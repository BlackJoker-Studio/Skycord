//! Plugin manifest (`plugin.json`), permissions and dependency checks.
//!
//! **Status in Skycord 0.1:** plugins can be validated, installed,
//! enabled/disabled and dependency-checked. *Executing* plugin code is
//! planned for the WebAssembly runtime (Phase 5) and is not available yet;
//! Skycord says so in its UI instead of pretending plugins run.

use crate::common::{validate_package_path, CommonMeta, ExtensionId};
use crate::error::{Issues, SdkError};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Capabilities a plugin can request. Nothing is granted implicitly; the
/// user approves the list at install time.
///
/// There is deliberately **no** permission for Discord tokens, credentials,
/// arbitrary file system access or process execution: such access cannot be
/// requested at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Permission {
    /// Read and write the plugin's own settings.
    Settings,
    /// Inject additional, validated CSS.
    Styles,
    /// Play sounds from installed soundpacks.
    Sounds,
    /// Show desktop notifications.
    Notifications,
    /// Read the content of messages in the currently open channel.
    ReadMessages,
    /// HTTPS requests to the hosts listed in `network`.
    Network,
}

impl Permission {
    /// Permissions that expose user content or leave the machine.
    pub fn is_sensitive(self) -> bool {
        matches!(self, Self::ReadMessages | Self::Network)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PluginManifest {
    #[serde(flatten)]
    pub meta: CommonMeta,
    /// Package-relative entry point. Must be a `.wasm` module.
    pub entry: String,
    #[serde(default)]
    pub permissions: BTreeSet<Permission>,
    /// Hosts reachable with the `network` permission (no wildcards).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub network: Vec<String>,
    /// Other plugins this one needs, with a semver requirement.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dependencies: BTreeMap<ExtensionId, semver::VersionReq>,
    /// Optional settings the user can change.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settings: Vec<PluginSetting>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginSetting {
    pub key: String,
    pub label: crate::LocalizedText,
    #[serde(flatten)]
    pub kind: SettingKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum SettingKind {
    Toggle {
        default: bool,
    },
    Text {
        default: String,
    },
    Choice {
        options: Vec<String>,
        default: String,
    },
}

fn valid_host(h: &str) -> bool {
    !h.is_empty()
        && h.len() <= 253
        && h.contains('.')
        && h.split('.').all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && l.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
                && !l.starts_with('-')
                && !l.ends_with('-')
        })
}

impl PluginManifest {
    pub fn from_json(src: &str) -> Result<Self, SdkError> {
        let m: Self = serde_json::from_str(src)?;
        m.validate()?;
        Ok(m)
    }

    pub fn validate(&self) -> Result<(), SdkError> {
        let mut issues = Issues::default();
        self.meta.validate(&mut issues);
        match validate_package_path(&self.entry) {
            Err(e) => issues.push("entry", "path.invalid", e),
            Ok(()) if !self.entry.ends_with(".wasm") => {
                issues.push("entry", "entry.type", "entry must be a .wasm module")
            }
            _ => {}
        }
        let has_net = self.permissions.contains(&Permission::Network);
        if has_net && self.network.is_empty() {
            issues.push(
                "network",
                "network.missing",
                "the network permission needs a host list",
            );
        }
        if !has_net && !self.network.is_empty() {
            issues.push(
                "network",
                "network.unused",
                "hosts listed without the network permission",
            );
        }
        for h in &self.network {
            if !valid_host(h) {
                issues.push(
                    "network",
                    "network.host",
                    format!("`{h}` is not a plain lowercase host name"),
                );
            }
        }
        if self.dependencies.contains_key(&self.meta.id) {
            issues.push(
                "dependencies",
                "deps.self",
                "a plugin cannot depend on itself",
            );
        }
        let mut keys = BTreeSet::new();
        for (i, s) in self.settings.iter().enumerate() {
            let f = format!("settings[{i}]");
            if s.key.is_empty()
                || s.key.len() > 40
                || !s.key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            {
                issues.push(&f, "setting.key", "key must be 1–40 chars of a-z, 0-9, _");
            }
            if !keys.insert(s.key.clone()) {
                issues.push(&f, "setting.duplicate", "duplicate setting key");
            }
            s.label.validate(&format!("{f}.label"), 80, &mut issues);
            if let SettingKind::Choice { options, default } = &s.kind {
                if options.is_empty() || !options.contains(default) {
                    issues.push(&f, "setting.choice", "default must be one of the options");
                }
            }
        }
        issues.into_result()
    }
}

/// Host functions of plugin API v1 and the permission each one needs.
pub const HOST_FUNCTIONS: &[(&str, Option<Permission>)] = &[
    ("log", None),
    ("setting_get", Some(Permission::Settings)),
    ("setting_set", Some(Permission::Settings)),
    ("add_css", Some(Permission::Styles)),
    ("notify", Some(Permission::Notifications)),
];

/// Permissions that Skycord's host API v1 can actually grant.
pub fn host_supports(p: Permission) -> bool {
    !matches!(
        p,
        Permission::ReadMessages | Permission::Network | Permission::Sounds
    )
}

/// Statically check a WebAssembly module against its manifest, exactly
/// like Skycord does before running it: valid module, only `skycord.*`
/// imports, each import covered by a declared permission, and the
/// required `skycord_init` export present.
pub fn check_module(manifest: &PluginManifest, wasm: &[u8]) -> Vec<String> {
    let mut problems = Vec::new();
    for p in &manifest.permissions {
        if !host_supports(*p) {
            problems.push(format!(
                "permission `{}` is not available in host API v1",
                serde_json::to_value(p)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_owned))
                    .unwrap_or_default()
            ));
        }
    }
    if let Err(e) = wasmparser::Validator::new().validate_all(wasm) {
        problems.push(format!("invalid WebAssembly module: {e}"));
        return problems;
    }
    let mut has_init = false;
    for payload in wasmparser::Parser::new(0).parse_all(wasm) {
        match payload {
            Ok(wasmparser::Payload::ImportSection(reader)) => {
                for imp in reader.into_imports() {
                    let imp = match imp {
                        Ok(i) => i,
                        Err(e) => {
                            problems.push(format!("unreadable import section: {e}"));
                            break;
                        }
                    };
                    let full = format!("{}.{}", imp.module, imp.name);
                    if imp.module != "skycord" {
                        problems.push(format!("unknown import `{full}`"));
                        continue;
                    }
                    match HOST_FUNCTIONS.iter().find(|(n, _)| *n == imp.name) {
                        None => problems.push(format!("unknown host function `{full}`")),
                        Some((_, Some(p))) if !manifest.permissions.contains(p) => {
                            problems.push(format!(
                                "`{full}` needs the `{}` permission",
                                serde_json::to_value(p)
                                    .ok()
                                    .and_then(|v| v.as_str().map(str::to_owned))
                                    .unwrap_or_default()
                            ))
                        }
                        _ => {}
                    }
                }
            }
            Ok(wasmparser::Payload::ExportSection(reader)) => {
                for exp in reader.into_iter().flatten() {
                    if exp.name == "skycord_init" {
                        has_init = true;
                    }
                }
            }
            Err(e) => problems.push(format!("cannot read module: {e}")),
            _ => {}
        }
    }
    if !has_init {
        problems.push("module does not export `skycord_init`".into());
    }
    problems
}

/// Result of checking one plugin's dependencies against what is installed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum DependencyProblem {
    Missing {
        id: ExtensionId,
        required: String,
    },
    WrongVersion {
        id: ExtensionId,
        required: String,
        installed: String,
    },
    Disabled {
        id: ExtensionId,
    },
}

/// Check `plugin`'s dependencies. `installed` maps id → (version, enabled).
pub fn check_dependencies(
    plugin: &PluginManifest,
    installed: &BTreeMap<ExtensionId, (semver::Version, bool)>,
) -> Vec<DependencyProblem> {
    plugin
        .dependencies
        .iter()
        .filter_map(|(id, req)| match installed.get(id) {
            None => Some(DependencyProblem::Missing {
                id: id.clone(),
                required: req.to_string(),
            }),
            Some((v, _)) if !req.matches(v) => Some(DependencyProblem::WrongVersion {
                id: id.clone(),
                required: req.to_string(),
                installed: v.to_string(),
            }),
            Some((_, false)) => Some(DependencyProblem::Disabled { id: id.clone() }),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: &str = r#"{
      "schema": 1, "id": "dev.example.hello", "name": "Hello", "version": "0.1.0",
      "author": "Example", "license": "MIT", "minSkycord": "0.1.0",
      "entry": "plugin.wasm", "permissions": ["settings", "network"],
      "network": ["api.example.org"],
      "dependencies": { "dev.example.base": "^1.2" },
      "settings": [ { "key": "greeting", "label": "Greeting", "type": "text", "default": "Hi" } ]
    }"#;

    #[test]
    fn parses() {
        let p = PluginManifest::from_json(P).unwrap();
        assert!(p.permissions.contains(&Permission::Network));
    }

    #[test]
    fn rejects_unknown_permission() {
        assert!(PluginManifest::from_json(
            &P.replace("\"settings\", \"network\"", "\"discord-token\"")
        )
        .is_err());
    }

    #[test]
    fn rejects_wildcard_hosts_and_js_entry() {
        assert!(PluginManifest::from_json(&P.replace("api.example.org", "*.example.org")).is_err());
        assert!(PluginManifest::from_json(&P.replace("plugin.wasm", "plugin.js")).is_err());
    }

    #[test]
    fn deps() {
        let p = PluginManifest::from_json(P).unwrap();
        let base = ExtensionId::parse("dev.example.base").unwrap();
        let mut inst = BTreeMap::new();
        assert!(matches!(
            check_dependencies(&p, &inst)[0],
            DependencyProblem::Missing { .. }
        ));
        inst.insert(base.clone(), ("1.0.0".parse().unwrap(), true));
        assert!(matches!(
            check_dependencies(&p, &inst)[0],
            DependencyProblem::WrongVersion { .. }
        ));
        inst.insert(base.clone(), ("1.3.0".parse().unwrap(), false));
        assert!(matches!(
            check_dependencies(&p, &inst)[0],
            DependencyProblem::Disabled { .. }
        ));
        inst.insert(base, ("1.3.0".parse().unwrap(), true));
        assert!(check_dependencies(&p, &inst).is_empty());
    }
}

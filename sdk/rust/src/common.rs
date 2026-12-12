use crate::error::Issues;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

/// The kinds of extension Skycord understands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExtensionKind {
    Theme,
    Plugin,
    Soundpack,
}

/// A reverse-DNS style identifier such as `skycord.classic-2012` or
/// `dev.example.my-plugin`.
///
/// Rules: 3–64 characters, lowercase ASCII letters, digits, `.` and `-`,
/// at least two dot-separated segments, every segment starts with a letter.
/// Because identifiers are also used as directory names, these rules make
/// path traversal through an id impossible.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ExtensionId(String);

fn id_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[a-z][a-z0-9-]*(\.[a-z][a-z0-9-]*)+$").expect("valid regex"))
}

impl ExtensionId {
    pub fn parse(value: &str) -> Result<Self, String> {
        if value.len() < 3 || value.len() > 64 {
            return Err("id must be between 3 and 64 characters".into());
        }
        if !id_regex().is_match(value) {
            return Err(
                "id must be lowercase reverse-DNS, e.g. `dev.example.my-theme` (a-z, 0-9, '-', '.')"
                    .into(),
            );
        }
        if value.contains("--") || value.ends_with('-') || value.contains("-.") {
            return Err("id segments must not end with '-' or contain '--'".into());
        }
        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Ids in the `skycord.` namespace are reserved for official extensions.
    pub fn is_official_namespace(&self) -> bool {
        self.0.starts_with("skycord.")
    }
}

impl TryFrom<String> for ExtensionId {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<ExtensionId> for String {
    fn from(value: ExtensionId) -> Self {
        value.0
    }
}

impl fmt::Display for ExtensionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Text that is either a plain string or a map of language code to string.
///
/// ```json
/// "name": "Classic 2012"
/// "name": { "en": "Classic 2012", "de": "Klassisch 2012" }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LocalizedText {
    Plain(String),
    Localized(BTreeMap<String, String>),
}

impl LocalizedText {
    /// Resolve for a language, falling back to English and then to any entry.
    pub fn get(&self, lang: &str) -> &str {
        match self {
            Self::Plain(s) => s,
            Self::Localized(map) => map
                .get(lang)
                .or_else(|| map.get("en"))
                .or_else(|| map.values().next())
                .map(String::as_str)
                .unwrap_or(""),
        }
    }

    pub(crate) fn validate(&self, field: &str, max_len: usize, issues: &mut Issues) {
        let values: Vec<&String> = match self {
            Self::Plain(s) => vec![s],
            Self::Localized(m) => {
                if m.is_empty() {
                    issues.push(field, "text.empty", "at least one language is required");
                }
                for k in m.keys() {
                    if !(k.len() == 2 && k.chars().all(|c| c.is_ascii_lowercase())) {
                        issues.push(
                            format!("{field}.{k}"),
                            "text.lang",
                            "language keys must be two-letter ISO 639-1 codes",
                        );
                    }
                }
                m.values().collect()
            }
        };
        for v in values {
            if v.trim().is_empty() {
                issues.push(field, "text.empty", "text must not be empty");
            }
            if v.chars().count() > max_len {
                issues.push(
                    field,
                    "text.length",
                    format!("text exceeds {max_len} characters"),
                );
            }
            if v.chars().any(|c| c.is_control() && c != '\n') {
                issues.push(
                    field,
                    "text.control",
                    "text must not contain control characters",
                );
            }
        }
    }
}

/// Metadata shared by every extension manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommonMeta {
    /// Manifest schema version. Must be `1` for this SDK.
    pub schema: u32,
    pub id: ExtensionId,
    pub name: LocalizedText,
    pub version: semver::Version,
    pub author: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<LocalizedText>,
    /// SPDX license expression, e.g. `MIT`, `CC0-1.0`, `MIT OR Apache-2.0`.
    pub license: String,
    /// Lowest Skycord version this extension supports.
    pub min_skycord: semver::Version,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homepage: Option<String>,
}

fn spdx_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^[A-Za-z0-9.+-]+( (AND|OR|WITH) [A-Za-z0-9.+-]+)*$").expect("valid regex")
    })
}

impl CommonMeta {
    pub(crate) fn validate(&self, issues: &mut Issues) {
        if self.schema != crate::SCHEMA_VERSION {
            issues.push(
                "schema",
                "schema.unsupported",
                format!(
                    "schema {} is not supported (expected {})",
                    self.schema,
                    crate::SCHEMA_VERSION
                ),
            );
        }
        self.name.validate("name", 64, issues);
        if let Some(d) = &self.description {
            d.validate("description", 500, issues);
        }
        let author = self.author.trim();
        if author.is_empty() || author.chars().count() > 64 {
            issues.push("author", "author.invalid", "author must be 1–64 characters");
        }
        if !spdx_regex().is_match(&self.license) {
            issues.push(
                "license",
                "license.invalid",
                "license must be an SPDX expression",
            );
        }
        if let Some(h) = &self.homepage {
            if !h.starts_with("https://") || h.len() > 200 {
                issues.push(
                    "homepage",
                    "homepage.invalid",
                    "homepage must be an https:// URL",
                );
            }
        }
    }

    /// Whether this extension can run on the given Skycord version.
    ///
    /// Pre-releases count as their release: an extension requiring `0.2.0`
    /// runs on `0.2.0-alpha.1`, because features are introduced during the
    /// pre-release phase of a version.
    pub fn supports(&self, skycord: &semver::Version) -> bool {
        semver::Version::new(skycord.major, skycord.minor, skycord.patch) >= self.min_skycord
    }
}

/// Validate a path that points *inside* an extension package.
///
/// Only relative, forward-slash paths made of safe characters are accepted.
/// `..`, absolute paths, drive letters, backslashes and hidden files are
/// rejected so a manifest can never reference files outside its package.
pub fn validate_package_path(path: &str) -> Result<(), &'static str> {
    if path.is_empty() || path.len() > 200 {
        return Err("path must be 1–200 characters");
    }
    if path.starts_with('/') || path.contains('\\') || path.contains(':') {
        return Err("path must be relative and use '/'");
    }
    for seg in path.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." || seg.starts_with('.') {
            return Err("path must not contain empty, '.', '..' or hidden segments");
        }
        if !seg
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        {
            return Err("path may only contain a-z, A-Z, 0-9, '-', '_' and '.'");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids() {
        assert!(ExtensionId::parse("skycord.classic-2012").is_ok());
        assert!(ExtensionId::parse("dev.example.my-plugin").is_ok());
        for bad in [
            "classic",
            "Sky.cord",
            "a..b",
            "../evil.x",
            "a.b/c",
            "x.-y",
            "a.b-",
            "1a.b",
            "a.b--c",
        ] {
            assert!(ExtensionId::parse(bad).is_err(), "{bad} should be rejected");
        }
    }

    #[test]
    fn package_paths() {
        assert!(validate_package_path("theme.css").is_ok());
        assert!(validate_package_path("img/bg-1.png").is_ok());
        for bad in [
            "../x",
            "/etc/passwd",
            "a\\b",
            "C:/x",
            "a//b",
            ".hidden",
            "a/./b",
            "a b",
        ] {
            assert!(
                validate_package_path(bad).is_err(),
                "{bad} should be rejected"
            );
        }
    }

    #[test]
    fn prerelease_supports_its_release() {
        let m: CommonMeta = serde_json::from_str(
            r#"{"schema":1,"id":"dev.x.y","name":"Y","version":"1.0.0","author":"A","license":"MIT","minSkycord":"0.2.0"}"#,
        )
        .unwrap();
        assert!(m.supports(&"0.2.0-alpha.1".parse().unwrap()));
        assert!(m.supports(&"0.3.0".parse().unwrap()));
        assert!(!m.supports(&"0.1.9".parse().unwrap()));
    }

    #[test]
    fn localized_fallback() {
        let t: LocalizedText = serde_json::from_str(r#"{"en":"Hello","de":"Hallo"}"#).unwrap();
        assert_eq!(t.get("de"), "Hallo");
        assert_eq!(t.get("fr"), "Hello");
    }
}

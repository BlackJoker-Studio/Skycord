//! Validation of an unpacked extension directory.
//!
//! This is the exact check Skycord runs before installing an extension, so
//! authors can run it locally or in CI (see the `skycord-validate` tool).

use crate::css::check_stylesheet;
use crate::error::{SdkError, ValidationIssue};
use crate::plugin::PluginManifest;
use crate::soundpack::{SoundpackManifest, MAX_SOUND_BYTES};
use crate::theme::ThemeManifest;
use crate::{ExtensionKind, PLUGIN_MANIFEST, SOUNDPACK_MANIFEST, THEME_MANIFEST};
use std::fs;
use std::path::Path;

/// Largest manifest Skycord will read.
pub const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
/// Largest single asset (images, fonts).
pub const MAX_ASSET_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone)]
pub enum Manifest {
    Theme(ThemeManifest),
    Plugin(PluginManifest),
    Soundpack(SoundpackManifest),
}

impl Manifest {
    pub fn kind(&self) -> ExtensionKind {
        match self {
            Self::Theme(_) => ExtensionKind::Theme,
            Self::Plugin(_) => ExtensionKind::Plugin,
            Self::Soundpack(_) => ExtensionKind::Soundpack,
        }
    }
    pub fn meta(&self) -> &crate::common::CommonMeta {
        match self {
            Self::Theme(m) => &m.meta,
            Self::Plugin(m) => &m.meta,
            Self::Soundpack(m) => &m.meta,
        }
    }
}

/// Validated extension plus the stylesheet (themes only) after checking.
#[derive(Debug, Clone)]
pub struct ValidatedPackage {
    pub manifest: Manifest,
    pub stylesheet: Option<crate::css::CheckedCss>,
}

fn issue(field: impl Into<String>, code: &'static str, msg: impl Into<String>) -> ValidationIssue {
    ValidationIssue::new(field, code, msg)
}

fn read_limited(
    path: &Path,
    max: u64,
    field: &str,
    issues: &mut Vec<ValidationIssue>,
) -> Option<String> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => {
            issues.push(issue(field, "file.missing", "file not found"));
            return None;
        }
    };
    if !meta.is_file() {
        issues.push(issue(
            field,
            "file.type",
            "not a regular file (symlinks are not allowed)",
        ));
        return None;
    }
    if meta.len() > max {
        issues.push(issue(
            field,
            "file.size",
            format!("file exceeds {max} bytes"),
        ));
        return None;
    }
    match fs::read_to_string(path) {
        Ok(s) => Some(s),
        Err(e) => {
            issues.push(issue(field, "file.read", e.to_string()));
            None
        }
    }
}

fn check_file(root: &Path, rel: &str, max: u64, field: &str, issues: &mut Vec<ValidationIssue>) {
    match fs::symlink_metadata(root.join(rel)) {
        Err(_) => issues.push(issue(
            field,
            "file.missing",
            format!("`{rel}` not found in package"),
        )),
        Ok(m) if !m.is_file() => issues.push(issue(
            field,
            "file.type",
            format!("`{rel}` is not a regular file"),
        )),
        Ok(m) if m.len() > max => issues.push(issue(
            field,
            "file.size",
            format!("`{rel}` exceeds {max} bytes"),
        )),
        Ok(_) => {}
    }
}

fn read_head(p: &Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut buf = vec![0u8; 16];
    let n = fs::File::open(p)?.read(&mut buf)?;
    buf.truncate(n);
    Ok(buf)
}

fn sdk_issues(e: SdkError) -> Vec<ValidationIssue> {
    match e {
        SdkError::Invalid(v) => v,
        SdkError::Json(j) => vec![issue("manifest", "manifest.json", j.to_string())],
    }
}

/// Detect the extension type from its manifest file and validate everything.
pub fn validate_dir(root: &Path) -> Result<ValidatedPackage, Vec<ValidationIssue>> {
    let candidates = [
        (THEME_MANIFEST, ExtensionKind::Theme),
        (PLUGIN_MANIFEST, ExtensionKind::Plugin),
        (SOUNDPACK_MANIFEST, ExtensionKind::Soundpack),
    ];
    let found: Vec<_> = candidates
        .iter()
        .filter(|(f, _)| root.join(f).exists())
        .collect();
    let (file, kind) = match found.as_slice() {
        [one] => **one,
        [] => {
            return Err(vec![issue(
                "manifest",
                "manifest.missing",
                "no theme.json, plugin.json or soundpack.json found",
            )])
        }
        _ => {
            return Err(vec![issue(
                "manifest",
                "manifest.ambiguous",
                "package contains more than one manifest",
            )])
        }
    };

    let mut issues = Vec::new();
    let Some(src) = read_limited(&root.join(file), MAX_MANIFEST_BYTES, file, &mut issues) else {
        return Err(issues);
    };

    let result = match kind {
        ExtensionKind::Theme => ThemeManifest::from_json(&src).map(Manifest::Theme),
        ExtensionKind::Plugin => PluginManifest::from_json(&src).map(Manifest::Plugin),
        ExtensionKind::Soundpack => SoundpackManifest::from_json(&src).map(Manifest::Soundpack),
    };
    let manifest = match result {
        Ok(m) => m,
        Err(e) => return Err(sdk_issues(e)),
    };

    let mut stylesheet = None;
    match &manifest {
        Manifest::Theme(t) => {
            if let Some(css_path) = &t.stylesheet {
                if let Some(css) = read_limited(
                    &root.join(css_path),
                    crate::css::MAX_CSS_BYTES as u64,
                    css_path,
                    &mut issues,
                ) {
                    match check_stylesheet(&css, css_path) {
                        Ok(checked) => {
                            for f in &checked.referenced_files {
                                check_file(root, f, MAX_ASSET_BYTES, css_path, &mut issues);
                            }
                            stylesheet = Some(checked);
                        }
                        Err(v) => issues.extend(v),
                    }
                }
            }
            if let Some(p) = &t.preview {
                check_file(root, p, MAX_ASSET_BYTES, "preview", &mut issues);
            }
        }
        Manifest::Soundpack(s) => {
            for (ev, f) in &s.sounds {
                let field = format!("sounds.{}", ev.key());
                check_file(root, f, MAX_SOUND_BYTES, &field, &mut issues);
                let ext = f.rsplit('.').next().unwrap_or("");
                if let Ok(head) = read_head(&root.join(f)) {
                    if !crate::soundpack::audio_magic_ok(ext, &head) {
                        issues.push(issue(
                            field,
                            "file.content",
                            format!("`{f}` is not a valid .{ext} file"),
                        ));
                    }
                }
            }
        }
        Manifest::Plugin(p) => {
            check_file(root, &p.entry, 16 * 1024 * 1024, "entry", &mut issues);
            if let Ok(wasm) = fs::read(root.join(&p.entry)) {
                for problem in crate::plugin::check_module(p, &wasm) {
                    issues.push(issue("entry", "plugin.module", problem));
                }
            }
        }
    }

    if issues.is_empty() {
        Ok(ValidatedPackage {
            manifest,
            stylesheet,
        })
    } else {
        Err(issues)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("skysdk-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn theme_dir_with_missing_asset_fails() {
        let d = tmp("theme");
        fs::write(
            d.join("theme.json"),
            r#"{"schema":1,"id":"dev.example.t","name":"T","version":"1.0.0","author":"A","license":"MIT",
            "minSkycord":"0.1.0","appearance":"light","stylesheet":"theme.css"}"#,
        )
        .unwrap();
        fs::write(d.join("theme.css"), ".a{background:url(bg.png)}").unwrap();
        let err = validate_dir(&d).unwrap_err();
        assert!(err.iter().any(|i| i.code == "file.missing"));
        fs::write(d.join("bg.png"), [0u8; 8]).unwrap();
        let ok = validate_dir(&d).unwrap();
        assert_eq!(ok.stylesheet.unwrap().referenced_files, vec!["bg.png"]);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn ambiguous_manifest() {
        let d = tmp("amb");
        fs::write(d.join("theme.json"), "{}").unwrap();
        fs::write(d.join("plugin.json"), "{}").unwrap();
        assert_eq!(validate_dir(&d).unwrap_err()[0].code, "manifest.ambiguous");
        fs::remove_dir_all(d).unwrap();
    }
}

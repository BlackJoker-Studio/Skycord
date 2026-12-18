//! Theme manifest (`theme.json`) and design tokens.
//!
//! A theme is data, never code: a set of typed design tokens plus an optional
//! stylesheet that is validated by [`crate::css::check_stylesheet`].
//!
//! Tokens compile to CSS custom properties named `--sky-<token with . → ->`,
//! e.g. `color.accent` → `--sky-color-accent`. The Discord integration bridge
//! maps these properties onto the client's own variables; that mapping is
//! versioned separately so a Discord UI change never breaks theme files.

use crate::common::{validate_package_path, CommonMeta, ExtensionId, LocalizedText};
use crate::error::{Issues, SdkError};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// File types a theme may reference from its stylesheet or `preview` field.
pub const ASSET_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "woff2"];

/// Value type of a design token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TokenType {
    /// `#rgb`, `#rrggbb`, `#rrggbbaa`, `rgb()/rgba()/hsl()/hsla()` or `transparent`.
    Color,
    /// Comma separated list of font family names.
    Font,
    /// `0`, or a number with `px`, `rem`, `em` or `%`.
    Length,
    /// Milliseconds, e.g. `150ms`.
    Duration,
    /// `true` / `false`.
    Flag,
}

/// Every token a theme may set, with its type and the documented default
/// (the neutral Skycord default theme). Order is the documentation order.
pub const TOKENS: &[(&str, TokenType, &str)] = &[
    ("color.background", TokenType::Color, "#ffffff"),
    ("color.surface", TokenType::Color, "#f4f7fa"),
    ("color.surfaceAlt", TokenType::Color, "#e6edf3"),
    ("color.sidebar", TokenType::Color, "#eef3f7"),
    ("color.titlebar", TokenType::Color, "#d9e6f0"),
    ("color.titlebarText", TokenType::Color, "#1f2a33"),
    ("color.chatBackground", TokenType::Color, "#ffffff"),
    ("color.text", TokenType::Color, "#1f2a33"),
    ("color.textMuted", TokenType::Color, "#56646f"),
    ("color.link", TokenType::Color, "#0b6fb3"),
    ("color.accent", TokenType::Color, "#1672bb"),
    ("color.accentText", TokenType::Color, "#ffffff"),
    ("color.border", TokenType::Color, "#c5d3de"),
    ("color.selection", TokenType::Color, "#cfe6f7"),
    ("color.bubbleIn", TokenType::Color, "#ffffff"),
    ("color.bubbleInText", TokenType::Color, "#1f2a33"),
    ("color.bubbleOut", TokenType::Color, "#dff1fc"),
    ("color.bubbleOutText", TokenType::Color, "#1f2a33"),
    ("color.statusOnline", TokenType::Color, "#3b962c"),
    ("color.statusIdle", TokenType::Color, "#d99a00"),
    ("color.statusDnd", TokenType::Color, "#d93a3a"),
    ("color.statusOffline", TokenType::Color, "#9aa7b2"),
    ("color.danger", TokenType::Color, "#c62f2f"),
    (
        "font.family",
        TokenType::Font,
        "\"Segoe UI\", Tahoma, Arial, sans-serif",
    ),
    ("font.size", TokenType::Length, "13px"),
    ("font.sizeSmall", TokenType::Length, "11px"),
    ("radius.avatar", TokenType::Length, "50%"),
    ("radius.bubble", TokenType::Length, "6px"),
    ("radius.control", TokenType::Length, "3px"),
    ("spacing.unit", TokenType::Length, "4px"),
    ("spacing.listRow", TokenType::Length, "28px"),
    ("animation.duration", TokenType::Duration, "120ms"),
    ("layout.hideServerBar", TokenType::Flag, "false"),
    ("layout.compact", TokenType::Flag, "false"),
    ("layout.showTimestamps", TokenType::Flag, "true"),
    ("layout.bubbles", TokenType::Flag, "true"),
    ("effect.gradients", TokenType::Flag, "false"),
];

/// Tokens introduced after SDK 0.1. Themes using them need
/// `minSkycord >= 0.2.0`, because older Skycord versions reject unknown tokens.
pub const TOKENS_SINCE_0_2: &[&str] = &[
    "color.titlebarText",
    "color.chatBackground",
    "layout.compact",
    "layout.showTimestamps",
    "layout.bubbles",
    // since 0.2.0-alpha.3
    "effect.gradients",
];

pub fn token_type(name: &str) -> Option<TokenType> {
    TOKENS
        .iter()
        .find(|(n, _, _)| *n == name)
        .map(|(_, t, _)| *t)
}

/// CSS custom property name for a token.
pub fn css_var(name: &str) -> String {
    let mut out = String::from("--sky-");
    for c in name.chars() {
        match c {
            '.' => out.push('-'),
            c if c.is_ascii_uppercase() => {
                out.push('-');
                out.push(c.to_ascii_lowercase());
            }
            c => out.push(c),
        }
    }
    out
}

fn re(cell: &'static OnceLock<Regex>, pat: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pat).expect("valid regex"))
}

/// Validate a token value against its type.
pub fn check_value(ty: TokenType, value: &str) -> bool {
    static COLOR_HEX: OnceLock<Regex> = OnceLock::new();
    static COLOR_FN: OnceLock<Regex> = OnceLock::new();
    static FONT: OnceLock<Regex> = OnceLock::new();
    static LENGTH: OnceLock<Regex> = OnceLock::new();
    static DURATION: OnceLock<Regex> = OnceLock::new();
    if value.len() > 120 {
        return false;
    }
    match ty {
        TokenType::Color => value == "transparent"
            || re(
                &COLOR_HEX,
                r"^#([0-9a-fA-F]{3}|[0-9a-fA-F]{4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$",
            )
            .is_match(value)
            || re(
                &COLOR_FN,
                r"^(rgb|rgba|hsl|hsla)\(\s*[0-9.]+%?\s*(,\s*[0-9.]+%?\s*){2}(,\s*[0-9.]+%?\s*)?\)$",
            )
            .is_match(value),
        TokenType::Font => re(&FONT, r#"^[A-Za-z0-9 ,"'-]+$"#).is_match(value),
        TokenType::Length => {
            re(&LENGTH, r"^(0|[0-9]{1,4}(\.[0-9]{1,3})?(px|rem|em|%))$").is_match(value)
        }
        TokenType::Duration => re(&DURATION, r"^[0-9]{1,4}ms$").is_match(value),
        TokenType::Flag => value == "true" || value == "false",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ThemeManifest {
    #[serde(flatten)]
    pub meta: CommonMeta,
    /// `light` or `dark` – lets the client pick matching defaults.
    pub appearance: Appearance,
    /// Design tokens. Unknown tokens are rejected.
    #[serde(default)]
    pub tokens: BTreeMap<String, String>,
    /// Optional package-relative stylesheet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stylesheet: Option<String>,
    /// Optional package-relative preview image (png/jpg/webp).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview: Option<String>,
    /// Optional soundpack the theme suggests (the user still decides).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub soundpack: Option<ExtensionId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tagline: Option<LocalizedText>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    Light,
    Dark,
}

impl ThemeManifest {
    pub fn from_json(src: &str) -> Result<Self, SdkError> {
        let m: Self = serde_json::from_str(src)?;
        m.validate()?;
        Ok(m)
    }

    pub fn validate(&self) -> Result<(), SdkError> {
        let mut issues = Issues::default();
        self.meta.validate(&mut issues);
        let v02 = semver::Version::new(0, 2, 0);
        for (k, v) in &self.tokens {
            if TOKENS_SINCE_0_2.contains(&k.as_str()) && self.meta.min_skycord < v02 {
                issues.push(
                    format!("tokens.{k}"),
                    "token.min_version",
                    "this token needs \"minSkycord\": \"0.2.0\" or later",
                );
            }
            match token_type(k) {
                None => issues.push(format!("tokens.{k}"), "token.unknown", "unknown token"),
                Some(t) if !check_value(t, v) => issues.push(
                    format!("tokens.{k}"),
                    "token.value",
                    format!("`{v}` is not a valid {t:?} value"),
                ),
                _ => {}
            }
        }
        if let Some(s) = &self.stylesheet {
            if let Err(e) = validate_package_path(s) {
                issues.push("stylesheet", "path.invalid", e);
            } else if !s.ends_with(".css") {
                issues.push("stylesheet", "path.type", "stylesheet must be a .css file");
            }
        }
        if let Some(p) = &self.preview {
            if let Err(e) = validate_package_path(p) {
                issues.push("preview", "path.invalid", e);
            } else if !["png", "jpg", "jpeg", "webp"]
                .iter()
                .any(|ext| p.to_ascii_lowercase().ends_with(&format!(".{ext}")))
            {
                issues.push("preview", "path.type", "preview must be png, jpg or webp");
            }
        }
        if let Some(t) = &self.tagline {
            t.validate("tagline", 120, &mut issues);
        }
        issues.into_result()
    }

    /// Resolved tokens: defaults overlaid with the theme's own values.
    pub fn resolved_tokens(&self) -> BTreeMap<&'static str, String> {
        TOKENS
            .iter()
            .map(|(name, _, default)| {
                let v = self
                    .tokens
                    .get(*name)
                    .cloned()
                    .unwrap_or_else(|| (*default).to_owned());
                (*name, v)
            })
            .collect()
    }

    /// The `:root { --sky-…: … }` block for this theme, including the
    /// derived `--sky-x-*` palette (see [`crate::palette`]).
    pub fn token_css(&self) -> String {
        crate::palette::root_css(&self.resolved_tokens(), self.is_dark())
    }

    pub fn is_dark(&self) -> bool {
        matches!(self.appearance, Appearance::Dark)
    }

    /// Derived palette and contrast report for this theme.
    pub fn analyze(&self) -> crate::palette::Derived {
        crate::palette::derive(&self.resolved_tokens(), self.is_dark())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: &str = r##"{
      "schema": 1, "id": "dev.example.blue", "name": "Blue", "version": "1.0.0",
      "author": "Example", "license": "MIT", "minSkycord": "0.1.0", "appearance": "light",
      "tokens": { "color.accent": "#00aaee", "radius.bubble": "8px" }
    }"##;

    #[test]
    fn parses_and_compiles() {
        let t = ThemeManifest::from_json(MIN).unwrap();
        let css = t.token_css();
        assert!(css.contains("--sky-color-accent: #00aaee;"));
        assert!(css.contains("--sky-color-surface-alt: #e6edf3;"));
        assert!(css.contains("--sky-layout-hide-server-bar: false;"));
    }

    #[test]
    fn rejects_bad_tokens() {
        let bad = MIN.replace("#00aaee", "red; } body { background: url(https://x)");
        assert!(ThemeManifest::from_json(&bad).is_err());
        let unknown = MIN.replace("radius.bubble", "radius.wobble");
        assert!(ThemeManifest::from_json(&unknown).is_err());
    }

    #[test]
    fn rejects_unknown_fields_and_bad_paths() {
        let extra = MIN.replace("\"appearance\"", "\"script\": \"x.js\", \"appearance\"");
        assert!(ThemeManifest::from_json(&extra).is_err());
        let path = MIN.replace("\"tokens\"", "\"stylesheet\": \"../x.css\", \"tokens\"");
        assert!(ThemeManifest::from_json(&path).is_err());
    }

    #[test]
    fn new_tokens_need_min_version() {
        let t = MIN.replace("\"radius.bubble\": \"8px\"", "\"layout.compact\": \"true\"");
        assert!(ThemeManifest::from_json(&t).is_err());
        assert!(ThemeManifest::from_json(
            &t.replace("\"minSkycord\": \"0.1.0\"", "\"minSkycord\": \"0.2.0\"")
        )
        .is_ok());
    }

    #[test]
    fn token_values() {
        assert!(check_value(TokenType::Color, "#abc"));
        assert!(check_value(TokenType::Color, "rgba(0, 0, 0, 0.5)"));
        assert!(!check_value(TokenType::Color, "url(x)"));
        assert!(check_value(TokenType::Length, "1.5rem"));
        assert!(!check_value(TokenType::Length, "calc(1px)"));
        assert!(check_value(TokenType::Font, "\"Segoe UI\", Arial"));
        assert!(!check_value(TokenType::Font, "x;}"));
    }
}

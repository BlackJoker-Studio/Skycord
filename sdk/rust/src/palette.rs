//! Derived palette and contrast report (theme engine 2.0).
//!
//! A theme sets a small set of colour tokens. Skycord derives every further
//! colour it needs from them – hover and pressed states, readable text on
//! each surface, input fields, tooltips, mentions, optional gradients – so
//! that backgrounds, text, borders and buttons stay consistent wherever the
//! theme is applied. Derived colours are emitted as `--sky-x-*` custom
//! properties next to the `--sky-*` tokens.
//!
//! Text colours are repaired automatically: if a token pair is below WCAG AA
//! (4.5:1), the derived colour is moved just far enough towards black or
//! white to be readable. The [`ContrastCheck`] list reports the original
//! ratio and the correction, so editors can warn about the combination.

use crate::color::{
    contrast, ensure_contrast, min_contrast, Rgba, AA_LARGE, AA_TEXT, BLACK, WHITE,
};
use serde::Serialize;
use std::collections::BTreeMap;

/// Result of one contrast check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Meets the target.
    Ok,
    /// Below the target but at least 3:1 – readable for large text only.
    Warn,
    /// Below 3:1 – hard to read.
    Fail,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContrastCheck {
    /// Stable id, e.g. `text-on-chat` (used for translations).
    pub id: &'static str,
    pub foreground: &'static str,
    pub backgrounds: Vec<&'static str>,
    /// Target ratio (4.5 for text, 3 for icons and status dots).
    pub target: f64,
    /// Lowest ratio of the theme's own colours, rounded to 2 decimals.
    pub ratio: f64,
    pub level: Level,
    /// Colour Skycord uses instead, if it had to repair the pair.
    pub corrected: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Derived {
    /// `--sky-x-*` name → value.
    pub variables: BTreeMap<String, String>,
    pub checks: Vec<ContrastCheck>,
    /// Background luminance says dark although the theme is declared light,
    /// or the other way round.
    pub appearance_mismatch: bool,
    pub dark: bool,
}

impl Derived {
    pub fn worst(&self) -> Level {
        if self.checks.iter().any(|c| c.level == Level::Fail) {
            Level::Fail
        } else if self.checks.iter().any(|c| c.level == Level::Warn) {
            Level::Warn
        } else {
            Level::Ok
        }
    }
}

struct Palette<'a> {
    tokens: &'a BTreeMap<&'static str, String>,
}

impl Palette<'_> {
    fn get(&self, name: &str) -> Rgba {
        self.tokens
            .get(name)
            .and_then(|v| Rgba::parse(v))
            .or_else(|| {
                crate::theme::TOKENS
                    .iter()
                    .find(|(n, _, _)| *n == name)
                    .and_then(|(_, _, d)| Rgba::parse(d))
            })
            .unwrap_or(BLACK)
    }
}

/// Repair a text/background pair. Near-white or near-black text keeps its
/// colour and the background moves; otherwise the text moves.
fn repair_pair(fg: Rgba, bg: Rgba) -> (Rgba, Rgba) {
    if contrast(fg, bg) >= AA_TEXT {
        return (fg, bg);
    }
    let l = fg.luminance();
    if !(0.02..=0.8).contains(&l) {
        let bg2 = ensure_contrast(bg, &[fg], AA_TEXT);
        if contrast(fg, bg2) >= AA_TEXT {
            return (fg, bg2);
        }
    }
    (ensure_contrast(fg, &[bg], AA_TEXT), bg)
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Pairs that are checked: (id, foreground, backgrounds, target, derived var).
const CHECKS: &[(&str, &str, &[&str], f64, &str)] = &[
    (
        "text-on-chat",
        "color.text",
        &["color.chatBackground"],
        AA_TEXT,
        "text",
    ),
    (
        "text-on-surfaces",
        "color.text",
        &["color.background", "color.surface", "color.sidebar"],
        AA_TEXT,
        "text",
    ),
    (
        "muted-on-chat",
        "color.textMuted",
        &["color.chatBackground"],
        AA_TEXT,
        "text-muted",
    ),
    (
        "muted-on-surfaces",
        "color.textMuted",
        &["color.background", "color.sidebar"],
        AA_TEXT,
        "text-muted",
    ),
    (
        "link-on-chat",
        "color.link",
        &["color.chatBackground", "color.background"],
        AA_TEXT,
        "link",
    ),
    (
        "button-text",
        "color.accentText",
        &["color.accent"],
        AA_TEXT,
        "accent-text",
    ),
    (
        "header-text",
        "color.titlebarText",
        &["color.titlebar"],
        AA_TEXT,
        "titlebar-text",
    ),
    (
        "bubble-in-text",
        "color.bubbleInText",
        &["color.bubbleIn"],
        AA_TEXT,
        "bubble-in-text",
    ),
    (
        "bubble-out-text",
        "color.bubbleOutText",
        &["color.bubbleOut"],
        AA_TEXT,
        "bubble-out-text",
    ),
    (
        "danger-text",
        "color.danger",
        &["color.background", "color.chatBackground"],
        AA_TEXT,
        "danger-text",
    ),
    (
        "status-online",
        "color.statusOnline",
        &["color.sidebar"],
        AA_LARGE,
        "",
    ),
];

/// Derive the full palette from resolved tokens (defaults already applied).
pub fn derive(tokens: &BTreeMap<&'static str, String>, declared_dark: bool) -> Derived {
    let p = Palette { tokens };
    let bg = p.get("color.background");
    let chat = p.get("color.chatBackground");
    let surface = p.get("color.surface");
    let surface_alt = p.get("color.surfaceAlt");
    let sidebar = p.get("color.sidebar");
    let titlebar = p.get("color.titlebar");
    let accent = p.get("color.accent");
    let border = p.get("color.border");
    let selection = p.get("color.selection");
    let dark = bg.over(WHITE).is_dark();

    let mut vars = BTreeMap::new();
    let mut set = |k: &str, v: String| {
        vars.insert(format!("--sky-x-{k}"), v);
    };

    let text_bgs = [chat, bg, surface, sidebar];
    let text = ensure_contrast(p.get("color.text"), &text_bgs, AA_TEXT);
    let muted = ensure_contrast(p.get("color.textMuted"), &[chat, bg, sidebar], AA_TEXT);
    set("scheme", if dark { "dark" } else { "light" }.into());
    set("text", text.hex());
    set("text-muted", muted.hex());
    set(
        "link",
        ensure_contrast(p.get("color.link"), &[chat, bg], AA_TEXT).hex(),
    );
    set(
        "icon",
        ensure_contrast(p.get("color.textMuted"), &[chat, bg, sidebar], AA_LARGE).hex(),
    );
    // White (or black) text on a brand colour: darken/lighten the colour a
    // little instead of turning classic white button text grey.
    let (titlebar_text, titlebar_bg) = repair_pair(p.get("color.titlebarText"), titlebar);
    let (accent_text, accent_bg) = repair_pair(p.get("color.accentText"), accent);
    set("titlebar", titlebar_bg.hex());
    set("titlebar-text", titlebar_text.hex());
    set("accent", accent_bg.hex());
    set("accent-text", accent_text.hex());
    set(
        "bubble-in-text",
        ensure_contrast(
            p.get("color.bubbleInText"),
            &[p.get("color.bubbleIn")],
            AA_TEXT,
        )
        .hex(),
    );
    set(
        "bubble-out-text",
        ensure_contrast(
            p.get("color.bubbleOutText"),
            &[p.get("color.bubbleOut")],
            AA_TEXT,
        )
        .hex(),
    );
    set(
        "danger-text",
        ensure_contrast(p.get("color.danger"), &[bg, chat], AA_TEXT).hex(),
    );

    // selected rows: whichever of text / accent text reads better on the selection
    let sel_fg = if contrast(p.get("color.accentText"), selection) >= contrast(text, selection) {
        p.get("color.accentText")
    } else {
        text
    };
    set(
        "selection-text",
        ensure_contrast(sel_fg, &[selection], AA_TEXT).hex(),
    );

    let (toward, hover_t, active_t) = if dark {
        (WHITE, 0.06, 0.12)
    } else {
        (BLACK, 0.05, 0.10)
    };
    set("hover", surface_alt.mix(text, hover_t).hex());
    set("active", surface_alt.mix(text, active_t).hex());
    set("border-strong", border.mix(text, 0.25).hex());
    set("accent-hover", accent_bg.mix(toward, 0.12).hex());
    set("accent-active", accent_bg.mix(toward, 0.22).hex());

    let input = if dark { bg.mix(WHITE, 0.05) } else { bg };
    set("input", input.hex());
    set("input-text", ensure_contrast(text, &[input], AA_TEXT).hex());
    let tooltip = if dark {
        bg.mix(WHITE, 0.14)
    } else {
        text.mix(BLACK, 0.15)
    };
    set("tooltip", tooltip.hex());
    set(
        "tooltip-text",
        ensure_contrast(if dark { text } else { bg }, &[tooltip], AA_TEXT).hex(),
    );
    set(
        "overlay",
        BLACK.with_alpha(if dark { 0.6 } else { 0.45 }).hex(),
    );
    set("scrollbar", border.mix(text, 0.2).hex());
    set("mention", accent.with_alpha(0.16).hex());
    set("button-secondary", surface_alt.hex());
    set("button-secondary-hover", surface_alt.mix(text, 0.08).hex());
    set(
        "button-secondary-text",
        ensure_contrast(text, &[surface_alt], AA_TEXT).hex(),
    );

    let gradients = tokens.get("effect.gradients").map(String::as_str) == Some("true");
    let grad = |c: Rgba, lift: f64| {
        if gradients {
            format!(
                "linear-gradient(180deg, {} 0%, {} 100%)",
                c.mix(WHITE, lift).hex(),
                c.hex()
            )
        } else {
            "none".into()
        }
    };
    set("titlebar-image", grad(titlebar_bg, 0.22));
    set("sidebar-image", grad(sidebar, 0.45));
    set("button-image", grad(accent_bg, 0.18));

    let mut checks = Vec::new();
    for (id, fg, bgs, target, derived) in CHECKS {
        let f = p.get(fg);
        let b: Vec<Rgba> = bgs.iter().map(|n| p.get(n)).collect();
        let ratio = min_contrast(f, &b);
        let level = if ratio >= *target {
            Level::Ok
        } else if ratio >= AA_LARGE || *target <= AA_LARGE {
            // non-text elements (status dots) are only ever a warning
            Level::Warn
        } else {
            Level::Fail
        };
        let corrected = if level == Level::Ok || derived.is_empty() {
            None
        } else {
            let key = |k: &str| vars.get(&format!("--sky-x-{k}")).cloned();
            match *derived {
                // pairs repaired through their background
                "accent-text" if key("accent") != Some(p.get("color.accent").hex()) => {
                    key("accent").map(|c| format!("background {c}"))
                }
                "titlebar-text" if key("titlebar") != Some(titlebar.hex()) => {
                    key("titlebar").map(|c| format!("background {c}"))
                }
                d => key(d),
            }
        };
        checks.push(ContrastCheck {
            id,
            foreground: fg,
            backgrounds: bgs.to_vec(),
            target: *target,
            ratio: round2(ratio),
            level,
            corrected,
        });
    }

    Derived {
        variables: vars,
        checks,
        appearance_mismatch: dark != declared_dark,
        dark,
    }
}

/// The complete `:root` block: tokens plus derived colours.
pub fn root_css(tokens: &BTreeMap<&'static str, String>, declared_dark: bool) -> String {
    let d = derive(tokens, declared_dark);
    let mut out = format!(
        ":root {{\n  color-scheme: {};\n",
        if declared_dark { "dark" } else { "light" }
    );
    for (name, value) in tokens {
        out.push_str(&format!("  {}: {};\n", crate::theme::css_var(name), value));
    }
    for (name, value) in &d.variables {
        out.push_str(&format!("  {name}: {value};\n"));
    }
    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::TOKENS;

    fn defaults() -> BTreeMap<&'static str, String> {
        TOKENS
            .iter()
            .map(|(n, _, v)| (*n, (*v).to_owned()))
            .collect()
    }

    #[test]
    fn defaults_are_readable() {
        let d = derive(&defaults(), false);
        assert!(!d.dark && !d.appearance_mismatch);
        let failing: Vec<_> = d.checks.iter().filter(|c| c.level == Level::Fail).collect();
        assert!(failing.is_empty(), "{failing:?}");
        for k in [
            "text",
            "hover",
            "tooltip",
            "titlebar-image",
            "selection-text",
        ] {
            assert!(d.variables.contains_key(&format!("--sky-x-{k}")), "{k}");
        }
        assert_eq!(d.variables["--sky-x-titlebar-image"], "none");
    }

    #[test]
    fn white_text_on_light_theme_is_reported_and_repaired() {
        let mut t = defaults();
        t.insert("color.text", "#ffffff".into());
        let d = derive(&t, false);
        let c = d.checks.iter().find(|c| c.id == "text-on-chat").unwrap();
        assert_eq!(c.level, Level::Fail);
        let fixed = Rgba::parse(c.corrected.as_deref().unwrap()).unwrap();
        assert!(contrast(fixed, WHITE) >= AA_TEXT);
        assert_eq!(d.worst(), Level::Fail);
    }

    #[test]
    fn white_button_text_keeps_white_and_darkens_the_button() {
        let mut t = defaults();
        t.insert("color.accent", "#4a97ea".into());
        t.insert("color.accentText", "#ffffff".into());
        let d = derive(&t, false);
        assert_eq!(d.variables["--sky-x-accent-text"], "#ffffff");
        let bg = Rgba::parse(&d.variables["--sky-x-accent"]).unwrap();
        assert!(contrast(WHITE, bg) >= AA_TEXT);
        assert!(bg.luminance() < Rgba::parse("#4a97ea").unwrap().luminance());
        let c = d.checks.iter().find(|c| c.id == "button-text").unwrap();
        assert!(c.corrected.as_deref().unwrap().starts_with("background #"));
    }

    #[test]
    fn dark_theme_derives_dark_scheme_and_flags_mismatch() {
        let mut t = defaults();
        for (k, v) in [
            ("color.background", "#1c2128"),
            ("color.chatBackground", "#1c2128"),
            ("color.surface", "#232a33"),
            ("color.sidebar", "#20262e"),
            ("color.text", "#e6edf3"),
            ("color.textMuted", "#9aa7b2"),
        ] {
            t.insert(k, v.into());
        }
        let d = derive(&t, false);
        assert!(d.dark && d.appearance_mismatch);
        assert_eq!(d.variables["--sky-x-scheme"], "dark");
        assert!(!derive(&t, true).appearance_mismatch);
    }

    #[test]
    fn gradients_only_when_enabled() {
        let mut t = defaults();
        t.insert("effect.gradients", "true".into());
        let d = derive(&t, false);
        assert!(d.variables["--sky-x-titlebar-image"].starts_with("linear-gradient(180deg"));
        let css = root_css(&t, false);
        assert!(css.contains("--sky-effect-gradients: true;"));
        assert!(css.contains("--sky-x-button-image: linear-gradient"));
    }
}

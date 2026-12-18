//! Colour arithmetic for themes: parsing the colour formats tokens allow,
//! WCAG 2.x contrast ratios and small adjustments (mixing, contrast repair).
//!
//! Everything works in sRGB. Alpha is composited over the background before a
//! contrast ratio is computed, so translucent text is judged as it is seen.

use std::fmt;

/// An sRGB colour with alpha, every channel in `0.0..=1.0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

pub const BLACK: Rgba = Rgba::rgb(0.0, 0.0, 0.0);
pub const WHITE: Rgba = Rgba::rgb(1.0, 1.0, 1.0);

/// WCAG AA for normal text.
pub const AA_TEXT: f64 = 4.5;
/// WCAG AA for large text and user-interface components.
pub const AA_LARGE: f64 = 3.0;

impl Rgba {
    pub const fn rgb(r: f64, g: f64, b: f64) -> Self {
        Rgba { r, g, b, a: 1.0 }
    }

    /// Parse `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()/rgba()`,
    /// `hsl()/hsla()` (comma separated, as tokens allow) or `transparent`.
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        if s.eq_ignore_ascii_case("transparent") {
            return Some(Rgba { a: 0.0, ..BLACK });
        }
        if let Some(hex) = s.strip_prefix('#') {
            return parse_hex(hex);
        }
        let lower = s.to_ascii_lowercase();
        let (name, rest) = lower.split_once('(')?;
        let inner = rest.strip_suffix(')')?;
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if !(3..=4).contains(&parts.len()) {
            return None;
        }
        let alpha = match parts.get(3) {
            Some(p) => num_or_pct(p, 1.0)?,
            None => 1.0,
        };
        match name.trim() {
            "rgb" | "rgba" => Some(
                Rgba {
                    r: num_or_pct(parts[0], 255.0)?,
                    g: num_or_pct(parts[1], 255.0)?,
                    b: num_or_pct(parts[2], 255.0)?,
                    a: alpha,
                }
                .clamped(),
            ),
            "hsl" | "hsla" => {
                let h: f64 = parts[0].trim_end_matches("deg").parse().ok()?;
                let sat = pct(parts[1])?;
                let light = pct(parts[2])?;
                let (r, g, b) = hsl_to_rgb(h, sat, light);
                Some(Rgba { r, g, b, a: alpha }.clamped())
            }
            _ => None,
        }
    }

    fn clamped(self) -> Self {
        Rgba {
            r: self.r.clamp(0.0, 1.0),
            g: self.g.clamp(0.0, 1.0),
            b: self.b.clamp(0.0, 1.0),
            a: self.a.clamp(0.0, 1.0),
        }
    }

    /// `#rrggbb`, or `#rrggbbaa` when not opaque.
    pub fn hex(&self) -> String {
        let c = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        if self.a >= 0.999 {
            format!("#{:02x}{:02x}{:02x}", c(self.r), c(self.g), c(self.b))
        } else {
            format!(
                "#{:02x}{:02x}{:02x}{:02x}",
                c(self.r),
                c(self.g),
                c(self.b),
                c(self.a)
            )
        }
    }

    /// `self` drawn over `bg` (alpha compositing; result is opaque if `bg` is).
    pub fn over(&self, bg: Rgba) -> Rgba {
        let a = self.a + bg.a * (1.0 - self.a);
        if a <= 0.0 {
            return Rgba { a: 0.0, ..BLACK };
        }
        let ch = |f: f64, b: f64| (f * self.a + b * bg.a * (1.0 - self.a)) / a;
        Rgba {
            r: ch(self.r, bg.r),
            g: ch(self.g, bg.g),
            b: ch(self.b, bg.b),
            a,
        }
    }

    /// WCAG relative luminance of the opaque colour.
    pub fn luminance(&self) -> f64 {
        let lin = |c: f64| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }

    pub fn is_dark(&self) -> bool {
        self.luminance() < 0.18
    }

    /// Linear mix in sRGB: `t = 0` → `self`, `t = 1` → `other`.
    pub fn mix(&self, other: Rgba, t: f64) -> Rgba {
        let t = t.clamp(0.0, 1.0);
        let m = |a: f64, b: f64| a + (b - a) * t;
        Rgba {
            r: m(self.r, other.r),
            g: m(self.g, other.g),
            b: m(self.b, other.b),
            a: m(self.a, other.a),
        }
    }

    pub fn with_alpha(&self, a: f64) -> Rgba {
        Rgba {
            a: a.clamp(0.0, 1.0),
            ..*self
        }
    }
}

impl fmt::Display for Rgba {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.hex())
    }
}

fn parse_hex(hex: &str) -> Option<Rgba> {
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let expand: String = match hex.len() {
        3 | 4 => hex.chars().flat_map(|c| [c, c]).collect(),
        6 | 8 => hex.to_owned(),
        _ => return None,
    };
    let byte = |i: usize| {
        u8::from_str_radix(&expand[i..i + 2], 16)
            .ok()
            .map(|v| v as f64 / 255.0)
    };
    Some(Rgba {
        r: byte(0)?,
        g: byte(2)?,
        b: byte(4)?,
        a: if expand.len() == 8 { byte(6)? } else { 1.0 },
    })
}

fn pct(s: &str) -> Option<f64> {
    s.strip_suffix('%')?
        .trim()
        .parse::<f64>()
        .ok()
        .map(|v| v / 100.0)
}

fn num_or_pct(s: &str, scale: f64) -> Option<f64> {
    match s.strip_suffix('%') {
        Some(p) => p.trim().parse::<f64>().ok().map(|v| v / 100.0),
        None => s.parse::<f64>().ok().map(|v| v / scale),
    }
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (f64, f64, f64) {
    let h = h.rem_euclid(360.0) / 360.0;
    if s <= 0.0 {
        return (l, l, l);
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let f = |mut t: f64| {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    (f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0))
}

/// WCAG contrast ratio (1–21) of `fg` drawn over `bg`. A translucent
/// background is assumed to sit on white.
pub fn contrast(fg: Rgba, bg: Rgba) -> f64 {
    let bg = bg.over(WHITE);
    let fg = fg.over(bg);
    let (a, b) = (fg.luminance(), bg.luminance());
    let (hi, lo) = if a > b { (a, b) } else { (b, a) };
    (hi + 0.05) / (lo + 0.05)
}

/// The lowest contrast of `fg` against any of `bgs`.
pub fn min_contrast(fg: Rgba, bgs: &[Rgba]) -> f64 {
    bgs.iter()
        .map(|b| contrast(fg, *b))
        .fold(f64::INFINITY, f64::min)
}

/// `fg`, moved as little as possible towards black or white until it reaches
/// `min` contrast against every colour in `bgs`. Hue is kept as far as the
/// mix allows. If even black or white cannot reach `min`, the better of the
/// two is returned.
pub fn ensure_contrast(fg: Rgba, bgs: &[Rgba], min: f64) -> Rgba {
    let fg = fg
        .with_alpha(1.0)
        .over(bgs.first().copied().unwrap_or(WHITE));
    if min_contrast(fg, bgs) >= min {
        return fg;
    }
    let best = |target: Rgba| -> Option<Rgba> {
        if min_contrast(target, bgs) < min {
            return None;
        }
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if min_contrast(fg.mix(target, mid), bgs) >= min {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        Some(fg.mix(target, hi))
    };
    let to_black = best(BLACK);
    let to_white = best(WHITE);
    match (to_black, to_white) {
        (Some(b), Some(w)) => {
            // the smaller change wins
            let d = |c: Rgba| (c.r - fg.r).abs() + (c.g - fg.g).abs() + (c.b - fg.b).abs();
            if d(b) <= d(w) {
                b
            } else {
                w
            }
        }
        (Some(b), None) => b,
        (None, Some(w)) => w,
        (None, None) => {
            if min_contrast(BLACK, bgs) >= min_contrast(WHITE, bgs) {
                BLACK
            } else {
                WHITE
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(s: &str) -> Rgba {
        Rgba::parse(s).unwrap()
    }

    #[test]
    fn parses_all_token_formats() {
        assert_eq!(c("#fff"), WHITE);
        assert_eq!(c("#000000").hex(), "#000000");
        assert_eq!(c("#1f7fe0").hex(), "#1f7fe0");
        assert_eq!(c("#11223380").hex(), "#11223380");
        assert_eq!(c("rgb(255, 0, 0)").hex(), "#ff0000");
        assert_eq!(c("rgba(0, 0, 0, 0.5)").a, 0.5);
        assert_eq!(c("hsl(120, 100%, 25%)").hex(), "#008000");
        assert_eq!(c("transparent").a, 0.0);
        assert!(Rgba::parse("red").is_none());
        assert!(Rgba::parse("#12").is_none());
    }

    #[test]
    fn wcag_reference_values() {
        assert!((contrast(BLACK, WHITE) - 21.0).abs() < 1e-9);
        assert!((contrast(WHITE, WHITE) - 1.0).abs() < 1e-9);
        // #767676 on white is the classic 4.54:1
        assert!((contrast(c("#767676"), WHITE) - 4.54).abs() < 0.01);
        // translucent black over white
        assert!(contrast(c("rgba(0, 0, 0, 0.5)"), WHITE) > 3.9);
    }

    #[test]
    fn repairs_unreadable_text_with_minimal_change() {
        // white text on a light settings page – the case from the Windows test
        let fixed = ensure_contrast(WHITE, &[c("#f2f7fd")], AA_TEXT);
        assert!(contrast(fixed, c("#f2f7fd")) >= AA_TEXT);
        // already readable text is not touched
        assert_eq!(
            ensure_contrast(c("#1b2733"), &[WHITE], AA_TEXT),
            c("#1b2733")
        );
        // muted grey keeps its hue direction (gets darker on light)
        let muted = ensure_contrast(c("#9aa7b2"), &[WHITE, c("#eaf3fd")], AA_TEXT);
        assert!(muted.luminance() < c("#9aa7b2").luminance());
        assert!(min_contrast(muted, &[WHITE, c("#eaf3fd")]) >= AA_TEXT);
        // on mid-grey both directions may be impossible: best effort
        let mid = ensure_contrast(c("#808080"), &[c("#777777")], 21.0);
        assert!(mid == BLACK || mid == WHITE);
    }
}

//! Colors, color-profile detection/degradation, and color math. Port of
//! `color.go` and the relevant bits of `colorprofile` and `go-colorful`.
//!
//! A [`Color`] mirrors Go's `color.Color` usage in Lip Gloss: it is created
//! from a string (`"1"`, `"21"`, `"#ff00ff"`), an ANSI index, or RGB. Color
//! blending (used by gradients and border blends) is done in the CIE L\*a\*b\*
//! color space, matching `go-colorful`.

/// A terminal color.
///
/// - [`Color::NoColor`] is the absence of color (default fg / no bg).
/// - [`Color::Basic`] is a 4-bit ANSI color (0–15).
/// - [`Color::Indexed`] is an 8-bit ANSI 256 color (0–255).
/// - [`Color::Rgb`] is a 24-bit truecolor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    NoColor,
    Basic(u8),
    Indexed(u8),
    Rgb(u8, u8, u8),
}

// 4-bit color constants (mirrors lipgloss Black..BrightWhite).
pub const BLACK: Color = Color::Basic(0);
pub const RED: Color = Color::Basic(1);
pub const GREEN: Color = Color::Basic(2);
pub const YELLOW: Color = Color::Basic(3);
pub const BLUE: Color = Color::Basic(4);
pub const MAGENTA: Color = Color::Basic(5);
pub const CYAN: Color = Color::Basic(6);
pub const WHITE: Color = Color::Basic(7);
pub const BRIGHT_BLACK: Color = Color::Basic(8);
pub const BRIGHT_RED: Color = Color::Basic(9);
pub const BRIGHT_GREEN: Color = Color::Basic(10);
pub const BRIGHT_YELLOW: Color = Color::Basic(11);
pub const BRIGHT_BLUE: Color = Color::Basic(12);
pub const BRIGHT_MAGENTA: Color = Color::Basic(13);
pub const BRIGHT_CYAN: Color = Color::Basic(14);
pub const BRIGHT_WHITE: Color = Color::Basic(15);

impl Color {
    /// Parses a color spec the way `lipgloss.Color(s)` does:
    /// - `"#rgb"` / `"#rrggbb"` → [`Color::Rgb`]
    /// - a number `< 16` → [`Color::Basic`]
    /// - a number `< 256` → [`Color::Indexed`]
    /// - a larger number → packed RGB
    /// - anything invalid → [`Color::NoColor`]
    pub fn parse(s: &str) -> Color {
        if let Some(hex) = s.strip_prefix('#') {
            return parse_hex(hex)
                .map(|(r, g, b)| Color::Rgb(r, g, b))
                .unwrap_or(Color::NoColor);
        }
        match s.parse::<i64>() {
            Ok(mut i) => {
                if i < 0 {
                    i = -i;
                }
                if i < 16 {
                    Color::Basic(i as u8)
                } else if i < 256 {
                    Color::Indexed(i as u8)
                } else {
                    let r = ((i >> 16) & 0xff) as u8;
                    let g = ((i >> 8) & 0xff) as u8;
                    let b = (i & 0xff) as u8;
                    Color::Rgb(r, g, b)
                }
            }
            Err(_) => Color::NoColor,
        }
    }

    /// True for [`Color::NoColor`].
    pub fn is_no_color(&self) -> bool {
        matches!(self, Color::NoColor)
    }

    /// 8-bit RGBA representation. [`Color::NoColor`] is opaque black.
    pub fn rgba(&self) -> (u8, u8, u8, u8) {
        match *self {
            Color::NoColor => (0, 0, 0, 255),
            Color::Basic(n) => {
                let (r, g, b) = basic_rgb(n);
                (r, g, b, 255)
            }
            Color::Indexed(n) => {
                let (r, g, b) = index_rgb(n);
                (r, g, b, 255)
            }
            Color::Rgb(r, g, b) => (r, g, b, 255),
        }
    }

    pub(crate) fn append_sgr_fg(&self, params: &mut Vec<String>) {
        match *self {
            Color::NoColor => {}
            Color::Basic(n) => {
                let code = if n < 8 { 30 + n } else { 90 + (n - 8) };
                params.push(code.to_string());
            }
            Color::Indexed(n) => {
                params.push("38".into());
                params.push("5".into());
                params.push(n.to_string());
            }
            Color::Rgb(r, g, b) => {
                params.push("38".into());
                params.push("2".into());
                params.push(r.to_string());
                params.push(g.to_string());
                params.push(b.to_string());
            }
        }
    }

    pub(crate) fn append_sgr_bg(&self, params: &mut Vec<String>) {
        match *self {
            Color::NoColor => {}
            Color::Basic(n) => {
                let code = if n < 8 { 40 + n } else { 100 + (n - 8) };
                params.push(code.to_string());
            }
            Color::Indexed(n) => {
                params.push("48".into());
                params.push("5".into());
                params.push(n.to_string());
            }
            Color::Rgb(r, g, b) => {
                params.push("48".into());
                params.push("2".into());
                params.push(r.to_string());
                params.push(g.to_string());
                params.push(b.to_string());
            }
        }
    }

    pub(crate) fn append_sgr_underline(&self, params: &mut Vec<String>) {
        match *self {
            Color::NoColor => {}
            Color::Basic(n) => {
                params.push("58".into());
                params.push("5".into());
                params.push(n.to_string());
            }
            Color::Indexed(n) => {
                params.push("58".into());
                params.push("5".into());
                params.push(n.to_string());
            }
            Color::Rgb(r, g, b) => {
                params.push("58".into());
                params.push("2".into());
                params.push(r.to_string());
                params.push(g.to_string());
                params.push(b.to_string());
            }
        }
    }

    /// Degrades this (truecolor) color down to the nearest color in `profile`.
    pub fn degrade(&self, profile: ColorProfile) -> Color {
        match profile {
            ColorProfile::TrueColor => *self,
            ColorProfile::Ansi256 => match *self {
                Color::Rgb(r, g, b) => Color::Indexed(rgb_to_index(r, g, b)),
                other => other,
            },
            ColorProfile::Ansi => {
                let (r, g, b, _) = self.rgba();
                if self.is_no_color() {
                    Color::NoColor
                } else {
                    Color::Basic(rgb_to_basic(r, g, b))
                }
            }
            ColorProfile::Ascii => Color::NoColor,
        }
    }
}

impl From<&str> for Color {
    fn from(s: &str) -> Self {
        Color::parse(s)
    }
}

fn parse_hex(h: &str) -> Option<(u8, u8, u8)> {
    let hex = |c: u8| -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            b'A'..=b'F' => Some(c - b'A' + 10),
            _ => None,
        }
    };
    let b = h.as_bytes();
    match b.len() {
        6 => Some((
            (hex(b[0])? << 4) + hex(b[1])?,
            (hex(b[2])? << 4) + hex(b[3])?,
            (hex(b[4])? << 4) + hex(b[5])?,
        )),
        3 => Some((hex(b[0])? * 17, hex(b[1])? * 17, hex(b[2])? * 17)),
        _ => None,
    }
}

fn basic_rgb(n: u8) -> (u8, u8, u8) {
    const PALETTE: [(u8, u8, u8); 16] = [
        (0x00, 0x00, 0x00),
        (0x80, 0x00, 0x00),
        (0x00, 0x80, 0x00),
        (0x80, 0x80, 0x00),
        (0x00, 0x00, 0x80),
        (0x80, 0x00, 0x80),
        (0x00, 0x80, 0x80),
        (0xc0, 0xc0, 0xc0),
        (0x80, 0x80, 0x80),
        (0xff, 0x00, 0x00),
        (0x00, 0xff, 0x00),
        (0xff, 0xff, 0x00),
        (0x00, 0x00, 0xff),
        (0xff, 0x00, 0xff),
        (0x00, 0xff, 0xff),
        (0xff, 0xff, 0xff),
    ];
    PALETTE[(n & 0x0f) as usize]
}

fn index_rgb(n: u8) -> (u8, u8, u8) {
    if n < 16 {
        return basic_rgb(n);
    }
    if n < 232 {
        let i = n - 16;
        let levels = [0u8, 95, 135, 175, 215, 255];
        let r = levels[(i / 36) as usize];
        let g = levels[((i / 6) % 6) as usize];
        let b = levels[(i % 6) as usize];
        (r, g, b)
    } else {
        let gray = 8 + (n - 232) * 10;
        (gray, gray, gray)
    }
}

fn rgb_to_index(r: u8, g: u8, b: u8) -> u8 {
    // Find the closest among the 6x6x6 cube + grayscale ramp.
    let mut best = 16u8;
    let mut best_d = u32::MAX;
    for n in 16..=255u8 {
        let (cr, cg, cb) = index_rgb(n);
        let d = dist2(r, g, b, cr, cg, cb);
        if d < best_d {
            best_d = d;
            best = n;
        }
    }
    best
}

fn rgb_to_basic(r: u8, g: u8, b: u8) -> u8 {
    let mut best = 0u8;
    let mut best_d = u32::MAX;
    for n in 0..16u8 {
        let (cr, cg, cb) = basic_rgb(n);
        let d = dist2(r, g, b, cr, cg, cb);
        if d < best_d {
            best_d = d;
            best = n;
        }
    }
    best
}

fn dist2(r1: u8, g1: u8, b1: u8, r2: u8, g2: u8, b2: u8) -> u32 {
    let dr = r1 as i32 - r2 as i32;
    let dg = g1 as i32 - g2 as i32;
    let db = b1 as i32 - b2 as i32;
    (dr * dr + dg * dg + db * db) as u32
}

// --- Color profile -----------------------------------------------------------

/// Terminal color capability, most to least capable. Analogue of
/// `colorprofile.Profile`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum ColorProfile {
    #[default]
    TrueColor,
    Ansi256,
    Ansi,
    Ascii,
}

/// Detects the color profile from environment variables. Mirrors the heuristics
/// used by `bubbletea-rs::color::detect_profile`.
pub fn detect_profile() -> ColorProfile {
    if std::env::var_os("NO_COLOR").is_some() {
        return ColorProfile::Ascii;
    }
    if let Ok(ct) = std::env::var("COLORTERM") {
        if ct.eq_ignore_ascii_case("truecolor") || ct.eq_ignore_ascii_case("24bit") {
            return ColorProfile::TrueColor;
        }
    }
    if let Ok(tp) = std::env::var("TERM_PROGRAM") {
        match tp.to_lowercase().as_str() {
            "iterm.app" | "hyper" | "wezterm" | "rio" => return ColorProfile::TrueColor,
            "apple_terminal" => return ColorProfile::Ansi256,
            _ => {}
        }
    }
    if let Ok(term) = std::env::var("TERM") {
        if term.contains("256color") {
            return ColorProfile::Ansi256;
        }
        if term.contains("truecolor") {
            return ColorProfile::TrueColor;
        }
        if matches!(
            term.as_str(),
            "xterm" | "vt100" | "screen" | "linux" | "ansi"
        ) {
            return ColorProfile::Ansi;
        }
        if term.starts_with("xterm") || term.starts_with("rxvt") {
            return ColorProfile::Ansi256;
        }
    }
    ColorProfile::Ansi256
}

/// Returns the appropriate color for `profile`. Port of `lipgloss.Complete`.
pub fn complete(profile: ColorProfile, ansi: Color, ansi256: Color, truecolor: Color) -> Color {
    match profile {
        ColorProfile::Ansi => ansi,
        ColorProfile::Ansi256 => ansi256,
        ColorProfile::TrueColor => truecolor,
        ColorProfile::Ascii => Color::NoColor,
    }
}

/// Returns `dark` if `is_dark`, else `light`. Port of `lipgloss.LightDark`.
pub fn light_dark(is_dark: bool, light: Color, dark: Color) -> Color {
    if is_dark {
        dark
    } else {
        light
    }
}

// --- Color math (sRGB / HSL / HSV / CIELAB) ----------------------------------

/// Returns whether a color is dark (HSL lightness < 0.5). Port of `isDarkColor`.
pub fn is_dark_color(c: Color) -> bool {
    let (r, g, b, _) = c.rgba();
    let (_, _, l) = rgb_to_hsl(r, g, b);
    l < 0.5
}

/// Adjusts the alpha of a color (0–1, clamped). Port of `lipgloss.Alpha`.
/// Since [`Color`] has no alpha channel, alpha=0 returns [`Color::NoColor`]
/// (fully transparent) and any other value returns the color unchanged.
pub fn alpha(c: Color, a: f64) -> Color {
    if c == Color::NoColor {
        return Color::NoColor;
    }
    if a.clamp(0.0, 1.0) == 0.0 {
        return Color::NoColor;
    }
    c
}

/// Darkens a color by `percent` (0–1, clamped). Port of `lipgloss.Darken`.
pub fn darken(c: Color, percent: f64) -> Color {
    if c == Color::NoColor {
        return Color::NoColor;
    }
    let mult = 1.0 - percent.clamp(0.0, 1.0);
    let (r, g, b, _) = c.rgba();
    Color::Rgb(
        (r as f64 * mult) as u8,
        (g as f64 * mult) as u8,
        (b as f64 * mult) as u8,
    )
}

/// Lightens a color by `percent` (0–1, clamped). Port of `lipgloss.Lighten`.
pub fn lighten(c: Color, percent: f64) -> Color {
    if c == Color::NoColor {
        return Color::NoColor;
    }
    let add = 255.0 * percent.clamp(0.0, 1.0);
    let (r, g, b, _) = c.rgba();
    Color::Rgb(
        (r as f64 + add).min(255.0) as u8,
        (g as f64 + add).min(255.0) as u8,
        (b as f64 + add).min(255.0) as u8,
    )
}

/// Returns the complementary color (hue + 180°). Port of `lipgloss.Complementary`.
pub fn complementary(c: Color) -> Color {
    if c == Color::NoColor {
        return Color::NoColor;
    }
    let (r, g, b, _) = c.rgba();
    let (mut h, s, v) = rgb_to_hsv(r, g, b);
    h += 180.0;
    if h >= 360.0 {
        h -= 360.0;
    } else if h < 0.0 {
        h += 360.0;
    }
    let (r, g, b) = hsv_to_rgb(h, s, v);
    Color::Rgb(r, g, b)
}

/// Blends `stops` over `steps` in CIE L\*a\*b\* space. Port of `lipgloss.Blend1D`.
pub fn blend_1d(steps: usize, stops: &[Color]) -> Vec<Color> {
    if steps == 0 || stops.is_empty() {
        return Vec::new();
    }
    if steps <= stops.len() {
        return stops[..steps].to_vec();
    }
    if stops.len() == 1 {
        return vec![stops[0]; steps];
    }

    let labs: Vec<(f64, f64, f64)> = stops
        .iter()
        .map(|c| {
            let (r, g, b, _) = c.rgba();
            rgb_to_lab(r, g, b)
        })
        .collect();

    let num_segments = labs.len() - 1;
    let default_size = steps / num_segments;
    let remaining = steps % num_segments;

    let mut out = Vec::with_capacity(steps);
    for i in 0..num_segments {
        let from = labs[i];
        let to = labs[i + 1];
        let mut seg = default_size;
        if i < remaining {
            seg += 1;
        }
        let divisor = (seg as f64 - 1.0).max(1.0);
        for j in 0..seg {
            let t = if seg > 1 { j as f64 / divisor } else { 0.0 };
            let l = from.0 + (to.0 - from.0) * t;
            let a = from.1 + (to.1 - from.1) * t;
            let bb = from.2 + (to.2 - from.2) * t;
            let (r, g, b) = lab_to_rgb(l, a, bb);
            out.push(Color::Rgb(r, g, b));
        }
    }
    out
}

/// Two-dimensional CIELAB blend across `width`×`height` with a rotation `angle`
/// in degrees, returned row-major. Port of `lipgloss.Blend2D`.
pub fn blend_2d(width: usize, height: usize, angle: f64, stops: &[Color]) -> Vec<Color> {
    let width = width.max(1);
    let height = height.max(1);
    let mut angle = angle % 360.0;
    if angle < 0.0 {
        angle += 360.0;
    }
    if stops.is_empty() {
        return Vec::new();
    }
    if stops.len() == 1 {
        return vec![stops[0]; width * height];
    }

    let diagonal = blend_1d(width.max(height), stops);
    if diagonal.is_empty() {
        return Vec::new();
    }
    let mut result = vec![Color::NoColor; width * height];
    let center_x = (width as f64 - 1.0) / 2.0;
    let center_y = (height as f64 - 1.0) / 2.0;
    let rad = angle * std::f64::consts::PI / 180.0;
    let (cos_a, sin_a) = (rad.cos(), rad.sin());
    let diag_len = ((width * width + height * height) as f64).sqrt();
    let grad_len = (diagonal.len() - 1) as f64;

    for y in 0..height {
        let dy = y as f64 - center_y;
        for x in 0..width {
            let dx = x as f64 - center_x;
            let rot_x = dx * cos_a - dy * sin_a;
            let pos = ((rot_x + diag_len / 2.0) / diag_len).clamp(0.0, 1.0);
            let mut idx = (pos * grad_len) as usize;
            if idx >= diagonal.len() {
                idx = diagonal.len() - 1;
            }
            result[y * width + x] = diagonal[idx];
        }
    }
    result
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
    let (r, g, b) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() < f64::EPSILON {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if max == r {
        ((g - b) / d + if g < b { 6.0 } else { 0.0 }) / 6.0
    } else if max == g {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    (h * 360.0, s, l)
}

fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
    let (r, g, b) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let v = max;
    let d = max - min;
    let s = if max <= 0.0 { 0.0 } else { d / max };
    let h = if d.abs() < f64::EPSILON {
        0.0
    } else if max == r {
        60.0 * (((g - b) / d) % 6.0)
    } else if max == g {
        60.0 * (((b - r) / d) + 2.0)
    } else {
        60.0 * (((r - g) / d) + 4.0)
    };
    let h = if h < 0.0 { h + 360.0 } else { h };
    (h, s, v)
}

fn hsv_to_rgb(h: f64, s: f64, v: f64) -> (u8, u8, u8) {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        (((r + m) * 255.0).round()).clamp(0.0, 255.0) as u8,
        (((g + m) * 255.0).round()).clamp(0.0, 255.0) as u8,
        (((b + m) * 255.0).round()).clamp(0.0, 255.0) as u8,
    )
}

fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f64) -> f64 {
    if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn rgb_to_lab(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
    let r = srgb_to_linear(r as f64 / 255.0);
    let g = srgb_to_linear(g as f64 / 255.0);
    let b = srgb_to_linear(b as f64 / 255.0);
    // Linear sRGB -> XYZ (D65).
    let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
    let f = |t: f64| {
        if t > 0.008856 {
            t.cbrt()
        } else {
            7.787 * t + 16.0 / 116.0
        }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
}

fn lab_to_rgb(l: f64, a: f64, b: f64) -> (u8, u8, u8) {
    let fy = (l + 16.0) / 116.0;
    let fx = fy + a / 500.0;
    let fz = fy - b / 200.0;
    let inv = |t: f64| {
        let t3 = t * t * t;
        if t3 > 0.008856 {
            t3
        } else {
            (t - 16.0 / 116.0) / 7.787
        }
    };
    let x = inv(fx) * 0.95047;
    let y = inv(fy);
    let z = inv(fz) * 1.08883;
    let r = 3.2406 * x - 1.5372 * y - 0.4986 * z;
    let g = -0.9689 * x + 1.8758 * y + 0.0415 * z;
    let bb = 0.0557 * x - 0.2040 * y + 1.0570 * z;
    let to_u8 = |c: f64| (linear_to_srgb(c).clamp(0.0, 1.0) * 255.0).round() as u8;
    (to_u8(r), to_u8(g), to_u8(bb))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_basic() {
        assert_eq!(Color::parse("1"), Color::Basic(1));
    }

    #[test]
    fn parse_indexed() {
        assert_eq!(Color::parse("21"), Color::Indexed(21));
    }

    #[test]
    fn parse_hex_full() {
        assert_eq!(Color::parse("#0000ff"), Color::Rgb(0, 0, 255));
    }

    #[test]
    fn parse_hex_short() {
        assert_eq!(Color::parse("#f0a"), Color::Rgb(255, 0, 170));
    }

    #[test]
    fn parse_invalid() {
        assert_eq!(Color::parse("nope"), Color::NoColor);
    }

    #[test]
    fn dark_and_light() {
        assert!(is_dark_color(Color::Rgb(0, 0, 0)));
        assert!(!is_dark_color(Color::Rgb(255, 255, 255)));
    }

    #[test]
    fn blend_endpoints() {
        let g = blend_1d(10, &[Color::Rgb(0, 0, 0), Color::Rgb(255, 255, 255)]);
        assert_eq!(g.len(), 10);
        assert_eq!(g[0], Color::Rgb(0, 0, 0));
        assert_eq!(g[9], Color::Rgb(255, 255, 255));
    }
}

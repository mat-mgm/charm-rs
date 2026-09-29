use crate::style::StylePrimitive;

/// Build ANSI escape sequence prefix for a StylePrimitive (open codes).
pub fn open_codes(s: &StylePrimitive) -> String {
    let mut codes = Vec::new();
    if let Some(color) = &s.color {
        if let Some(seq) = fg_seq(color) {
            codes.push(seq);
        }
    }
    if let Some(bg) = &s.background_color {
        if let Some(seq) = bg_seq(bg) {
            codes.push(seq);
        }
    }
    if s.bold == Some(true) {
        codes.push("\x1b[1m".into());
    }
    if s.italic == Some(true) {
        codes.push("\x1b[3m".into());
    }
    if s.underline == Some(true) {
        codes.push("\x1b[4m".into());
    }
    if s.crossed_out == Some(true) {
        codes.push("\x1b[9m".into());
    }
    if s.faint == Some(true) {
        codes.push("\x1b[2m".into());
    }
    if s.inverse == Some(true) {
        codes.push("\x1b[7m".into());
    }
    if s.blink == Some(true) {
        codes.push("\x1b[5m".into());
    }
    codes.concat()
}

/// Reset ANSI code — only emit if we set any codes.
pub fn close_codes(s: &StylePrimitive) -> &'static str {
    let any = s.color.is_some()
        || s.background_color.is_some()
        || s.bold == Some(true)
        || s.italic == Some(true)
        || s.underline == Some(true)
        || s.crossed_out == Some(true)
        || s.faint == Some(true)
        || s.inverse == Some(true)
        || s.blink == Some(true);
    if any {
        "\x1b[0m"
    } else {
        ""
    }
}

/// Wrap `text` with ANSI codes from `style`.
pub fn styled(text: &str, style: &StylePrimitive) -> String {
    if text.is_empty() {
        return String::new();
    }
    let open = open_codes(style);
    let close = close_codes(style);
    // Apply case transforms.
    let text = apply_case(text, style);
    format!("{open}{text}{close}")
}

fn apply_case(text: &str, style: &StylePrimitive) -> String {
    if style.upper == Some(true) {
        text.to_uppercase()
    } else if style.lower == Some(true) {
        text.to_lowercase()
    } else if style.title == Some(true) {
        title_case(text)
    } else {
        text.to_string()
    }
}

fn title_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut cap = true;
    for c in s.chars() {
        if c.is_whitespace() {
            cap = true;
            out.push(c);
        } else if cap {
            for u in c.to_uppercase() {
                out.push(u);
            }
            cap = false;
        } else {
            out.push(c);
        }
    }
    out
}

fn fg_seq(color: &str) -> Option<String> {
    parse_color(color).map(|c| match c {
        ColorSpec::Ansi256(n) => format!("\x1b[38;5;{n}m"),
        ColorSpec::Rgb(r, g, b) => format!("\x1b[38;2;{r};{g};{b}m"),
    })
}

fn bg_seq(color: &str) -> Option<String> {
    parse_color(color).map(|c| match c {
        ColorSpec::Ansi256(n) => format!("\x1b[48;5;{n}m"),
        ColorSpec::Rgb(r, g, b) => format!("\x1b[48;2;{r};{g};{b}m"),
    })
}

enum ColorSpec {
    Ansi256(u8),
    Rgb(u8, u8, u8),
}

fn parse_color(s: &str) -> Option<ColorSpec> {
    let s = s.trim();
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            return Some(ColorSpec::Rgb(r, g, b));
        }
    }
    // Try 256-color index.
    if let Ok(n) = s.parse::<u8>() {
        return Some(ColorSpec::Ansi256(n));
    }
    None
}

//! Whitespace rendering for placement. Port of `whitespace.go`.

use crate::ansi;
use crate::style::Style;

/// An option configuring how placement whitespace is rendered. Analogue of
/// `lipgloss.WhitespaceOption`.
#[derive(Clone)]
pub enum WhitespaceOption {
    /// Style applied to the rendered whitespace.
    Style(Box<Style>),
    /// Characters cycled through to fill the whitespace.
    Chars(String),
}

/// Sets the style for placement whitespace. Port of `WithWhitespaceStyle`.
pub fn with_whitespace_style(s: Style) -> WhitespaceOption {
    WhitespaceOption::Style(Box::new(s))
}

/// Sets the fill characters for placement whitespace. Port of `WithWhitespaceChars`.
pub fn with_whitespace_chars(s: &str) -> WhitespaceOption {
    WhitespaceOption::Chars(s.to_string())
}

/// Renders `width` columns of whitespace using the given options. Port of
/// `whitespace.render`.
pub fn whitespace_render(width: usize, opts: &[WhitespaceOption]) -> String {
    let mut chars = String::new();
    let mut style: Option<Style> = None;
    for opt in opts {
        match opt {
            WhitespaceOption::Style(s) => style = Some(*s.clone()),
            WhitespaceOption::Chars(c) => chars = c.clone(),
        }
    }
    if chars.is_empty() {
        chars = " ".to_string();
    }

    let runes: Vec<char> = chars.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    let mut j = 0usize;
    while i < width {
        let r = runes[j];
        out.push(r);
        let mut rw = ansi::string_width(&r.to_string());
        if rw < 1 {
            rw = 1;
        }
        i += rw;
        j += 1;
        if j >= runes.len() {
            j = 0;
        }
    }
    let short = width as i32 - ansi::string_width(&out) as i32;
    if short > 0 {
        out.push_str(&" ".repeat(short as usize));
    }

    match style {
        Some(s) => s.render(&[&out]),
        None => Style::new().render(&[&out]),
    }
}

//! Minimal port of the parts of `github.com/charmbracelet/x/ansi` that Lip
//! Gloss relies on: SGR style construction, cell-width measurement, ANSI
//! stripping, truncation/cutting by display column, and OSC-8 hyperlinks.
//!
//! Width is measured by grapheme cluster using `unicode-segmentation` +
//! `unicode-width`, which mirrors Go's grapheme-aware `ansi.StringWidth`.

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use crate::color::Color;

/// SGR reset sequence (`ESC [ m`).
pub const RESET_STYLE: &str = "\x1b[m";

/// Underline line style. Port of `ansi.Underline`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Underline {
    /// No underline (the default).
    #[default]
    None,
    /// Single underline.
    Single,
    /// Double underline.
    Double,
    /// Curly underline.
    Curly,
    /// Dotted underline.
    Dotted,
    /// Dashed underline.
    Dashed,
}

/// An accumulator for SGR (Select Graphic Rendition) attributes that renders
/// styled strings. Analogue of `ansi.Style`.
#[derive(Debug, Clone, Default)]
pub struct Sgr {
    pub bold: bool,
    pub faint: bool,
    pub italic: bool,
    pub blink: bool,
    pub reverse: bool,
    pub strikethrough: bool,
    pub underline: bool,
    pub underline_style: Underline,
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub ul: Option<Color>,
}

impl Sgr {
    /// Returns true if no attributes are set (renders as a no-op).
    pub fn is_empty(&self) -> bool {
        !self.bold
            && !self.faint
            && !self.italic
            && !self.blink
            && !self.reverse
            && !self.strikethrough
            && !self.underline
            && self.fg.is_none()
            && self.bg.is_none()
            && self.ul.is_none()
    }

    /// The opening SGR sequence (`ESC [ ... m`), or empty if no attributes.
    pub fn sequence(&self) -> String {
        if self.is_empty() {
            return String::new();
        }
        let mut params: Vec<String> = Vec::new();
        if self.bold {
            params.push("1".into());
        }
        if self.faint {
            params.push("2".into());
        }
        if self.italic {
            params.push("3".into());
        }
        if self.underline {
            match self.underline_style {
                Underline::None | Underline::Single => params.push("4".into()),
                Underline::Double => params.push("4:2".into()),
                Underline::Curly => params.push("4:3".into()),
                Underline::Dotted => params.push("4:4".into()),
                Underline::Dashed => params.push("4:5".into()),
            }
        }
        if self.blink {
            params.push("5".into());
        }
        if self.reverse {
            params.push("7".into());
        }
        if self.strikethrough {
            params.push("9".into());
        }
        if let Some(c) = self.fg {
            c.append_sgr_fg(&mut params);
        }
        if let Some(c) = self.bg {
            c.append_sgr_bg(&mut params);
        }
        if let Some(c) = self.ul {
            c.append_sgr_underline(&mut params);
        }
        format!("\x1b[{}m", params.join(";"))
    }

    /// Wrap `s` with the opening sequence and a reset. No-op when empty.
    pub fn styled(&self, s: &str) -> String {
        if self.is_empty() {
            return s.to_string();
        }
        format!("{}{}{}", self.sequence(), s, RESET_STYLE)
    }
}

/// Returns the display (cell) width of `s`, ignoring ANSI escape sequences and
/// measuring wide runes (CJK, emoji) appropriately. Port of `ansi.StringWidth`.
pub fn string_width(s: &str) -> usize {
    let stripped = strip(s);
    stripped
        .graphemes(true)
        .map(UnicodeWidthStr::width)
        .sum()
}

/// Removes ANSI escape sequences (CSI, OSC, and lone ESC-prefixed) from `s`.
/// Port of `ansi.Strip`.
pub fn strip(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == 0x1b {
            i = skip_escape(bytes, i);
            continue;
        }
        // Copy a full UTF-8 codepoint.
        let len = utf8_len(b);
        let end = (i + len).min(bytes.len());
        out.push_str(std::str::from_utf8(&bytes[i..end]).unwrap_or(""));
        i = end;
    }
    out
}

/// Given that `bytes[i] == ESC`, returns the index just past the escape
/// sequence.
fn skip_escape(bytes: &[u8], i: usize) -> usize {
    let n = bytes.len();
    if i + 1 >= n {
        return n;
    }
    match bytes[i + 1] {
        b'[' => {
            // CSI: params/intermediates until a final byte 0x40..=0x7e.
            let mut j = i + 2;
            while j < n && !(0x40..=0x7e).contains(&bytes[j]) {
                j += 1;
            }
            (j + 1).min(n)
        }
        b']' => {
            // OSC: terminated by BEL (0x07) or ST (ESC \).
            let mut j = i + 2;
            while j < n {
                if bytes[j] == 0x07 {
                    return j + 1;
                }
                if bytes[j] == 0x1b && j + 1 < n && bytes[j + 1] == b'\\' {
                    return j + 2;
                }
                j += 1;
            }
            n
        }
        // Other escapes: ESC followed by a single byte.
        _ => (i + 2).min(n),
    }
}

fn utf8_len(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b >> 5 == 0b110 {
        2
    } else if b >> 4 == 0b1110 {
        3
    } else if b >> 3 == 0b11110 {
        4
    } else {
        1
    }
}

/// Truncates `s` to at most `width` display columns, appending `tail` (whose
/// own width is reserved). ANSI sequences are preserved and a reset is appended
/// if any styling was open. Simplified port of `ansi.Truncate`.
pub fn truncate(s: &str, width: usize, tail: &str) -> String {
    let tail_width = string_width(tail);
    if string_width(s) <= width {
        return s.to_string();
    }
    let target = width.saturating_sub(tail_width);

    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut cur = 0usize;
    let mut i = 0;
    let mut saw_seq = false;
    while i < bytes.len() {
        let b = bytes[i];
        if b == 0x1b {
            let end = skip_escape(bytes, i);
            out.push_str(std::str::from_utf8(&bytes[i..end]).unwrap_or(""));
            saw_seq = true;
            i = end;
            continue;
        }
        let len = utf8_len(b);
        let end = (i + len).min(bytes.len());
        let g = std::str::from_utf8(&bytes[i..end]).unwrap_or("");
        let w = UnicodeWidthStr::width(g);
        if cur + w > target {
            break;
        }
        out.push_str(g);
        cur += w;
        i = end;
    }
    out.push_str(tail);
    if saw_seq {
        out.push_str(RESET_STYLE);
    }
    out
}

/// Returns the substring of `s` between display columns `start` and `end`,
/// preserving ANSI sequences. Simplified port of `ansi.Cut`.
pub fn cut(s: &str, start: usize, end: usize) -> String {
    let bytes = s.as_bytes();
    let mut out = String::new();
    let mut col = 0usize;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == 0x1b {
            let e = skip_escape(bytes, i);
            out.push_str(std::str::from_utf8(&bytes[i..e]).unwrap_or(""));
            i = e;
            continue;
        }
        let len = utf8_len(b);
        let e = (i + len).min(bytes.len());
        let g = std::str::from_utf8(&bytes[i..e]).unwrap_or("");
        let w = UnicodeWidthStr::width(g).max(1);
        if col >= end {
            break;
        }
        // Include a character if it lies entirely within or straddles the START
        // of [start, end), but NOT if it straddles the END (mirrors Go's ansi.Cut):
        //   include if: col + w > start  AND  col + w <= end
        //   (characters that end strictly after `end` are excluded)
        if col + w > start && col + w <= end {
            out.push_str(g);
        }
        col += w;
        i = e;
    }
    out
}

/// Like [`cut`] from `start` to the end of the string.
pub fn truncate_left(s: &str, start: usize, _prefix: &str) -> String {
    cut(s, start, usize::MAX)
}

/// OSC-8 hyperlink open sequence.
pub fn set_hyperlink(url: &str, params: &str) -> String {
    format!("\x1b]8;{};{}\x07", params, url)
}

/// OSC-8 hyperlink close sequence.
pub fn reset_hyperlink() -> String {
    "\x1b]8;;\x07".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_ignores_ansi() {
        let s = format!("{}hello{}", "\x1b[1;31m", RESET_STYLE);
        assert_eq!(string_width(&s), 5);
    }

    #[test]
    fn strip_removes_sequences() {
        let s = "\x1b[1mbold\x1b[m";
        assert_eq!(strip(s), "bold");
    }

    #[test]
    fn wide_runes() {
        assert_eq!(string_width("你好"), 4);
    }

    #[test]
    fn sgr_bold_red() {
        let st = Sgr {
            bold: true,
            fg: Some(Color::Basic(1)),
            ..Default::default()
        };
        assert_eq!(st.styled("x"), "\x1b[1;31mx\x1b[m");
    }

    #[test]
    fn empty_sgr_noop() {
        assert_eq!(Sgr::default().styled("x"), "x");
    }
}

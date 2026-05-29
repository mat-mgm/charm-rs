//! Measuring rendered text. Port of `size.go`.

use crate::ansi;

/// Cell width of the widest line in `s`, ignoring ANSI sequences. Port of
/// `lipgloss.Width`.
pub fn width(s: &str) -> usize {
    s.split('\n').map(ansi::string_width).max().unwrap_or(0)
}

/// Height of `s` in cells (newline count + 1). Port of `lipgloss.Height`.
pub fn height(s: &str) -> usize {
    s.matches('\n').count() + 1
}

/// Width and height of `s` in cells. Port of `lipgloss.Size`.
pub fn size(s: &str) -> (usize, usize) {
    (width(s), height(s))
}

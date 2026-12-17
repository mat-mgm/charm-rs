//! Styling column ranges of a string. Port of `ranges.go`.

use crate::ansi;
use crate::style::Style;

/// A range of columns and the style to apply to it. Used with [`style_ranges`].
#[derive(Clone)]
pub struct Range {
    pub start: usize,
    pub end: usize,
    pub style: Style,
}

/// Returns a [`Range`]. Port of `lipgloss.NewRange`.
pub fn new_range(start: usize, end: usize, style: Style) -> Range {
    Range { start, end, style }
}

/// Applies styling to non-overlapping ranges of `s`, preserving existing
/// styling. Port of `lipgloss.StyleRanges`.
pub fn style_ranges(s: &str, ranges: &[Range]) -> String {
    if ranges.is_empty() {
        return s.to_string();
    }
    let mut buf = String::new();
    let mut last_idx = 0usize;
    let stripped = ansi::strip(s);

    for rng in ranges {
        if rng.start > last_idx {
            buf.push_str(&ansi::cut(s, last_idx, rng.start));
        }
        buf.push_str(
            &rng.style
                .render(&[&ansi::cut(&stripped, rng.start, rng.end)]),
        );
        last_idx = rng.end;
    }
    buf.push_str(&ansi::truncate_left(s, last_idx, ""));
    buf
}

//! Positions and placement. Port of `position.go`.

use crate::ansi;
use crate::whitespace::{whitespace_render, WhitespaceOption};

/// A position along an axis: `0.0` = start (left/top), `1.0` = end
/// (right/bottom), `0.5` = center.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Position(pub f64);

impl Position {
    /// Clamped value in `[0, 1]`.
    pub fn value(self) -> f64 {
        self.0.clamp(0.0, 1.0)
    }
}

pub const TOP: Position = Position(0.0);
pub const BOTTOM: Position = Position(1.0);
pub const CENTER: Position = Position(0.5);
pub const LEFT: Position = Position(0.0);
pub const RIGHT: Position = Position(1.0);

fn get_lines(s: &str) -> (Vec<&str>, usize) {
    let lines: Vec<&str> = s.split('\n').collect();
    let widest = lines
        .iter()
        .map(|l| ansi::string_width(l))
        .max()
        .unwrap_or(0);
    (lines, widest)
}

/// Places a block in a box of the given size with the given alignment.
/// Port of `lipgloss.Place`.
pub fn place(
    width: i32,
    height: i32,
    h_pos: Position,
    v_pos: Position,
    s: &str,
    opts: &[WhitespaceOption],
) -> String {
    place_vertical(
        height,
        v_pos,
        &place_horizontal(width, h_pos, s, opts),
        opts,
    )
}

/// Places a block horizontally in an unstyled block of the given width.
/// Port of `lipgloss.PlaceHorizontal`.
pub fn place_horizontal(width: i32, pos: Position, s: &str, opts: &[WhitespaceOption]) -> String {
    let (lines, content_width) = get_lines(s);
    let gap = width - content_width as i32;
    if gap <= 0 {
        return s.to_string();
    }
    let mut out = String::new();
    for (i, l) in lines.iter().enumerate() {
        let short = (content_width as i32 - ansi::string_width(l) as i32).max(0);
        if pos == LEFT {
            out.push_str(l);
            out.push_str(&whitespace_render((gap + short) as usize, opts));
        } else if pos == RIGHT {
            out.push_str(&whitespace_render((gap + short) as usize, opts));
            out.push_str(l);
        } else {
            let total = gap + short;
            let split = (total as f64 * pos.value()).round() as i32;
            let left = total - split;
            let right = total - left;
            out.push_str(&whitespace_render(left as usize, opts));
            out.push_str(l);
            out.push_str(&whitespace_render(right as usize, opts));
        }
        if i < lines.len() - 1 {
            out.push('\n');
        }
    }
    out
}

/// Places a block vertically in an unstyled block of the given height.
/// Port of `lipgloss.PlaceVertical`.
pub fn place_vertical(height: i32, pos: Position, s: &str, opts: &[WhitespaceOption]) -> String {
    let content_height = s.matches('\n').count() as i32 + 1;
    let gap = height - content_height;
    if gap <= 0 {
        return s.to_string();
    }
    let (_, width) = get_lines(s);
    let empty_line = whitespace_render(width, opts);
    let mut out = String::new();
    if pos == TOP {
        out.push_str(s);
        out.push('\n');
        for i in 0..gap {
            out.push_str(&empty_line);
            if i < gap - 1 {
                out.push('\n');
            }
        }
    } else if pos == BOTTOM {
        for _ in 0..gap {
            out.push_str(&empty_line);
            out.push('\n');
        }
        out.push_str(s);
    } else {
        let split = (gap as f64 * pos.value()).round() as i32;
        let top = gap - split;
        let bottom = gap - top;
        for _ in 0..top {
            out.push_str(&empty_line);
            out.push('\n');
        }
        out.push_str(s);
        for _ in 0..bottom {
            out.push('\n');
            out.push_str(&empty_line);
        }
    }
    out
}

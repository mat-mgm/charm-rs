//! Border definitions, presets, and edge-rendering helpers. Port of `borders.go`.

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use crate::ansi;

/// The runes comprising the parts of a border. Empty strings render as spaces
/// where a side is enabled. Port of `lipgloss.Border`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Border {
    pub top: String,
    pub bottom: String,
    pub left: String,
    pub right: String,
    pub top_left: String,
    pub top_right: String,
    pub bottom_left: String,
    pub bottom_right: String,
    pub middle_left: String,
    pub middle_right: String,
    pub middle: String,
    pub middle_top: String,
    pub middle_bottom: String,
}

impl Border {
    /// Width of the top edge (widest of its runes).
    pub fn top_size(&self) -> i32 {
        edge_width(&[&self.top_left, &self.top, &self.top_right])
    }
    /// Width of the right edge.
    pub fn right_size(&self) -> i32 {
        edge_width(&[&self.top_right, &self.right, &self.bottom_right])
    }
    /// Width of the bottom edge.
    pub fn bottom_size(&self) -> i32 {
        edge_width(&[&self.bottom_left, &self.bottom, &self.bottom_right])
    }
    /// Width of the left edge.
    pub fn left_size(&self) -> i32 {
        edge_width(&[&self.top_left, &self.left, &self.bottom_left])
    }
}

fn edge_width(parts: &[&str]) -> i32 {
    parts.iter().map(|p| max_rune_width(p)).max().unwrap_or(0)
}

/// Maximum grapheme display width within `s`. Port of `maxRuneWidth`.
pub fn max_rune_width(s: &str) -> i32 {
    s.graphemes(true)
        .map(|g| UnicodeWidthStr::width(g) as i32)
        .max()
        .unwrap_or(0)
}

fn b(s: &str) -> String {
    s.to_string()
}

macro_rules! border_preset {
    ($name:ident, $t:expr, $bo:expr, $l:expr, $r:expr, $tl:expr, $tr:expr, $bl:expr, $br:expr, $ml:expr, $mr:expr, $m:expr, $mt:expr, $mb:expr) => {
        /// Border preset.
        pub fn $name() -> Border {
            Border {
                top: b($t),
                bottom: b($bo),
                left: b($l),
                right: b($r),
                top_left: b($tl),
                top_right: b($tr),
                bottom_left: b($bl),
                bottom_right: b($br),
                middle_left: b($ml),
                middle_right: b($mr),
                middle: b($m),
                middle_top: b($mt),
                middle_bottom: b($mb),
            }
        }
    };
}

/// An empty border (renders nothing).
pub fn no_border() -> Border {
    Border::default()
}

border_preset!(
    normal_border,
    "─",
    "─",
    "│",
    "│",
    "┌",
    "┐",
    "└",
    "┘",
    "├",
    "┤",
    "┼",
    "┬",
    "┴"
);
border_preset!(
    rounded_border,
    "─",
    "─",
    "│",
    "│",
    "╭",
    "╮",
    "╰",
    "╯",
    "├",
    "┤",
    "┼",
    "┬",
    "┴"
);
border_preset!(
    block_border,
    "█",
    "█",
    "█",
    "█",
    "█",
    "█",
    "█",
    "█",
    "█",
    "█",
    "█",
    "█",
    "█"
);
border_preset!(
    thick_border,
    "━",
    "━",
    "┃",
    "┃",
    "┏",
    "┓",
    "┗",
    "┛",
    "┣",
    "┫",
    "╋",
    "┳",
    "┻"
);
border_preset!(
    double_border,
    "═",
    "═",
    "║",
    "║",
    "╔",
    "╗",
    "╚",
    "╝",
    "╠",
    "╣",
    "╬",
    "╦",
    "╩"
);
border_preset!(
    hidden_border,
    " ",
    " ",
    " ",
    " ",
    " ",
    " ",
    " ",
    " ",
    " ",
    " ",
    " ",
    " ",
    " "
);
border_preset!(
    markdown_border,
    "-",
    "-",
    "|",
    "|",
    "|",
    "|",
    "|",
    "|",
    "|",
    "|",
    "|",
    "|",
    "|"
);
border_preset!(
    ascii_border,
    "-",
    "-",
    "|",
    "|",
    "+",
    "+",
    "+",
    "+",
    "+",
    "+",
    "+",
    "+",
    "+"
);

/// Half-block border that sits outside the frame.
pub fn outer_half_block_border() -> Border {
    Border {
        top: b("▀"),
        bottom: b("▄"),
        left: b("▌"),
        right: b("▐"),
        top_left: b("▛"),
        top_right: b("▜"),
        bottom_left: b("▙"),
        bottom_right: b("▟"),
        ..Border::default()
    }
}

/// Half-block border that sits inside the frame.
pub fn inner_half_block_border() -> Border {
    Border {
        top: b("▄"),
        bottom: b("▀"),
        left: b("▐"),
        right: b("▌"),
        top_left: b("▗"),
        top_right: b("▖"),
        bottom_left: b("▝"),
        bottom_right: b("▘"),
        ..Border::default()
    }
}

/// Renders a top/bottom border edge of the given total `width`. Port of
/// `renderHorizontalEdge`.
pub fn render_horizontal_edge(left: &str, middle: &str, right: &str, width: i32) -> String {
    let middle = if middle.is_empty() { " " } else { middle };
    let left_width = ansi::string_width(left) as i32;
    let right_width = ansi::string_width(right) as i32;
    let runes: Vec<char> = middle.chars().collect();
    let mut out = String::new();
    out.push_str(left);
    let mut i = 0i32;
    let mut j = 0usize;
    while i < width - left_width - right_width {
        let r = runes[j];
        out.push(r);
        i += ansi::string_width(&r.to_string()) as i32;
        j += 1;
        if j >= runes.len() {
            j = 0;
        }
    }
    out.push_str(right);
    out
}

/// Returns the first grapheme of `s` as a string. Port of `getFirstRuneAsString`.
pub fn first_rune(s: &str) -> String {
    if s.is_empty() {
        return String::new();
    }
    s.chars().next().map(|c| c.to_string()).unwrap_or_default()
}

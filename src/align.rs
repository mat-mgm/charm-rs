//! Internal text alignment used by [`crate::style::Style::render`]. Port of
//! `align.go`.

use crate::ansi::{self, Sgr};
use crate::position::{Position, BOTTOM, CENTER, RIGHT, TOP};

fn get_lines(s: &str) -> (Vec<&str>, usize) {
    let lines: Vec<&str> = s.split('\n').collect();
    let widest = lines
        .iter()
        .map(|l| ansi::string_width(l))
        .max()
        .unwrap_or(0);
    (lines, widest)
}

fn styled(style: Option<&Sgr>, s: &str) -> String {
    match style {
        Some(st) => st.styled(s),
        None => s.to_string(),
    }
}

/// Aligns each line horizontally, padding short lines so all lines share the
/// same width (the wider of `width` and the widest line).
pub fn align_text_horizontal(s: &str, pos: Position, width: i32, style: Option<&Sgr>) -> String {
    let (lines, widest) = get_lines(s);
    let mut b = String::new();
    for (i, l) in lines.iter().enumerate() {
        let line_width = ansi::string_width(l) as i32;
        let mut short = widest as i32 - line_width;
        short += (width - (short + line_width)).max(0);

        if short > 0 {
            if pos == RIGHT {
                b.push_str(&styled(style, &" ".repeat(short as usize)));
                b.push_str(l);
            } else if pos == CENTER {
                let left = short / 2;
                let right = left + short % 2;
                b.push_str(&styled(style, &" ".repeat(left as usize)));
                b.push_str(l);
                b.push_str(&styled(style, &" ".repeat(right as usize)));
            } else {
                b.push_str(l);
                b.push_str(&styled(style, &" ".repeat(short as usize)));
            }
        } else {
            b.push_str(l);
        }

        if i < lines.len() - 1 {
            b.push('\n');
        }
    }
    b
}

/// Aligns a block vertically within `height` lines.
pub fn align_text_vertical(s: &str, pos: Position, height: i32) -> String {
    let str_height = s.matches('\n').count() as i32 + 1;
    if height < str_height {
        let lines: Vec<&str> = s.split('\n').collect();
        let h = height.max(0) as usize;
        if pos == TOP {
            return lines[..h].join("\n");
        } else if pos == BOTTOM {
            return lines[lines.len() - h..].join("\n");
        } else {
            let extra = lines.len() - h;
            let start = (extra as f64 * pos.value()).round() as usize;
            return lines[start..start + h].join("\n");
        }
    }
    if pos == TOP {
        format!("{}{}", s, "\n".repeat((height - str_height) as usize))
    } else if pos == BOTTOM {
        format!("{}{}", "\n".repeat((height - str_height) as usize), s)
    } else if pos == CENTER {
        let mut top = (height - str_height) / 2;
        let mut bottom = (height - str_height) / 2;
        if str_height + top + bottom > height {
            top -= 1;
        } else if str_height + top + bottom < height {
            bottom += 1;
        }
        format!(
            "{}{}{}",
            "\n".repeat(top.max(0) as usize),
            s,
            "\n".repeat(bottom.max(0) as usize)
        )
    } else {
        s.to_string()
    }
}

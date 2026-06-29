use pulldown_cmark::Alignment;
use unicode_width::UnicodeWidthStr;
use crate::style::StyleTable;

const COL_SEP: &str = "│";
const H_LINE: &str = "─";

/// Render collected table rows with Unicode box-drawing borders.
/// Row 0 is treated as the header; a separator is drawn after it.
pub fn render_table(rows: Vec<Vec<String>>, alignments: &[Alignment], _style: &StyleTable) -> String {
    if rows.is_empty() {
        return String::new();
    }

    let ncols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    if ncols == 0 {
        return String::new();
    }

    // Compute max column widths (visible width, ignoring ANSI).
    let mut col_widths = vec![1usize; ncols];
    for row in &rows {
        for (i, cell) in row.iter().enumerate() {
            let w = visible_width(cell);
            if w > col_widths[i] {
                col_widths[i] = w;
            }
        }
    }

    // Build a horizontal border line.
    let make_border = |left: &str, mid: &str, right: &str| -> String {
        let parts: Vec<String> = col_widths.iter()
            .map(|w| H_LINE.repeat(w + 2))
            .collect();
        format!("{left}{}{right}", parts.join(mid))
    };

    let top_border = make_border("┌", "┬", "┐");
    let mid_border = make_border("├", "┼", "┤");
    let bot_border = make_border("└", "┴", "┘");

    // Render a single data row: "│ cell1 │ cell2 │"
    let render_row = |row: &[String]| -> String {
        let mut line = COL_SEP.to_string();
        for ci in 0..ncols {
            let cell = row.get(ci).map(|s| s.as_str()).unwrap_or("");
            let width = col_widths[ci];
            let visible = visible_width(cell);
            let pad = width.saturating_sub(visible);
            let align = alignments.get(ci).copied().unwrap_or(Alignment::None);
            let (lpad, rpad) = match align {
                Alignment::Center => { let l = pad / 2; (l, pad - l) }
                Alignment::Right => (pad, 0),
                _ => (0, pad),
            };
            line.push(' ');
            line.push_str(&" ".repeat(lpad));
            line.push_str(cell);
            line.push_str(&" ".repeat(rpad));
            line.push(' ');
            line.push_str(COL_SEP);
        }
        line
    };

    let mut out = String::new();
    for (ri, row) in rows.iter().enumerate() {
        if ri == 0 {
            out.push_str(&top_border);
            out.push('\n');
        } else if ri == 1 {
            out.push_str(&mid_border);
            out.push('\n');
        }
        out.push_str(&render_row(row));
        out.push('\n');
    }
    out.push_str(&bot_border);
    out.push('\n');

    out
}

/// String display width ignoring ANSI escape sequences.
fn visible_width(s: &str) -> usize {
    strip_ansi(s).width()
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            while let Some(&nc) = chars.peek() {
                chars.next();
                if nc.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

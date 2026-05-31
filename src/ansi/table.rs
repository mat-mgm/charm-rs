use pulldown_cmark::Alignment;
use unicode_width::UnicodeWidthStr;
use crate::style::StyleTable;

/// Render collected table rows with simple ASCII borders.
pub fn render_table(rows: Vec<Vec<String>>, alignments: &[Alignment], style: &StyleTable) -> String {
    if rows.is_empty() {
        return String::new();
    }

    let col_sep = style.column_separator.as_deref().unwrap_or("|");
    let row_sep = style.row_separator.as_deref().unwrap_or("-");
    let center_sep = style.center_separator.as_deref().unwrap_or("+");

    let ncols = rows.iter().map(|r| r.len()).max().unwrap_or(0);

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

    let mut out = String::new();

    // Header separator builder.
    let make_sep = |widths: &[usize]| -> String {
        let parts: Vec<String> = widths.iter().map(|w| row_sep.repeat(*w + 2)).collect();
        format!("{center_sep}{}{center_sep}", parts.join(center_sep))
    };

    for (ri, row) in rows.iter().enumerate() {
        // Top border / header separator.
        if ri == 0 || ri == 1 {
            out.push_str(&make_sep(&col_widths));
            out.push('\n');
        }

        // Row cells.
        out.push_str(col_sep);
        for (ci, cell) in row.iter().enumerate() {
            let width = col_widths.get(ci).copied().unwrap_or(1);
            let visible = visible_width(cell);
            let pad = width.saturating_sub(visible);
            let align = alignments.get(ci).copied().unwrap_or(Alignment::None);
            let (lpad, rpad) = match align {
                Alignment::Center => {
                    let l = pad / 2;
                    let r = pad - l;
                    (l, r)
                }
                Alignment::Right => (pad, 0),
                _ => (0, pad),
            };
            out.push(' ');
            out.push_str(&" ".repeat(lpad));
            out.push_str(cell);
            out.push_str(&" ".repeat(rpad));
            out.push(' ');
            out.push_str(col_sep);
        }
        out.push('\n');
    }

    // Bottom border.
    out.push_str(&make_sep(&col_widths));
    out.push('\n');

    out
}

/// String display width ignoring ANSI escape sequences.
fn visible_width(s: &str) -> usize {
    let plain = strip_ansi(s);
    plain.width()
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // Consume until end of escape sequence (letter).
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

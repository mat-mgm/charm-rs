use pulldown_cmark::Alignment;
use unicode_width::UnicodeWidthStr;
use crate::style::StyleTable;

const COL_SEP: &str = "│";
const H_LINE: &str = "─";
const H_CROSS: &str = "┼";

/// Render collected table rows with glamour-style formatting:
/// equal-width columns based on available_width, no outer borders,
/// `│` column separators, `─┼─` header separator.
/// Row 0 is the header; rows 1+ are body.
pub fn render_table(
    rows: Vec<Vec<String>>,
    alignments: &[Alignment],
    _style: &StyleTable,
    available_width: usize,
) -> String {
    if rows.is_empty() {
        return String::new();
    }

    let ncols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    if ncols == 0 {
        return String::new();
    }

    // Compute per-column total width (including 1-space left+right padding).
    // Distribute available_width evenly: (available - (ncols-1) separators) / ncols.
    // Fall back to content-based widths if available_width is 0.
    let col_total = if available_width > 0 && ncols > 0 {
        let sep_chars = ncols.saturating_sub(1);
        (available_width.saturating_sub(sep_chars)) / ncols
    } else {
        // content width max + 2 padding
        let mut max_w = 1usize;
        for row in &rows {
            for cell in row {
                max_w = max_w.max(visible_width(cell) + 2);
            }
        }
        max_w
    };
    let col_total = col_total.max(3); // at minimum " X " per cell
    let col_content = col_total.saturating_sub(2); // subtract 1 space each side

    // Header separator: col_total ─'s per column, joined by ┼
    let sep_seg = H_LINE.repeat(col_total);
    let separator: String = (0..ncols)
        .map(|_| sep_seg.as_str())
        .collect::<Vec<_>>()
        .join(H_CROSS);

    // Render a single row: "cell1│cell2│cell3" where each cell is
    // " " + content_padded_to_col_content + " "
    let render_row = |row: &[String]| -> String {
        let cells: Vec<String> = (0..ncols)
            .map(|ci| {
                let cell = row.get(ci).map(|s| s.as_str()).unwrap_or("");
                let vis = visible_width(cell);
                let pad = col_content.saturating_sub(vis);
                let align = alignments.get(ci).copied().unwrap_or(Alignment::None);
                let (lpad, rpad) = match align {
                    Alignment::Center => {
                        let l = pad / 2;
                        (l, pad - l)
                    }
                    Alignment::Right => (pad, 0),
                    _ => (0, pad),
                };
                format!(" {}{}{} ", " ".repeat(lpad), cell, " ".repeat(rpad))
            })
            .collect();
        cells.join(COL_SEP)
    };

    let mut out = String::new();

    // Row 0 = header
    out.push_str(&render_row(&rows[0]));
    out.push('\n');
    // Header separator
    out.push_str(&separator);
    out.push('\n');
    // Body rows
    for row in rows.iter().skip(1) {
        out.push_str(&render_row(row));
        out.push('\n');
    }

    out
}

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

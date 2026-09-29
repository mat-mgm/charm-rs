//! Cell buffer for compositing. Backs [Canvas] and the [Compositor] renderer.
//!
//! Port of the `ultraviolet.ScreenBuffer` subset used by `canvas.go` / `layer.go`.

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// A single cell in the buffer.
pub struct Cell {
    /// The grapheme cluster displayed in this cell.  Empty string = continuation
    /// cell (right half of a wide character) or unfilled space.
    pub grapheme: String,
    /// Display width: 2 for wide (CJK/emoji), 0 for continuation, 1 otherwise.
    pub width: usize,
    /// Raw SGR escape sequence active when this cell was written.  Empty = default style.
    pub sgr: String,
}

impl Default for Cell {
    fn default() -> Self {
        Cell {
            grapheme: " ".to_string(),
            width: 1,
            sgr: String::new(),
        }
    }
}

impl Clone for Cell {
    fn clone(&self) -> Self {
        Cell {
            grapheme: self.grapheme.clone(),
            width: self.width,
            sgr: self.sgr.clone(),
        }
    }
}

/// A rectangular grid of [Cell]s. Row-major: `cells[y * width + x]`.
pub struct ScreenBuffer {
    pub width: usize,
    pub height: usize,
    cells: Vec<Cell>,
}

impl ScreenBuffer {
    /// Create a new buffer filled with default (space) cells.
    pub fn new(width: usize, height: usize) -> Self {
        let cap = width.max(1) * height.max(1);
        let mut cells = Vec::with_capacity(cap);
        for _ in 0..cap {
            cells.push(Cell::default());
        }
        ScreenBuffer {
            width,
            height,
            cells,
        }
    }

    /// Reset all cells to default (space, no style).
    pub fn clear(&mut self) {
        for c in &mut self.cells {
            c.grapheme = " ".to_string();
            c.width = 1;
            c.sgr.clear();
        }
    }

    /// Borrow the cell at `(x, y)`.  Returns a default cell reference if out of range.
    pub fn cell_at(&self, x: usize, y: usize) -> &Cell {
        if x >= self.width || y >= self.height {
            return &self.cells[0]; // safe sentinel (buffer is never empty)
        }
        &self.cells[y * self.width + x]
    }

    /// Mutably borrow the cell at `(x, y)`.  Panics if out of range.
    pub fn cell_at_mut(&mut self, x: usize, y: usize) -> &mut Cell {
        &mut self.cells[y * self.width + x]
    }

    /// Write a single grapheme cluster at `(x, y)` with the given display width and SGR.
    /// Also marks the continuation cell for wide (width=2) characters.
    pub fn set_cell(&mut self, x: usize, y: usize, grapheme: &str, w: usize, sgr: &str) {
        if x >= self.width || y >= self.height {
            return;
        }
        {
            let cell = self.cell_at_mut(x, y);
            cell.grapheme = grapheme.to_string();
            cell.width = w;
            cell.sgr = sgr.to_string();
        }
        // Mark the continuation cell for wide characters.
        if w == 2 && x + 1 < self.width {
            let cont = self.cell_at_mut(x + 1, y);
            cont.grapheme = String::new();
            cont.width = 0;
            cont.sgr = sgr.to_string();
        }
    }

    /// Parse `s` (an ANSI-encoded string) and draw its graphemes onto the buffer
    /// starting at cell `(off_x, off_y)`.  Newlines advance the row; wide
    /// characters occupy two columns.
    pub fn draw_string(&mut self, off_x: usize, off_y: usize, s: &str) {
        let mut col = 0usize;
        let mut row = 0usize;
        let mut current_sgr = String::new();

        for_each_token(s, |tok| match tok {
            Token::OtherEsc => {} // skip non-SGR escape sequences
            Token::Sgr(seq) => {
                // Detect reset: ESC[m or ESC[0m (params empty or "0")
                let params = seq
                    .strip_prefix("\x1b[")
                    .and_then(|s| s.strip_suffix('m'))
                    .unwrap_or("");
                if params.is_empty() || params == "0" {
                    current_sgr.clear();
                } else {
                    current_sgr = seq.to_string();
                }
            }
            Token::Text(span) => {
                for g in span.graphemes(true) {
                    let gw = UnicodeWidthStr::width(g).max(1);
                    let x = off_x + col;
                    let y = off_y + row;
                    self.set_cell(x, y, g, gw, &current_sgr);
                    col += gw;
                    if off_x + col >= self.width {
                        break;
                    }
                }
            }
            Token::Newline => {
                row += 1;
                col = 0;
                if off_y + row >= self.height {
                    // Signal stop by a flag isn't easy in this closure model;
                    // just let subsequent tokens no-op via out-of-bounds checks.
                }
            }
        });
    }

    /// Render the buffer to an ANSI-encoded string.  Trailing spaces (with default
    /// style) on each row are trimmed.  Rows are joined with `\n`.
    pub fn render(&self) -> String {
        let mut out = String::new();
        let mut last_sgr = String::new();

        for row in 0..self.height {
            if row > 0 {
                // Reset style at row boundary if needed, then newline.
                if !last_sgr.is_empty() {
                    out.push_str("\x1b[m");
                    last_sgr.clear();
                }
                out.push('\n');
            }

            // Find the last non-trailing-space cell in this row.
            let row_end = {
                let mut end = 0usize;
                for col in 0..self.width {
                    let c = self.cell_at(col, row);
                    if c.grapheme != " " || !c.sgr.is_empty() {
                        end = col + 1;
                    }
                }
                end
            };

            let mut col = 0usize;
            while col < row_end {
                let cell = self.cell_at(col, row);
                // Skip continuation cells (right half of wide char).
                if cell.width == 0 {
                    col += 1;
                    continue;
                }
                // Emit SGR change.
                if cell.sgr != last_sgr {
                    if cell.sgr.is_empty() {
                        out.push_str("\x1b[m");
                    } else {
                        out.push_str(&cell.sgr);
                    }
                    last_sgr = cell.sgr.clone();
                }
                out.push_str(&cell.grapheme);
                col += cell.width.max(1);
            }
        }

        if !last_sgr.is_empty() {
            out.push_str("\x1b[m");
        }
        out
    }
}

// ---------------------------------------------------------------------------
// Internal ANSI token parser
// ---------------------------------------------------------------------------

enum Token<'a> {
    Sgr(&'a str),
    #[allow(dead_code)]
    OtherEsc,
    Text(&'a str),
    Newline,
}

fn for_each_token(s: &str, mut f: impl FnMut(Token)) {
    let bytes = s.as_bytes();
    let mut i = 0usize;
    let mut text_start = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'\x1b' {
            // Flush accumulated text before the escape.
            if i > text_start {
                f(Token::Text(&s[text_start..i]));
            }
            let (len, tok) = parse_escape(s, bytes, i);
            f(tok);
            i += len;
            text_start = i;
        } else if bytes[i] == b'\n' {
            if i > text_start {
                f(Token::Text(&s[text_start..i]));
            }
            f(Token::Newline);
            i += 1;
            text_start = i;
        } else if bytes[i] == b'\r' {
            // Skip bare CR (handle \r\n as plain \n via the \n branch).
            if i > text_start {
                f(Token::Text(&s[text_start..i]));
            }
            i += 1;
            text_start = i;
        } else {
            // Advance by UTF-8 character length.
            i += utf8_char_len(bytes[i]);
        }
    }
    if text_start < s.len() {
        f(Token::Text(&s[text_start..]));
    }
}

/// Parse one escape sequence starting at `i`.  Returns `(bytes_consumed, token)`.
fn parse_escape<'a>(s: &'a str, bytes: &[u8], i: usize) -> (usize, Token<'a>) {
    let start = i;
    let mut j = i + 1; // skip ESC
    if j >= bytes.len() {
        return (1, Token::OtherEsc);
    }
    match bytes[j] {
        b'[' => {
            // CSI: ESC [ params final
            j += 1;
            let params_start = j;
            while j < bytes.len() && !(0x40..=0x7E).contains(&bytes[j]) {
                j += 1;
            }
            if j >= bytes.len() {
                return (j - start, Token::OtherEsc);
            }
            let final_byte = bytes[j];
            j += 1; // consume final byte
            if final_byte == b'm' {
                Token::Sgr(&s[start..j])
            } else {
                let _ = params_start;
                Token::OtherEsc
            };
            let tok = if final_byte == b'm' {
                Token::Sgr(&s[start..j])
            } else {
                Token::OtherEsc
            };
            (j - start, tok)
        }
        b']' => {
            // OSC: ESC ] ... BEL or ST (ESC \)
            j += 1;
            while j < bytes.len() {
                if bytes[j] == b'\x07' {
                    j += 1;
                    break;
                }
                if bytes[j] == b'\x1b' && j + 1 < bytes.len() && bytes[j + 1] == b'\\' {
                    j += 2;
                    break;
                }
                j += 1;
            }
            (j - start, Token::OtherEsc)
        }
        _ => {
            // Two-byte sequence.
            (2, Token::OtherEsc)
        }
    }
}

fn utf8_char_len(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b < 0xE0 {
        2
    } else if b < 0xF0 {
        3
    } else {
        4
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_buffer_renders_empty_lines() {
        let buf = ScreenBuffer::new(5, 3);
        // All spaces, all trimmed → three empty rows joined by \n
        assert_eq!(buf.render(), "\n\n");
    }

    #[test]
    fn draw_string_plain() {
        let mut buf = ScreenBuffer::new(5, 1);
        buf.draw_string(0, 0, "Hello");
        assert_eq!(buf.render(), "Hello");
    }

    #[test]
    fn draw_string_multiline() {
        let mut buf = ScreenBuffer::new(5, 2);
        buf.draw_string(0, 0, "AB\nCD");
        assert_eq!(buf.render(), "AB\nCD");
    }

    #[test]
    fn set_cell_and_render() {
        let mut buf = ScreenBuffer::new(5, 3);
        // Fill row 1 cols 1-3 with '#' (mimics the Go canvas test)
        for x in 1..4 {
            buf.set_cell(x, 1, "#", 1, "");
        }
        // Fill everything else with '.'
        for y in 0..3 {
            for x in 0..5 {
                if buf.cell_at(x, y).grapheme == " " {
                    buf.set_cell(x, y, ".", 1, "");
                }
            }
        }
        assert_eq!(buf.render(), ".....\n.###.\n.....");
    }

    #[test]
    fn trailing_spaces_trimmed() {
        let mut buf = ScreenBuffer::new(5, 2);
        for y in 0..2 {
            for x in 0..3 {
                buf.set_cell(x, y, "A", 1, "");
            }
            // cols 3-4 stay as default space
        }
        assert_eq!(buf.render(), "AAA\nAAA");
    }

    #[test]
    fn draw_string_ansi_sgr() {
        let mut buf = ScreenBuffer::new(5, 1);
        buf.draw_string(0, 0, "\x1b[1mHi\x1b[m");
        let r = buf.render();
        assert!(r.contains("Hi"));
        assert!(r.contains("\x1b[1m"));
    }
}

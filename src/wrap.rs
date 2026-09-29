//! Word wrapping that preserves ANSI styling. Port of `wrap.go` (built on
//! `ansi.Wrap` in Go).
//!
//! This is a from-scratch word-wrap: it greedily fills lines to `width`
//! display columns, hard-breaking words that are individually wider than the
//! limit. ANSI escape sequences are passed through without counting toward
//! width. Known divergence from Go: runs of interior spaces are collapsed and
//! the style-reapplication of `WrapWriter` across hard newlines is not
//! reproduced.

use crate::ansi;

/// Wraps `s` to `width` columns. A `width` of 0 disables wrapping. Port of
/// `lipgloss.Wrap`.
pub fn wrap(s: &str, width: usize, _breakpoints: &str) -> String {
    if width == 0 {
        return s.to_string();
    }
    let mut out = String::new();
    for (i, line) in s.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&wrap_line(line, width));
    }
    out
}

fn wrap_line(line: &str, width: usize) -> String {
    let words: Vec<&str> = line.trim_end_matches(' ').split(' ').collect();
    let mut out = String::new();
    let mut line_w = 0usize;
    let mut first = true;

    for word in words {
        let ww = ansi::string_width(word);
        if first {
            if ww <= width {
                out.push_str(word);
                line_w = ww;
            } else {
                let chunks = break_word(word, width);
                for (k, chunk) in chunks.iter().enumerate() {
                    if k > 0 {
                        out.push('\n');
                    }
                    out.push_str(chunk);
                    line_w = ansi::string_width(chunk);
                }
            }
            first = false;
            continue;
        }

        if line_w + 1 + ww <= width {
            out.push(' ');
            out.push_str(word);
            line_w += 1 + ww;
        } else if ww <= width {
            out.push('\n');
            out.push_str(word);
            line_w = ww;
        } else {
            out.push('\n');
            let chunks = break_word(word, width);
            for (k, chunk) in chunks.iter().enumerate() {
                if k > 0 {
                    out.push('\n');
                }
                out.push_str(chunk);
                line_w = ansi::string_width(chunk);
            }
        }
    }
    out
}

/// Hard-breaks a single word into `width`-column chunks, preserving ANSI
/// sequences.
fn break_word(word: &str, width: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut cur = String::new();
    let mut cur_w = 0usize;
    let bytes = word.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let by = bytes[i];
        if by == 0x1b {
            // Copy escape sequence verbatim without counting width.
            let mut j = i + 1;
            if j < bytes.len() && bytes[j] == b'[' {
                j += 1;
                while j < bytes.len() && !(0x40..=0x7e).contains(&bytes[j]) {
                    j += 1;
                }
                j += 1;
            } else {
                j += 1;
            }
            let end = j.min(bytes.len());
            cur.push_str(std::str::from_utf8(&bytes[i..end]).unwrap_or(""));
            i = end;
            continue;
        }
        let len = utf8_len(by);
        let end = (i + len).min(bytes.len());
        let g = std::str::from_utf8(&bytes[i..end]).unwrap_or("");
        let gw = ansi::string_width(g);
        if cur_w + gw > width && cur_w > 0 {
            chunks.push(std::mem::take(&mut cur));
            cur_w = 0;
        }
        cur.push_str(g);
        cur_w += gw;
        i = end;
    }
    if !cur.is_empty() {
        chunks.push(cur);
    }
    chunks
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

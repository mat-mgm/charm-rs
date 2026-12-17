//! Joining text blocks. Port of `join.go`.

use crate::ansi;
use crate::position::{Position, BOTTOM, LEFT, RIGHT, TOP};

fn get_lines(s: &str) -> (Vec<String>, usize) {
    let lines: Vec<String> = s.split('\n').map(|l| l.to_string()).collect();
    let widest = lines
        .iter()
        .map(|l| ansi::string_width(l))
        .max()
        .unwrap_or(0);
    (lines, widest)
}

/// Joins blocks horizontally along a vertical axis. Port of `JoinHorizontal`.
pub fn join_horizontal(pos: Position, strs: &[&str]) -> String {
    if strs.is_empty() {
        return String::new();
    }
    if strs.len() == 1 {
        return strs[0].to_string();
    }

    let mut blocks: Vec<Vec<String>> = Vec::with_capacity(strs.len());
    let mut max_widths: Vec<usize> = Vec::with_capacity(strs.len());
    let mut max_height = 0usize;
    for s in strs {
        let (lines, w) = get_lines(s);
        if lines.len() > max_height {
            max_height = lines.len();
        }
        blocks.push(lines);
        max_widths.push(w);
    }

    for block in blocks.iter_mut() {
        if block.len() >= max_height {
            continue;
        }
        let extra = max_height - block.len();
        let mut empties = vec![String::new(); extra];
        if pos == TOP {
            block.append(&mut empties);
        } else if pos == BOTTOM {
            empties.append(block);
            *block = empties;
        } else {
            let n = extra;
            // split = lines placed BEFORE the block (mirrors Go's math.Round logic)
            let split = (n as f64 * pos.value()).round() as usize;
            let mut head = vec![String::new(); split];
            let mut tail = vec![String::new(); n - split];
            head.append(block);
            head.append(&mut tail);
            *block = head;
        }
    }

    let mut b = String::new();
    let rows = blocks[0].len();
    for i in 0..rows {
        for (j, block) in blocks.iter().enumerate() {
            let line = &block[i];
            b.push_str(line);
            let pad = max_widths[j] as i32 - ansi::string_width(line) as i32;
            if pad > 0 {
                b.push_str(&" ".repeat(pad as usize));
            }
        }
        if i < rows - 1 {
            b.push('\n');
        }
    }
    b
}

/// Joins blocks vertically along a horizontal axis. Port of `JoinVertical`.
pub fn join_vertical(pos: Position, strs: &[&str]) -> String {
    if strs.is_empty() {
        return String::new();
    }
    if strs.len() == 1 {
        return strs[0].to_string();
    }

    let mut blocks: Vec<Vec<String>> = Vec::with_capacity(strs.len());
    let mut max_width = 0usize;
    for s in strs {
        let (lines, w) = get_lines(s);
        if w > max_width {
            max_width = w;
        }
        blocks.push(lines);
    }

    let mut b = String::new();
    let n_blocks = blocks.len();
    for (i, block) in blocks.iter().enumerate() {
        let n_lines = block.len();
        for (j, line) in block.iter().enumerate() {
            let w = max_width as i32 - ansi::string_width(line) as i32;
            if pos == LEFT {
                b.push_str(line);
                if w > 0 {
                    b.push_str(&" ".repeat(w as usize));
                }
            } else if pos == RIGHT {
                if w > 0 {
                    b.push_str(&" ".repeat(w as usize));
                }
                b.push_str(line);
            } else if w < 1 {
                b.push_str(line);
            } else {
                let split = (w as f64 * pos.value()).round() as i32;
                let right = w - split;
                let left = w - right;
                b.push_str(&" ".repeat(left.max(0) as usize));
                b.push_str(line);
                b.push_str(&" ".repeat(right.max(0) as usize));
            }
            if !(i == n_blocks - 1 && j == n_lines - 1) {
                b.push('\n');
            }
        }
    }
    b
}

//! Per-rune styling. Port of `runes.go`.

use std::collections::HashSet;

use crate::style::Style;

/// Applies `matched` to runes at the given indices and `unmatched` to the rest.
/// Out-of-bounds indices are ignored. Port of `lipgloss.StyleRunes`.
pub fn style_runes(s: &str, indices: &[usize], matched: &Style, unmatched: &Style) -> String {
    let set: HashSet<usize> = indices.iter().copied().collect();
    let runes: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut group = String::new();

    for (i, r) in runes.iter().enumerate() {
        group.push(*r);
        let matches = set.contains(&i);
        let next_matches = set.contains(&(i + 1));
        if matches != next_matches || i == runes.len() - 1 {
            let style = if matches { matched } else { unmatched };
            out.push_str(&style.render(&[&group]));
            group.clear();
        }
    }
    out
}

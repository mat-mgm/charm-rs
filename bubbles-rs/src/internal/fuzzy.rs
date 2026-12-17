//! Minimal fuzzy string matcher. Port of the `sahilm/fuzzy` surface used
//! by the `list` component.
//!
//! Implements a simple character-subsequence (not substring) fuzzy match,
//! returning a score and the matched byte ranges. Higher score = better match.

#[allow(dead_code)]
/// A single fuzzy match result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    /// The matched string (copy of the source).
    pub str: String,
    /// Index of the source string in the original slice.
    pub index: usize,
    /// Matched character positions (byte indices) within `str`.
    pub match_ranges: Vec<(usize, usize)>,
    /// Match quality score — higher is better.
    pub score: i32,
}

#[allow(dead_code)]
/// Find all strings in `source` that contain the characters of `pattern` as
/// a subsequence, ranked by match quality.
///
/// Returns matches sorted descending by score.
pub fn find(pattern: &str, source: &[String]) -> Vec<Match> {
    if pattern.is_empty() {
        return source
            .iter()
            .enumerate()
            .map(|(i, s)| Match {
                str: s.clone(),
                index: i,
                match_ranges: vec![],
                score: 0,
            })
            .collect();
    }

    let pat: Vec<char> = pattern.chars().collect();
    let pat_lower: Vec<char> = pattern.to_lowercase().chars().collect();

    let mut results: Vec<Match> = source
        .iter()
        .enumerate()
        .filter_map(|(i, s)| score_match(s, i, &pat, &pat_lower))
        .collect();

    results.sort_by(|a, b| b.score.cmp(&a.score));
    results
}

fn score_match(s: &str, index: usize, pat: &[char], pat_lower: &[char]) -> Option<Match> {
    let s_chars: Vec<char> = s.chars().collect();
    let _s_lower: Vec<char> = s.to_lowercase().chars().collect();

    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut pat_i = 0;
    let mut score: i32 = 0;
    let mut last_match: Option<usize> = None;
    let mut byte_pos = 0;

    for (ci, &sc) in s_chars.iter().enumerate() {
        if pat_i < pat_lower.len() && sc.to_lowercase().next().unwrap_or(sc) == pat_lower[pat_i] {
            // Consecutive match bonus
            if let Some(last) = last_match {
                if last + 1 == ci {
                    score += 3;
                }
            }
            // Exact case match bonus
            if pat_i < pat.len() && sc == pat[pat_i] {
                score += 1;
            }
            // Start of word bonus
            if ci == 0 || matches!(s_chars[ci - 1], ' ' | '_' | '-' | '/') {
                score += 2;
            }
            let byte_start = byte_pos;
            let byte_end = byte_start + sc.len_utf8();
            ranges.push((byte_start, byte_end));
            last_match = Some(ci);
            pat_i += 1;
            score += 1;
        }
        byte_pos += sc.len_utf8();
    }

    if pat_i < pat_lower.len() {
        return None; // not all pattern chars matched
    }

    Some(Match {
        str: s.to_string(),
        index,
        match_ranges: ranges,
        score,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn empty_pattern_returns_all() {
        let src = strs(&["foo", "bar"]);
        let m = find("", &src);
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn no_match_excluded() {
        let src = strs(&["foo", "bar"]);
        let m = find("xyz", &src);
        assert!(m.is_empty());
    }

    #[test]
    fn exact_match_high_score() {
        let src = strs(&["abc", "xyz"]);
        let m = find("abc", &src);
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].str, "abc");
    }

    #[test]
    fn case_insensitive() {
        let src = strs(&["Hello"]);
        let m = find("he", &src);
        assert_eq!(m.len(), 1);
    }
}

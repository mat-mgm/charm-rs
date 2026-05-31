use crate::style::{StyleCodeBlock, StylePrimitive};
use super::emphasis::styled;
use syntect::easy::HighlightLines;
use syntect::highlighting::ThemeSet;
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

/// Highlight `code` with syntect if a known language is given; otherwise
/// fall back to plain styled block.
pub fn highlight_code(code: &str, lang: &str, style: &StyleCodeBlock) -> String {
    if !lang.is_empty() {
        if let Some(highlighted) = try_highlight(code, lang) {
            return highlighted;
        }
    }
    // Plain fallback: apply code_block color to each line.
    plain_code(code, &style.block.base)
}

fn plain_code(code: &str, style: &StylePrimitive) -> String {
    let trimmed = code.trim_end_matches('\n');
    trimmed
        .lines()
        .map(|l| styled(l, style))
        .collect::<Vec<_>>()
        .join("\n")
}

fn try_highlight(code: &str, lang: &str) -> Option<String> {
    let ss = SyntaxSet::load_defaults_newlines();
    let ts = ThemeSet::load_defaults();

    let syntax = ss
        .find_syntax_by_token(lang)
        .or_else(|| ss.find_syntax_by_extension(lang))?;
    let theme = ts.themes.get("base16-ocean.dark")?;

    let mut h = HighlightLines::new(syntax, theme);
    let mut out = String::new();

    for line in LinesWithEndings::from(code) {
        let ranges = h.highlight_line(line, &ss).ok()?;
        for (style, text) in &ranges {
            let fg = style.foreground;
            let seq = format!("\x1b[38;2;{};{};{}m", fg.r, fg.g, fg.b);
            out.push_str(&seq);
            out.push_str(text);
            out.push_str("\x1b[0m");
        }
    }

    // Strip trailing newline to keep consistent with plain_code.
    if out.ends_with("\x1b[0m\n") || out.ends_with('\n') {
        while out.ends_with('\n') {
            out.pop();
        }
    }

    Some(out)
}

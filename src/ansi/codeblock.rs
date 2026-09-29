use super::emphasis::styled;
use crate::style::{StyleCodeBlock, StylePrimitive};
use syntect::easy::HighlightLines;
use syntect::highlighting::ThemeSet;
use syntect::parsing::SyntaxSet;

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
    let mut line_outs: Vec<String> = Vec::new();

    // Process each source line individually (without the trailing newline), so
    // the joined output never has a stray '\n' embedded before reset codes.
    for line in code.trim_end_matches('\n').lines() {
        let line_nl = format!("{line}\n"); // syntect needs the newline for grammar state
        let ranges = h.highlight_line(&line_nl, &ss).ok()?;
        let mut lout = String::new();
        for (style, text) in &ranges {
            let text = text.strip_suffix('\n').unwrap_or(text);
            if text.is_empty() {
                continue;
            }
            let fg = style.foreground;
            lout.push_str(&format!(
                "\x1b[38;2;{};{};{}m{text}\x1b[0m",
                fg.r, fg.g, fg.b
            ));
        }
        line_outs.push(lout);
    }

    Some(line_outs.join("\n"))
}

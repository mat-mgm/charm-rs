/// Apply left margin (spaces) and optional indent token to each line of `text`.
pub fn apply_margin(text: &str, margin: u32, indent: u32, indent_token: &str) -> String {
    let left = " ".repeat(margin as usize);
    let ind = indent_token.repeat(indent as usize);
    let prefix = format!("{left}{ind}");
    if prefix.is_empty() {
        return text.to_string();
    }
    text.lines()
        .map(|l| format!("{prefix}{l}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Indent all lines of `text` with `prefix`.
pub fn indent_lines(text: &str, prefix: &str) -> String {
    if prefix.is_empty() {
        return text.to_string();
    }
    text.lines()
        .map(|l| {
            if l.trim().is_empty() {
                String::new()
            } else {
                format!("{prefix}{l}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

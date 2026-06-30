use crate::style::StyleConfig;
use super::emphasis::styled;

/// Render a link: styled link text, then space + styled URL (no parentheses).
/// Matches glamour's Go link renderer: `TEXT URL` (space-separated).
pub fn render_link(text: &str, url: &str, cfg: &StyleConfig) -> String {
    let link_text = styled(text, &cfg.link_text);
    let link_url = styled(url, &cfg.link);
    if url.is_empty() || url == text {
        // Bare autolink — text and URL are the same, show only once.
        link_text
    } else {
        format!("{link_text} {link_url}")
    }
}

/// Render an image: styled format text + space + styled URL (no parentheses).
/// When alt is empty, show only the URL (matches Go glamour's `len(text) == 0` branch).
pub fn render_image(alt: &str, url: &str, cfg: &StyleConfig) -> String {
    if alt.is_empty() {
        // No alt text: show only the URL with a leading space (Go: Prefix: " ").
        if url.is_empty() {
            return String::new();
        }
        return format!(" {}", styled(url, &cfg.image));
    }
    let text = if let Some(fmt) = &cfg.image_text.format {
        fmt.replace("{{.text}}", alt)
    } else {
        format!("Image: {alt} →")
    };
    let styled_text = styled(&text, &cfg.image_text);
    let styled_url = styled(url, &cfg.image);
    if url.is_empty() {
        styled_text
    } else {
        format!("{styled_text} {styled_url}")
    }
}

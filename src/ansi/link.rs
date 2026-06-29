use crate::style::StyleConfig;
use super::emphasis::styled;

/// Render a link: styled link text + optional URL appended.
/// For email autolinks (dest_url = "mailto:<addr>"), only the address is shown.
pub fn render_link(text: &str, url: &str, cfg: &StyleConfig) -> String {
    // Email autolinks: pulldown-cmark sets dest_url = "mailto:<addr>", text = "<addr>".
    if url == format!("mailto:{text}") {
        return styled(text, &cfg.link_text);
    }
    let link_text = styled(text, &cfg.link_text);
    let link_url = styled(url, &cfg.link);
    if url.is_empty() || url == text {
        // Autolink or anchor — show only the styled text/URL.
        link_text
    } else {
        format!("{link_text} ({link_url})")
    }
}

/// Render an image: format from image_text.format if set, else "Image: <alt> →".
pub fn render_image(alt: &str, url: &str, cfg: &StyleConfig) -> String {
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
        format!("{styled_text} ({styled_url})")
    }
}

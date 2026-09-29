use super::emphasis::styled;
use crate::style::{StyleConfig, StylePrimitive};
use linkify::{LinkFinder, LinkKind};

fn osc8_wrap(content: &str, url: &str) -> String {
    format!("\x1b]8;;{url}\x07{content}\x1b]8;;\x07")
}

/// Render a link: styled link text, then space + styled URL (no parentheses).
/// Matches glamour's Go link renderer: `TEXT URL` (space-separated).
/// When `hyperlinks` is true, wraps both parts in OSC 8 hyperlink sequences.
pub fn render_link(text: &str, url: &str, cfg: &StyleConfig, hyperlinks: bool) -> String {
    let link_text = styled(text, &cfg.link_text);
    let link_url = styled(url, &cfg.link);
    if url.is_empty() || url == text {
        // Bare autolink — text and URL are the same, show only once.
        if hyperlinks && !url.is_empty() {
            osc8_wrap(&link_text, url)
        } else {
            link_text
        }
    } else if hyperlinks {
        let ht = osc8_wrap(&link_text, url);
        let hu = osc8_wrap(&link_url, url);
        format!("{ht} {hu}")
    } else {
        format!("{link_text} {link_url}")
    }
}

/// Scan `text` for bare URLs and emails and apply link styling.
/// Plain-text portions use `text_style`; URLs use `cfg.link`; emails use
/// `cfg.link_text` + space + `cfg.link` for the mailto: URL — matching Go
/// glamour's linkify/autolink rendering.
pub fn linkify_text(
    text: &str,
    text_style: &StylePrimitive,
    cfg: &StyleConfig,
    hyperlinks: bool,
) -> String {
    let finder = LinkFinder::new();
    let spans: Vec<_> = finder.spans(text).collect();
    // If no links found, fast path.
    if spans.len() == 1 && spans[0].kind().is_none() {
        return styled(text, text_style);
    }
    let mut out = String::new();
    for span in spans {
        match span.kind() {
            None => {
                out.push_str(&styled(span.as_str(), text_style));
            }
            Some(LinkKind::Url) => {
                let url = span.as_str();
                let link_url = styled(url, &cfg.link);
                if hyperlinks {
                    out.push_str(&osc8_wrap(&link_url, url));
                } else {
                    out.push_str(&link_url);
                }
            }
            Some(LinkKind::Email) => {
                let email = span.as_str();
                let mailto = format!("mailto:{email}");
                let link_text = styled(email, &cfg.link_text);
                let link_url = styled(&mailto, &cfg.link);
                if hyperlinks {
                    let ht = osc8_wrap(&link_text, &mailto);
                    let hu = osc8_wrap(&link_url, &mailto);
                    out.push_str(&format!("{ht} {hu}"));
                } else {
                    out.push_str(&format!("{link_text} {link_url}"));
                }
            }
            _ => {
                out.push_str(&styled(span.as_str(), text_style));
            }
        }
    }
    out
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

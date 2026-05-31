pub mod style;
pub mod ansi;

pub use style::{Style, StyleConfig};

use ansi::Renderer as AnsiRenderer;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;

/// Renders Markdown to ANSI-styled terminal output.
pub struct TermRenderer {
    config: StyleConfig,
    word_wrap: usize,
}

impl TermRenderer {
    pub fn new(style: Style) -> Result<Self> {
        Ok(Self {
            config: style.config()?,
            word_wrap: 80,
        })
    }

    pub fn new_with_config(config: StyleConfig) -> Self {
        Self { config, word_wrap: 80 }
    }

    pub fn with_word_wrap(mut self, width: usize) -> Self {
        self.word_wrap = width;
        self
    }

    pub fn render(&self, input: &str) -> Result<String> {
        let renderer = AnsiRenderer::new(&self.config, self.word_wrap);
        renderer.render(input)
    }

    pub fn render_bytes(&self, input: &[u8]) -> Result<Vec<u8>> {
        let s = std::str::from_utf8(input)?;
        Ok(self.render(s)?.into_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(md: &str, style: Style) -> String {
        TermRenderer::new(style).unwrap().render(md).unwrap()
    }

    #[test]
    fn heading_and_emphasis() {
        let out = render("# Hello\n**bold** and *italic*", Style::Ascii);
        assert!(!out.is_empty(), "output should not be empty");
        assert!(out.contains("Hello"), "heading text should appear");
        assert!(out.contains("bold"), "bold text should appear");
        assert!(out.contains("italic"), "italic text should appear");
    }

    #[test]
    fn headings_produce_distinct_output() {
        let out = render("# H1\n## H2\n### H3", Style::Ascii);
        assert!(out.contains("# H1"));
        assert!(out.contains("## H2"));
        assert!(out.contains("### H3"));
    }

    #[test]
    fn render_nonempty_for_all_styles() {
        let md = "# Hello\nThis is **bold** and *italic*.\n";
        for style in [
            Style::Dark, Style::Light, Style::DraculaDark,
            Style::TokyoNight, Style::Ascii, Style::Notty,
        ] {
            let out = render(md, style);
            assert!(!out.is_empty(), "{style:?} rendered empty");
        }
    }

    #[test]
    fn ansi_codes_present_for_styled_themes() {
        let out = render("**bold**", Style::DraculaDark);
        assert!(out.contains("\x1b["), "styled output should contain ANSI codes");
    }
}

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

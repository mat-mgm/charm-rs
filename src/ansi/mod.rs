pub mod codeblock;
pub mod elements;
pub mod emphasis;
pub mod link;
pub mod margin;
pub mod table;

use crate::{Result, StyleConfig};

/// Walks pulldown-cmark events and produces a styled ANSI string.
pub struct Renderer<'a> {
    pub(crate) config: &'a StyleConfig,
    pub(crate) word_wrap: usize,
    pub(crate) hyperlinks: bool,
}

impl<'a> Renderer<'a> {
    pub fn new(config: &'a StyleConfig, word_wrap: usize) -> Self {
        Self {
            config,
            word_wrap,
            hyperlinks: false,
        }
    }

    pub fn with_hyperlinks(mut self, enabled: bool) -> Self {
        self.hyperlinks = enabled;
        self
    }

    pub fn render(&self, input: &str) -> Result<String> {
        use pulldown_cmark::{Options, Parser};
        let opts = Options::ENABLE_TABLES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_TASKLISTS
            | Options::ENABLE_DEFINITION_LIST;
        let parser = Parser::new_ext(input, opts);
        elements::render_events(parser, self.config, self.word_wrap, self.hyperlinks)
    }
}

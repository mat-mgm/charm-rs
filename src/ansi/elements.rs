use pulldown_cmark::Parser;
use crate::{Result, StyleConfig};

pub fn render_events<'a>(
    _parser: Parser<'a>,
    _config: &StyleConfig,
    _word_wrap: usize,
) -> Result<String> {
    Ok(String::new())
}

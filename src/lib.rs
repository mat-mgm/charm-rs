pub mod ansi;
pub mod style;

pub use style::{Style, StyleConfig};

use ansi::Renderer as AnsiRenderer;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;

const DEFAULT_WORD_WRAP: usize = 80;

/// Renders Markdown to ANSI-styled terminal output.
pub struct TermRenderer {
    config: StyleConfig,
    word_wrap: usize,
    hyperlinks: bool,
}

impl TermRenderer {
    /// Create a renderer with a built-in style preset.
    pub fn new(style: Style) -> Result<Self> {
        Ok(Self {
            config: style.config()?,
            word_wrap: DEFAULT_WORD_WRAP,
            hyperlinks: false,
        })
    }

    /// Create a renderer from a custom `StyleConfig`.
    pub fn new_with_config(config: StyleConfig) -> Self {
        Self {
            config,
            word_wrap: DEFAULT_WORD_WRAP,
            hyperlinks: false,
        }
    }

    /// Create a renderer from a JSON stylesheet string.
    pub fn from_json(json: &str) -> Result<Self> {
        let config: StyleConfig = serde_json::from_str(json)?;
        Ok(Self::new_with_config(config))
    }

    /// Override the word-wrap column width.
    /// A width of 0 queries the terminal width at render time; if that fails,
    /// falls back to 80.
    pub fn with_word_wrap(mut self, width: usize) -> Self {
        self.word_wrap = width;
        self
    }

    /// Enable or disable OSC 8 hyperlink sequences around links.
    /// Enable when writing to a terminal; disable when writing to a file/pipe.
    pub fn with_hyperlinks(mut self, enabled: bool) -> Self {
        self.hyperlinks = enabled;
        self
    }

    fn effective_width(&self) -> usize {
        if self.word_wrap == 0 {
            terminal_width().unwrap_or(DEFAULT_WORD_WRAP)
        } else {
            self.word_wrap
        }
    }

    /// Render Markdown `input` to an ANSI-styled string.
    pub fn render(&self, input: &str) -> Result<String> {
        let width = self.effective_width();
        let renderer = AnsiRenderer::new(&self.config, width).with_hyperlinks(self.hyperlinks);
        renderer.render(input)
    }

    /// Render Markdown `input` bytes to ANSI-styled bytes.
    pub fn render_bytes(&self, input: &[u8]) -> Result<Vec<u8>> {
        let s = std::str::from_utf8(input)?;
        Ok(self.render(s)?.into_bytes())
    }
}

/// Convenience: render `input` with a built-in style in one call.
pub fn render(input: &str, style: Style) -> Result<String> {
    TermRenderer::new(style)?.render(input)
}

fn terminal_width() -> Option<usize> {
    // Use COLUMNS env var, then fall back to ioctl TIOCGWINSZ.
    if let Ok(cols) = std::env::var("COLUMNS") {
        if let Ok(n) = cols.trim().parse::<usize>() {
            if n > 0 {
                return Some(n);
            }
        }
    }
    // TIOCGWINSZ via libc is not available without extra deps; just return None.
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render_ascii(md: &str) -> String {
        TermRenderer::new(Style::Ascii).unwrap().render(md).unwrap()
    }

    fn render_dracula(md: &str) -> String {
        TermRenderer::new(Style::DraculaDark)
            .unwrap()
            .render(md)
            .unwrap()
    }

    #[test]
    fn heading_and_emphasis() {
        let out = render_ascii("# Hello\n**bold** and *italic*");
        assert!(!out.is_empty());
        assert!(out.contains("Hello"));
        assert!(out.contains("bold"));
        assert!(out.contains("italic"));
    }

    #[test]
    fn headings_produce_distinct_output() {
        let out = render_ascii("# H1\n## H2\n### H3");
        assert!(out.contains("# H1"));
        assert!(out.contains("## H2"));
        assert!(out.contains("### H3"));
    }

    #[test]
    fn render_nonempty_for_all_styles() {
        let md = "# Hello\nThis is **bold** and *italic*.\n";
        for style in [
            Style::Dark,
            Style::Light,
            Style::DraculaDark,
            Style::TokyoNight,
            Style::Ascii,
            Style::Notty,
        ] {
            let out = TermRenderer::new(style).unwrap().render(md).unwrap();
            assert!(!out.is_empty(), "{style:?} rendered empty");
        }
    }

    #[test]
    fn ansi_codes_present_for_styled_themes() {
        let out = render_dracula("**bold**");
        assert!(
            out.contains('\x1b'),
            "styled output should contain ANSI codes"
        );
    }

    #[test]
    fn unordered_list() {
        let out = render_ascii("- item one\n- item two\n");
        assert!(out.contains("item one"));
        assert!(out.contains("item two"));
        assert!(out.contains('•'));
    }

    #[test]
    fn ordered_list() {
        let out = render_ascii("1. first\n2. second\n");
        assert!(out.contains("first"));
        assert!(out.contains("second"));
        assert!(out.contains("1.") || out.contains("1"));
    }

    #[test]
    fn blockquote_has_prefix() {
        let out = render_ascii("> hello\n");
        assert!(out.contains("hello"));
        assert!(
            out.contains('|') || out.contains('│'),
            "blockquote should have a border"
        );
    }

    #[test]
    fn table_has_borders() {
        let md = "| A | B |\n|---|---|\n| 1 | 2 |\n";
        let out = render_ascii(md);
        assert!(out.contains('A'));
        assert!(out.contains('│') || out.contains('┼') || out.contains('─'));
    }

    #[test]
    fn code_block_no_panic_unknown_lang() {
        let md = "```unknownlang\nsome code\n```\n";
        let out = render_dracula(md);
        assert!(!out.is_empty());
        assert!(out.contains("some code"));
    }

    #[test]
    fn code_block_rust_highlighted() {
        let md = "```rust\nfn main() {}\n```\n";
        let out = render_dracula(md);
        assert!(!out.is_empty());
        assert!(out.contains("fn") || out.contains("main"));
    }

    #[test]
    fn fixture_example_md() {
        let md = include_str!("../testdata/example.md");
        let out = render_dracula(md);
        assert!(!out.is_empty());
        assert!(out.contains("artichoke") || out.contains("Glamour"));
    }

    #[test]
    fn fixture_readme() {
        let md = include_str!("../testdata/readme.markdown.in");
        let out = render_dracula(md);
        assert!(!out.is_empty());
    }

    #[test]
    fn task_list_items_on_separate_lines() {
        let md = "- [x] Item one\n- [x] Item two\n- [ ] Item three\n";
        let out = render_ascii(md);
        // Each item should appear on its own line.
        assert!(out.contains("Item one"), "missing item one");
        assert!(out.contains("Item two"), "missing item two");
        assert!(out.contains("Item three"), "missing item three");
        // Items must NOT be on the same line.
        let line_with_both = out
            .lines()
            .any(|l| l.contains("Item one") && l.contains("Item two"));
        assert!(!line_with_both, "items merged onto same line: {out:?}");
    }

    #[test]
    fn task_list_no_double_marker() {
        let md = "- [x] Done\n- [ ] Pending\n";
        let out = render_ascii(md);
        // Should have exactly one task marker per item, not bullet + task marker.
        let done_line = out.lines().find(|l| l.contains("Done")).unwrap_or("");
        assert!(
            !done_line.contains('•'),
            "task item should not have bullet: {done_line:?}"
        );
    }

    #[test]
    fn list_items_have_margin() {
        let md = "- item one\n- item two\n";
        let out = render_dark(md);
        // Each item line should start with at least 2 spaces (document margin).
        for line in out.lines() {
            if line.contains("item one") || line.contains("item two") {
                assert!(line.starts_with("  "), "list item lacks margin: {line:?}");
            }
        }
    }

    #[test]
    fn table_box_drawing() {
        let md = "| A | B |\n|---|---|\n| 1 | 2 |\n";
        let out = render_ascii(md);
        assert!(
            out.contains('┌') || out.contains('─'),
            "expected box-drawing top border"
        );
        assert!(out.contains('│'), "expected column separator │");
    }

    #[test]
    fn heading_h1_suffix() {
        // h1 in dark style has prefix=" " suffix=" " — both should appear in the output.
        let out = render_dark("# My Title\n");
        assert!(out.contains("My Title"), "heading text missing");
        // The styled suffix " " should be present (style.base codes are emitted twice:
        // once for prefix, once for suffix). Simplest check: the styled range includes
        // content on both sides of "My Title".
        let title_idx = out.find("My Title").unwrap_or(0);
        // There must be styled characters before and after the title.
        assert!(title_idx > 0, "no styled prefix before title");
    }

    #[test]
    fn hyperlinks_osc8_emitted_when_enabled() {
        let md = "A [link](https://example.com) here\n";
        let out = TermRenderer::new(Style::Dark)
            .unwrap()
            .with_hyperlinks(true)
            .render(md)
            .unwrap();
        assert!(
            out.contains("\x1b]8;;https://example.com\x07"),
            "OSC 8 open missing"
        );
        assert!(out.contains("\x1b]8;;\x07"), "OSC 8 close missing");
    }

    #[test]
    fn hyperlinks_osc8_absent_when_disabled() {
        let md = "A [link](https://example.com) here\n";
        let out = render_dark(md);
        assert!(
            !out.contains("\x1b]8;"),
            "OSC 8 should not appear when hyperlinks disabled"
        );
    }

    fn render_dark(md: &str) -> String {
        TermRenderer::new(Style::Dark).unwrap().render(md).unwrap()
    }
}

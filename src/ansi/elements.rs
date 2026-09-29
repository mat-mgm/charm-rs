use lipgloss_rs::wrap;
use pulldown_cmark::{
    Alignment, CodeBlockKind, Event, HeadingLevel, LinkType, Parser, Tag, TagEnd,
    TagEnd::DefinitionListDefinition, TagEnd::DefinitionListTitle,
};

use super::codeblock::highlight_code;
use super::emphasis::styled;
use super::link::{linkify_text, render_image, render_link};
use super::margin::{apply_margin, indent_lines};
use crate::style::{StyleBlock, StylePrimitive};
use crate::{Result, StyleConfig};

/// A block on the stack: accumulated text + block-level style.
struct Block {
    buf: String,
    style: StyleBlock,
}

/// Active inline style layer (for emphasis, strong, etc.).
#[derive(Clone)]
struct InlineStyle {
    style: StylePrimitive,
}

/// List state: ordered (Some(counter)) or unordered (None), nesting depth,
/// and whether this is the outermost (top-level) list.
#[derive(Clone)]
struct ListState {
    ordered: Option<u64>,
    depth: usize,
    is_top_level: bool,
}

struct TableState {
    rows: Vec<Vec<String>>,
    current_row: Vec<String>,
    current_cell: String,
    alignments: Vec<Alignment>,
    in_head: bool,
}

/// Rendering context.
struct RenderCtx<'cfg> {
    cfg: &'cfg StyleConfig,
    word_wrap: usize,
    blocks: Vec<Block>,
    inline_stack: Vec<InlineStyle>,
    list_stack: Vec<ListState>,
    table: Option<TableState>,
    /// Active link URL (set while inside a Link/Image event).
    link_url: Option<String>,
    /// Collected link text while inside a link.
    link_text: String,
    /// Whether we're inside an image (collect alt text).
    in_image: bool,
    /// Whether we're in a raw fenced code block (no inline styling).
    in_code_block: bool,
    code_lang: String,
    /// Pending list-item prefix ("• " or "1. ") — written on first text/task marker.
    pending_item_prefix: Option<String>,
    /// Nesting depth of open list items.
    item_depth: usize,
    /// True when inside a Paragraph that is directly inside a list item.
    /// We skip the paragraph block push and write inline to the item block.
    in_list_item_para: bool,
    /// Emit OSC 8 hyperlink sequences around links.
    hyperlinks: bool,
}

impl<'cfg> RenderCtx<'cfg> {
    fn new(cfg: &'cfg StyleConfig, word_wrap: usize) -> Self {
        let doc_block = Block {
            buf: String::new(),
            style: cfg.document.clone(),
        };
        Self {
            cfg,
            word_wrap,
            blocks: vec![doc_block],
            inline_stack: Vec::new(),
            list_stack: Vec::new(),
            table: None,
            link_url: None,
            link_text: String::new(),
            in_image: false,
            in_code_block: false,
            code_lang: String::new(),
            pending_item_prefix: None,
            item_depth: 0,
            in_list_item_para: false,
            hyperlinks: false,
        }
    }

    fn push_block(&mut self, style: StyleBlock) {
        self.blocks.push(Block {
            buf: String::new(),
            style,
        });
    }

    fn pop_block(&mut self) -> Option<Block> {
        if self.blocks.len() > 1 {
            self.blocks.pop()
        } else {
            None
        }
    }

    fn current_buf(&mut self) -> &mut String {
        &mut self.blocks.last_mut().unwrap().buf
    }

    fn current_style(&self) -> &StyleBlock {
        &self.blocks.last().unwrap().style
    }

    /// Compute effective inline style (cascade parent block style + all inline layers).
    fn effective_inline(&self) -> StylePrimitive {
        let base = self.current_style().base.clone();
        self.inline_stack
            .iter()
            .fold(base, |acc, s| StylePrimitive::cascade(&acc, &s.style))
    }

    /// Available width for the current block after subtracting margins.
    fn available_width(&self) -> usize {
        if self.word_wrap == 0 {
            return 0;
        }
        let doc_margin = self.cfg.document.margin.unwrap_or(0) as usize * 2;
        let level = self.cfg.list.level_indent as usize;
        let level = if level == 0 { 2 } else { level };
        let list_indent: usize = self.list_stack.len() * level;
        let bq_indent: usize = self
            .blocks
            .iter()
            .filter(|b| b.style.indent.is_some())
            .map(|b| {
                let token_len = b.style.indent_token.as_deref().unwrap_or(" ").len();
                b.style.indent.unwrap_or(0) as usize * token_len
            })
            .sum();
        self.word_wrap
            .saturating_sub(doc_margin + list_indent + bq_indent)
    }

    /// Flush the pending item prefix to the current buffer, if any.
    fn flush_item_prefix(&mut self) {
        if let Some(prefix) = self.pending_item_prefix.take() {
            self.current_buf().push_str(&prefix);
        }
    }
}

pub fn render_events<'a>(
    parser: Parser<'a>,
    config: &StyleConfig,
    word_wrap: usize,
    hyperlinks: bool,
) -> Result<String> {
    let mut ctx = RenderCtx::new(config, word_wrap);
    ctx.hyperlinks = hyperlinks;

    // Track whether the next block element is the first sibling (for spacing).
    let mut first_block = true;

    for event in parser {
        match event {
            // ── Text content ────────────────────────────────────────────
            Event::Text(text) => {
                if ctx.in_code_block {
                    ctx.current_buf().push_str(&text);
                } else if ctx.in_image {
                    ctx.link_text.push_str(&text);
                } else if ctx.link_url.is_some() {
                    ctx.link_text.push_str(&text);
                } else if ctx.table.is_some() {
                    ctx.table.as_mut().unwrap().current_cell.push_str(&text);
                } else {
                    // Flush pending item prefix before the first text token.
                    ctx.flush_item_prefix();
                    let cur_style = ctx.effective_inline();
                    let linked = linkify_text(&text, &cur_style, ctx.cfg, ctx.hyperlinks);
                    ctx.current_buf().push_str(&linked);
                }
            }

            Event::Code(code) => {
                let s = styled(&code, &ctx.cfg.code.base);
                // Normalize \u{00a0} (non-breaking space) → ' ' to match glamour Go's rendering.
                let normalize = |s: &str| s.replace('\u{00a0}', " ");
                let prefix = normalize(ctx.cfg.code.base.prefix.as_deref().unwrap_or(""));
                let suffix = normalize(ctx.cfg.code.base.suffix.as_deref().unwrap_or(""));
                let block_prefix = ctx
                    .cfg
                    .code
                    .base
                    .block_prefix
                    .as_deref()
                    .unwrap_or("")
                    .to_string();
                let block_suffix = ctx
                    .cfg
                    .code
                    .base
                    .block_suffix
                    .as_deref()
                    .unwrap_or("")
                    .to_string();
                let inline = format!("{block_prefix}{prefix}{s}{suffix}{block_suffix}");
                ctx.current_buf().push_str(&inline);
            }

            Event::SoftBreak => {
                if !ctx.in_code_block {
                    // Preserve source line breaks as newlines (matches original glamour/goldmark).
                    ctx.current_buf().push('\n');
                }
            }

            Event::HardBreak => {
                ctx.current_buf().push('\n');
            }

            Event::Rule => {
                let rule_style = &ctx.cfg.horizontal_rule;
                let raw = rule_style.format.as_deref().unwrap_or("\n--------\n");
                // The format includes surrounding newlines; apply doc margin to the content only.
                let content = raw.trim_matches('\n');
                let s = styled(content, rule_style);
                let margin = ctx.cfg.document.margin.unwrap_or(0);
                let indented = if margin > 0 {
                    apply_margin(&s, margin, 0, "")
                } else {
                    s
                };
                let buf = &mut ctx.blocks.last_mut().unwrap().buf;
                buf.push('\n');
                buf.push_str(&indented);
                buf.push('\n');
            }

            Event::TaskListMarker(checked) => {
                // Replace the bullet marker with the task marker, but keep leading indent spaces.
                if let Some(prefix) = ctx.pending_item_prefix.take() {
                    // The indent is pure ASCII spaces; the bullet begins at the first non-space.
                    let indent_end = prefix.find(|c: char| c != ' ').unwrap_or(0);
                    if indent_end > 0 {
                        ctx.current_buf().push_str(&prefix[..indent_end]);
                    }
                }
                let task = &ctx.cfg.task;
                let marker = if checked {
                    task.ticked.as_deref().unwrap_or("[✓] ")
                } else {
                    task.unticked.as_deref().unwrap_or("[ ] ")
                };
                ctx.current_buf().push_str(marker);
            }

            // ── Block elements ──────────────────────────────────────────
            Event::Start(Tag::Paragraph) => {
                if ctx.item_depth > 0 {
                    // Paragraph directly inside a list item — write inline to item
                    // block, no separate paragraph block, no margin, no separator.
                    ctx.in_list_item_para = true;
                    // Flush the pending item prefix (if not already cleared by task marker).
                    ctx.flush_item_prefix();
                } else {
                    // Only add blank-line separator when writing to the document block
                    // (blocks.len()==1 before the para block is pushed). Inside nested
                    // blocks (blockquotes, etc.), the separator would corrupt the parent
                    // block's content by introducing a blank line that gets the block's
                    // prefix (e.g. "│ ") applied to it.
                    if !first_block && ctx.blocks.len() == 1 {
                        ctx.current_buf().push('\n');
                    }
                    first_block = false;
                    let style =
                        StyleBlock::cascade(&ctx.current_style().clone(), &ctx.cfg.paragraph);
                    ctx.push_block(style);
                }
            }

            Event::End(TagEnd::Paragraph) => {
                if ctx.in_list_item_para {
                    // Paragraph inside list item: content written inline to item block.
                    // No newline here — paragraphs concatenate (matches original glamour).
                    ctx.in_list_item_para = false;
                } else if let Some(blk) = ctx.pop_block() {
                    let width = ctx.available_width();
                    let wrapped = if width > 0 {
                        wrap(&blk.buf, width, "")
                    } else {
                        blk.buf.clone()
                    };
                    // Apply document margin only at document level (blocks len==1 after pop).
                    // Paragraphs inside blockquotes must NOT get extra margin — the blockquote
                    // block applies margin for the whole block at End(BlockQuote).
                    let at_doc_level = ctx.blocks.len() == 1;
                    let margin = if at_doc_level {
                        ctx.cfg.document.margin.unwrap_or(0)
                    } else {
                        0
                    };
                    let indented = if margin > 0 {
                        apply_margin(&wrapped, margin, 0, "")
                    } else {
                        wrapped
                    };
                    ctx.current_buf().push_str(&indented);
                    ctx.current_buf().push('\n');
                }
            }

            Event::Start(Tag::Heading { level, .. }) => {
                if !first_block && ctx.blocks.len() == 1 {
                    ctx.current_buf().push('\n');
                }
                first_block = false;
                let level_style = heading_style(ctx.cfg, level);
                let style = StyleBlock::cascade(
                    &StyleBlock::cascade(&ctx.current_style().clone(), &ctx.cfg.heading),
                    &level_style,
                );
                ctx.push_block(style);
                // Emit styled prefix into the heading block buffer.
                let prefix = ctx.blocks.last().unwrap().style.base.prefix.clone();
                if let Some(p) = prefix {
                    let st = ctx.blocks.last().unwrap().style.base.clone();
                    let s = styled(&p, &st);
                    ctx.blocks.last_mut().unwrap().buf.push_str(&s);
                }
            }

            Event::End(TagEnd::Heading(_)) => {
                if let Some(blk) = ctx.pop_block() {
                    let width = ctx.available_width();
                    let margin = ctx.cfg.document.margin.unwrap_or(0);
                    let wrapped = if width > 0 {
                        wrap(&blk.buf, width, "")
                    } else {
                        blk.buf.clone()
                    };
                    let indented = if margin > 0 {
                        apply_margin(&wrapped, margin, 0, "")
                    } else {
                        wrapped
                    };
                    ctx.current_buf().push_str(&indented);
                    // Emit inline suffix in heading style (e.g. h1's trailing " " inside bg color).
                    let suffix = blk.style.base.suffix.as_deref().unwrap_or("");
                    if !suffix.is_empty() {
                        let s = styled(suffix, &blk.style.base);
                        ctx.current_buf().push_str(&s);
                    }
                    let block_suffix = blk.style.base.block_suffix.as_deref().unwrap_or("");
                    ctx.current_buf().push_str(block_suffix);
                    if block_suffix.is_empty() {
                        ctx.current_buf().push('\n');
                    }
                }
            }

            Event::Start(Tag::BlockQuote(_)) => {
                let style = StyleBlock::cascade(&ctx.current_style().clone(), &ctx.cfg.block_quote);
                ctx.push_block(style);
            }

            Event::End(TagEnd::BlockQuote(_)) => {
                if let Some(blk) = ctx.pop_block() {
                    let indent = blk.style.indent.unwrap_or(0);
                    let token = blk.style.indent_token.as_deref().unwrap_or("│ ");
                    let prefix = token.repeat(indent as usize);
                    let indented = indent_lines(&blk.buf, &prefix);
                    // Only apply document margin at the outermost blockquote level.
                    // Nested blockquotes must NOT get extra margin — the outer block
                    // applies margin when it finishes.
                    let at_doc_level = ctx.blocks.len() == 1;
                    let margin = if at_doc_level {
                        ctx.cfg.document.margin.unwrap_or(0)
                    } else {
                        0
                    };
                    let with_margin = if margin > 0 {
                        apply_margin(&indented, margin, 0, "")
                    } else {
                        indented
                    };
                    if at_doc_level {
                        // At doc level, use first_block to add the blank-line separator.
                        if !first_block {
                            ctx.current_buf().push('\n');
                        }
                        first_block = false;
                    } else {
                        // Inside a parent block (nested blockquote), add separator if
                        // parent already has content (mirrors block_prefix: "\n" cascade).
                        let parent = ctx.current_buf();
                        if !parent.is_empty() && !parent.ends_with("\n\n") {
                            parent.push('\n');
                        }
                    }
                    ctx.current_buf().push_str(&with_margin);
                    ctx.current_buf().push('\n');
                }
            }

            // ── Code blocks ─────────────────────────────────────────────
            Event::Start(Tag::CodeBlock(kind)) => {
                ctx.in_code_block = true;
                ctx.code_lang = match &kind {
                    CodeBlockKind::Fenced(lang) => lang.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                ctx.push_block(ctx.cfg.code_block.block.clone());
            }

            Event::End(TagEnd::CodeBlock) => {
                ctx.in_code_block = false;
                if let Some(blk) = ctx.pop_block() {
                    let highlighted = highlight_code(&blk.buf, &ctx.code_lang, &ctx.cfg.code_block);
                    // Apply code_block's own margin, then the document margin on top.
                    let cb_margin = ctx.cfg.code_block.block.margin.unwrap_or(0);
                    let with_cb = if cb_margin > 0 {
                        apply_margin(&highlighted, cb_margin, 0, "")
                    } else {
                        highlighted
                    };
                    let doc_margin = ctx.cfg.document.margin.unwrap_or(0);
                    let indented = if doc_margin > 0 {
                        apply_margin(&with_cb, doc_margin, 0, "")
                    } else {
                        with_cb
                    };
                    ctx.current_buf().push('\n');
                    ctx.current_buf().push_str(&indented);
                    ctx.current_buf().push('\n');
                }
                ctx.code_lang.clear();
            }

            // ── Lists ────────────────────────────────────────────────────
            Event::Start(Tag::List(start)) => {
                let is_top_level = ctx.list_stack.is_empty();
                let depth = ctx.list_stack.len();
                ctx.list_stack.push(ListState {
                    ordered: start,
                    depth,
                    is_top_level,
                });

                if is_top_level {
                    // Top-level list: push a dedicated block to collect content,
                    // then apply the document margin once when the list ends.
                    if first_block {
                        first_block = false;
                    } else {
                        ctx.current_buf().push('\n');
                    }
                    let list_style = StyleBlock {
                        base: ctx.current_style().base.clone(),
                        ..Default::default()
                    };
                    ctx.push_block(list_style);
                } else {
                    // Nested list: write directly into the parent item block.
                    ctx.current_buf().push('\n');
                }
            }

            Event::End(TagEnd::List(_)) => {
                let state = ctx.list_stack.pop();
                let is_top = state.as_ref().map(|s| s.is_top_level).unwrap_or(false);
                if is_top {
                    if let Some(blk) = ctx.pop_block() {
                        let margin = ctx.cfg.document.margin.unwrap_or(0);
                        let content = if margin > 0 {
                            apply_margin(&blk.buf, margin, 0, "")
                        } else {
                            blk.buf
                        };
                        ctx.current_buf().push_str(&content);
                        if !content.ends_with('\n') {
                            ctx.current_buf().push('\n');
                        }
                    }
                }
                // Nested list end: nothing to do — items already wrote to parent item block.
            }

            Event::Start(Tag::Item) => {
                let level_indent = ctx.cfg.list.level_indent as usize;
                let depth = ctx.list_stack.last().map(|l| l.depth).unwrap_or(0);
                let indent = " ".repeat(depth * if level_indent == 0 { 2 } else { level_indent });

                // Build marker but DON'T emit it yet — wait to see if it's a task item.
                let marker = if let Some(ls) = ctx.list_stack.last_mut() {
                    match &mut ls.ordered {
                        Some(n) => {
                            let enum_suffix =
                                ctx.cfg.enumeration.block_prefix.as_deref().unwrap_or(". ");
                            let m = format!("{n}{enum_suffix}");
                            *n += 1;
                            styled(&m, &ctx.cfg.enumeration)
                        }
                        None => {
                            let bullet = ctx.cfg.item.block_prefix.as_deref().unwrap_or("• ");
                            styled(bullet, &ctx.cfg.item)
                        }
                    }
                } else {
                    "• ".to_string()
                };

                ctx.pending_item_prefix = Some(format!("{indent}{marker}"));
                ctx.item_depth += 1;

                let item_style = StyleBlock {
                    base: ctx.current_style().base.clone(),
                    ..Default::default()
                };
                ctx.push_block(item_style);
            }

            Event::End(TagEnd::Item) => {
                // Flush any remaining prefix (handles empty items).
                ctx.flush_item_prefix();
                ctx.item_depth = ctx.item_depth.saturating_sub(1);
                if let Some(blk) = ctx.pop_block() {
                    // Word-wrap the item content (bullet + text) at available width.
                    let width = ctx.available_width();
                    let content = blk.buf.trim_end_matches('\n');
                    let wrapped = if width > 0 && !content.is_empty() {
                        wrap(content, width, "")
                    } else {
                        content.to_string()
                    };
                    ctx.current_buf().push_str(&wrapped);
                    ctx.current_buf().push('\n');
                }
            }

            // ── Inline emphasis ──────────────────────────────────────────
            Event::Start(Tag::Emphasis) => {
                ctx.inline_stack.push(InlineStyle {
                    style: ctx.cfg.emph.clone(),
                });
            }
            Event::End(TagEnd::Emphasis) => {
                ctx.inline_stack.pop();
            }

            Event::Start(Tag::Strong) => {
                ctx.inline_stack.push(InlineStyle {
                    style: ctx.cfg.strong.clone(),
                });
            }
            Event::End(TagEnd::Strong) => {
                ctx.inline_stack.pop();
            }

            Event::Start(Tag::Strikethrough) => {
                ctx.inline_stack.push(InlineStyle {
                    style: ctx.cfg.strikethrough.clone(),
                });
            }
            Event::End(TagEnd::Strikethrough) => {
                ctx.inline_stack.pop();
            }

            // ── Links ────────────────────────────────────────────────────
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                ..
            }) => {
                // pulldown-cmark strips "mailto:" from email autolinks; restore it so
                // render_link sees the full URL and formats it as "addr mailto:addr"
                // matching original glamour (goldmark-based) output.
                let url = if link_type == LinkType::Email {
                    format!("mailto:{dest_url}")
                } else {
                    dest_url.to_string()
                };
                ctx.link_url = Some(url);
                ctx.link_text.clear();
            }
            Event::End(TagEnd::Link) => {
                let url = ctx.link_url.take().unwrap_or_default();
                let text = std::mem::take(&mut ctx.link_text);
                let rendered = render_link(&text, &url, ctx.cfg, ctx.hyperlinks);
                ctx.current_buf().push_str(&rendered);
            }

            // ── Images ───────────────────────────────────────────────────
            Event::Start(Tag::Image { dest_url, .. }) => {
                ctx.in_image = true;
                ctx.link_url = Some(dest_url.to_string());
                ctx.link_text.clear();
            }
            Event::End(TagEnd::Image) => {
                ctx.in_image = false;
                let url = ctx.link_url.take().unwrap_or_default();
                let alt = std::mem::take(&mut ctx.link_text);
                let rendered = render_image(&alt, &url, ctx.cfg);
                ctx.current_buf().push_str(&rendered);
            }

            // ── Tables ───────────────────────────────────────────────────
            Event::Start(Tag::Table(aligns)) => {
                ctx.table = Some(TableState {
                    rows: Vec::new(),
                    current_row: Vec::new(),
                    current_cell: String::new(),
                    alignments: aligns,
                    in_head: false,
                });
            }
            Event::End(TagEnd::Table) => {
                if let Some(tbl) = ctx.table.take() {
                    let avail = ctx.available_width();
                    let rendered = super::table::render_table(
                        tbl.rows,
                        &tbl.alignments,
                        &ctx.cfg.table,
                        avail,
                    );
                    let margin = ctx.cfg.document.margin.unwrap_or(0);
                    let indented = if margin > 0 {
                        apply_margin(&rendered, margin, 0, "")
                    } else {
                        rendered
                    };
                    if !first_block && ctx.blocks.len() == 1 {
                        ctx.current_buf().push('\n');
                    }
                    first_block = false;
                    ctx.current_buf().push_str(&indented);
                    // Ensure there is a trailing newline so the next element gets a separator.
                    if !ctx.current_buf().ends_with('\n') {
                        ctx.current_buf().push('\n');
                    }
                }
            }
            Event::Start(Tag::TableHead) => {
                if let Some(t) = &mut ctx.table {
                    t.in_head = true;
                    t.current_row.clear();
                }
            }
            Event::End(TagEnd::TableHead) => {
                if let Some(t) = &mut ctx.table {
                    t.in_head = false;
                    if !t.current_row.is_empty() {
                        let row = std::mem::take(&mut t.current_row);
                        t.rows.insert(0, row);
                    }
                }
            }
            Event::Start(Tag::TableRow) => {
                if let Some(t) = &mut ctx.table {
                    t.current_row.clear();
                }
            }
            Event::End(TagEnd::TableRow) => {
                if let Some(t) = &mut ctx.table {
                    if !t.current_row.is_empty() {
                        let row = std::mem::take(&mut t.current_row);
                        t.rows.push(row);
                    }
                }
            }
            Event::Start(Tag::TableCell) => {
                if let Some(t) = &mut ctx.table {
                    t.current_cell.clear();
                }
            }
            Event::End(TagEnd::TableCell) => {
                if let Some(t) = &mut ctx.table {
                    let cell = std::mem::take(&mut t.current_cell);
                    t.current_row.push(cell);
                }
            }

            // ── HTML ──────────────────────────────────────────────────────
            // Start/End(HtmlBlock) are structural markers — skip them.
            Event::Start(Tag::HtmlBlock) | Event::End(TagEnd::HtmlBlock) => {}
            Event::Html(html) => {
                // Strip HTML tags; render text directly without blank-line separator.
                // Go glamour renders HTML blocks as BaseElement where the inherited
                // block_prefix "\n" is coalesced with the preceding newline, so no blank
                // line appears. We model this by NOT updating first_block here — the next
                // paragraph won't see it as "after a full block" and skips its separator.
                let text = strip_html_tags(&html);
                let text = text.trim().to_string();
                if !text.is_empty() {
                    let width = ctx.available_width();
                    let wrapped = if width > 0 {
                        wrap(&text, width, "")
                    } else {
                        text
                    };
                    let margin = ctx.cfg.document.margin.unwrap_or(0);
                    let indented = if margin > 0 {
                        apply_margin(&wrapped, margin, 0, "")
                    } else {
                        wrapped
                    };
                    ctx.current_buf().push_str(&indented);
                    ctx.current_buf().push('\n');
                    // Reset first_block so the following paragraph does NOT add a blank line
                    // (matches Go glamour's newline coalescing behavior for HTML blocks).
                    first_block = true;
                }
            }
            Event::InlineHtml(html) => {
                // Inline HTML: strip tags and render text content inline.
                let text = strip_html_tags(&html);
                ctx.current_buf().push_str(&text);
            }

            // ── Definition lists ──────────────────────────────────────────
            Event::Start(Tag::DefinitionList) => {
                if !first_block && ctx.blocks.len() == 1 {
                    ctx.current_buf().push('\n');
                }
                first_block = false;
                // Push a block to collect all content for margin application.
                let style = StyleBlock {
                    base: ctx.current_style().base.clone(),
                    ..Default::default()
                };
                ctx.push_block(style);
            }
            Event::End(TagEnd::DefinitionList) => {
                if let Some(blk) = ctx.pop_block() {
                    let margin = ctx.cfg.document.margin.unwrap_or(0);
                    let indented = if margin > 0 {
                        apply_margin(&blk.buf, margin, 0, "")
                    } else {
                        blk.buf.clone()
                    };
                    ctx.current_buf().push_str(&indented);
                    if !indented.ends_with('\n') {
                        ctx.current_buf().push('\n');
                    }
                    // Go glamour adds block_suffix "\n" (inherited from doc) → extra blank line.
                    ctx.current_buf().push('\n');
                }
            }
            Event::Start(Tag::DefinitionListTitle) => {}
            Event::End(DefinitionListTitle) => {
                // Title text was written to the definition list block — end with newline.
                let buf = ctx.current_buf();
                if !buf.ends_with('\n') {
                    buf.push('\n');
                }
            }
            Event::Start(Tag::DefinitionListDefinition) => {
                // Emit the bullet (skip the leading "\n" from block_prefix since title
                // already ended with "\n").
                let block_prefix = ctx
                    .cfg
                    .definition_description
                    .block_prefix
                    .as_deref()
                    .unwrap_or(": ");
                let bullet = block_prefix.trim_start_matches('\n');
                ctx.current_buf().push_str(bullet);
            }
            Event::End(DefinitionListDefinition) => {
                let buf = ctx.current_buf();
                if !buf.ends_with('\n') {
                    buf.push('\n');
                }
            }

            // ── FootnoteReference (skip) ─────────────────────────────────
            Event::FootnoteReference(_) => {}

            // ── InlineMath / DisplayMath (passthrough) ───────────────────
            Event::InlineMath(s) => {
                ctx.current_buf().push_str(&s);
            }
            Event::DisplayMath(s) => {
                ctx.current_buf().push('\n');
                ctx.current_buf().push_str(&s);
                ctx.current_buf().push('\n');
            }

            _ => {}
        }
    }

    // Finalize document block.
    let doc = ctx.blocks.into_iter().next().unwrap();
    let block_prefix = doc.style.base.block_prefix.as_deref().unwrap_or("");
    let block_suffix = doc.style.base.block_suffix.as_deref().unwrap_or("");
    Ok(format!("{block_prefix}{}{block_suffix}", doc.buf))
}

/// Strip HTML tags from `s`, returning the raw text content.
fn strip_html_tags(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        if c == '<' {
            in_tag = true;
        } else if c == '>' {
            in_tag = false;
        } else if !in_tag {
            out.push(c);
        }
    }
    out
}

fn heading_style(cfg: &StyleConfig, level: HeadingLevel) -> StyleBlock {
    match level {
        HeadingLevel::H1 => cfg.h1.clone(),
        HeadingLevel::H2 => cfg.h2.clone(),
        HeadingLevel::H3 => cfg.h3.clone(),
        HeadingLevel::H4 => cfg.h4.clone(),
        HeadingLevel::H5 => cfg.h5.clone(),
        HeadingLevel::H6 => cfg.h6.clone(),
    }
}

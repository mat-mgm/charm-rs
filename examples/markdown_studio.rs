//! Interactive split-pane Markdown Studio & Theme Previewer.
//! Showcases `glamour-rs`, `bubbles-rs` (`list`, `viewport`, `textarea`),
//! `bubbletea-rs`, and `lipgloss-rs`.
//!
//! Run with: `cargo run --example markdown_studio`

use bubbles_rs::list::{self, DefaultDelegate, Item};
use bubbles_rs::{textarea, viewport};
use bubbletea_rs as tea;
use glamour_rs::{Style as GlamourStyle, TermRenderer};
use lipgloss_rs::{border, join_horizontal, join_vertical, Color, Style, LEFT, TOP};

struct DocItem {
    title: String,
    desc: String,
    markdown: String,
}

impl DocItem {
    fn new(title: &str, desc: &str, markdown: &str) -> Self {
        Self {
            title: title.into(),
            desc: desc.into(),
            markdown: markdown.into(),
        }
    }
}

impl Item for DocItem {
    fn filter_value(&self) -> &str { &self.title }
    fn title(&self) -> Option<&str> { Some(&self.title) }
    fn description(&self) -> Option<&str> { Some(&self.desc) }
}

const THEMES: &[(GlamourStyle, &str)] = &[
    (GlamourStyle::DraculaDark, "DraculaDark"),
    (GlamourStyle::TokyoNight, "TokyoNight"),
    (GlamourStyle::Dark, "Dark"),
    (GlamourStyle::Light, "Light"),
    (GlamourStyle::Ascii, "Ascii"),
];

struct StudioApp {
    list: list::Model,
    vp: viewport::Model,
    editor: textarea::Model,
    docs: Vec<String>,
    theme_idx: usize,
    focus_preview: bool,
    editing: bool,
    active_doc: usize,
}

impl StudioApp {
    fn new() -> Self {
        let initial_docs = vec![
            DocItem::new(
                "Charm-RS Overview",
                "Headings, quotes & callouts",
                "# Charm-RS Stack\n\n\
                A native **Rust** port of the [Charm](https://charm.land) terminal ecosystem.\n\n\
                > Composable TUI primitives powered by `tokio`, `crossterm`, and `pulldown-cmark`.\n\n\
                ### Core Crates\n\
                - `lipgloss-rs` — declarative styling & layout\n\
                - `bubbletea-rs` — Elm Architecture runtime\n\
                - `bubbles-rs` — reusable interactive widgets\n\
                - `glamour-rs` — stylesheet Markdown engine\n",
            ),
            DocItem::new(
                "Syntax Highlighting",
                "Fenced Rust & TOML blocks",
                "# Syntax Highlighting\n\n\
                `glamour-rs` highlights fenced code blocks via `syntect`:\n\n\
                ```rust\n\
                use lipgloss_rs::{border, Color, Style};\n\n\
                pub fn badge(label: &str) -> String {\n\
                    Style::new()\n\
                        .bold(true)\n\
                        .foreground(Color::parse(\"#11111B\"))\n\
                        .background(Color::parse(\"#EE6FF8\"))\n\
                        .border(border::rounded_border(), &[])\n\
                        .render(&[label])\n\
                }\n\
                ```\n",
            ),
            DocItem::new(
                "Tables & Checklists",
                "GFM tables and task items",
                "# GFM Tables & Tasks\n\n\
                | Crate | Layer | Status |\n\
                |---|---|---|\n\
                | `lipgloss-rs` | Styling | Ready |\n\
                | `bubbletea-rs` | Runtime | Ready |\n\
                | `glamour-rs` | Markdown | Ready |\n\n\
                ### Release Checklist\n\
                - [x] TrueColor & ANSI-256 support\n\
                - [x] OSC 8 terminal hyperlinks\n\
                - [ ] Custom user theme JSON\n",
            ),
            DocItem::new(
                "Live Scratchpad",
                "Press 'e' to edit live",
                "# Live Scratchpad\n\n\
                Press **`e`** to edit this Markdown source in a `bubbles_rs::textarea`!\n\n\
                - Supports *italic*, **bold**, and `inline code`\n\
                - Re-renders instantaneously on every keystroke\n",
            ),
        ];

        let docs: Vec<String> = initial_docs.iter().map(|d| d.markdown.clone()).collect();
        let items: Vec<Box<dyn Item>> = initial_docs
            .into_iter()
            .map(|d| Box::new(d) as Box<dyn Item>)
            .collect();

        let mut delegate = DefaultDelegate::new();
        delegate.set_spacing(0);
        let mut list = list::Model::new(items, Box::new(delegate), 28, 19);
        list.title = "Documents".into();
        list.set_show_help(false);
        list.set_show_status_bar(false);

        let mut vp = viewport::Model::new();
        vp.set_width(58);
        vp.set_height(19);

        let mut editor = textarea::Model::new();
        editor.set_width(28);
        editor.set_height(17);
        editor.show_line_numbers = true;
        editor.set_value(&docs[0]);

        let mut app = Self {
            list,
            vp,
            editor,
            docs,
            theme_idx: 0,
            focus_preview: false,
            editing: false,
            active_doc: 0,
        };
        app.rerender_preview();
        app
    }

    fn rerender_preview(&mut self) {
        let style = THEMES[self.theme_idx].0;
        let md = &self.docs[self.active_doc];
        let rendered = TermRenderer::new(style)
            .and_then(|r| r.with_word_wrap(56).render(md))
            .unwrap_or_else(|e| format!("Render error: {e}"));
        self.vp.set_content(&rendered);
        self.vp.goto_top();
    }
}

impl tea::Model for StudioApp {
    fn init(&mut self) -> Option<tea::Cmd> {
        None
    }

    fn update(&mut self, msg: tea::Msg) -> Option<tea::Cmd> {
        if let Some(kp) = msg.downcast_ref::<tea::KeyPressMsg>() {
            let k = kp.to_string();
            if k == "ctrl+c" {
                return Some(tea::quit());
            }

            if self.editing {
                if k == "esc" {
                    self.editing = false;
                    self.editor.blur();
                    return None;
                }
                let cmd = self.editor.update(&msg);
                self.docs[self.active_doc] = self.editor.value();
                self.rerender_preview();
                return cmd;
            }

            match k.as_str() {
                "q" => return Some(tea::quit()),
                "t" => {
                    self.theme_idx = (self.theme_idx + 1) % THEMES.len();
                    self.rerender_preview();
                    return None;
                }
                "tab" => {
                    self.focus_preview = !self.focus_preview;
                    return None;
                }
                "e" => {
                    self.editing = true;
                    self.editor.set_value(&self.docs[self.active_doc]);
                    return self.editor.focus();
                }
                _ => {}
            }
        }

        if self.editing {
            return self.editor.update(&msg);
        }

        if self.focus_preview {
            self.vp.update(&msg)
        } else {
            let prev_idx = self.list.index();
            let cmd = self.list.update(&msg);
            let new_idx = self.list.index();
            if new_idx != prev_idx && new_idx < self.docs.len() {
                self.active_doc = new_idx;
                self.rerender_preview();
            }
            cmd
        }
    }

    fn view(&self) -> tea::View {
        let purple = Color::parse("#7D56F4");
        let pink = Color::parse("#EE6FF8");
        let mint = Color::parse("#04B575");
        let blue = Color::parse("#89B4FA");
        let muted = Color::parse("#6C7086");

        let theme_name = THEMES[self.theme_idx].1;
        let mode_badge = if self.editing {
            Style::new()
                .bold(true)
                .foreground(Color::parse("#11111B"))
                .background(mint)
                .padding(&[0, 1])
                .render(&["EDITING"])
        } else if self.focus_preview {
            Style::new()
                .bold(true)
                .foreground(Color::parse("#11111B"))
                .background(blue)
                .padding(&[0, 1])
                .render(&["PREVIEW"])
        } else {
            Style::new()
                .bold(true)
                .foreground(Color::parse("#11111B"))
                .background(pink)
                .padding(&[0, 1])
                .render(&["BROWSE"])
        };

        let theme_pill = Style::new()
            .bold(true)
            .foreground(Color::parse("#CDD6F4"))
            .background(Color::parse("#313244"))
            .padding(&[0, 1])
            .render(&[&format!("theme: {theme_name}")]);

        let scroll_info = Style::new()
            .foreground(muted)
            .render(&[&format!("scroll {:.0}%", self.vp.scroll_percent() * 100.0)]);

        let top_bar = Style::new()
            .border(border::rounded_border(), &[])
            .border_foreground(&[purple])
            .padding(&[0, 1])
            .width(94)
            .render(&[&format!(
                "{}   {}   {}   {}",
                Style::new().bold(true).foreground(pink).render(&["◈ GLAMOUR STUDIO"]),
                mode_badge,
                theme_pill,
                scroll_info
            )]);

        let left_border = if !self.focus_preview || self.editing {
            pink
        } else {
            Color::parse("#45475A")
        };
        let left_inner = if self.editing {
            format!(
                "{}\n{}",
                Style::new().bold(true).foreground(mint).render(&["Markdown Source (esc done)"]),
                self.editor.view()
            )
        } else {
            self.list.view()
        };
        let left_pane = Style::new()
            .border(border::rounded_border(), &[])
            .border_foreground(&[left_border])
            .padding(&[0, 1])
            .width(32)
            .height(21)
            .render(&[&left_inner]);

        let right_border = if self.focus_preview {
            blue
        } else {
            Color::parse("#45475A")
        };
        let right_pane = Style::new()
            .border(border::rounded_border(), &[])
            .border_foreground(&[right_border])
            .padding(&[0, 1])
            .width(61)
            .height(21)
            .render(&[&self.vp.view()]);

        let split = join_horizontal(TOP, &[&left_pane, " ", &right_pane]);
        let help = Style::new().foreground(muted).render(&[
            "  ↑/↓ select/scroll   t cycle theme   e edit live   tab switch pane   q quit",
        ]);

        let content = join_vertical(LEFT, &[&top_bar, &split, &help]);
        let mut v = tea::View::new(content);
        v.alt_screen = true;
        v.window_title = "charm-rs • Markdown Studio".into();
        v
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    tea::Program::new(StudioApp::new()).run().await?;
    Ok(())
}

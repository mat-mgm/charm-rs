//! Single-shot layout & styling gallery showcasing `lipgloss-rs`.
//!
//! Run with: `cargo run --example lipgloss_gallery`

use std::sync::Arc;

use lipgloss_rs::list::{arabic, List};
use lipgloss_rs::table::{Table, HEADER_ROW};
use lipgloss_rs::tree::{Tree, TreeNode};
use lipgloss_rs::{
    blend_1d, border, join_horizontal, join_vertical, Color, Style, LEFT, TOP,
};

fn gradient_text(text: &str, stops: &[Color], bold: bool) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return String::new();
    }
    let palette = blend_1d(chars.len(), stops);
    chars
        .into_iter()
        .zip(palette)
        .map(|(ch, color)| {
            Style::new()
                .bold(bold)
                .foreground(color)
                .render(&[&ch.to_string()])
        })
        .collect()
}

fn color_bar(width: usize, stops: &[Color]) -> String {
    blend_1d(width, stops)
        .into_iter()
        .map(|c| Style::new().foreground(c).render(&["█"]))
        .collect()
}

fn pill(label: &str, fg: &str, bg: &str) -> String {
    Style::new()
        .bold(true)
        .foreground(Color::parse(fg))
        .background(Color::parse(bg))
        .padding(&[0, 1])
        .render(&[label])
}

fn main() {
    let purple = Color::parse("#7D56F4");
    let pink = Color::parse("#EE6FF8");
    let mint = Color::parse("#04B575");
    let blue = Color::parse("#89B4FA");
    let peach = Color::parse("#F5A97F");
    let text = Color::parse("#CDD6F4");
    let muted = Color::parse("#6C7086");
    let surface = Color::parse("#313244");

    // 1. Top Gradient Banner
    let title = gradient_text(
        "  ◈ CHARM-RS  •  Declarative Terminal UI Stack in Pure Rust",
        &[purple, pink, mint],
        true,
    );
    let subtitle = Style::new()
        .foreground(muted)
        .render(&["  TrueColor  •  CIE L*a*b* Gradients  •  Unicode Width  •  Composable Boxes"]);
    let banner = Style::new()
        .border(border::rounded_border(), &[])
        .border_foreground(&[purple])
        .padding(&[0, 1])
        .width(94)
        .render(&[&format!("{title}\n{subtitle}")]);

    // 2. Left Column: Architecture Tree + Highlights List
    let arch_tree = Tree::new()
        .root("◈ charm-rs")
        .root_style(Style::new().bold(true).foreground(pink))
        .enumerator_style(Style::new().foreground(purple).padding_right(1))
        .indenter_style(Style::new().foreground(muted).padding_right(1))
        .item_style(Style::new().foreground(text))
        .child(vec![
            TreeNode::Tree(Box::new(
                Tree::new().root("lipgloss-rs").child(vec![
                    TreeNode::Tree(Box::new(
                        Tree::new().root("bubbletea-rs").child(vec![
                            TreeNode::Leaf { value: "bubbles-rs → huh-rs".into(), hidden: false },
                        ]),
                    )),
                ]),
            )),
            TreeNode::Tree(Box::new(
                Tree::new().root("glamour-rs").child(vec![
                    TreeNode::Leaf { value: "glow-rs".into(), hidden: false },
                ]),
            )),
        ]);

    let tree_card = Style::new()
        .border(border::rounded_border(), &[])
        .border_foreground(&[blue])
        .padding(&[0, 1])
        .width(30)
        .render(&[&format!(
            "{}\n{}",
            Style::new().bold(true).foreground(blue).render(&["Dependency Tree"]),
            arch_tree.render()
        )]);

    let highlights = List::new()
        .enumerator(Arc::new(arabic))
        .enumerator_style(Style::new().bold(true).foreground(mint).padding_right(1))
        .item_style(Style::new().foreground(text))
        .item("Zero-flicker renderer")
        .item("Async Tokio Elm loop")
        .item("14+ Bubbles widgets")
        .item("Syntect Markdown");

    let list_card = Style::new()
        .border(border::rounded_border(), &[])
        .border_foreground(&[mint])
        .padding(&[0, 1])
        .width(30)
        .render(&[&format!(
            "{}\n{}",
            Style::new().bold(true).foreground(mint).render(&["Stack Highlights"]),
            highlights.render()
        )]);

    let left_col = join_vertical(LEFT, &[&tree_card, &list_card]);

    // 3. Right Column: Crate Comparison Table + Badges + Blend Spectrum
    let crate_table = Table::new()
        .border(border::rounded_border())
        .border_style(Style::new().foreground(surface))
        .headers(vec!["Crate", "Upstream", "Role", "Status"])
        .rows(vec![
            vec!["lipgloss-rs", "Lip Gloss", "Styling & layout", "● Ready"],
            vec!["bubbletea-rs", "Bubble Tea", "Elm TUI runtime", "● Ready"],
            vec!["bubbles-rs", "Bubbles", "14 TUI widgets", "● Ready"],
            vec!["huh-rs", "Huh?", "Forms & prompts", "● Ready"],
            vec!["glamour-rs", "Glamour", "Markdown → ANSI", "● Ready"],
            vec!["glow-rs", "Glow", "Reader CLI / TUI", "● Ready"],
        ])
        .style_fn(Arc::new(move |row, col| {
            if row == HEADER_ROW {
                Style::new()
                    .bold(true)
                    .foreground(pink)
                    .padding(&[0, 1])
            } else {
                let fg = match col {
                    0 => blue,
                    3 => mint,
                    _ => {
                        if row % 2 == 0 {
                            text
                        } else {
                            Color::parse("#BAC2DE")
                        }
                    }
                };
                Style::new().foreground(fg).padding(&[0, 1])
            }
        }));

    let badges = join_horizontal(
        TOP,
        &[
            &pill("TRUECOLOR", "#11111B", "#7D56F4"),
            " ",
            &pill("TOKIO", "#11111B", "#89B4FA"),
            " ",
            &pill("ELM ARCH", "#11111B", "#04B575"),
            " ",
            &pill("COMMONMARK", "#11111B", "#F5A97F"),
        ],
    );

    let spectrum = format!(
        "{} {}",
        Style::new().foreground(muted).render(&["CIE Lab Blend:"]),
        color_bar(42, &[purple, pink, peach, mint, blue])
    );

    let right_col = join_vertical(
        LEFT,
        &[
            &crate_table.render(),
            &Style::new().padding(&[0, 1]).render(&[&badges]),
            &Style::new().padding(&[0, 1]).render(&[&spectrum]),
        ],
    );

    // 4. Assemble Full Layout
    let spacer = Style::new().width(2).render(&[""]);
    let body = join_horizontal(TOP, &[&left_col, &spacer, &right_col]);
    let footer = Style::new()
        .foreground(muted)
        .padding(&[0, 1])
        .render(&["lipgloss_rs • rounded_border • join_horizontal • blend_1d • Table • Tree • List"]);

    let page = join_vertical(LEFT, &[&banner, &body, &footer]);
    println!("{page}");
}

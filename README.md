# glamour-rs

A native Rust port of [Glamour](https://github.com/charmbracelet/glamour), a stylesheet-based terminal Markdown renderer.

## Features

- Full CommonMark rendering: headings, paragraphs, lists, blockquotes, tables, links, horizontal rules, and inline formatting (bold, italic, strikethrough, code).
- Syntax highlighting for fenced code blocks using `syntect`.
- Built-in style presets:
  - `Dark` (Charm dark theme)
  - `Light` (Charm light theme)
  - `DraculaDark`
  - `TokyoNight`
  - `Ascii`
  - `Notty`
- Custom stylesheets via `StyleConfig` (compatible with Glamour JSON stylesheets).
- Word wrapping with configurable width or automatic terminal detection.
- Clickable terminal hyperlinks using OSC 8 escape sequences.
- Linkification of bare URLs and email addresses.

## Installation

Add `glamour-rs` and `lipgloss-rs` to your `Cargo.toml`:

```toml
[dependencies]
glamour-rs = "0.1.0"
lipgloss-rs = "0.1.0"
```

## Quick Start

```rust
use glamour_rs::{Style, TermRenderer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let markdown = r#"
# Heading 1

This is a **paragraph** with `inline code` and a [link](https://github.com).

```rust
fn main() {
    println!("Hello from Rust!");
}
```
"#;

    let renderer = TermRenderer::new(Style::DraculaDark)?
        .with_word_wrap(80);

    let output = renderer.render(markdown)?;
    print!("{output}");

    Ok(())
}
```

## Built-in Styles

`glamour-rs` supports multiple built-in styles through the `Style` enum:

- `Style::Dark`: Default dark theme.
- `Style::Light`: Default light theme.
- `Style::DraculaDark`: Popular Dracula theme.
- `Style::TokyoNight`: Tokyo Night theme.
- `Style::Ascii`: Plain text formatting without ANSI colors.
- `Style::Notty`: Minimal ANSI formatting without background colors.

Custom stylesheets can also be loaded from JSON using `StyleConfig`:

```rust
use glamour_rs::{StyleConfig, TermRenderer};

let config: StyleConfig = serde_json::from_str(r#"{ ... }"#)?;
let renderer = TermRenderer::with_config(config);
```

## Examples

Run the included example with Cargo:

```bash
cargo run --example render
```

## License

This project is licensed under the MIT License.

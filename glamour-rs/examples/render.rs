use glamour_rs::{Style, TermRenderer};

fn main() {
    let md = r#"# Glamour-rs Example

A terminal Markdown renderer written in Rust.

## Features

- **Bold** and *italic* text
- `inline code`
- [Links](https://example.com)

## Code Block

```rust
fn main() {
    println!("Hello, world!");
}
```

## Table

| Name  | Language |
|-------|----------|
| glamour | Go   |
| glamour-rs | Rust |

> "The terminal is a canvas."
"#;

    for style in [Style::DraculaDark, Style::TokyoNight, Style::Ascii] {
        let renderer = TermRenderer::new(style)
            .expect("style load")
            .with_word_wrap(80);
        let out = renderer.render(md).expect("render");
        println!("=== {style:?} ===");
        print!("{out}");
    }
}

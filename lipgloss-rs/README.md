# lipgloss-rs

A native Rust port of [Lip Gloss](https://charm.land/lipgloss), a declarative styling and layout library for terminal applications.

## Features

- Declarative `Style` builder for colors, text attributes, padding, margins, borders, alignment, and dimensions.
- Color handling: TrueColor (24-bit hex/RGB), ANSI 256-color, ANSI 16-color, AdaptiveColor (light/dark terminal switching), and CompleteColor.
- Color manipulation: blending, alpha blending, lighten, darken, and complementary color calculations.
- Borders: built-in styles (normal, rounded, thick, double, hidden) with customizable colors and per-side toggles.
- Layout and composition: horizontal and vertical joining (`join_horizontal`, `join_vertical`), placement within boxes (`place`, `place_horizontal`, `place_vertical`), and whitespace filling.
- Text processing: width calculation taking East Asian wide characters and ANSI escape sequences into account, soft wrapping, and truncation.
- High-level data display: table, tree, and list formatting subpackages.
- Minimal dependencies: relies only on `unicode-width` and `unicode-segmentation`.

## Installation

Add `lipgloss-rs` to your `Cargo.toml`:

```toml
[dependencies]
lipgloss-rs = "0.1.0"
```

## Quick Start

```rust
use lipgloss_rs::{border, Color, Style};

fn main() {
    let style = Style::new()
        .bold(true)
        .foreground(Color::parse("#FAFAFA"))
        .background(Color::parse("#7D56F4"))
        .padding(&[1, 3])
        .margin(&[1, 2])
        .border(border::rounded_border(), &[]);

    println!("{}", style.render(&["Hello, terminal."]));
}
```

## Layout Primitives

### Joining Blocks

```rust
use lipgloss_rs::{join_horizontal, join_vertical, Position, Style};

let block_a = Style::new().padding(&[1, 2]).render(&["Left"]);
let block_b = Style::new().padding(&[1, 2]).render(&["Right"]);

// Horizontal join aligned to top
let combined = join_horizontal(Position::Top, &[&block_a, &block_b]);

// Vertical join aligned to center
let stacked = join_vertical(Position::Center, &[&block_a, &block_b]);
```

### Positioning Within Dimensions

```rust
use lipgloss_rs::{place, Position, Style};

let content = "Centered text";
let boxed = place(40, 10, Position::Center, Position::Center, content, None);
```

## Examples

The repository includes runnable examples:

- `simple`: Basic styled and bordered text box.
- `borders`: Demonstration of different border styles and colors.
- `layout`: Multi-column layouts using horizontal and vertical joining.

Run any example with Cargo:

```bash
cargo run --example simple
```

## License

This project is licensed under the MIT License.

# bubbles-rs

A native Rust port of [Bubbles](https://charm.land/bubbles), the standard TUI component library for Bubble Tea.

## Components Included

- `cursor`: Terminal cursor management and blinking modes.
- `filepicker`: Interactive directory and file selection component.
- `help`: Key binding helper and footer renderer (compact and full modes).
- `key`: Key binding definitions and matching.
- `list`: Filterable, paginated list component with fuzzy search.
- `paginator`: Dot and numeric pagination indicator.
- `progress`: Animated and spring-physics progress bar.
- `spinner`: Configurable terminal spinners with pre-defined styles (dots, line, pulse, etc.).
- `stopwatch`: Elapsed time tracking component.
- `table`: Scrollable tabular data view with column sizing and row selection.
- `textarea`: Multi-line text editor with navigation, soft-wrapping, and selection.
- `textinput`: Single-line text input with character masking, placeholders, and suggestion auto-complete.
- `timer`: Countdown timer component.
- `viewport`: Scrollable viewport for terminal content.

## Installation

Add `bubbles-rs` and its dependencies to your `Cargo.toml`:

```toml
[dependencies]
bubbles-rs = "0.1.0"
bubbletea-rs = "0.1.0"
lipgloss-rs = "0.1.0"
tokio = { version = "1", features = ["full"] }
```

Optional features:
- `clipboard`: System clipboard integration via `arboard` (for copy/paste support in text inputs).

## Quick Start: Spinner

```rust
use bubbles_rs::spinner;
use bubbletea_rs as tea;

struct App {
    spinner: spinner::Model,
}

impl tea::Model for App {
    fn init(&mut self) -> Option<tea::Cmd> {
        Some(self.spinner.tick())
    }

    fn update(&mut self, msg: tea::Msg) -> Option<tea::Cmd> {
        if let Some(kp) = msg.downcast_ref::<tea::KeyPressMsg>() {
            let s = kp.to_string();
            if s == "q" || s == "ctrl+c" {
                return Some(tea::quit());
            }
        }
        self.spinner.update(&msg)
    }

    fn view(&self) -> tea::View {
        tea::View::new(format!("{} Loading... Press 'q' to exit.\n", self.spinner.view()))
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    let mut sp = spinner::Model::new();
    sp.spinner = spinner::dot();
    tea::Program::new(App { spinner: sp }).run().await?;
    Ok(())
}
```

## Examples

Run any of the included examples with Cargo:

```bash
cargo run --example spinner
cargo run --example progress
cargo run --example textinput
cargo run --example textarea
cargo run --example viewport
cargo run --example table
cargo run --example list
cargo run --example timer
cargo run --example stopwatch
cargo run --example filepicker
```

## License

This project is licensed under the MIT License.

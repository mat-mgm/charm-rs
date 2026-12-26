# charm-rs

A native, idiomatic **Rust** port of the [Charm](https://charm.land) terminal UI stack — bringing declarative styling, The Elm Architecture, reusable TUI components, interactive forms, and terminal Markdown rendering to Rust with `tokio` and `crossterm`.

<p align="center">
  <img src="assets/ops_dashboard.gif" alt="charm-rs ops_dashboard live demo" width="880" />
</p>

<p align="center">
  <a href="assets/ops_dashboard.mp4">Watch full MP4 video</a> ·
  <a href="#showcase-examples">Showcase Examples</a> ·
  <a href="#stack-architecture">Stack Architecture</a> ·
  <a href="#getting-started">Getting Started</a>
</p>

---

## Stack Architecture

`charm-rs` mirrors the layered design of the Go Charm ecosystem. Each crate lives in its own directory with independent tests, examples, and `flake.nix`, and can be used standalone or composed together:

```text
  lipgloss-rs      Declarative styling, TrueColor/CIE L*a*b* blending, borders, tables, trees, lists
       │
       ├──▶ bubbletea-rs   Async Tokio Elm-Architecture runtime (Model / Update / View) & diff renderer
       │         │
       │         └──▶ bubbles-rs   14+ TUI widgets (table, list, viewport, progress, spinner, textinput, textarea...)
       │                   │
       │                   └──▶ huh-rs   Multi-step interactive forms, validation, themes & accessible mode
       │
       └──▶ glamour-rs     Stylesheet-driven CommonMark → ANSI renderer (syntect highlighting, OSC 8 links)
                 │
                 └──▶ glow-rs      Full-featured CLI & TUI Markdown reader
```

### Crates in This Stack

| Crate | Upstream | Role | Key Capabilities |
|---|---|---|---|
| [`lipgloss-rs`](./lipgloss-rs) | [Lip Gloss](https://charm.land/lipgloss) | Styling & layout | `Style` builder, 24-bit TrueColor, `blend_1d`/`blend_2d`, rounded/thick/double borders, `join_horizontal`/`join_vertical`, `Table`, `Tree`, `List` |
| [`bubbletea-rs`](./bubbletea-rs) | [Bubble Tea](https://charm.land/bubbletea) | TUI runtime | Async `Program` loop on `tokio`, `StandardRenderer` line-diffing, alt-screen, mouse & focus events, `exec_process`, RAII terminal restore |
| [`bubbles-rs`](./bubbles-rs) | [Bubbles](https://charm.land/bubbles) | Component library | `spinner`, `progress` (spring physics), `table`, `list` (fuzzy filter), `viewport`, `textinput`, `textarea`, `stopwatch`, `timer`, `filepicker`, `help`, `paginator` |
| [`huh-rs`](./huh-rs) | [Huh?](https://github.com/charmbracelet/huh) | Forms & prompts | Multi-group `Form`, `Input`, `Text`, `Select`, `MultiSelect`, `Confirm`, `FilePicker`, `Note`, validation closures, Catppuccin/Charm themes, accessible fallback |
| [`glamour-rs`](./glamour-rs) | [Glamour](https://github.com/charmbracelet/glamour) | Markdown engine | CommonMark + GFM tables/task lists, `syntect` syntax highlighting, `Dark`/`Light`/`DraculaDark`/`TokyoNight`/`Ascii`/`Notty` styles, OSC 8 hyperlinks |
| [`glow-rs`](./glow-rs) | [Glow](https://github.com/charmbracelet/glow) | Markdown reader | CLI + paged + interactive TUI reader for local files, directories, stdin, HTTP URLs, and GitHub/GitLab READMEs |

---

## Showcase Examples

All showcase examples live in [`examples/`](./examples) and are built from the umbrella [`Cargo.toml`](./Cargo.toml).

### 1. `lipgloss_gallery` — Declarative Layout, Tables, Trees & CIE L\*a\*b\* Gradients

Demonstrates `lipgloss-rs` composition primitives (`join_horizontal`, `join_vertical`, `border::rounded_border`), `blend_1d` TrueColor gradients, `Tree`, `List`, and `Table` with custom `StyleFunc` row/column styling.

```bash
cargo run --example lipgloss_gallery
```

![lipgloss_gallery screenshot](assets/lipgloss_gallery.png)

---

### 2. `ops_dashboard` — Async Telemetry Dashboard (`bubbletea-rs` + `bubbles-rs` + `lipgloss-rs`)

Full-screen (`alt_screen`) service telemetry dashboard combining a `bubbles_rs::spinner`, live `stopwatch`, interactive `table`, three spring-animated `progress` bars, scrollable `viewport` event stream, and `/` `textinput` row filter.

```bash
cargo run --example ops_dashboard
```

| Animated Recording | Keybindings |
|---|---|
| ![ops_dashboard demo](assets/ops_dashboard.gif) | `↑`/`↓` or `j`/`k` navigate · `r` rolling restart · `/` filter · `c` clear filter · `tab` focus logs · `q` quit |

- Video: [`assets/ops_dashboard.mp4`](assets/ops_dashboard.mp4) · Still: [`assets/ops_dashboard.png`](assets/ops_dashboard.png)

---

### 3. `project_wizard` — Multi-Group Form + Markdown Output (`huh-rs` + `glamour-rs` + `bubbletea-rs`)

Embeds a multi-step `huh_rs::Form` (`Input`, `Select`, `MultiSelect`, `Confirm`) inside a `bubbletea_rs::Model` with a live right-hand `lipgloss-rs` blueprint card, then transitions on completion to a `glamour_rs::TermRenderer` (`TokyoNight`) Markdown summary with syntax-highlighted `Cargo.toml`.

```bash
cargo run --example project_wizard
```

| Animated Recording | Keybindings |
|---|---|
| ![project_wizard demo](assets/project_wizard.gif) | `↑`/`↓` move · `space`/`x` toggle · `enter`/`tab` next field · `shift+tab` previous · `ctrl+c` abort |

- Video: [`assets/project_wizard.mp4`](assets/project_wizard.mp4) · Still: [`assets/project_wizard.png`](assets/project_wizard.png)

---

### 4. `markdown_studio` — Split-Pane Markdown Studio (`glamour-rs` + `bubbles-rs` + `bubbletea-rs`)

Split-pane Markdown browser and live editor pairing `bubbles_rs::list` with `bubbles_rs::viewport`, `bubbles_rs::textarea` live editing (`e`), and instant `glamour-rs` theme cycling (`t` across `DraculaDark`, `TokyoNight`, `Dark`, `Light`, `Ascii`).

```bash
cargo run --example markdown_studio
```

| Animated Recording | Keybindings |
|---|---|
| ![markdown_studio demo](assets/markdown_studio.gif) | `↑`/`↓` select/scroll · `t` cycle theme · `e` edit live (`esc` done) · `tab` switch pane · `q` quit |

- Video: [`assets/markdown_studio.mp4`](assets/markdown_studio.mp4) · Still: [`assets/markdown_studio.png`](assets/markdown_studio.png)

---

### 5. `glow-rs` — Terminal Markdown Reader CLI & TUI

The [`glow-rs`](./glow-rs) application brings the full stack together into a standalone Markdown reader binary supporting local files, pipes, URLs, and an interactive TUI browser.

```bash
cargo run --manifest-path glow-rs/Cargo.toml -- --tui -s dracula tests/all-elements.md
```

![glow-rs TUI screenshot](assets/glow_tui.png)

---

## Getting Started

### Clone

```bash
git clone https://git.rsrun.org/mat-mgm/charm-rs.git
cd charm-rs
```

Each crate's full history was merged in from its original repository, so
`git log` covers all of it; for one crate's commits before the merge, use
`git log <merge-commit>^2` (e.g. `git log --grep 'Merge lipgloss-rs'` to find it).

### Depend on Individual Crates via Git

Cargo automatically resolves individual crates inside this monorepo by package name:

```toml
[dependencies]
lipgloss-rs  = { git = "https://git.rsrun.org/mat-mgm/charm-rs.git" }
bubbletea-rs = { git = "https://git.rsrun.org/mat-mgm/charm-rs.git" }
bubbles-rs   = { git = "https://git.rsrun.org/mat-mgm/charm-rs.git" }
```

### Run Any Showcase Example

```bash
# Optional: enter reproducible Nix devShell
nix develop

# Run examples
cargo run --example lipgloss_gallery
cargo run --example ops_dashboard
cargo run --example project_wizard
cargo run --example markdown_studio
```

### Quick Code Example

Combining `bubbletea-rs`, `bubbles-rs`, and `lipgloss-rs`:

```rust
use bubbles_rs::spinner;
use bubbletea_rs as tea;
use lipgloss_rs::{border, Color, Style};

struct App {
    spinner: spinner::Model,
}

impl tea::Model for App {
    fn init(&mut self) -> Option<tea::Cmd> {
        Some(self.spinner.tick())
    }

    fn update(&mut self, msg: tea::Msg) -> Option<tea::Cmd> {
        if let Some(kp) = msg.downcast_ref::<tea::KeyPressMsg>() {
            if matches!(kp.to_string().as_str(), "q" | "ctrl+c") {
                return Some(tea::quit());
            }
        }
        self.spinner.update(&msg)
    }

    fn view(&self) -> tea::View {
        let card = Style::new()
            .border(border::rounded_border(), &[])
            .border_foreground(&[Color::parse("#7D56F4")])
            .padding(&[1, 3])
            .render(&[&format!("{}  Building charm-rs stack...", self.spinner.view())]);
        tea::View::new(card)
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    let sp = spinner::Model::new()
        .with_spinner(spinner::mini_dot())
        .with_style(Style::new().foreground(Color::parse("#EE6FF8")));
    tea::Program::new(App { spinner: sp }).run().await
}
```

### Crate-Level Examples & Tests

Each crate also ships its own focused examples and test suite:

```bash
# Run tests for a crate
cargo test --manifest-path lipgloss-rs/Cargo.toml
cargo test --manifest-path bubbletea-rs/Cargo.toml
cargo test --manifest-path bubbles-rs/Cargo.toml
cargo test --manifest-path huh-rs/Cargo.toml
cargo test --manifest-path glamour-rs/Cargo.toml

# Run crate-specific examples
cargo run --manifest-path bubbles-rs/Cargo.toml --example list
cargo run --manifest-path huh-rs/Cargo.toml --example multi_group
```

### Regenerating Screenshots & Videos

All visuals in [`assets/`](./assets) are captured from live PTY runs via [`scripts/record_examples.py`](./scripts/record_examples.py) (requires Python `Pillow`, `wcwidth`, and `ffmpeg`):

```bash
cargo build --release --examples
cargo build --release --manifest-path glow-rs/Cargo.toml --target-dir target
python3 scripts/record_examples.py
```

---

## License

Licensed under the [MIT License](./lipgloss-rs/Cargo.toml) across all crates in the stack.

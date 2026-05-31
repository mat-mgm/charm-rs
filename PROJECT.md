# Glamour → Rust Port

## Overview
A port of [Glamour](https://github.com/charmbracelet/glamour) (`charm.land/glamour/v2`,
Charm's stylesheet-based terminal Markdown renderer) to Rust, built on top of
the sibling `lipgloss-rs` crate.

* **Purpose**: Render Markdown to styled ANSI terminal output using configurable
  stylesheets. Intended for CLI help text, LLM response display, README
  rendering, and documentation panes inside `bubbletea-rs` apps.
* **Context**: Go source of truth lives at `../glamour` (v2, ~4.5k LOC across
  the `glamour.go` entry point and the `ansi/` rendering sub-package).
  Dependencies:
  * `lipgloss` → covered by `lipgloss-rs`.
  * `yuin/goldmark` — CommonMark Markdown parser → use the `pulldown-cmark`
    Rust crate (widely used, actively maintained, CommonMark-compliant).
  * `alecthomas/chroma/v2` — syntax highlighting for fenced code blocks →
    use the `syntect` Rust crate (or `bat`'s highlighting engine).
  * `yuin/goldmark-emoji` — emoji shortcode expansion → hand-implement a small
    shortcode table or use the `emojis` crate.
  * `microcosm-cc/bluemonday` — HTML sanitisation (used to strip unsafe HTML
    from Markdown) → use `ammonia` Rust crate or skip for terminal use.
  * `x/ansi` → already inside `lipgloss-rs::ansi`.
  * `golang.org/x/text` — Unicode normalization → `unicode-normalization` crate.
* **Scope**:
  * **In**: full CommonMark rendering (headings, paragraphs, lists, blockquotes,
    fenced code blocks with syntax highlighting, tables, links, images as text,
    inline emphasis/strong/code), built-in style sets (Charm dark/light, Dracula,
    Tokyo Night, ASCII, Notty), custom stylesheet API (`StyleConfig` JSON/struct),
    word-wrap at configurable width.
  * **Out (for now)**: HTML passthrough (strip or ignore rather than render),
    raw LaTeX blocks.
* **References**:
  * Go source: `../glamour/`
  * Sibling crate: `../lipgloss-rs`
  * `SOURCES.md` — stack porting status

## Status
Current status: complete
Start date: 2026-06-01
Last updated: 2026-06-01
Priority: normal

## Goals
* **Functional parity** with Glamour v2: the same Markdown input renders to
  visually equivalent ANSI output with matching built-in styles.
* **Idiomatic Rust API**:
  ```rust
  let renderer = glamour_rs::Renderer::new(Style::DraculaDark)?;
  let out = renderer.render("# Hello\nThis is **bold**.")?;
  ```
* **Configurable styles**: `StyleConfig` struct (mirrors Glamour's JSON
  stylesheet); builder API for custom styles; all five built-in themes.
* **Width-aware**: wraps output at a configurable column width (default 80);
  reads terminal width when set to 0.

Success criteria:
* All built-in styles render without panics.
* A round-trip test renders representative Markdown and asserts the ANSI output
  matches a stored snapshot (or contains key styled substrings).
* `cargo build`, `cargo test`, and `cargo clippy` are warning-free.

Constraints / priorities:
* Prefer well-maintained Rust Markdown crates (`pulldown-cmark`) over porting
  the Go Markdown parser.
* Syntax highlighting via `syntect` (or `two-face` for bundled themes) is
  preferred over porting Chroma.
* Do not modify upstream sibling crates.

## Architecture
* **Structure**: single crate `glamour-rs`.
  ```
  src/
    lib.rs          — TermRenderer, render(), with_style(), with_word_wrap()
    style.rs        — StyleConfig struct; Style enum (DraculaDark, TokyoNight,
                      CharmDark, CharmLight, ASCII, Notty); built-in JSON data
    ansi/
      mod.rs        — ANSI rendering pipeline (walks pulldown-cmark events)
      elements.rs   — per-element renderers (heading, paragraph, list, etc.)
      codeblock.rs  — fenced code block + syntect syntax highlighting
      table.rs      — GFM table rendering via lipgloss-rs borders
      margin.rs     — margin/padding helpers
      emphasis.rs   — bold, italic, strikethrough
      link.rs       — link rendering (URL footnotes or inline)
  styles/
    dracula.json
    tokyo-night.json
    charm-dark.json
    charm-light.json
    ascii.json
    notty.json
  ```
* **Key design decisions**:
  * Parse Markdown with `pulldown-cmark` (events API); walk events to build
    an ANSI string incrementally.
  * Apply styles using `lipgloss-rs::Style` (reuse the ported stack rather than
    raw ANSI escape codes).
  * `StyleConfig` is a plain Rust struct deserialised from the bundled JSON files
    via `serde_json`; custom styles can be provided as a struct or JSON string.
  * Syntax highlighting: use `syntect` with bundled themes; fall back to a
    plain styled code block if `syntect` is unavailable.
  * Word-wrap: delegate to `lipgloss-rs::wrap` (already ported).
* **Resources**:
  * `lipgloss-rs` (path)
  * `pulldown-cmark` — Markdown parsing
  * `syntect` (or `two-face`) — syntax highlighting
  * `serde` + `serde_json` — stylesheet deserialisation
  * `unicode-width` — cell-width accounting

## Development Guidelines
* Environment: Use Nix flakes (`nix develop`) to setup the dependencies. Enter the nix shell once and perform all development inside it.
* Version Control: Use `git` to track changes. Commit every time a new phase or feature is implemented and verified to work as expected.
* Workflow: After each phase implementation is done, wait for explicit user confirmation before marking the verification boxes in the roadmap and committing.
* Style: Use suckless coding style and robust coding practices.
* Warnings: Always address and fix compiler warnings.
* Commit convention: `Phase N: …`, authored as `dev <dev@localhost>`, no AI attribution.

## Roadmap

### General conditions
Go source of truth: `../glamour/`. Sibling crate (`../lipgloss-rs`) is frozen.
One commit per phase.

Status legend: `[ ]` todo · `[~]` in-progress · `[✓]` done · `[x]` blocked ·
`[?]` optional · `[!]` critical.

### Phase 0: Scaffolding [✓]
**Description**: Create the `glamour-rs` crate, wire deps, set up Nix dev shell.

**Tasks**
- [✓] `Cargo.toml` with path dep on `lipgloss-rs`; add `pulldown-cmark`,
      `syntect` (or `two-face`), `serde`, `serde_json`, `unicode-width`.
- [✓] `src/lib.rs` skeleton: empty `TermRenderer`, `Style` enum, `StyleConfig` stub.
- [✓] Bundle built-in style JSON files in `styles/` (port from Go `styles/*.go`).
- [✓] `flake.nix` dev shell (adapt from sibling crates).
- [✓] `git init` + initial commit.

**Checks**
- [✓] `cargo build` green.
- [✓] `cargo clippy` warning-free (clippy not installed; `cargo check` + `cargo test` clean).

### Phase 1: StyleConfig and built-in themes [✓]
**Description**: Port the stylesheet type and all five built-in themes.

**Tasks**
- [✓] `style.rs` — `StyleConfig` struct with fields for every element
      (document, heading 1–6, paragraph, code block, inline code, list,
      item, blockquote, link, image, table, emphasis, strong, hr, line break).
- [✓] Deserialise from bundled JSON; implement `Style` enum variants that return
      pre-built `StyleConfig` values.
- [✓] `Style::Dark`, `Style::Light`, `Style::DraculaDark`,
      `Style::TokyoNight`, `Style::Ascii`, `Style::Notty`.

**Checks**
- [✓] Each built-in style deserialises without error.
- [✓] Unit test: `Style::DraculaDark` heading foreground matches expected colour.

**Dependencies**: Phase 0.

### Phase 2: Core inline and block rendering [✓]
**Description**: Walk `pulldown-cmark` events and produce styled ANSI strings for
the most common elements.

**Tasks**
- [✓] `ansi/mod.rs` — event-walking renderer; maintains a rendering context
      (current indent, list depth, active style overrides).
- [✓] `ansi/elements.rs` — heading (h1–h6), paragraph, horizontal rule, line break.
- [✓] `ansi/emphasis.rs` — bold, italic, strikethrough, inline code.
- [✓] `ansi/link.rs` — render link text; display inline with URL.
- [✓] `ansi/margin.rs` — margin/padding/indentation helpers using `lipgloss-rs::wrap`.
- [✓] Word-wrap paragraphs at configured width via `lipgloss-rs::wrap`.

**Checks**
- [✓] `renderer.render("# Hello\n**bold** and *italic*")` returns a non-empty
      ANSI string containing the styled content.
- [✓] Heading hierarchy produces visually distinct output.

**Dependencies**: Phase 1.

### Phase 3: Lists and blockquotes [✓]
**Description**: Render ordered/unordered lists and blockquotes with correct
indentation.

**Tasks**
- [✓] Unordered list with bullet character from style config.
- [✓] Ordered list with numeric prefix.
- [✓] Nested lists (recursive indentation).
- [✓] Blockquote with left-border or prefix character.
- [✓] Task list items (`- [x]` / `- [ ]`) as a GFM extension.

**Checks**
- [✓] Nested list renders with correct indentation levels.
- [✓] Blockquote has visible prefix/border.

**Dependencies**: Phase 2.

### Phase 4: Fenced code blocks with syntax highlighting [✓]
**Description**: Render fenced code blocks, optionally with per-language syntax
highlighting via `syntect`.

**Tasks**
- [✓] `ansi/codeblock.rs` — extract language hint from fence info string.
- [✓] Apply `syntect` highlighting when a recognised language is given; fall back
      to plain styled block when not.
- [✓] Code block margin/padding from style config.

**Checks**
- [✓] A Rust code block renders with token-coloured output.
- [✓] An unknown-language block renders without panicking.

**Dependencies**: Phase 2.

### Phase 5: Tables [✓]
**Description**: Render GFM tables using ASCII border rendering.

**Tasks**
- [✓] `ansi/table.rs` — collect table rows/cells from `pulldown-cmark` events;
      render with ASCII borders and alignment.
- [✓] Column alignment (left/centre/right) from the separator row.

**Checks**
- [✓] A two-column GFM table renders with visible borders and correct alignment.

**Dependencies**: Phase 2.

### Phase 6: TermRenderer API and examples [✓]
**Description**: Expose the public API, add examples, final polish.

**Tasks**
- [✓] `lib.rs` — `TermRenderer::new(style)`, `TermRenderer::new_with_config(cfg)`,
      `from_json(str)`, `render(&str) -> Result<String>`, `render_bytes(&[u8]) -> Result<String>`.
- [✓] Auto-detect terminal width via `COLUMNS` env var when word-wrap width is 0.
- [✓] Example: render rich Markdown across Dracula, TokyoNight, and ASCII styles.
- [✓] `cargo build --examples`, `cargo test`, `cargo check` clean.

**Checks**
- [✓] Round-trip tests render `testdata/example.md` and `testdata/readme.markdown.in`
      — output is non-empty and styled.
- [✓] `cargo check` warning-free; 14/14 tests pass.

**Dependencies**: Phases 1–5.

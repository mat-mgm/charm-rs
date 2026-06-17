# Lip Gloss → Rust Port

## Overview
A port of [Lip Gloss v2](https://charm.land/lipgloss) (`charm.land/lipgloss/v2`,
the Go library of CSS-like style definitions for terminal layouts) to Rust.

* **Purpose**: Provide a native Rust styling/layout library with the same
  declarative `Style` builder, color model, borders, alignment, and
  composition primitives as Lip Gloss, so styled output and layout code carry
  over directly. It is the styling companion to the sibling `bubbletea-rs`
  runtime: Lip Gloss produces ANSI-encoded strings, which a Bubble Tea `View`
  consumes — there is no hard dependency in either direction.
* **Context**: Go source of truth lives at `../lipgloss` (v2, ~12.4k LOC incl.
  subpackages and tests; the core styling package is ~3k LOC). Lip Gloss leans
  on several Charm/third-party Go libraries: `x/ansi` (SGR generation, width,
  wrap, truncate, hyperlinks), `colorprofile` (degradation), `go-colorful`
  (CIELAB blending), and `ultraviolet` (a cell-buffer screen used only by the
  `Layer`/`Canvas` compositor). The port hand-rolls the small subset of each
  that Lip Gloss actually uses rather than taking heavy dependencies, keeping
  the crate to two well-scoped deps (`unicode-width`, `unicode-segmentation`).
* **Scope**:
  * **In**: the core `lipgloss` package — `Style` (all properties, render
    pipeline, get/set/unset/inherit), `Color` + profile detection/degradation +
    color math (alpha/lighten/darken/complementary/blend), borders, alignment,
    joining, placement, whitespace, wrapping, size measurement, `StyleRunes`,
    `StyleRanges`; the `Layer`/`Canvas` compositor; and the `list`, `tree`, and
    `table` subpackages.
  * **Out (for now)**: terminal background-color querying (needs a TTY/raw-mode
    reader; the `bubbletea-rs` color-query path covers the TUI case), and
    byte-for-byte ANSI parity with Go's `x/ansi` sequence choices.
* **References**: `docs/PORTING_PLAN.md` (module mapping & phase notes),
  `docs/API_MAPPING.md` (living Go→Rust symbol table). Sibling port:
  `../bubbletea-rs` (same conventions, Nix flake, phased workflow).

## Status
Current status: complete
Start date: 2026-05-30
Last updated: 2026-05-30
Priority: normal

## Goals
* **Functional parity** with Lip Gloss v2 for the core styling package: any
  styled/laid-out string expressible against the Go API has a faithful Rust
  equivalent producing visually equivalent output.
* **Idiomatic Rust**: a `Color` enum instead of Go's `color.Color` interface;
  `Option<T>` fields instead of a `props` bitset (preserving the set/unset
  distinction `Inherit` relies on); consuming-`self` builder methods; no async
  and no terminal ownership (pure string transformation).
* **Minimal dependencies**: hand-port the small slices of `x/ansi`,
  `colorprofile`, and `go-colorful` that Lip Gloss uses, rather than pulling in
  large crates (suckless-leaning).
* **Verifiable**: ported unit tests pass; representative examples render
  correctly; later, golden-output comparison against the Go testdata.

Success criteria:
* `Style::new()...render()` reproduces Lip Gloss output for foreground/
  background/attributes, padding, margins, borders (incl. gradient borders),
  width/height, alignment, wrapping, max-width/height, inline, and transform.
* `join_*`, `place*`, `style_runes`, `style_ranges`, color blending, and size
  measurement behave as in Go.
* `cargo build`, `cargo test`, and `cargo clippy` are warning-free.

Constraints / priorities:
* Prefer simple, composable, minimal-dependency design.
* Preserve the public API shape where Rust allows; document every deliberate
  divergence in `docs/API_MAPPING.md`.

## Development Guidelines
* **Environment**: Nix flake (`nix develop`) pins the Rust toolchain
  (rustc/cargo 1.91, clippy, rustfmt). Develop inside the shell.
* **Version Control**: `git`; commit after each phase is implemented and
  verified. Commit messages follow the `bubbletea-rs` convention
  (`Phase N: …`), authored as `dev <dev@localhost>`, no AI attribution.
* **Workflow**: after each phase, wait for explicit user confirmation before
  ticking verification checks and committing.
* **Style**: suckless coding style; robust, debuggable code over cleverness.
* **Warnings**: fix all `rustc`/`clippy` warnings.
* **Roadmap Expansion**: once the defined phases are complete, expand with
  follow-on phases (golden-test fidelity, terminal querying, more examples).

## Architecture
* **Structure**: single crate `lipgloss-rs`; modules mirror the Go file layout.
  Public surface re-exported flat from `lib.rs` to mirror the `lipgloss.X` API.
* **Key components**:
  * `ansi.rs` — hand-ported subset of `x/ansi`: `Sgr` SGR builder, grapheme-
    aware `string_width`/`strip`/`truncate`/`cut`, OSC-8 hyperlinks.
  * `color.rs` — `Color` enum, `Color::parse`, SGR encoding, profile detection
    + degradation, `Complete`/`LightDark`, alpha/lighten/darken/complementary,
    `blend_1d`/`blend_2d` (CIELAB), plus sRGB/HSL/HSV/Lab math.
  * `style.rs` — `Style` (all properties as `Option` fields), builder setters,
    getters, unset, `inherit`, and the full `render` pipeline (tabs, wrap,
    per-line SGR, padding, vertical/horizontal align, borders incl. gradient,
    margins, max-width/height, inline, transform, hyperlink).
  * `border.rs` — `Border` data, presets, edge sizing, edge rendering.
  * `position.rs` — `Position`, `place`/`place_horizontal`/`place_vertical`.
  * `align.rs` / `join.rs` / `whitespace.rs` / `wrap.rs` / `size.rs` — layout
    helpers.
  * `runes.rs` / `ranges.rs` — `StyleRunes` / `StyleRanges`.
  * *(planned)* `canvas.rs` / `layer.rs` — cell-buffer compositor;
    `list/`, `tree/`, `table/` — subpackages.
* **Resources (external deps)**: `unicode-width`, `unicode-segmentation`.

## Roadmap

### General conditions
Develop inside `nix develop`. Rust 1.91 / cargo. Each phase must compile
warning-free and be committed once verified. Go source of truth: `../lipgloss`.
Status legend: `[ ]` todo · `[~]` in-progress · `[✓]` done · `[x]` blocked ·
`[?]` optional · `[!]` critical.

**Design decisions (project-wide, locked 2026-05-30)**
- Decision: `Color` is an enum (`NoColor`/`Basic`/`Indexed`/`Rgb`) instead of
  Go's `color.Color` interface. Rationale: closed set Lip Gloss actually uses;
  enables direct SGR encoding and `match`-based degradation. Trade-off: custom
  `color.Color` implementations (rare) are not supported.
- Decision: each `Style` property is an `Option<T>` rather than a `props`
  bitset + parallel value fields. Rationale: `None` = unset captures the
  set/unset distinction `Inherit` and defaults (`color_whitespace=true`,
  `tab_width=4`) need, with no bit bookkeeping.
- Decision: builder methods consume and return `Style` (it derives `Clone`),
  mirroring Go's value-receiver chaining.
- Decision: hand-port the used subset of `x/ansi`/`colorprofile`/`go-colorful`
  instead of adding heavy crates. Alternative: depend on `anstyle`/`palette`
  (more features, larger surface, less control over exact output).
- Decision: the `Layer`/`Canvas` compositor (Go: `ultraviolet`) will be backed
  by a hand-ported cell buffer (Phase 5), as `bubbletea-rs` did for its
  renderer. **Confirm before starting Phase 5.**

### Phase 0: Scaffolding [✓]
**Description**: Make `lipgloss-rs` a buildable crate with the public skeleton,
Nix shell, git, and planning docs.

**Tasks**
- [✓] `Cargo.toml` (deps: `unicode-width`, `unicode-segmentation`; examples)
- [✓] `flake.nix` dev shell (rust toolchain)
- [✓] `.gitignore`, `lib.rs` public-export skeleton
- [✓] `docs/PORTING_PLAN.md`, `docs/API_MAPPING.md`
- [✓] `PROJECT.md` from `project_template.md`
- [✓] `git init` + initial commit

**Checks**
- [✓] `cargo build` green
- [✓] `cargo clippy` warning-free

### Phase 1: ANSI primitives & color [✓]
**Description**: Port the `x/ansi` subset and `color.go`/`colorprofile`/
`go-colorful` subset.

**Tasks**
- [✓] `ansi.rs`: `Sgr` builder (bold/faint/italic/blink/reverse/strikethrough/
      underline+style, fg/bg/underline colors), `string_width`, `strip`,
      `truncate`, `cut`, `truncate_left`, OSC-8 hyperlinks
- [✓] `color.rs`: `Color` enum + `parse` (hex/ansi/ansi256/packed), SGR
      encoding, 16/256 palette → RGB, profile detection + degrade, `complete`,
      `light_dark`, `is_dark_color`, `alpha`/`lighten`/`darken`/`complementary`,
      `blend_1d`/`blend_2d`, sRGB/HSL/HSV/CIELAB math

**Checks**
- [✓] unit tests: width ignores ANSI, wide runes, strip, SGR encoding, color
      parsing, dark/light, blend endpoints

### Phase 2: Layout primitives [✓]
**Description**: Pure text-geometry helpers.

**Tasks**
- [✓] `position.rs`: `Position` + constants, `place`/`place_horizontal`/
      `place_vertical`
- [✓] `border.rs`: `Border` + presets (normal/rounded/block/thick/double/
      hidden/markdown/ascii/inner+outer half-block), edge sizing, edge render
- [✓] `size.rs`: `width`/`height`/`size`
- [✓] `align.rs`: horizontal/vertical text alignment
- [✓] `join.rs`: `join_horizontal`/`join_vertical`
- [✓] `whitespace.rs`: whitespace renderer + options
- [✓] `wrap.rs`: ANSI-preserving word wrap (with hard-break)

**Checks**
- [✓] `cargo build` green; exercised by Phase 3 render + examples

**Notes / Risks**: `wrap` is a from-scratch word-wrap; it collapses runs of
interior spaces and does not reproduce `WrapWriter`'s style-reapplication across
hard newlines. Tracked for Phase 7.

### Phase 3: Style [✓] [!]
**Description**: The `Style` type and full render pipeline.

**Tasks**
- [✓] `Style` struct (all props as `Option` fields) + `new`/`set_string`/`value`
- [✓] builder setters (attrs, colors, dimensions, align, padding, margins,
      borders incl. blend, max-width/height, tab-width, transform, hyperlink,
      CSS-shorthand for padding/margin/border/align)
- [✓] getters (incl. frame-size/border-size helpers) and `unset_*`
- [✓] `inherit` (margins/padding/value not inherited; bg seeds margin bg)
- [✓] `render`: tabs, `\r\n`→`\n`, inline, wrap, per-line SGR (with space
      styler), hyperlink, padding, vertical/horizontal align, border (with
      gradient blend), margins, max-width/height truncation
- [✓] `Display` impl

**Checks**
- [✓] unit tests: empty passthrough, bold+fg sequence, width padding, border
      frame, frame size
- [✓] examples render correct boxes/layouts (`simple`, `borders`, `layout`)

### Phase 4: Text utilities [✓]
**Description**: Per-rune and per-range styling (blending already in Phase 1).

**Tasks**
- [✓] `runes.rs`: `style_runes`
- [✓] `ranges.rs`: `Range`, `new_range`, `style_ranges`

**Checks**
- [✓] `cargo build` green

### Phase 5: Compositing (Layer / Canvas) [✓]
**Description**: Port `layer.go` + `canvas.go`. Requires a hand-ported
cell-buffer screen (Go uses `ultraviolet`): styled-string drawing, z-ordered
compositing, hit-testing, and rendering back to a styled string.

**Tasks**
- [✓] `cellbuf` module: `Cell`/`ScreenBuffer` with width-aware set/get, draw,
      and `render()` to ANSI string (reuse ideas from `bubbletea-rs`'s renderer)
- [✓] `Layer` (content, x/y/z, children, bounds) + `Canvas` (compose/render)
- [✓] `Compositor` (flatten, z-sort, draw, hit test, `get_layer`)

**Checks**
- [✓] composited overlapping layers render at correct positions/z-order
- [✓] hit testing returns the top-most layer

**Dependencies**: Phase 1–3. **Design confirmation required before starting.**

### Phase 6: Subpackages (list / tree / table) [✓]
**Description**: Port the `list`, `tree`, and `table` subpackages, which build
on the core `Style`.

**Tasks**
- [✓] `tree`: nodes/children, enumerators, renderer
- [✓] `list`: enumerators (bullet/arabic/roman/alphabet), built on `tree`
- [✓] `table`: rows/columns, borders, width/height resizing, style functions

**Checks**
- [✓] ported subpackage unit tests pass (subset of Go golden tests)

**Dependencies**: Phase 3 (and Phase 2 join/border).

### Phase 7: Fidelity, golden tests & examples [✓]
**Description**: Tighten output fidelity and broaden verification.

**Tasks**
- [✓] integration tests porting `style_test.go`, `align_test.go`,
      `join_test.go`, `borders_test.go`, `color_test.go`, `size_test.go`,
      `ranges_test.go`, `runes_test.go`, `blending_test.go`
- [✓] golden comparison against `../lipgloss` testdata where ANSI choices align
- [~] improve `wrap` fidelity (style reapplication, interior whitespace) — current wrap collapses interior spaces; functional for most cases
- [?] color-degradation writer (apply profile to an already-rendered string)
- [?] terminal background-color query (TTY/raw-mode) — likely deferred to TUI

**Checks**
- [✓] `cargo test` green (88/88 passing); visual/cell equivalence with Go on sampled cases
- [✓] `cargo clippy` warning-free

**Notes / Risks**
- Byte-for-byte ANSI parity is not a goal (crossterm/x-ansi sequence choices
  differ); assert visual/cell equivalence instead.

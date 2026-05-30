# Bubbles → Rust Port

## Overview
A port of [Bubbles](https://github.com/charmbracelet/bubbles) (`charm.land/bubbles/v2`,
the official component library for Bubble Tea) to Rust, built on top of the
sibling `bubbletea-rs` runtime and `lipgloss-rs` styling crates.

* **Purpose**: Provide reusable, idiomatic Rust TUI components (spinner, text
  input, text area, table, progress bar, paginator, viewport, list, file
  picker, help, key bindings, timer, stopwatch, cursor) implementing the
  `bubbletea_rs::Model` trait so they can be composed into Bubble Tea-style
  Rust applications with the same ergonomics as the Go originals.
* **Context**: Go source of truth lives at `../bubbles` (v2, ~13.3k LOC across
  14 components plus the `key` sub-package). The library depends on:
  * `bubbletea` — message/model/cmd plumbing → covered by `../bubbletea-rs`.
  * `lipgloss` — styling, layout, borders → covered by `../lipgloss-rs`.
  * `x/ansi` — width, wrap, truncate → already hand-ported inside
    `lipgloss-rs::ansi` (reuse, do not re-port).
  * `harmonica` — spring physics for the animated progress bar.
  * `uniseg` / `mattn/go-runewidth` — grapheme/width handling →
    `unicode-segmentation` + `unicode-width`.
  * `sahilm/fuzzy` — fuzzy matching for the `list` filter.
  * `atotto/clipboard` — system clipboard (textarea/textinput paste).
  * `MakeNowJust/heredoc`, `dustin/go-humanize` — only used by tests/examples.
  The port hand-rolls the small slices it needs (harmonica spring, fuzzy
  matcher) to keep the dependency footprint small, matching the suckless
  posture of the sibling crates.
* **Scope**:
  * **In**: every component shipped by the Go library — `cursor`, `key`,
    `help`, `spinner`, `progress`, `paginator`, `viewport`, `textinput`,
    `textarea`, `table`, `list`, `filepicker`, `timer`, `stopwatch` — plus
    ported unit tests and representative examples driven by `bubbletea-rs`.
  * **Out (for now)**: byte-for-byte ANSI parity with Go (visual/cell
    equivalence instead); Windows hidden-file detection in `filepicker`
    (best-effort via `cfg`).
* **References**: `docs/PORTING_PLAN.md` (per-component module mapping & phase
  notes, created in Phase 0), `docs/API_MAPPING.md` (living Go→Rust symbol
  table). Sibling ports: `../bubbletea-rs`, `../lipgloss-rs` (same
  conventions, Nix flake, phased workflow, commit style).

## Status
Current status: defined
Start date: 2026-05-30
Last updated: 2026-05-30
Priority: normal

## Goals
* **Functional parity** with Bubbles v2 for every shipped component: any
  program expressible against the Go API has a faithful Rust equivalent.
* **Idiomatic Rust**: components implement `bubbletea_rs::Model` directly
  (no `Update(Msg)->(Model,Cmd)` value return; in-place `&mut self` mutation
  matching the `bubbletea-rs` convention); functional-option setters become
  consuming-`self` builder methods; `KeyMap` structs as plain Rust structs
  with `key::Binding` fields.
* **Reuse, don't re-port**: lean on `bubbletea-rs` for runtime/messages,
  `lipgloss-rs` for styling, ANSI width and wrapping. No duplicate ANSI or
  styling code in this crate.
* **Minimal extra dependencies**: hand-port `harmonica` (small spring solver,
  ~150 LOC) and `sahilm/fuzzy` (small matcher); use `arboard` only if a
  clipboard backend is genuinely required (defer behind a feature flag).
* **Verifiable**: ported unit tests pass; representative examples render
  correctly against a real terminal via `bubbletea-rs`.

Success criteria:
* Each component module compiles, its ported unit tests pass, and a
  representative example program (spinner, textinput, textarea, table, list,
  progress, paginator, viewport, filepicker, timer/stopwatch, help) runs
  correctly under `bubbletea-rs`.
* `cargo build`, `cargo test`, and `cargo clippy` are warning-free.

Constraints / priorities:
* Prefer simple, composable, minimal-dependency design.
* Preserve the public API shape where Rust allows; document every deliberate
  divergence in `docs/API_MAPPING.md`.
* Do not modify `bubbletea-rs` or `lipgloss-rs` from this crate — if a
  missing primitive is found, surface it as a separate, scoped change in the
  upstream sibling crate first.

## Architecture
* **Structure**: single crate `bubbles-rs`; one module per Go sub-package,
  re-exported flat from `lib.rs` to mirror the `bubbles::X` Go API. Path
  dependencies on the sibling crates:
  ```toml
  bubbletea-rs = { path = "../bubbletea-rs" }
  lipgloss-rs  = { path = "../lipgloss-rs" }
  ```
* **Key components** (file ↔ Go source):
  * `key.rs` ← `key/key.go` — `Binding`, `Matches`, key help metadata.
  * `cursor.rs` ← `cursor/cursor.go` — blink-cycle `Model`.
  * `help.rs` ← `help/help.go` — short/full help renderer driven by `KeyMap`s.
  * `spinner.rs` ← `spinner/spinner.go` — animated spinner with built-in
    frame sets.
  * `progress.rs` ← `progress/progress.go` — solid/gradient progress bar;
    optional animated mode via the hand-ported spring solver.
  * `paginator.rs` ← `paginator/paginator.go` — dot/arabic paginator.
  * `viewport.rs` ← `viewport/viewport.go` + `highlight.go` + `keymap.go` —
    scrollable region with search highlighting.
  * `textinput.rs` ← `textinput/textinput.go` — single-line editor +
    validation + suggestions.
  * `textarea.rs` ← `textarea/textarea.go` — multi-line editor.
  * `table.rs` ← `table/table.go` — column/row tabular view with selection.
  * `list/` ← `list/{list,defaultitem,style,keys}.go` — paginated, filterable
    list; default-item delegate; fuzzy filter via the hand-ported matcher.
  * `filepicker.rs` ← `filepicker/filepicker.go` (+ `hidden_unix.go` /
    `hidden_windows.go` behind `#[cfg]`) — directory browser.
  * `timer.rs` ← `timer/timer.go` — countdown.
  * `stopwatch.rs` ← `stopwatch/stopwatch.go` — count-up.
  * `internal/` (private):
    * `harmonica.rs` — minimal spring solver (port of the `harmonica`
      package functions actually used by `progress`).
    * `fuzzy.rs` — minimal fuzzy matcher (port of the `sahilm/fuzzy`
      surface used by `list`).
* **Resources (external deps)**: `bubbletea-rs` (path), `lipgloss-rs`
  (path), `unicode-width`, `unicode-segmentation`, optionally `arboard`
  behind a `clipboard` feature.

## Roadmap

### General conditions
Develop inside `nix develop` (flake adapted from `lipgloss-rs/flake.nix`).
Rust 1.91 / cargo. Each phase must compile warning-free and be committed
once verified by the user. Go source of truth: `../bubbles`. Sibling crates
(`../bubbletea-rs`, `../lipgloss-rs`) are treated as **frozen**: do not
modify them as part of this port; if a gap is found, surface it as a
separate task before continuing.

Commit convention: `Phase N: …`, authored as `dev <dev@localhost>`, no AI
attribution (matches `bubbletea-rs` / `lipgloss-rs`).

Status legend: `[ ]` todo · `[~]` in-progress · `[✓]` done · `[x]` blocked ·
`[?]` optional · `[!]` critical.

**Design decisions (project-wide, draft — confirm in Phase 0)**
- Decision: components implement `bubbletea_rs::Model` directly; `update`
  takes `&mut self` and returns `Option<Cmd>` (matches the sibling
  runtime's convention).
  Rationale: avoids cloning component state per message; consistent with
  `bubbletea-rs`.
- Decision: functional options (`WithFoo(...)`) become consuming-`self`
  builder methods (`.with_foo(...)`).
  Rationale: idiomatic Rust; matches `lipgloss-rs::Style`.
- Decision: hand-port `harmonica` (spring solver) and `sahilm/fuzzy`
  (matcher) into `src/internal/`; do not pull external crates for these.
  Rationale: both are small; keeps the dependency footprint suckless-tight.
- Decision: clipboard support gated behind a `clipboard` cargo feature
  using `arboard`; off by default.
  Rationale: most users don't need it; avoids native build deps in the
  default build.
- Decision: ignore byte-for-byte ANSI parity; test visual/cell equivalence
  (same posture as `bubbletea-rs` / `lipgloss-rs`).

### Phase 0: Scaffolding [ ]
**Description**: Make `bubbles-rs` a buildable crate with the public
skeleton, path-dep wiring to the sibling crates, git + Nix in place, and
the porting plan / API mapping documents seeded.

**Tasks**
- [ ] `Cargo.toml` with path deps on `bubbletea-rs` and `lipgloss-rs`, plus
      `unicode-width`, `unicode-segmentation`; optional `clipboard` feature.
- [ ] `src/lib.rs` module skeleton + planned re-exports (empty modules).
- [ ] `flake.nix` dev shell (adapt `lipgloss-rs/flake.nix`).
- [ ] `git init` + initial commit.
- [ ] `docs/PORTING_PLAN.md`: per-component mapping, dependency notes,
      ordering rationale.
- [ ] `docs/API_MAPPING.md`: empty Go→Rust symbol table seeded with the
      component list.
- [ ] Confirm draft design decisions with the user; lock in `PROJECT.md`.

**Checks**
- [ ] `cargo build` green on empty skeleton.
- [ ] `cargo clippy` warning-free.
- [ ] `nix develop` enters a working shell.

### Phase 1: Foundations — key & cursor [ ]
**Description**: Port the smallest, dependency-free components first; both
are reused by nearly every later component.

**Tasks**
- [ ] `key.rs` — `Binding`, `NewBinding`/`with_keys`/`with_help`,
      `Matches` (against `bubbletea_rs::KeyPressMsg`).
- [ ] `cursor.rs` — blink-cycle `Model` (uses `bubbletea_rs::tick`).
- [ ] Port Go unit tests (`key_test.go`, `cursor_test.go`).

**Checks**
- [ ] Unit tests pass.
- [ ] `key` and `cursor` re-exported from `lib.rs`.

**Dependencies**: Phase 0.

### Phase 2: Display primitives — help, spinner, paginator, progress [ ]
**Description**: Port the read-only display components. `progress` pulls in
the hand-ported `harmonica` spring solver.

**Tasks**
- [ ] `help.rs` — short/full help layout via `lipgloss_rs` join/place.
- [ ] `spinner.rs` — built-in frame sets (line/dot/etc.); tick-driven.
- [ ] `paginator.rs` — dot + arabic styles.
- [ ] `internal/harmonica.rs` — port the `Spring` solver functions used by
      `progress`.
- [ ] `progress.rs` — solid + gradient fills; static + animated modes.
- [ ] Port any associated unit tests.

**Checks**
- [ ] Unit tests pass.
- [ ] Example programs `spinner`, `progress` run under `bubbletea-rs`.

**Dependencies**: Phase 1.

### Phase 3: Input — textinput, textarea [ ]
**Description**: Port the line/multi-line editors. Optional clipboard
support gated behind the `clipboard` feature.

**Tasks**
- [ ] `textinput.rs` — value, cursor, scrolling, validation, suggestions.
- [ ] `textarea.rs` — multi-line editing, soft-wrap, line numbers, cursor.
- [ ] Wire `arboard` paste behind `cfg(feature = "clipboard")`.
- [ ] Port Go unit tests (`textinput_test.go` if present; textarea tests).

**Checks**
- [ ] Unit tests pass.
- [ ] `textinput` and `textarea` examples run under `bubbletea-rs`.

**Dependencies**: Phase 1.

### Phase 4: Scrolling — viewport [ ]
**Description**: Port the scrollable region used by `list` and many apps,
including search highlighting and the dedicated keymap.

**Tasks**
- [ ] `viewport.rs` — content, scroll offsets, key handling, soft-wrap.
- [ ] `viewport/highlight` logic (search highlights).
- [ ] Port `viewport_test.go`.

**Checks**
- [ ] Unit tests pass.
- [ ] `viewport` example runs under `bubbletea-rs`.

**Dependencies**: Phase 1, 2 (help/key reuse).

### Phase 5: Tabular & list views — table, list [ ]
**Description**: Port the heavier collection components. `list` pulls in
the hand-ported fuzzy matcher.

**Tasks**
- [ ] `table.rs` — columns, rows, selection, styles, pagination.
- [ ] `internal/fuzzy.rs` — port the `sahilm/fuzzy` surface used by `list`.
- [ ] `list/mod.rs` + `defaultitem.rs` + `style.rs` + `keys.rs` —
      paginated, filterable list with default item delegate.
- [ ] Port `list_test.go`.

**Checks**
- [ ] Unit tests pass.
- [ ] `list` and `table` examples run under `bubbletea-rs`.

**Dependencies**: Phase 2 (paginator, key), Phase 4 (viewport).

### Phase 6: Time — timer, stopwatch [ ]
**Description**: Port the two small tick-driven components.

**Tasks**
- [ ] `timer.rs` — countdown with start/stop/reset; tick via
      `bubbletea_rs::every`.
- [ ] `stopwatch.rs` — count-up with start/stop/reset.

**Checks**
- [ ] Examples run under `bubbletea-rs` (countdown + stopwatch).

**Dependencies**: Phase 1.

### Phase 7: filepicker [ ]
**Description**: Port the directory browser; handle hidden-file detection
per platform behind `#[cfg]`.

**Tasks**
- [ ] `filepicker.rs` — directory listing, navigation, selection, styles.
- [ ] `#[cfg(unix)]` / `#[cfg(windows)]` hidden-file detection
      (Windows: best-effort via file attributes).
- [ ] Port any associated tests.

**Checks**
- [ ] Unit tests pass.
- [ ] `filepicker` example runs under `bubbletea-rs` (Unix priority).

**Dependencies**: Phase 4 (viewport reuse possible), Phase 2 (key, help).

### Phase 8: Examples & polish [ ]
**Description**: Round out the example set, ensure the full test suite is
green, address any remaining clippy warnings, and update README.

**Tasks**
- [ ] One representative example per component, mirroring the Go examples.
- [ ] Top-level `README.md` describing usage and the sibling-crate setup.
- [ ] Final clippy/test sweep.

**Checks**
- [ ] `cargo build --examples` green.
- [ ] `cargo test` green across all components.
- [ ] `cargo clippy` warning-free.

**Notes / Risks**
- `harmonica` and `fuzzy` ports are small but easy to get subtly wrong;
  keep them behind explicit unit tests against Go-derived fixtures.
- `textarea` is the largest single component; budget time accordingly
  and consider splitting into multiple sub-phases if Phase 3 grows.
- Windows file-attribute handling in `filepicker` is best-effort; mark
  any unverified paths as `[MANUAL]`.

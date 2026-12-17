# Bubbles → bubbles-rs Porting Plan

## Source of truth

Go source: `../bubbles` (v2 layout, `charm.land/bubbles/v2`). ~13.3k LOC across
14 component sub-packages plus the `key` helper.

## Module mapping

| Go package         | Rust module           | LOC (go) | Notes                                       |
|--------------------|-----------------------|---------:|---------------------------------------------|
| `key`              | `key.rs`              |     140  | `Binding`, `Matches`, builder options       |
| `cursor`           | `cursor.rs`           |       *  | blink-cycle Model, uses `bubbletea_rs::tick`|
| `help`             | `help.rs`             |     253  | short/full help layout via `lipgloss_rs`    |
| `spinner`          | `spinner.rs`          |     211  | built-in frame sets                         |
| `paginator`        | `paginator.rs`        |     200  | dot + arabic                                |
| `progress`         | `progress.rs`         |     438  | solid + gradient, optional animated         |
| `internal/harmonica` | `internal/harmonica.rs` |  ~150 | hand-port spring solver                     |
| `viewport`         | `viewport.rs`         |     765  | + `highlight.go` (141) + `keymap.go` (58)   |
| `textinput`        | `textinput.rs`        |     968  | single-line editor (+ `styles.go`, 96)      |
| `textarea`         | `textarea.rs`         |   1,900  | multi-line editor                           |
| `table`            | `table.rs`            |     453  | columns/rows/selection                      |
| `internal/fuzzy`   | `internal/fuzzy.rs`   |   ~250   | hand-port `sahilm/fuzzy` surface            |
| `list`             | `list/mod.rs` + `defaultitem.rs` + `style.rs` + `keys.rs` | 1,753 | paginated filterable list |
| `filepicker`       | `filepicker.rs`       |       *  | dir browser (+ `hidden_unix.go` / `hidden_windows.go`) |
| `timer`            | `timer.rs`            |     208  | countdown                                   |
| `stopwatch`        | `stopwatch.rs`        |     168  | count-up                                    |

## Dependency / ordering rationale

Each phase depends only on what came before; nothing circles back. This is the
reverse of the bubbles-go import graph as observed by `go list`:

1. `key`, `cursor` — leaf utilities used by almost everyone.
2. `help` needs `key`; `spinner`/`paginator` are independent display widgets;
   `progress` needs the harmonica spring port for animated mode.
3. `textinput` needs `cursor` + `key`; `textarea` needs `cursor` + `key` +
   `viewport`-like wrapping helpers (but not `viewport`).
4. `viewport` reuses `help`, `key`; pulled in here because phase 5
   components want it.
5. `table` and `list` are the heavy collection components; `list` pulls
   `paginator`, `textinput`, `viewport`, and the fuzzy matcher.
6. `timer`, `stopwatch` — small, tick-driven; deferred so phases 1-5 settle.
7. `filepicker` — uses `key`, optional viewport reuse.
8. Examples + polish.

## Conventions

- `bubbletea_rs::Model` trait: `update(&mut self, msg: Msg) -> Option<Cmd>`.
- Functional options `WithFoo(...)` become consuming-`self` builders
  `.with_foo(...)`. `KeyMap` Go structs become Rust structs with
  `key::Binding` fields and a `Default` impl.
- Re-export each component module flat from `lib.rs`.
- Internal helpers (`harmonica`, `fuzzy`) live under `src/internal/` and
  are `pub(crate)`.
- Clipboard support is feature-gated (`clipboard`), uses `arboard`.
- No edits to sibling crates (`bubbletea-rs`, `lipgloss-rs`); surface gaps
  as separate scoped changes there if found.

## Test posture

- Port the Go `*_test.go` files alongside their components; visual/cell
  equivalence rather than byte-for-byte ANSI parity.
- Hand-ported `harmonica` and `fuzzy` get explicit numeric/string fixtures
  from the Go side so subtle divergences surface fast.

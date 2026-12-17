# Lip Gloss → Rust Port Plan

A port of [Lip Gloss v2](https://charm.land/lipgloss) (`charm.land/lipgloss/v2`)
to Rust, preserving the declarative `Style` API and the layout/composition
primitives while replacing Go-specific machinery (`color.Color` interface,
deferred functions, package-level globals) with idiomatic Rust equivalents.

Source of truth: `../lipgloss` (Go v2; core ~3k LOC, total ~12.4k LOC incl.
subpackages and tests).

## Locked Design Decisions

| Concern | Go | Rust port | Rationale |
|---|---|---|---|
| Color type | `image/color.Color` interface | `Color` enum (`NoColor`/`Basic`/`Indexed`/`Rgb`) | Closed set Lip Gloss actually uses; enables direct SGR encoding and `match`-based degradation. |
| Style props | `props` bitset + parallel value fields | `Option<T>` per field | `None` = unset captures the set/unset distinction `Inherit` needs, with no bit bookkeeping. |
| Builder chaining | value-receiver methods on `Style` | consuming-`self` methods returning `Style` (Clone-able) | Mirrors Go's chaining ergonomics in idiomatic Rust. |
| ANSI / SGR | `github.com/charmbracelet/x/ansi` | hand-ported `ansi` module (`Sgr`, width, strip, truncate, cut, OSC-8) | Tiny subset is enough; avoids a heavy dep and matches `bubbletea-rs`'s approach. |
| Color profile | `github.com/charmbracelet/colorprofile` | ported `ColorProfile` + `detect_profile` + `Color::degrade` | Same heuristics as `bubbletea-rs::color::detect_profile`. |
| Color math | `github.com/lucasb-eyer/go-colorful` | hand-ported sRGB/HSL/HSV/CIELAB in `color.rs` | Only need Lab interpolation + HSV rotation + HSL lightness for what Lip Gloss exposes. |
| Width / graphemes | `displaywidth` + `uniseg` | `unicode-width` + `unicode-segmentation` | Grapheme-aware width, well-maintained. |
| Compositor | `github.com/charmbracelet/ultraviolet` | (Phase 5) hand-ported cell buffer | No direct crate equivalent; reuse ideas from `bubbletea-rs`'s renderer. |
| Transform | `func(string) string` | `Arc<dyn Fn(&str) -> String + Send + Sync>` | `Clone` + thread-safe. |

## Crate Layout

```
lipgloss-rs/
  Cargo.toml
  src/
    lib.rs          # public flat re-exports mirroring `lipgloss.X`
    ansi.rs         # SGR builder, width, strip, truncate, cut, hyperlinks
    color.rs        # Color, parse, SGR encoding, profile, degrade,
                    # alpha/lighten/darken/complementary, blend_1d/2d
    style.rs        # Style: props, get/set/unset, inherit, render pipeline
    border.rs       # Border data + presets + edge sizing/rendering
    position.rs     # Position + place/place_horizontal/place_vertical
    align.rs        # align_text_horizontal / align_text_vertical
    join.rs         # join_horizontal / join_vertical
    whitespace.rs   # whitespace renderer + options
    wrap.rs         # word-wrap preserving ANSI
    size.rs         # width / height / size
    runes.rs        # style_runes
    ranges.rs       # Range + style_ranges
    # planned:
    # cellbuf.rs    # hand-ported cell buffer (Phase 5)
    # canvas.rs     # Canvas (Phase 5)
    # layer.rs      # Layer + Compositor (Phase 5)
    # list/, tree/, table/ subpackages (Phase 6)
  examples/
    simple.rs       # styled bordered box
    borders.rs      # border presets + gradient blend
    layout.rs       # join + place
  docs/
    PORTING_PLAN.md # this file
    API_MAPPING.md  # Go symbol → Rust symbol table (living doc)
```

## Public API Target

```rust
use lipgloss_rs::{border, Color, Style, CENTER, join_horizontal, place,
                  with_whitespace_chars};

let style = Style::new()
    .bold(true)
    .foreground(Color::parse("#FAFAFA"))
    .background(Color::parse("#7D56F4"))
    .padding(&[1, 2])
    .border(border::rounded_border(), &[]);
let card = style.render(&["Hello, kitty"]);

let row = join_horizontal(CENTER, &[&card, &card]);
let placed = place(80, 20, CENTER, CENTER, &row, &[with_whitespace_chars("·")]);
println!("{placed}");
```

Notable shape differences from Go:

- `lipgloss.Color(s)` → `Color::parse(s)` (also `Color::from(&str)`); the
  `lipgloss.Red`, `lipgloss.BrightCyan`, … constants are `color::RED`,
  `color::BRIGHT_CYAN`, …
- Variadic CSS-shorthand setters take slices: `.padding(&[1, 2])`,
  `.border(b, &[])`, `.align(&[CENTER, CENTER])`, etc.
- Border presets are namespaced under `border::` (`border::rounded_border()`).
- Render returns a `String`: `style.render(&["text"])`. `Style` also implements
  `Display`.

## Phases

Each phase is independently compilable and testable. Phases marked **[opus]**
require design judgment; **[sonnet]** are mechanical ports.

### Phase 0 — Scaffolding **[opus]**
`Cargo.toml` (deps: `unicode-width`, `unicode-segmentation`), `lib.rs`
skeleton with public flat re-exports, `flake.nix`, `.gitignore`, planning docs,
`PROJECT.md` from `project_template.md`, `git init` + initial commit.

### Phase 1 — ANSI primitives & color **[opus]**
- `ansi.rs`: `Sgr` (bold/faint/italic/blink/reverse/strikethrough/underline+
  style, fg/bg/underline colors), grapheme-aware `string_width`, `strip`,
  `truncate`, `cut`, `truncate_left`, OSC-8 hyperlinks.
- `color.rs`: `Color` enum, `parse` (hex/ansi/ansi256/packed), SGR encoding,
  16/256 palette → RGB, `ColorProfile` + `detect_profile` + `Color::degrade`,
  `complete`/`light_dark`, alpha/lighten/darken/complementary, `blend_1d`/
  `blend_2d`, sRGB/HSL/HSV/CIELAB math.

### Phase 2 — Layout primitives **[opus for align/wrap, sonnet for rest]**
- `position.rs`, `border.rs` (data + presets + sizing + edge render),
  `size.rs`, `align.rs`, `join.rs`, `whitespace.rs`, `wrap.rs`.

### Phase 3 — Style **[opus]** **[!]**
- `Style` struct with `Option<T>` fields; full builder API
  (attributes/colors/dimensions/align/padding/margins/borders incl. blend/
  max-width-height/tab-width/transform/hyperlink, plus CSS-shorthand).
- Getters and `unset_*`; `inherit` (margins/padding/value not inherited; bg
  also seeds margin bg).
- `render`: tabs → spaces, `\r\n`→`\n`, inline, wrap, per-line SGR (with
  separate "space styler" path), hyperlink, padding, vertical/horizontal
  align, border (incl. per-cell gradient blend), margins, max-width/height
  truncation. `Display` impl.

### Phase 4 — Text utilities **[sonnet]**
- `runes.rs` (`style_runes`), `ranges.rs` (`Range`, `new_range`,
  `style_ranges`). Blending already landed in Phase 1.

### Phase 5 — Compositing (Layer / Canvas) **[opus]**
- Hand-ported `cellbuf` (width-aware `Cell`/`ScreenBuffer`, `render()` to
  ANSI). Reuse ideas from `bubbletea-rs`'s renderer (line-level/cell-level
  diff was needed there; here we only need plain composition + render).
- `Layer` (content, x/y/z, children, bounds), `Canvas` (compose/render),
  `Compositor` (flatten, z-sort, draw, hit test, `get_layer`).

### Phase 6 — Subpackages (list / tree / table) **[opus → sonnet]**
- `tree` first (node + enumerators + renderer).
- `list` builds on `tree` with enumerators (bullet/arabic/roman/alphabet).
- `table` (rows/columns, borders, width/height resizing, style functions).

### Phase 7 — Fidelity, golden tests, examples **[sonnet]**
- Port the Go unit tests as Rust `#[test]`s: `style_test.go`, `align_test.go`,
  `join_test.go`, `borders_test.go`, `color_test.go`, `size_test.go`,
  `ranges_test.go`, `runes_test.go`, `blending_test.go`.
- Golden comparison against `../lipgloss` testdata where SGR choices align.
- Tighten `wrap` (style-reapplication across newlines; preserve interior
  spaces) and optionally add a color-degradation writer.

## Open Questions / Risks

- **Compositor cell buffer**: confirm whether to port `ultraviolet`'s
  `ScreenBuffer` shape or to use a simpler `Vec<Cell>` row-major buffer (the
  latter is easier and sufficient for `Layer`/`Canvas`).
- **Terminal background query** (`terminal.go`): deferred — needs raw-mode
  reader; TUI users get this through `bubbletea-rs`.
- **Wrap fidelity**: Go's `ansi.Wrap` + `WrapWriter` reapply style after every
  hard newline and preserve interior whitespace; ours collapses spaces and
  does not reapply. Tracked for Phase 7.
- **ANSI parity**: byte-for-byte equivalence with Go is not asserted; cell/
  visual equivalence is the target.

## Status Tracking

Progress is reflected in `PROJECT.md` (phase checkboxes) and which phases
compile + pass tests. `API_MAPPING.md` is updated as symbols land.

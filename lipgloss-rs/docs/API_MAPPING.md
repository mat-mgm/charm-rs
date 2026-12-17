# Go → Rust API Mapping

Living table mapping Lip Gloss v2 (Go) symbols to their `lipgloss-rs` equivalents.
Updated as each phase lands. `lipgloss.` is the Go package; `lipgloss_rs::` is this
crate. Internal helpers not part of the public API are omitted.

## Color

| Go | Rust | Notes |
|---|---|---|
| `lipgloss.Color(s string) color.Color` | `Color::parse(s: &str) -> Color` | hex `#RRGGBB`/`#RGB`, ANSI `0`–`15`, ANSI-256 `16`–`255`, packed int |
| `lipgloss.NoColor{}` | `Color::NoColor` | transparent/no-op |
| `lipgloss.RGBColor{R,G,B}` | `Color::Rgb(r, g, b)` | 24-bit truecolor |
| `ansi.IndexedColor` (`ANSIColor`) | `Color::Basic(n)` / `Color::Indexed(n)` | `Basic`: 0–15; `Indexed`: 16–255 |
| `lipgloss.LightDark(isDark)(light, dark)` | `light_dark(is_dark, light, dark) -> Color` | selects color by background darkness |
| `lipgloss.Complete(profile)(ansi, ansi256, tc)` | `complete(profile, ansi, ansi256, truecolor) -> Color` | profile-aware color selection |
| `lipgloss.isDarkColor(c)` | `is_dark_color(c: Color) -> bool` | luminance threshold |
| `lipgloss.Alpha(c, alpha)` | `alpha(c: Color, a: f64) -> Color` | blend toward transparent (black) |
| `lipgloss.Darken(c, pct)` | `darken(c: Color, percent: f64) -> Color` | HSL lightness decrease |
| `lipgloss.Lighten(c, pct)` | `lighten(c: Color, percent: f64) -> Color` | HSL lightness increase |
| `lipgloss.Complementary(c)` | `complementary(c: Color) -> Color` | HSV hue rotate 180° |
| `lipgloss.Blend1D(steps, stops...)` | `blend_1d(steps: usize, stops: &[Color]) -> Vec<Color>` | CIELAB linear interpolation |
| `lipgloss.Blend2D(w, h, angle, stops...)` | `blend_2d(width, height: usize, angle: f64, stops: &[Color]) -> Vec<Color>` | 2-D CIELAB gradient |
| `colorprofile.Profile` | `ColorProfile` enum (`TrueColor`/`Ansi256`/`Ansi`/`NoColor`) | |
| `colorprofile.Detect(out, env)` | `detect_profile() -> ColorProfile` | reads `NO_COLOR`, `COLORTERM`, `TERM_PROGRAM`, `TERM` |
| `c.Convert(profile)` | `Color::degrade(profile) -> Color` | degrades to profile capabilities |

## Style — construction

| Go | Rust | Notes |
|---|---|---|
| `lipgloss.NewStyle()` | `Style::new()` | |
| `s.SetString(strs...)` | `s.set_string(strs: &[&str])` | variadic → slice |
| `s.Value()` | `s.value() -> &str` | |
| `s.Copy()` | `s.clone()` | `Style` derives `Clone` |
| `s.String()` | `format!("{}", s)` | `Style` implements `Display` |
| `s.Render(strs...)` | `s.render(strs: &[&str]) -> String` | variadic → slice |
| `s.Inherit(i)` | `s.inherit(i: &Style)` | |

## Style — setters (attributes)

| Go | Rust | Notes |
|---|---|---|
| `s.Bold(v)` | `s.bold(v: bool)` | |
| `s.Italic(v)` | `s.italic(v: bool)` | |
| `s.Underline(v)` | `s.underline(v: bool)` | |
| `s.UnderlineStyle(u)` | `s.underline_style(u: Underline)` | |
| `s.UnderlineColor(c)` | `s.underline_color(c: Color)` | |
| `s.Strikethrough(v)` | `s.strikethrough(v: bool)` | |
| `s.Reverse(v)` | `s.reverse(v: bool)` | |
| `s.Blink(v)` | `s.blink(v: bool)` | |
| `s.Faint(v)` | `s.faint(v: bool)` | |
| `s.UnderlineSpaces(v)` | `s.underline_spaces(v: bool)` | |
| `s.StrikethroughSpaces(v)` | `s.strikethrough_spaces(v: bool)` | |
| `s.ColorWhitespace(v)` | `s.color_whitespace(v: bool)` | |
| `s.Inline(v)` | `s.inline(v: bool)` | |

## Style — setters (colors, dimensions, align)

| Go | Rust | Notes |
|---|---|---|
| `s.Foreground(c)` | `s.foreground(c: Color)` | |
| `s.Background(c)` | `s.background(c: Color)` | |
| `s.Width(i)` | `s.width(i: i32)` | |
| `s.Height(i)` | `s.height(i: i32)` | |
| `s.MaxWidth(n)` | `s.max_width(n: i32)` | |
| `s.MaxHeight(n)` | `s.max_height(n: i32)` | |
| `s.TabWidth(n)` | `s.tab_width(n: i32)` | `-1` = `NO_TAB_CONVERSION` |
| `s.Align(p...)` | `s.align(p: &[Position])` | variadic → slice |
| `s.AlignHorizontal(p)` | `s.align_horizontal(p: Position)` | |
| `s.AlignVertical(p)` | `s.align_vertical(p: Position)` | |

## Style — setters (padding / margin)

| Go | Rust | Notes |
|---|---|---|
| `s.Padding(i...)` | `s.padding(sides: &[i32])` | CSS-shorthand: 1/2/4 values |
| `s.PaddingTop(i)` | `s.padding_top(i: i32)` | |
| `s.PaddingRight(i)` | `s.padding_right(i: i32)` | |
| `s.PaddingBottom(i)` | `s.padding_bottom(i: i32)` | |
| `s.PaddingLeft(i)` | `s.padding_left(i: i32)` | |
| `s.PaddingChar(r)` | `s.padding_char(r: char)` | |
| `s.Margin(i...)` | `s.margin(sides: &[i32])` | CSS-shorthand: 1/2/4 values |
| `s.MarginTop(i)` | `s.margin_top(i: i32)` | |
| `s.MarginRight(i)` | `s.margin_right(i: i32)` | |
| `s.MarginBottom(i)` | `s.margin_bottom(i: i32)` | |
| `s.MarginLeft(i)` | `s.margin_left(i: i32)` | |
| `s.MarginBackground(c)` | `s.margin_background(c: Color)` | |
| `s.MarginChar(r)` | `s.margin_char(r: char)` | |

## Style — setters (borders)

| Go | Rust | Notes |
|---|---|---|
| `s.Border(b, sides...)` | `s.border(b: Border, sides: &[bool])` | variadic → slice |
| `s.BorderStyle(b)` | `s.border_style(b: Border)` | |
| `s.BorderTop(v)` | `s.border_top(v: bool)` | |
| `s.BorderRight(v)` | `s.border_right(v: bool)` | |
| `s.BorderBottom(v)` | `s.border_bottom(v: bool)` | |
| `s.BorderLeft(v)` | `s.border_left(v: bool)` | |
| `s.BorderForeground(c...)` | `s.border_foreground(c: &[Color])` | variadic → slice |
| `s.BorderTopForeground(c)` | `s.border_top_foreground(c: Color)` | |
| `s.BorderRightForeground(c)` | `s.border_right_foreground(c: Color)` | |
| `s.BorderBottomForeground(c)` | `s.border_bottom_foreground(c: Color)` | |
| `s.BorderLeftForeground(c)` | `s.border_left_foreground(c: Color)` | |
| `s.BorderForegroundBlend(c...)` | `s.border_foreground_blend(c: &[Color])` | gradient blend |
| `s.BorderForegroundBlendOffset(v)` | `s.border_foreground_blend_offset(v: i32)` | |
| `s.BorderBackground(c...)` | `s.border_background(c: &[Color])` | variadic → slice |
| `s.BorderTopBackground(c)` | `s.border_top_background(c: Color)` | |
| `s.BorderRightBackground(c)` | `s.border_right_background(c: Color)` | |
| `s.BorderBottomBackground(c)` | `s.border_bottom_background(c: Color)` | |
| `s.BorderLeftBackground(c)` | `s.border_left_background(c: Color)` | |

## Style — setters (misc)

| Go | Rust | Notes |
|---|---|---|
| `s.Transform(fn func(string) string)` | `s.transform(f: impl Fn(&str) -> String + Send + Sync + 'static)` | stored as `Arc<dyn Fn>` |
| `s.Hyperlink(link, params...)` | `s.hyperlink(link: &str, params: &[&str])` | OSC-8 |

## Style — getters

| Go | Rust | Notes |
|---|---|---|
| `s.GetBold()` | `s.get_bold() -> bool` | |
| `s.GetItalic()` | `s.get_italic() -> bool` | |
| `s.GetUnderline()` | `s.get_underline() -> bool` | |
| `s.GetStrikethrough()` | `s.get_strikethrough() -> bool` | |
| `s.GetReverse()` | `s.get_reverse() -> bool` | |
| `s.GetBlink()` | `s.get_blink() -> bool` | |
| `s.GetFaint()` | `s.get_faint() -> bool` | |
| `s.GetForeground()` | `s.get_foreground() -> Color` | |
| `s.GetBackground()` | `s.get_background() -> Color` | |
| `s.GetWidth()` | `s.get_width() -> i32` | |
| `s.GetHeight()` | `s.get_height() -> i32` | |
| `s.GetPadding()` | `s.get_padding() -> (i32, i32, i32, i32)` | top, right, bottom, left |
| `s.GetMargin()` | `s.get_margin() -> (i32, i32, i32, i32)` | top, right, bottom, left |
| `s.GetHorizontalPadding()` | `s.get_horizontal_padding() -> i32` | |
| `s.GetVerticalPadding()` | `s.get_vertical_padding() -> i32` | |
| `s.GetHorizontalMargins()` | `s.get_horizontal_margins() -> i32` | |
| `s.GetVerticalMargins()` | `s.get_vertical_margins() -> i32` | |
| `s.GetAlignHorizontal()` | `s.get_align_horizontal() -> Position` | |
| `s.GetAlignVertical()` | `s.get_align_vertical() -> Position` | |
| `s.GetBorderStyle()` | `s.get_border_style() -> Border` | |
| `s.GetTabWidth()` | `s.get_tab_width() -> i32` | |
| `s.GetInline()` | `s.get_inline() -> bool` | |
| `s.GetMaxWidth()` | `s.get_max_width() -> i32` | |
| `s.GetMaxHeight()` | `s.get_max_height() -> i32` | |
| `s.GetHyperlink()` | `s.get_hyperlink() -> (String, String)` | link, params |
| `s.GetHorizontalFrameSize()` | `s.get_horizontal_frame_size() -> i32` | padding + border |
| `s.GetVerticalFrameSize()` | `s.get_vertical_frame_size() -> i32` | padding + border |
| `s.GetFrameSize()` | `s.get_frame_size() -> (i32, i32)` | horizontal, vertical |

## Style — unset

| Go | Rust | Notes |
|---|---|---|
| `s.UnsetBold()` | `s.unset_bold()` | |
| `s.UnsetForeground()` | `s.unset_foreground()` | |
| `s.UnsetBackground()` | `s.unset_background()` | |
| `s.UnsetWidth()` | `s.unset_width()` | |
| `s.UnsetHeight()` | `s.unset_height()` | |
| `s.UnsetPadding()` | `s.unset_padding()` | clears all four sides |
| `s.UnsetPaddingTop()` etc. | _(not yet ported)_ | Phase 7 |
| `s.UnsetMargins()` (all sides) | `s.unset_margins()` | clears all four sides |
| `s.UnsetMarginTop()` etc. | _(not yet ported)_ | Phase 7 |
| `s.UnsetBorderStyle()` | `s.unset_border_style()` | |
| `s.UnsetInline()` | _(not yet ported)_ | Phase 7 |
| `s.UnsetMaxWidth()` | _(not yet ported)_ | Phase 7 |
| `s.UnsetMaxHeight()` | _(not yet ported)_ | Phase 7 |
| `s.UnsetTabWidth()` | _(not yet ported)_ | Phase 7 |
| `s.UnsetTransform()` | _(not yet ported)_ | Phase 7 |
| `s.UnsetHyperlink()` | _(not yet ported)_ | Phase 7 |
| `s.UnsetString()` | _(not yet ported)_ | Phase 7 |

## Border

| Go | Rust | Notes |
|---|---|---|
| `lipgloss.Border` struct | `Border` struct | |
| `lipgloss.NormalBorder()` | `border::normal_border()` | |
| `lipgloss.RoundedBorder()` | `border::rounded_border()` | |
| `lipgloss.BlockBorder()` | `border::block_border()` | |
| `lipgloss.ThickBorder()` | `border::thick_border()` | |
| `lipgloss.DoubleBorder()` | `border::double_border()` | |
| `lipgloss.HiddenBorder()` | `border::hidden_border()` | |
| `lipgloss.MarkdownBorder()` | `border::markdown_border()` | |
| `lipgloss.ASCIIBorder()` | `border::ascii_border()` | |
| `lipgloss.OuterHalfBlockBorder()` | `border::outer_half_block_border()` | |
| `lipgloss.InnerHalfBlockBorder()` | `border::inner_half_block_border()` | |
| `b.GetTopSize()` | `b.top_size() -> i32` | |
| `b.GetRightSize()` | `b.right_size() -> i32` | |
| `b.GetBottomSize()` | `b.bottom_size() -> i32` | |
| `b.GetLeftSize()` | `b.left_size() -> i32` | |

## Position & placement

| Go | Rust | Notes |
|---|---|---|
| `lipgloss.Position` | `Position(f64)` | newtype; same float semantics |
| `lipgloss.Left` / `Center` / `Right` / `Top` / `Bottom` | `LEFT` / `CENTER` / `RIGHT` / `TOP` / `BOTTOM` | |
| `lipgloss.Place(w, h, h, v, s, opts...)` | `place(w, h, h_pos, v_pos, s, opts: &[WhitespaceOption])` | |
| `lipgloss.PlaceHorizontal(w, pos, s, opts...)` | `place_horizontal(w, pos, s, opts)` | |
| `lipgloss.PlaceVertical(h, pos, s, opts...)` | `place_vertical(h, pos, s, opts)` | |
| `lipgloss.WithWhitespaceStyle(s)` | `with_whitespace_style(s: Style)` | |
| `lipgloss.WithWhitespaceChars(s)` | `with_whitespace_chars(s: &str)` | |

## Layout helpers

| Go | Rust | Notes |
|---|---|---|
| `lipgloss.JoinHorizontal(pos, strs...)` | `join_horizontal(pos: Position, strs: &[&str])` | variadic → slice |
| `lipgloss.JoinVertical(pos, strs...)` | `join_vertical(pos: Position, strs: &[&str])` | variadic → slice |
| `lipgloss.Width(s)` | `width(s: &str) -> usize` | |
| `lipgloss.Height(s)` | `height(s: &str) -> usize` | |
| `lipgloss.Size(s)` | `size(s: &str) -> (usize, usize)` | |
| `lipgloss.Wrap(s, w, bp)` | `wrap(s: &str, width: usize, breakpoints: &str) -> String` | |

## Text utilities

| Go | Rust | Notes |
|---|---|---|
| `lipgloss.StyleRunes(s, idx, matched, unmatched)` | `style_runes(s, indices: &[usize], matched, unmatched: &Style)` | |
| `lipgloss.NewRange(start, end, style)` | `new_range(start, end: usize, style: Style) -> Range` | |
| `lipgloss.StyleRanges(s, ranges...)` | `style_ranges(s: &str, ranges: &[Range]) -> String` | variadic → slice |

## Not yet ported (planned phase)

| Go | Planned phase | Notes |
|---|---|---|
| `lipgloss.NewCanvas` / `Canvas` / `Layer` / `Compositor` | Phase 5 | cell-buffer compositor |
| `lipgloss/list` subpackage | Phase 6 | |
| `lipgloss/tree` subpackage | Phase 6 | |
| `lipgloss/table` subpackage | Phase 6 | |
| `lipgloss.BackgroundColor` / `HasDarkBackground` | Phase 7 (optional) | needs TTY raw-mode reader |
| Remaining `Unset*` methods | Phase 7 | |

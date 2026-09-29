//! The `Style` type: a set of rendering rules. Port of `style.go`, `set.go`,
//! `get.go`, and `unset.go`.
//!
//! Unlike Go's `props` bitset, each property is an `Option`: `None` means
//! "unset" (and `unset_*` returns it to that state), which preserves the
//! set/unset distinction used by [`Style::inherit`] and by defaults such as
//! `color_whitespace` (true) and `tab_width` (4).

use std::sync::Arc;

use crate::align::{align_text_horizontal, align_text_vertical};
use crate::ansi::{self, Sgr, Underline};
use crate::border::{self, Border};
use crate::color::Color;
use crate::position::{Position, LEFT, TOP};
use crate::wrap::wrap;

const TAB_WIDTH_DEFAULT: i32 = 4;
/// Non-breaking space rune (` `).
pub const NBSP: char = '\u{00A0}';
/// Pass to [`Style::tab_width`] to disable tab→space conversion.
pub const NO_TAB_CONVERSION: i32 = -1;

type TransformFn = Arc<dyn Fn(&str) -> String + Send + Sync>;

/// A set of rules describing how to render a string. Construct with
/// [`Style::new`] and chain builder methods. Cheap to clone.
#[derive(Clone, Default)]
pub struct Style {
    value: String,
    link: Option<String>,
    link_params: Option<String>,

    bold: Option<bool>,
    italic: Option<bool>,
    strikethrough: Option<bool>,
    reverse: Option<bool>,
    blink: Option<bool>,
    faint: Option<bool>,
    underline_spaces: Option<bool>,
    strikethrough_spaces: Option<bool>,
    color_whitespace: Option<bool>,
    inline: Option<bool>,

    underline_style: Option<Underline>,
    fg: Option<Color>,
    bg: Option<Color>,
    ul_color: Option<Color>,

    width: Option<i32>,
    height: Option<i32>,
    align_h: Option<Position>,
    align_v: Option<Position>,

    padding_top: Option<i32>,
    padding_right: Option<i32>,
    padding_bottom: Option<i32>,
    padding_left: Option<i32>,
    padding_char: Option<char>,

    margin_top: Option<i32>,
    margin_right: Option<i32>,
    margin_bottom: Option<i32>,
    margin_left: Option<i32>,
    margin_bg: Option<Color>,
    margin_char: Option<char>,

    border_style: Option<Border>,
    border_top: Option<bool>,
    border_right: Option<bool>,
    border_bottom: Option<bool>,
    border_left: Option<bool>,
    border_top_fg: Option<Color>,
    border_right_fg: Option<Color>,
    border_bottom_fg: Option<Color>,
    border_left_fg: Option<Color>,
    border_blend_fg: Option<Vec<Color>>,
    border_blend_offset: Option<i32>,
    border_top_bg: Option<Color>,
    border_right_bg: Option<Color>,
    border_bottom_bg: Option<Color>,
    border_left_bg: Option<Color>,

    max_width: Option<i32>,
    max_height: Option<i32>,
    tab_width: Option<i32>,

    transform: Option<TransformFn>,
}

fn which_sides_i32(v: &[i32]) -> Option<(i32, i32, i32, i32)> {
    match v.len() {
        1 => Some((v[0], v[0], v[0], v[0])),
        2 => Some((v[0], v[1], v[0], v[1])),
        3 => Some((v[0], v[1], v[2], v[1])),
        4 => Some((v[0], v[1], v[2], v[3])),
        _ => None,
    }
}

fn which_sides_bool(v: &[bool]) -> Option<(bool, bool, bool, bool)> {
    match v.len() {
        1 => Some((v[0], v[0], v[0], v[0])),
        2 => Some((v[0], v[1], v[0], v[1])),
        3 => Some((v[0], v[1], v[2], v[1])),
        4 => Some((v[0], v[1], v[2], v[3])),
        _ => None,
    }
}

fn which_sides_color(v: &[Color]) -> Option<(Color, Color, Color, Color)> {
    match v.len() {
        1 => Some((v[0], v[0], v[0], v[0])),
        2 => Some((v[0], v[1], v[0], v[1])),
        3 => Some((v[0], v[1], v[2], v[1])),
        4 => Some((v[0], v[1], v[2], v[3])),
        _ => None,
    }
}

impl Style {
    /// Returns a new, empty style. Port of `lipgloss.NewStyle`.
    pub fn new() -> Style {
        Style::default()
    }

    // --- value / string -----------------------------------------------------

    /// Sets the underlying string value (joined with spaces). Port of `SetString`.
    pub fn set_string(mut self, strs: &[&str]) -> Style {
        self.value = strs.join(" ");
        self
    }

    /// Returns the underlying string value. Port of `Value`.
    pub fn value(&self) -> &str {
        &self.value
    }

    // --- boolean attributes --------------------------------------------------

    pub fn bold(mut self, v: bool) -> Style {
        self.bold = Some(v);
        self
    }
    pub fn italic(mut self, v: bool) -> Style {
        self.italic = Some(v);
        self
    }
    pub fn strikethrough(mut self, v: bool) -> Style {
        self.strikethrough = Some(v);
        self
    }
    pub fn reverse(mut self, v: bool) -> Style {
        self.reverse = Some(v);
        self
    }
    pub fn blink(mut self, v: bool) -> Style {
        self.blink = Some(v);
        self
    }
    pub fn faint(mut self, v: bool) -> Style {
        self.faint = Some(v);
        self
    }
    pub fn underline(self, v: bool) -> Style {
        if v {
            self.underline_style(Underline::Single)
        } else {
            self.underline_style(Underline::None)
        }
    }
    pub fn underline_style(mut self, u: Underline) -> Style {
        self.underline_style = Some(u);
        self
    }
    pub fn underline_spaces(mut self, v: bool) -> Style {
        self.underline_spaces = Some(v);
        self
    }
    pub fn strikethrough_spaces(mut self, v: bool) -> Style {
        self.strikethrough_spaces = Some(v);
        self
    }
    pub fn color_whitespace(mut self, v: bool) -> Style {
        self.color_whitespace = Some(v);
        self
    }
    pub fn inline(mut self, v: bool) -> Style {
        self.inline = Some(v);
        self
    }

    // --- colors --------------------------------------------------------------

    pub fn foreground(mut self, c: Color) -> Style {
        self.fg = Some(c);
        self
    }
    pub fn background(mut self, c: Color) -> Style {
        self.bg = Some(c);
        self
    }
    pub fn underline_color(mut self, c: Color) -> Style {
        self.ul_color = Some(c);
        self
    }

    // --- dimensions ----------------------------------------------------------

    pub fn width(mut self, i: i32) -> Style {
        self.width = Some(i.max(0));
        self
    }
    pub fn height(mut self, i: i32) -> Style {
        self.height = Some(i.max(0));
        self
    }
    pub fn max_width(mut self, i: i32) -> Style {
        self.max_width = Some(i.max(0));
        self
    }
    pub fn max_height(mut self, i: i32) -> Style {
        self.max_height = Some(i.max(0));
        self
    }
    pub fn tab_width(mut self, n: i32) -> Style {
        self.tab_width = Some(if n <= -1 { -1 } else { n });
        self
    }

    // --- alignment -----------------------------------------------------------

    /// Sets horizontal (and optionally vertical) alignment. Port of `Align`.
    pub fn align(mut self, p: &[Position]) -> Style {
        if !p.is_empty() {
            self.align_h = Some(p[0]);
        }
        if p.len() > 1 {
            self.align_v = Some(p[1]);
        }
        self
    }
    pub fn align_horizontal(mut self, p: Position) -> Style {
        self.align_h = Some(p);
        self
    }
    pub fn align_vertical(mut self, p: Position) -> Style {
        self.align_v = Some(p);
        self
    }

    // --- padding -------------------------------------------------------------

    /// CSS-shorthand padding (1–4 values). Port of `Padding`.
    pub fn padding(mut self, sides: &[i32]) -> Style {
        if let Some((t, r, b, l)) = which_sides_i32(sides) {
            self.padding_top = Some(t.max(0));
            self.padding_right = Some(r.max(0));
            self.padding_bottom = Some(b.max(0));
            self.padding_left = Some(l.max(0));
        }
        self
    }
    pub fn padding_top(mut self, i: i32) -> Style {
        self.padding_top = Some(i.max(0));
        self
    }
    pub fn padding_right(mut self, i: i32) -> Style {
        self.padding_right = Some(i.max(0));
        self
    }
    pub fn padding_bottom(mut self, i: i32) -> Style {
        self.padding_bottom = Some(i.max(0));
        self
    }
    pub fn padding_left(mut self, i: i32) -> Style {
        self.padding_left = Some(i.max(0));
        self
    }
    pub fn padding_char(mut self, r: char) -> Style {
        self.padding_char = Some(r);
        self
    }

    // --- margins -------------------------------------------------------------

    /// CSS-shorthand margin (1–4 values). Port of `Margin`.
    pub fn margin(mut self, sides: &[i32]) -> Style {
        if let Some((t, r, b, l)) = which_sides_i32(sides) {
            self.margin_top = Some(t.max(0));
            self.margin_right = Some(r.max(0));
            self.margin_bottom = Some(b.max(0));
            self.margin_left = Some(l.max(0));
        }
        self
    }
    pub fn margin_top(mut self, i: i32) -> Style {
        self.margin_top = Some(i.max(0));
        self
    }
    pub fn margin_right(mut self, i: i32) -> Style {
        self.margin_right = Some(i.max(0));
        self
    }
    pub fn margin_bottom(mut self, i: i32) -> Style {
        self.margin_bottom = Some(i.max(0));
        self
    }
    pub fn margin_left(mut self, i: i32) -> Style {
        self.margin_left = Some(i.max(0));
        self
    }
    pub fn margin_background(mut self, c: Color) -> Style {
        self.margin_bg = Some(c);
        self
    }
    pub fn margin_char(mut self, r: char) -> Style {
        self.margin_char = Some(r);
        self
    }

    // --- borders -------------------------------------------------------------

    /// Sets the border style and which sides to draw (CSS-shorthand). With no
    /// sides given, all sides are drawn. Port of `Border`.
    pub fn border(mut self, b: Border, sides: &[bool]) -> Style {
        self.border_style = Some(b);
        let (t, r, bo, l) = which_sides_bool(sides).unwrap_or((true, true, true, true));
        self.border_top = Some(t);
        self.border_right = Some(r);
        self.border_bottom = Some(bo);
        self.border_left = Some(l);
        self
    }
    pub fn border_style(mut self, b: Border) -> Style {
        self.border_style = Some(b);
        self
    }
    pub fn border_top(mut self, v: bool) -> Style {
        self.border_top = Some(v);
        self
    }
    pub fn border_right(mut self, v: bool) -> Style {
        self.border_right = Some(v);
        self
    }
    pub fn border_bottom(mut self, v: bool) -> Style {
        self.border_bottom = Some(v);
        self
    }
    pub fn border_left(mut self, v: bool) -> Style {
        self.border_left = Some(v);
        self
    }
    pub fn border_foreground(mut self, c: &[Color]) -> Style {
        if let Some((t, r, b, l)) = which_sides_color(c) {
            self.border_top_fg = Some(t);
            self.border_right_fg = Some(r);
            self.border_bottom_fg = Some(b);
            self.border_left_fg = Some(l);
        }
        self
    }
    pub fn border_top_foreground(mut self, c: Color) -> Style {
        self.border_top_fg = Some(c);
        self
    }
    pub fn border_right_foreground(mut self, c: Color) -> Style {
        self.border_right_fg = Some(c);
        self
    }
    pub fn border_bottom_foreground(mut self, c: Color) -> Style {
        self.border_bottom_fg = Some(c);
        self
    }
    pub fn border_left_foreground(mut self, c: Color) -> Style {
        self.border_left_fg = Some(c);
        self
    }
    pub fn border_foreground_blend(mut self, c: &[Color]) -> Style {
        if c.is_empty() {
            return self;
        }
        if c.len() == 1 {
            return self.border_foreground(c);
        }
        self.border_blend_fg = Some(c.to_vec());
        self
    }
    pub fn border_foreground_blend_offset(mut self, v: i32) -> Style {
        self.border_blend_offset = Some(v);
        self
    }
    pub fn border_background(mut self, c: &[Color]) -> Style {
        if let Some((t, r, b, l)) = which_sides_color(c) {
            self.border_top_bg = Some(t);
            self.border_right_bg = Some(r);
            self.border_bottom_bg = Some(b);
            self.border_left_bg = Some(l);
        }
        self
    }
    pub fn border_top_background(mut self, c: Color) -> Style {
        self.border_top_bg = Some(c);
        self
    }
    pub fn border_right_background(mut self, c: Color) -> Style {
        self.border_right_bg = Some(c);
        self
    }
    pub fn border_bottom_background(mut self, c: Color) -> Style {
        self.border_bottom_bg = Some(c);
        self
    }
    pub fn border_left_background(mut self, c: Color) -> Style {
        self.border_left_bg = Some(c);
        self
    }

    // --- transform / hyperlink ----------------------------------------------

    pub fn transform<F: Fn(&str) -> String + Send + Sync + 'static>(mut self, f: F) -> Style {
        self.transform = Some(Arc::new(f));
        self
    }
    pub fn hyperlink(mut self, link: &str, params: &[&str]) -> Style {
        self.link = Some(link.to_string());
        if !params.is_empty() {
            self.link_params = Some(params.join(":"));
        }
        self
    }

    // --- getters -------------------------------------------------------------

    pub fn get_bold(&self) -> bool {
        self.bold.unwrap_or(false)
    }
    pub fn get_italic(&self) -> bool {
        self.italic.unwrap_or(false)
    }
    pub fn get_underline(&self) -> bool {
        matches!(self.underline_style, Some(u) if u != Underline::None)
    }
    pub fn get_strikethrough(&self) -> bool {
        self.strikethrough.unwrap_or(false)
    }
    pub fn get_reverse(&self) -> bool {
        self.reverse.unwrap_or(false)
    }
    pub fn get_blink(&self) -> bool {
        self.blink.unwrap_or(false)
    }
    pub fn get_faint(&self) -> bool {
        self.faint.unwrap_or(false)
    }
    pub fn get_foreground(&self) -> Color {
        self.fg.unwrap_or(Color::NoColor)
    }
    pub fn get_background(&self) -> Color {
        self.bg.unwrap_or(Color::NoColor)
    }
    pub fn get_width(&self) -> i32 {
        self.width.unwrap_or(0)
    }
    pub fn get_height(&self) -> i32 {
        self.height.unwrap_or(0)
    }
    pub fn get_padding(&self) -> (i32, i32, i32, i32) {
        (
            self.padding_top.unwrap_or(0),
            self.padding_right.unwrap_or(0),
            self.padding_bottom.unwrap_or(0),
            self.padding_left.unwrap_or(0),
        )
    }
    pub fn get_margin(&self) -> (i32, i32, i32, i32) {
        (
            self.margin_top.unwrap_or(0),
            self.margin_right.unwrap_or(0),
            self.margin_bottom.unwrap_or(0),
            self.margin_left.unwrap_or(0),
        )
    }
    pub fn get_horizontal_padding(&self) -> i32 {
        self.padding_left.unwrap_or(0) + self.padding_right.unwrap_or(0)
    }
    pub fn get_vertical_padding(&self) -> i32 {
        self.padding_top.unwrap_or(0) + self.padding_bottom.unwrap_or(0)
    }
    pub fn get_horizontal_margins(&self) -> i32 {
        self.margin_left.unwrap_or(0) + self.margin_right.unwrap_or(0)
    }
    pub fn get_vertical_margins(&self) -> i32 {
        self.margin_top.unwrap_or(0) + self.margin_bottom.unwrap_or(0)
    }
    pub fn get_align_horizontal(&self) -> Position {
        self.align_h.unwrap_or(LEFT)
    }
    pub fn get_align_vertical(&self) -> Position {
        self.align_v.unwrap_or(TOP)
    }
    pub fn get_border_style(&self) -> Border {
        self.border_style.clone().unwrap_or_else(border::no_border)
    }
    pub fn get_tab_width(&self) -> i32 {
        self.tab_width.unwrap_or(TAB_WIDTH_DEFAULT)
    }
    pub fn get_inline(&self) -> bool {
        self.inline.unwrap_or(false)
    }
    pub fn get_max_width(&self) -> i32 {
        self.max_width.unwrap_or(0)
    }
    pub fn get_max_height(&self) -> i32 {
        self.max_height.unwrap_or(0)
    }
    pub fn get_hyperlink(&self) -> (String, String) {
        (
            self.link.clone().unwrap_or_default(),
            self.link_params.clone().unwrap_or_default(),
        )
    }

    /// Sum of horizontal margins, padding, and border widths. Port of
    /// `GetHorizontalFrameSize`.
    pub fn get_horizontal_frame_size(&self) -> i32 {
        self.get_horizontal_margins()
            + self.get_horizontal_padding()
            + self.horizontal_border_size()
    }
    /// Sum of vertical margins, padding, and border widths.
    pub fn get_vertical_frame_size(&self) -> i32 {
        self.get_vertical_margins() + self.get_vertical_padding() + self.vertical_border_size()
    }
    /// Both frame sizes. Port of `GetFrameSize`.
    pub fn get_frame_size(&self) -> (i32, i32) {
        (
            self.get_horizontal_frame_size(),
            self.get_vertical_frame_size(),
        )
    }

    // --- individual margin/padding/border getters ----------------------------

    pub fn get_margin_top(&self) -> i32 {
        self.margin_top.unwrap_or(0)
    }
    pub fn get_margin_right(&self) -> i32 {
        self.margin_right.unwrap_or(0)
    }
    pub fn get_margin_bottom(&self) -> i32 {
        self.margin_bottom.unwrap_or(0)
    }
    pub fn get_margin_left(&self) -> i32 {
        self.margin_left.unwrap_or(0)
    }

    pub fn get_padding_top(&self) -> i32 {
        self.padding_top.unwrap_or(0)
    }
    pub fn get_padding_right(&self) -> i32 {
        self.padding_right.unwrap_or(0)
    }
    pub fn get_padding_bottom(&self) -> i32 {
        self.padding_bottom.unwrap_or(0)
    }
    pub fn get_padding_left(&self) -> i32 {
        self.padding_left.unwrap_or(0)
    }
    pub fn get_padding_char(&self) -> char {
        self.padding_char.unwrap_or(' ')
    }

    pub fn get_border_top(&self) -> bool {
        self.border_top.unwrap_or(false)
    }
    pub fn get_border_right(&self) -> bool {
        self.border_right.unwrap_or(false)
    }
    pub fn get_border_bottom(&self) -> bool {
        self.border_bottom.unwrap_or(false)
    }
    pub fn get_border_left(&self) -> bool {
        self.border_left.unwrap_or(false)
    }

    pub fn get_underline_spaces(&self) -> bool {
        self.underline_spaces.unwrap_or(false)
    }
    pub fn get_strikethrough_spaces(&self) -> bool {
        self.strikethrough_spaces.unwrap_or(false)
    }
    pub fn get_underline_color(&self) -> Color {
        self.ul_color.unwrap_or(Color::NoColor)
    }

    // --- unset ---------------------------------------------------------------

    pub fn unset_bold(mut self) -> Style {
        self.bold = None;
        self
    }
    pub fn unset_italic(mut self) -> Style {
        self.italic = None;
        self
    }
    pub fn unset_underline(mut self) -> Style {
        self.underline_style = None;
        self
    }
    pub fn unset_underline_spaces(mut self) -> Style {
        self.underline_spaces = None;
        self
    }
    pub fn unset_strikethrough(mut self) -> Style {
        self.strikethrough = None;
        self
    }
    pub fn unset_strikethrough_spaces(mut self) -> Style {
        self.strikethrough_spaces = None;
        self
    }
    pub fn unset_reverse(mut self) -> Style {
        self.reverse = None;
        self
    }
    pub fn unset_blink(mut self) -> Style {
        self.blink = None;
        self
    }
    pub fn unset_faint(mut self) -> Style {
        self.faint = None;
        self
    }
    pub fn unset_inline(mut self) -> Style {
        self.inline = None;
        self
    }
    pub fn unset_foreground(mut self) -> Style {
        self.fg = None;
        self
    }
    pub fn unset_background(mut self) -> Style {
        self.bg = None;
        self
    }
    pub fn unset_width(mut self) -> Style {
        self.width = None;
        self
    }
    pub fn unset_height(mut self) -> Style {
        self.height = None;
        self
    }
    pub fn unset_padding(mut self) -> Style {
        self.padding_top = None;
        self.padding_right = None;
        self.padding_bottom = None;
        self.padding_left = None;
        self
    }
    pub fn unset_padding_top(mut self) -> Style {
        self.padding_top = None;
        self
    }
    pub fn unset_padding_right(mut self) -> Style {
        self.padding_right = None;
        self
    }
    pub fn unset_padding_bottom(mut self) -> Style {
        self.padding_bottom = None;
        self
    }
    pub fn unset_padding_left(mut self) -> Style {
        self.padding_left = None;
        self
    }
    pub fn unset_padding_char(mut self) -> Style {
        self.padding_char = None;
        self
    }
    pub fn unset_margins(mut self) -> Style {
        self.margin_top = None;
        self.margin_right = None;
        self.margin_bottom = None;
        self.margin_left = None;
        self
    }
    pub fn unset_margin_top(mut self) -> Style {
        self.margin_top = None;
        self
    }
    pub fn unset_margin_right(mut self) -> Style {
        self.margin_right = None;
        self
    }
    pub fn unset_margin_bottom(mut self) -> Style {
        self.margin_bottom = None;
        self
    }
    pub fn unset_margin_left(mut self) -> Style {
        self.margin_left = None;
        self
    }
    pub fn unset_border_style(mut self) -> Style {
        self.border_style = None;
        self
    }
    pub fn unset_border_top(mut self) -> Style {
        self.border_top = None;
        self
    }
    pub fn unset_border_right(mut self) -> Style {
        self.border_right = None;
        self
    }
    pub fn unset_border_bottom(mut self) -> Style {
        self.border_bottom = None;
        self
    }
    pub fn unset_border_left(mut self) -> Style {
        self.border_left = None;
        self
    }
    pub fn unset_tab_width(mut self) -> Style {
        self.tab_width = None;
        self
    }
    pub fn unset_hyperlink(mut self) -> Style {
        self.link = None;
        self.link_params = None;
        self
    }

    // --- inherit -------------------------------------------------------------

    /// Copies explicitly-set values from `i` that are not already set on
    /// `self`. Margins, padding, and the string value are not inherited; a
    /// background color also seeds the margin background. Port of `Inherit`.
    pub fn inherit(mut self, i: &Style) -> Style {
        macro_rules! inherit_field {
            ($f:ident) => {
                if self.$f.is_none() {
                    if let Some(v) = i.$f.clone() {
                        self.$f = Some(v);
                    }
                }
            };
        }
        inherit_field!(bold);
        inherit_field!(italic);
        inherit_field!(strikethrough);
        inherit_field!(reverse);
        inherit_field!(blink);
        inherit_field!(faint);
        inherit_field!(underline_spaces);
        inherit_field!(strikethrough_spaces);
        inherit_field!(color_whitespace);
        inherit_field!(inline);
        inherit_field!(underline_style);
        inherit_field!(fg);
        inherit_field!(ul_color);
        // Background also seeds the margin background.
        if self.bg.is_none() {
            if let Some(v) = i.bg {
                self.bg = Some(v);
                if self.margin_bg.is_none() {
                    self.margin_bg = Some(v);
                }
            }
        }
        inherit_field!(width);
        inherit_field!(height);
        inherit_field!(align_h);
        inherit_field!(align_v);
        inherit_field!(border_style);
        inherit_field!(border_top);
        inherit_field!(border_right);
        inherit_field!(border_bottom);
        inherit_field!(border_left);
        inherit_field!(border_top_fg);
        inherit_field!(border_right_fg);
        inherit_field!(border_bottom_fg);
        inherit_field!(border_left_fg);
        inherit_field!(border_top_bg);
        inherit_field!(border_right_bg);
        inherit_field!(border_bottom_bg);
        inherit_field!(border_left_bg);
        inherit_field!(max_width);
        inherit_field!(max_height);
        inherit_field!(tab_width);
        inherit_field!(transform);
        self
    }

    // --- border sizing -------------------------------------------------------

    fn is_border_style_set_without_sides(&self) -> bool {
        let set_border =
            self.border_style.is_some() && self.border_style.as_ref() != Some(&border::no_border());
        let sides_set = self.border_top.is_some()
            || self.border_right.is_some()
            || self.border_bottom.is_some()
            || self.border_left.is_some();
        set_border && !sides_set
    }

    fn border_top_size(&self) -> i32 {
        if self.is_border_style_set_without_sides() {
            return 1;
        }
        if !self.border_top.unwrap_or(false) {
            return 0;
        }
        self.get_border_style().top_size()
    }
    fn border_bottom_size(&self) -> i32 {
        if self.is_border_style_set_without_sides() {
            return 1;
        }
        if !self.border_bottom.unwrap_or(false) {
            return 0;
        }
        self.get_border_style().bottom_size()
    }
    fn border_left_size(&self) -> i32 {
        if self.is_border_style_set_without_sides() {
            return 1;
        }
        if !self.border_left.unwrap_or(false) {
            return 0;
        }
        self.get_border_style().left_size()
    }
    fn border_right_size(&self) -> i32 {
        if self.is_border_style_set_without_sides() {
            return 1;
        }
        if !self.border_right.unwrap_or(false) {
            return 0;
        }
        self.get_border_style().right_size()
    }
    fn horizontal_border_size(&self) -> i32 {
        self.border_left_size() + self.border_right_size()
    }
    fn vertical_border_size(&self) -> i32 {
        self.border_top_size() + self.border_bottom_size()
    }

    fn is_unset(&self) -> bool {
        self.bold.is_none()
            && self.italic.is_none()
            && self.strikethrough.is_none()
            && self.reverse.is_none()
            && self.blink.is_none()
            && self.faint.is_none()
            && self.underline_spaces.is_none()
            && self.strikethrough_spaces.is_none()
            && self.color_whitespace.is_none()
            && self.inline.is_none()
            && self.underline_style.is_none()
            && self.fg.is_none()
            && self.bg.is_none()
            && self.ul_color.is_none()
            && self.width.is_none()
            && self.height.is_none()
            && self.align_h.is_none()
            && self.align_v.is_none()
            && self.padding_top.is_none()
            && self.padding_right.is_none()
            && self.padding_bottom.is_none()
            && self.padding_left.is_none()
            && self.padding_char.is_none()
            && self.margin_top.is_none()
            && self.margin_right.is_none()
            && self.margin_bottom.is_none()
            && self.margin_left.is_none()
            && self.margin_bg.is_none()
            && self.margin_char.is_none()
            && self.border_style.is_none()
            && self.border_top.is_none()
            && self.border_right.is_none()
            && self.border_bottom.is_none()
            && self.border_left.is_none()
            && self.max_width.is_none()
            && self.max_height.is_none()
            && self.tab_width.is_none()
            && self.transform.is_none()
            && self.link.is_none()
    }

    fn maybe_convert_tabs(&self, s: &str) -> String {
        let tw = self.tab_width.unwrap_or(TAB_WIDTH_DEFAULT);
        match tw {
            -1 => s.to_string(),
            0 => s.replace('\t', ""),
            n => s.replace('\t', &" ".repeat(n as usize)),
        }
    }

    // --- render --------------------------------------------------------------

    /// Applies the style to the given strings (joined with spaces, after the
    /// stored [`Style::set_string`] value). Port of `Style.Render`.
    pub fn render(&self, strs: &[&str]) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if !self.value.is_empty() {
            parts.push(&self.value);
        }
        parts.extend_from_slice(strs);
        let mut str = parts.join(" ");

        if let Some(t) = &self.transform {
            str = t(&str);
        }

        if self.is_unset() {
            return self.maybe_convert_tabs(&str);
        }

        let bold = self.get_bold();
        let italic = self.get_italic();
        let strikethrough = self.get_strikethrough();
        let reverse = self.get_reverse();
        let blink = self.get_blink();
        let faint = self.get_faint();
        let fg = self.get_foreground();
        let bg = self.get_background();
        let ul = self.ul_color.unwrap_or(Color::NoColor);
        let underline = self.get_underline();
        let underline_style = self.underline_style.unwrap_or(Underline::None);

        let mut width = self.get_width();
        let mut height = self.get_height();
        let h_align = self.get_align_horizontal();
        let v_align = self.get_align_vertical();

        let top_padding = self.padding_top.unwrap_or(0);
        let right_padding = self.padding_right.unwrap_or(0);
        let bottom_padding = self.padding_bottom.unwrap_or(0);
        let left_padding = self.padding_left.unwrap_or(0);

        let horizontal_border_size = self.horizontal_border_size();
        let vertical_border_size = self.vertical_border_size();

        let color_whitespace = self.color_whitespace.unwrap_or(true);
        let inline = self.get_inline();
        let max_width = self.get_max_width();
        let max_height = self.get_max_height();

        let underline_spaces = self.underline_spaces.unwrap_or(underline);
        let strikethrough_spaces = self.strikethrough_spaces.unwrap_or(strikethrough);

        let style_whitespace = reverse;
        let use_space_styler =
            underline || underline_spaces || strikethrough || strikethrough_spaces;

        // Core text styler.
        let mut te = Sgr::default();
        let mut te_space = Sgr::default();
        let mut te_whitespace = Sgr::default();
        te.bold = bold;
        te.italic = italic;
        if underline {
            te.underline = true;
            te.underline_style = underline_style;
        }
        if reverse {
            te.reverse = true;
            te_whitespace.reverse = true;
        }
        te.blink = blink;
        te.faint = faint;

        if !fg.is_no_color() {
            te.fg = Some(fg);
            if style_whitespace {
                te_whitespace.fg = Some(fg);
            }
            if use_space_styler {
                te_space.fg = Some(fg);
            }
        }
        if !bg.is_no_color() {
            te.bg = Some(bg);
            if color_whitespace {
                te_whitespace.bg = Some(bg);
            }
            if use_space_styler {
                te_space.bg = Some(bg);
            }
        }
        if !ul.is_no_color() {
            te.ul = Some(ul);
            if color_whitespace {
                te_whitespace.ul = Some(ul);
            }
            if use_space_styler {
                te_space.ul = Some(ul);
            }
        }
        if strikethrough {
            te.strikethrough = true;
        }
        if underline_spaces {
            te_space.underline = true;
        }
        if strikethrough_spaces {
            te_space.strikethrough = true;
        }

        str = self.maybe_convert_tabs(&str);
        str = str.replace("\r\n", "\n");
        if inline {
            str = str.replace('\n', "");
        }

        width -= horizontal_border_size;
        height -= vertical_border_size;

        if !inline && width > 0 {
            let wrap_at = width - left_padding - right_padding;
            str = wrap(&str, wrap_at.max(0) as usize, "");
        }

        // Render core text.
        {
            let mut b = String::new();
            for (i, line) in str.split('\n').enumerate() {
                if i > 0 {
                    b.push('\n');
                }
                if use_space_styler {
                    for ch in line.chars() {
                        if ch.is_whitespace() {
                            b.push_str(&te_space.styled(&ch.to_string()));
                        } else {
                            b.push_str(&te.styled(&ch.to_string()));
                        }
                    }
                } else {
                    b.push_str(&te.styled(line));
                }
            }
            str = b;

            let (link, link_params) = self.get_hyperlink();
            if !link.is_empty() {
                str = format!(
                    "{}{}{}",
                    ansi::set_hyperlink(&link, &link_params),
                    str,
                    ansi::reset_hyperlink()
                );
            }
        }

        // Padding.
        if !inline {
            let pad_char = self.padding_char.unwrap_or(' ');
            let ws = if color_whitespace || style_whitespace {
                Some(&te_whitespace)
            } else {
                None
            };
            if left_padding > 0 {
                str = pad(&str, -left_padding, ws, pad_char);
            }
            if right_padding > 0 {
                str = pad(&str, right_padding, ws, pad_char);
            }
            if top_padding > 0 {
                str = format!("{}{}", "\n".repeat(top_padding as usize), str);
            }
            if bottom_padding > 0 {
                str = format!("{}{}", str, "\n".repeat(bottom_padding as usize));
            }
        }

        if height > 0 {
            str = align_text_vertical(&str, v_align, height);
        }

        {
            let num_lines = str.matches('\n').count();
            if num_lines != 0 || width != 0 {
                let ws = if color_whitespace || style_whitespace {
                    Some(&te_whitespace)
                } else {
                    None
                };
                str = align_text_horizontal(&str, h_align, width, ws);
            }
        }

        if !inline {
            str = self.apply_border(&str);
            str = self.apply_margins(&str);
        }

        if max_width > 0 {
            str = str
                .split('\n')
                .map(|l| ansi::truncate(l, max_width as usize, ""))
                .collect::<Vec<_>>()
                .join("\n");
        }
        if max_height > 0 {
            let lines: Vec<&str> = str.split('\n').collect();
            let h = (max_height as usize).min(lines.len());
            str = lines[..h].join("\n");
        }

        str
    }

    fn apply_margins(&self, s: &str) -> String {
        let top_margin = self.margin_top.unwrap_or(0);
        let right_margin = self.margin_right.unwrap_or(0);
        let bottom_margin = self.margin_bottom.unwrap_or(0);
        let left_margin = self.margin_left.unwrap_or(0);

        let mut style = Sgr::default();
        let bgc = self.margin_bg.unwrap_or(Color::NoColor);
        if !bgc.is_no_color() {
            style.bg = Some(bgc);
        }
        let style_opt = if style.is_empty() { None } else { Some(&style) };

        let margin_char = self.margin_char.unwrap_or(' ');
        let mut str = pad(s, -left_margin, style_opt, margin_char);
        str = pad(&str, right_margin, style_opt, margin_char);

        let (_, width) = get_lines(&str);
        let spaces = " ".repeat(width);
        if top_margin > 0 {
            let block = (0..top_margin)
                .map(|_| format!("{}\n", spaces))
                .collect::<String>();
            let styled = match style_opt {
                Some(st) => st.styled(&block),
                None => block,
            };
            str = format!("{}{}", styled, str);
        }
        if bottom_margin > 0 {
            let block = (0..bottom_margin)
                .map(|_| format!("\n{}", spaces))
                .collect::<String>();
            let styled = match style_opt {
                Some(st) => st.styled(&block),
                None => block,
            };
            str = format!("{}{}", str, styled);
        }
        str
    }

    fn apply_border(&self, s: &str) -> String {
        let mut bd = self.get_border_style();
        let mut has_top = self.border_top.unwrap_or(false);
        let mut has_right = self.border_right.unwrap_or(false);
        let mut has_bottom = self.border_bottom.unwrap_or(false);
        let mut has_left = self.border_left.unwrap_or(false);

        if self.is_border_style_set_without_sides() {
            has_top = true;
            has_right = true;
            has_bottom = true;
            has_left = true;
        }

        if bd == border::no_border() || (!has_top && !has_right && !has_bottom && !has_left) {
            return s.to_string();
        }

        let (lines, mut width) = get_lines(s);

        if has_left {
            if bd.left.is_empty() {
                bd.left = " ".to_string();
            }
            width += border::max_rune_width(&bd.left) as usize;
        }
        if has_right {
            if bd.right.is_empty() {
                bd.right = " ".to_string();
            }
            width += border::max_rune_width(&bd.right) as usize;
        }

        if has_top && has_left && bd.top_left.is_empty() {
            bd.top_left = " ".into();
        }
        if has_top && has_right && bd.top_right.is_empty() {
            bd.top_right = " ".into();
        }
        if has_bottom && has_left && bd.bottom_left.is_empty() {
            bd.bottom_left = " ".into();
        }
        if has_bottom && has_right && bd.bottom_right.is_empty() {
            bd.bottom_right = " ".into();
        }

        if has_top {
            if !has_left && !has_right {
                bd.top_left = String::new();
                bd.top_right = String::new();
            } else if !has_left {
                bd.top_left = String::new();
            } else if !has_right {
                bd.top_right = String::new();
            }
        }
        if has_bottom {
            if !has_left && !has_right {
                bd.bottom_left = String::new();
                bd.bottom_right = String::new();
            } else if !has_left {
                bd.bottom_left = String::new();
            } else if !has_right {
                bd.bottom_right = String::new();
            }
        }

        bd.top_left = border::first_rune(&bd.top_left);
        bd.top_right = border::first_rune(&bd.top_right);
        bd.bottom_right = border::first_rune(&bd.bottom_right);
        bd.bottom_left = border::first_rune(&bd.bottom_left);

        let top_fg = self.border_top_fg.unwrap_or(Color::NoColor);
        let right_fg = self.border_right_fg.unwrap_or(Color::NoColor);
        let bottom_fg = self.border_bottom_fg.unwrap_or(Color::NoColor);
        let left_fg = self.border_left_fg.unwrap_or(Color::NoColor);
        let top_bg = self.border_top_bg.unwrap_or(Color::NoColor);
        let right_bg = self.border_right_bg.unwrap_or(Color::NoColor);
        let bottom_bg = self.border_bottom_bg.unwrap_or(Color::NoColor);
        let left_bg = self.border_left_bg.unwrap_or(Color::NoColor);

        let blend = self
            .border_blend_fg
            .as_ref()
            .filter(|c| !c.is_empty())
            .map(|colors| self.compute_border_blend(width as i32, lines.len() as i32, colors));

        let mut out = String::new();

        if has_top {
            let top =
                border::render_horizontal_edge(&bd.top_left, &bd.top, &bd.top_right, width as i32);
            if let Some(bl) = &blend {
                out.push_str(&style_border_blend(&top, &bl.top, top_bg));
            } else {
                out.push_str(&style_border(&top, top_fg, top_bg));
            }
            out.push('\n');
        }

        let left_runes: Vec<char> = bd.left.chars().collect();
        let right_runes: Vec<char> = bd.right.chars().collect();
        let mut li = 0usize;
        let mut ri = 0usize;

        for (i, l) in lines.iter().enumerate() {
            if has_left {
                let r = if left_runes.is_empty() {
                    String::new()
                } else {
                    let c = left_runes[li].to_string();
                    li = (li + 1) % left_runes.len();
                    c
                };
                if let Some(bl) = &blend {
                    out.push_str(&style_border(&r, bl.left[i], left_bg));
                } else {
                    out.push_str(&style_border(&r, left_fg, left_bg));
                }
            }
            out.push_str(l);
            if has_right {
                let r = if right_runes.is_empty() {
                    String::new()
                } else {
                    let c = right_runes[ri].to_string();
                    ri = (ri + 1) % right_runes.len();
                    c
                };
                if let Some(bl) = &blend {
                    out.push_str(&style_border(&r, bl.right[i], right_bg));
                } else {
                    out.push_str(&style_border(&r, right_fg, right_bg));
                }
            }
            if i < lines.len() - 1 {
                out.push('\n');
            }
        }

        if has_bottom {
            let bottom = border::render_horizontal_edge(
                &bd.bottom_left,
                &bd.bottom,
                &bd.bottom_right,
                width as i32,
            );
            out.push('\n');
            if let Some(bl) = &blend {
                out.push_str(&style_border_blend(&bottom, &bl.bottom, bottom_bg));
            } else {
                out.push_str(&style_border(&bottom, bottom_fg, bottom_bg));
            }
        }

        out
    }

    fn compute_border_blend(&self, width: i32, height: i32, colors: &[Color]) -> BorderBlend {
        let mut gradient = crate::color::blend_1d(((height + width + 2) * 2) as usize, colors);
        let r = -self.border_blend_offset.unwrap_or(0);
        if r != 0 && !gradient.is_empty() {
            let n = gradient.len() as i32;
            let mut r = r % n;
            if r < 0 {
                r += n;
            }
            let r = r as usize;
            gradient[..r].reverse();
            gradient[r..].reverse();
            gradient.reverse();
        }

        let mut offset = 0usize;
        let mut take = |size: usize| -> Vec<Color> {
            let s = gradient[offset..(offset + size).min(gradient.len())].to_vec();
            offset += size;
            s
        };
        let top = take((width + 2) as usize);
        let right = take(height as usize);
        let bottom = take((width + 2) as usize);
        let left = take(height as usize);

        let mut bottom = bottom;
        let mut left = left;
        bottom.reverse();
        left.reverse();

        BorderBlend {
            top,
            right,
            bottom,
            left,
        }
    }
}

struct BorderBlend {
    top: Vec<Color>,
    right: Vec<Color>,
    bottom: Vec<Color>,
    left: Vec<Color>,
}

fn style_border(border: &str, fg: Color, bg: Color) -> String {
    if fg.is_no_color() && bg.is_no_color() {
        return border.to_string();
    }
    let mut st = Sgr::default();
    if !fg.is_no_color() {
        st.fg = Some(fg);
    }
    if !bg.is_no_color() {
        st.bg = Some(bg);
    }
    st.styled(border)
}

fn style_border_blend(border: &str, fg: &[Color], bg: Color) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    let mut out = String::new();
    for (i, g) in border.graphemes(true).enumerate() {
        let mut st = Sgr::default();
        if let Some(c) = fg.get(i) {
            if !c.is_no_color() {
                st.fg = Some(*c);
            }
        }
        if !bg.is_no_color() {
            st.bg = Some(bg);
        }
        out.push_str(&st.sequence());
        out.push_str(g);
    }
    out.push_str(ansi::RESET_STYLE);
    out
}

fn get_lines(s: &str) -> (Vec<String>, usize) {
    let s = s.replace('\t', "    ").replace("\r\n", "\n");
    let lines: Vec<String> = s.split('\n').map(|l| l.to_string()).collect();
    let widest = lines
        .iter()
        .map(|l| ansi::string_width(l))
        .max()
        .unwrap_or(0);
    (lines, widest)
}

/// Pads each line of `str`. Negative `n` pads the left; positive pads the
/// right. Port of `pad`.
fn pad(s: &str, n: i32, style: Option<&Sgr>, r: char) -> String {
    if n == 0 {
        return s.to_string();
    }
    let mut sp: String = std::iter::repeat_n(r, n.unsigned_abs() as usize).collect();
    if let Some(st) = style {
        sp = st.styled(&sp);
    }
    let mut b = String::new();
    for (i, line) in s.split('\n').enumerate() {
        if i > 0 {
            b.push('\n');
        }
        if n > 0 {
            b.push_str(line);
            b.push_str(&sp);
        } else {
            b.push_str(&sp);
            b.push_str(line);
        }
    }
    b
}

impl std::fmt::Display for Style {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.render(&[]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_style_passthrough() {
        assert_eq!(Style::new().render(&["hello"]), "hello");
    }

    #[test]
    fn bold_foreground() {
        let s = Style::new().bold(true).foreground(Color::Basic(1));
        assert_eq!(s.render(&["x"]), "\x1b[1;31mx\x1b[m");
    }

    #[test]
    fn width_pads_line() {
        let s = Style::new().width(5).render(&["ab"]);
        assert_eq!(ansi::string_width(&s), 5);
    }

    #[test]
    fn border_adds_frame() {
        let s = Style::new()
            .border(border::normal_border(), &[])
            .render(&["hi"]);
        let lines: Vec<&str> = s.split('\n').collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with('┌'));
    }

    #[test]
    fn frame_size() {
        let s = Style::new()
            .padding(&[1, 2])
            .border(border::normal_border(), &[]);
        assert_eq!(s.get_horizontal_frame_size(), 2 * 2 + 2);
    }
}

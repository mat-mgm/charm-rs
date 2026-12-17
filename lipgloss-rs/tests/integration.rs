// Integration tests ported from the Go lipgloss test suite.
// Byte-for-byte ANSI parity is not a goal; tests assert visual/cell equivalence.
// Tests that depend on Go-specific x/ansi sequence choices are skipped or adapted.

use lipgloss::{
    align_text_vertical, alpha, blend_1d, blend_2d, complementary, darken, height, join_horizontal,
    join_vertical, lighten, new_range, style_ranges, style_runes, width, Color, Position, Style,
    BOTTOM, CENTER, LEFT, RIGHT, TOP,
};
use lipgloss_rs as lipgloss;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn strip(s: &str) -> String {
    lipgloss::ansi::strip(s)
}

fn color_rgb(c: Color) -> Option<(u8, u8, u8)> {
    match c {
        Color::Rgb(r, g, b) => Some((r, g, b)),
        Color::Basic(_) | Color::Indexed(_) => {
            let (r, g, b, _) = c.rgba();
            Some((r, g, b))
        }
        Color::NoColor => None,
    }
}

// ---------------------------------------------------------------------------
// align_test.go: TestAlignTextVertical
// ---------------------------------------------------------------------------

#[test]
fn align_text_vertical_top() {
    assert_eq!(align_text_vertical("Foo", TOP, 2), "Foo\n");
    assert_eq!(align_text_vertical("Foo\nBar", TOP, 5), "Foo\nBar\n\n\n");
    assert_eq!(
        align_text_vertical("Foo\nBar\nBaz", TOP, 3),
        "Foo\nBar\nBaz"
    );
}

#[test]
fn align_text_vertical_center() {
    assert_eq!(align_text_vertical("Foo", CENTER, 5), "\n\nFoo\n\n");
    assert_eq!(align_text_vertical("Foo\nBar", CENTER, 5), "\nFoo\nBar\n\n");
    assert_eq!(
        align_text_vertical("Foo\nBar\nBaz", CENTER, 5),
        "\nFoo\nBar\nBaz\n"
    );
    assert_eq!(
        align_text_vertical("Foo\nBar\nBaz", CENTER, 3),
        "Foo\nBar\nBaz"
    );
    assert_eq!(
        align_text_vertical("Foo\nBar\nBaz", CENTER, 9),
        "\n\n\nFoo\nBar\nBaz\n\n\n"
    );
    assert_eq!(
        align_text_vertical("Foo\nBar\nBaz", CENTER, 10),
        "\n\n\nFoo\nBar\nBaz\n\n\n\n"
    );
}

#[test]
fn align_text_vertical_bottom() {
    assert_eq!(align_text_vertical("Foo", BOTTOM, 5), "\n\n\n\nFoo");
    assert_eq!(align_text_vertical("Foo\nBar", BOTTOM, 5), "\n\n\nFoo\nBar");
    assert_eq!(
        align_text_vertical("Foo\nBar\nBaz", BOTTOM, 5),
        "\n\nFoo\nBar\nBaz"
    );
    assert_eq!(
        align_text_vertical("Foo\nBar\nBaz", BOTTOM, 3),
        "Foo\nBar\nBaz"
    );
}

#[test]
fn align_text_vertical_no_overflow() {
    // Content already fills height: no padding added.
    assert_eq!(
        align_text_vertical("Foo\n\n\n\nBar", BOTTOM, 5),
        "Foo\n\n\n\nBar"
    );
    assert_eq!(
        align_text_vertical("Foo\n\n\n\nBar", CENTER, 5),
        "Foo\n\n\n\nBar"
    );
    assert_eq!(
        align_text_vertical("Foo\n\n\n\nBar", TOP, 5),
        "Foo\n\n\n\nBar"
    );
}

// ---------------------------------------------------------------------------
// join_test.go: TestJoinVertical / TestJoinHorizontal
// ---------------------------------------------------------------------------

#[test]
fn join_vertical_left() {
    assert_eq!(join_vertical(LEFT, &["A", "BBBB"]), "A   \nBBBB");
}

#[test]
fn join_vertical_right() {
    assert_eq!(join_vertical(RIGHT, &["A", "BBBB"]), "   A\nBBBB");
}

#[test]
fn join_vertical_quarter() {
    assert_eq!(join_vertical(Position(0.25), &["A", "BBBB"]), " A  \nBBBB");
}

#[test]
fn join_horizontal_top() {
    assert_eq!(join_horizontal(TOP, &["A", "B\nB\nB\nB"]), "AB\n B\n B\n B");
}

#[test]
fn join_horizontal_bottom() {
    assert_eq!(
        join_horizontal(BOTTOM, &["A", "B\nB\nB\nB"]),
        " B\n B\n B\nAB"
    );
}

#[test]
fn join_horizontal_quarter() {
    assert_eq!(
        join_horizontal(Position(0.25), &["A", "B\nB\nB\nB"]),
        " B\nAB\n B\n B"
    );
}

// ---------------------------------------------------------------------------
// color_test.go: TestHexToColor
// ---------------------------------------------------------------------------

#[test]
fn hex_to_color_red() {
    let c = Color::parse("#FF0000");
    assert_eq!(color_rgb(c), Some((255, 0, 0)));
}

#[test]
fn hex_to_color_short_blue() {
    let c = Color::parse("#00F");
    assert_eq!(color_rgb(c), Some((0, 0, 255)));
}

#[test]
fn hex_to_color_6b50ff() {
    let c = Color::parse("#6B50FF");
    assert_eq!(color_rgb(c), Some((107, 80, 255)));
}

#[test]
fn hex_to_color_invalid() {
    let c = Color::parse("invalid color");
    assert_eq!(color_rgb(c), None);
}

// color_test.go: TestRGBA - indexed colors map to known RGB
#[test]
fn color_indexed_9_is_red() {
    // ANSI 9 → bright red → #FF0000
    let c = Color::parse("9");
    if let Some((r, g, b)) = color_rgb(c) {
        assert_eq!((r, g, b), (255, 0, 0));
    }
}

#[test]
fn color_indexed_21_is_blue() {
    // ANSI 21 → #0000FF
    let c = Color::parse("21");
    if let Some((r, g, b)) = color_rgb(c) {
        assert_eq!((r, g, b), (0, 0, 255));
    }
}

// color_test.go: TestAlpha
#[test]
fn color_alpha_full_opacity() {
    let c = Color::Rgb(255, 0, 0);
    let out = alpha(c, 1.0);
    assert_eq!(out, Color::Rgb(255, 0, 0));
}

#[test]
fn color_alpha_zero_opacity() {
    // alpha=0 → NoColor (fully transparent; Color has no alpha channel).
    let c = Color::Rgb(255, 255, 255);
    let out = alpha(c, 0.0);
    assert_eq!(out, Color::NoColor);
}

#[test]
fn color_alpha_clamp_below_zero() {
    // alpha=-0.5 clamps to 0 → NoColor.
    let c = Color::Rgb(255, 255, 0);
    let out = alpha(c, -0.5);
    assert_eq!(out, Color::NoColor);
}

#[test]
fn color_alpha_clamp_above() {
    let c = Color::Rgb(255, 0, 255);
    let out = alpha(c, 1.5);
    assert_eq!(out, Color::Rgb(255, 0, 255));
}

// color_test.go: TestComplementary
#[test]
fn complementary_red() {
    let c = Color::parse("#FF0000");
    let comp = complementary(c);
    assert_eq!(color_rgb(comp), Some((0, 255, 255)));
}

#[test]
fn complementary_green() {
    let c = Color::parse("#00FF00");
    let comp = complementary(c);
    assert_eq!(color_rgb(comp), Some((255, 0, 255)));
}

#[test]
fn complementary_blue() {
    let c = Color::parse("#0000FF");
    let comp = complementary(c);
    assert_eq!(color_rgb(comp), Some((255, 255, 0)));
}

#[test]
fn complementary_nocolor() {
    let comp = complementary(Color::NoColor);
    assert_eq!(comp, Color::NoColor);
}

// color_test.go: TestDarken / TestLighten
#[test]
fn darken_white_50_percent() {
    let c = Color::parse("#FFFFFF");
    let d = darken(c, 0.5);
    // Approximate: white darkened 50% → ~#7F7F7F
    if let Some((r, g, b)) = color_rgb(d) {
        let expected = 127u8;
        assert!((r as i32 - expected as i32).abs() <= 2);
        assert!((g as i32 - expected as i32).abs() <= 2);
        assert!((b as i32 - expected as i32).abs() <= 2);
    }
}

#[test]
fn lighten_black_50_percent() {
    let c = Color::parse("#000000");
    let l = lighten(c, 0.5);
    if let Some((r, g, b)) = color_rgb(l) {
        let expected = 127u8;
        assert!((r as i32 - expected as i32).abs() <= 2);
        assert!((g as i32 - expected as i32).abs() <= 2);
        assert!((b as i32 - expected as i32).abs() <= 2);
    }
}

#[test]
fn darken_nocolor_is_nocolor() {
    assert_eq!(darken(Color::NoColor, 0.5), Color::NoColor);
}

#[test]
fn lighten_nocolor_is_nocolor() {
    assert_eq!(lighten(Color::NoColor, 0.5), Color::NoColor);
}

// ---------------------------------------------------------------------------
// blending_test.go: TestBlend1D
// ---------------------------------------------------------------------------

fn color_matches(got: Color, r: u8, g: u8, b: u8) -> bool {
    if let Some((cr, cg, cb)) = color_rgb(got) {
        (cr as i32 - r as i32).abs() <= 3
            && (cg as i32 - g as i32).abs() <= 3
            && (cb as i32 - b as i32).abs() <= 3
    } else {
        false
    }
}

#[test]
fn blend_1d_2colors_10steps_endpoints() {
    let stops = vec![Color::Rgb(255, 0, 0), Color::Rgb(0, 0, 255)];
    let out = blend_1d(10, &stops);
    assert_eq!(out.len(), 10);
    // First is red, last is blue.
    assert!(color_matches(out[0], 255, 0, 0));
    assert!(color_matches(out[9], 0, 0, 255));
}

#[test]
fn blend_1d_3colors_4steps() {
    let stops = vec![
        Color::Rgb(255, 0, 0),
        Color::Rgb(0, 255, 0),
        Color::Rgb(0, 0, 255),
    ];
    let out = blend_1d(4, &stops);
    assert_eq!(out.len(), 4);
    assert!(color_matches(out[0], 255, 0, 0));
    assert!(color_matches(out[3], 0, 0, 255));
}

#[test]
fn blend_1d_black_to_white_5steps() {
    let stops = vec![Color::Rgb(0, 0, 0), Color::Rgb(255, 255, 255)];
    let out = blend_1d(5, &stops);
    assert_eq!(out.len(), 5);
    assert!(color_matches(out[0], 0, 0, 0));
    assert!(color_matches(out[4], 255, 255, 255));
    // Middle step is approximately gray
    if let Some((r, g, b)) = color_rgb(out[2]) {
        assert!((r as i32 - 119).abs() <= 5);
        assert!((g as i32 - 119).abs() <= 5);
        assert!((b as i32 - 119).abs() <= 5);
    }
}

#[test]
fn blend_1d_zero_steps() {
    let stops: Vec<Color> = vec![];
    let out = blend_1d(0, &stops);
    assert_eq!(out.len(), 0);
}

#[test]
fn blend_1d_single_stop() {
    let stops = vec![Color::Rgb(255, 0, 0)];
    let out = blend_1d(3, &stops);
    assert_eq!(out.len(), 3);
    for c in &out {
        assert!(color_matches(*c, 255, 0, 0));
    }
}

#[test]
fn blend_1d_one_step() {
    let stops = vec![Color::Rgb(255, 0, 0), Color::Rgb(0, 0, 255)];
    let out = blend_1d(1, &stops);
    assert_eq!(out.len(), 1);
    assert!(color_matches(out[0], 255, 0, 0));
}

// blending_test.go: TestBlend2D
#[test]
fn blend_2d_dimensions() {
    let stops = vec![Color::Rgb(255, 0, 0), Color::Rgb(0, 0, 255)];
    let out = blend_2d(2, 2, 0.0, &stops);
    assert_eq!(out.len(), 4);
}

#[test]
fn blend_2d_3x2() {
    let stops = vec![Color::Rgb(255, 0, 0), Color::Rgb(0, 0, 255)];
    let out = blend_2d(3, 2, 90.0, &stops);
    assert_eq!(out.len(), 6);
}

#[test]
fn blend_2d_no_nil_colors() {
    let stops = vec![Color::Rgb(255, 0, 0), Color::Rgb(0, 0, 255)];
    let out = blend_2d(4, 4, 45.0, &stops);
    for c in &out {
        assert_ne!(*c, Color::NoColor);
    }
}

#[test]
fn blend_2d_single_color() {
    let stops = vec![Color::Rgb(255, 0, 0)];
    let out = blend_2d(2, 2, 0.0, &stops);
    assert_eq!(out.len(), 4);
    for c in &out {
        assert!(color_matches(*c, 255, 0, 0));
    }
}

// ---------------------------------------------------------------------------
// style_test.go: TestStyleValue (behavioral, no ANSI)
// ---------------------------------------------------------------------------

#[test]
fn style_value_empty() {
    let s = Style::new().render(&["foo"]);
    assert_eq!(s, "foo");
}

#[test]
fn style_value_set_string() {
    let s = Style::new().set_string(&["bar"]).render(&["foo"]);
    // "bar foo"
    assert_eq!(s, "bar foo");
}

#[test]
fn style_value_set_string_multiple() {
    let s = Style::new().set_string(&["bar", "foobar"]).render(&["foo"]);
    assert_eq!(s, "bar foobar foo");
}

#[test]
fn style_value_margin_right() {
    let s = Style::new().margin_right(1).render(&["foo"]);
    assert_eq!(s, "foo ");
}

#[test]
fn style_value_margin_left() {
    let s = Style::new().margin_left(1).render(&["foo"]);
    assert_eq!(s, " foo");
}

#[test]
fn style_value_empty_margin_right() {
    let s = Style::new().margin_right(1).render(&[""]);
    assert_eq!(s, " ");
}

#[test]
fn style_value_empty_margin_left() {
    let s = Style::new().margin_left(1).render(&[""]);
    assert_eq!(s, " ");
}

// style_test.go: TestCustomPaddingChar
#[test]
fn custom_padding_char() {
    let s = Style::new()
        .padding_left(3)
        .padding_right(3)
        .padding_char('x');
    assert_eq!(s.render(&["TEST"]), "xxxTESTxxx");
}

// style_test.go: TestTabConversion
#[test]
fn tab_conversion_default() {
    let s = Style::new();
    assert_eq!(s.render(&["[\t]"]), "[    ]");
}

#[test]
fn tab_conversion_width_2() {
    let s = Style::new().tab_width(2);
    assert_eq!(s.render(&["[\t]"]), "[  ]");
}

#[test]
fn tab_conversion_width_0() {
    let s = Style::new().tab_width(0);
    assert_eq!(s.render(&["[\t]"]), "[]");
}

#[test]
fn tab_conversion_disabled() {
    use lipgloss::NO_TAB_CONVERSION;
    let s = Style::new().tab_width(NO_TAB_CONVERSION);
    assert_eq!(s.render(&["[\t]"]), "[\t]");
}

// style_test.go: TestStringTransform (simplified — just checks content)
#[test]
fn string_transform_uppercase() {
    let s = Style::new().bold(true).transform(|t| t.to_uppercase());
    let rendered = s.render(&["raow"]);
    assert!(strip(&rendered).contains("RAOW"));
}

// style_test.go: TestCarriageReturnInRender
#[test]
fn carriage_return_in_render() {
    let text_with_cr = "Super duper california oranges\r\nHello world\r\n";
    let text_without = "Super duper california oranges\nHello world\n";
    let style = Style::new().margin_left(1);
    assert_eq!(style.render(&[text_with_cr]), style.render(&[text_without]));
}

// style_test.go: TestStyleRender — only simple attribute tests (no underline per-char)
#[test]
fn style_render_bold() {
    let s = Style::new().bold(true).render(&["hello"]);
    assert_eq!(s, "\x1b[1mhello\x1b[m");
}

#[test]
fn style_render_italic() {
    let s = Style::new().italic(true).render(&["hello"]);
    assert_eq!(s, "\x1b[3mhello\x1b[m");
}

#[test]
fn style_render_blink() {
    let s = Style::new().blink(true).render(&["hello"]);
    assert_eq!(s, "\x1b[5mhello\x1b[m");
}

#[test]
fn style_render_faint() {
    let s = Style::new().faint(true).render(&["hello"]);
    assert_eq!(s, "\x1b[2mhello\x1b[m");
}

#[test]
fn style_render_foreground_rgb() {
    let s = Style::new()
        .foreground(Color::parse("#5A56E0"))
        .render(&["hello"]);
    assert_eq!(s, "\x1b[38;2;90;86;224mhello\x1b[m");
}

// style_test.go: TestStyleInherit
#[test]
fn style_inherit_attributes() {
    let parent = Style::new()
        .bold(true)
        .italic(true)
        .foreground(Color::parse("#ffffff"))
        .background(Color::parse("#111111"))
        .margin_top(1)
        .margin_bottom(1)
        .margin_left(1)
        .margin_right(1)
        .padding_top(1)
        .padding_bottom(1)
        .padding_left(1)
        .padding_right(1);

    let child = Style::new().inherit(&parent);

    assert_eq!(child.get_bold(), parent.get_bold());
    assert_eq!(child.get_italic(), parent.get_italic());
    assert_eq!(child.get_foreground(), parent.get_foreground());
    assert_eq!(child.get_background(), parent.get_background());
    // Margins and padding are not inherited.
    assert_ne!(child.get_margin_left(), parent.get_margin_left());
    assert_ne!(child.get_padding_left(), parent.get_padding_left());
}

// style_test.go: TestStyleCopy
#[test]
fn style_copy() {
    let s = Style::new()
        .bold(true)
        .italic(true)
        .foreground(Color::parse("#ffffff"))
        .background(Color::parse("#111111"))
        .margin_top(1)
        .margin_right(1)
        .margin_bottom(1)
        .margin_left(1)
        .padding_top(1)
        .padding_right(1)
        .padding_bottom(1)
        .padding_left(1)
        .tab_width(2);

    let copy = s.clone();
    assert_eq!(s.get_bold(), copy.get_bold());
    assert_eq!(s.get_italic(), copy.get_italic());
    assert_eq!(s.get_foreground(), copy.get_foreground());
    assert_eq!(s.get_background(), copy.get_background());
    assert_eq!(s.get_margin_left(), copy.get_margin_left());
    assert_eq!(s.get_padding_left(), copy.get_padding_left());
    assert_eq!(s.get_tab_width(), copy.get_tab_width());
}

// style_test.go: TestStyleUnset (subset)
#[test]
fn style_unset_bold() {
    let s = Style::new().bold(true);
    assert!(s.get_bold());
    let s = s.unset_bold();
    assert!(!s.get_bold());
}

#[test]
fn style_unset_italic() {
    let s = Style::new().italic(true);
    assert!(s.get_italic());
    let s = s.unset_italic();
    assert!(!s.get_italic());
}

#[test]
fn style_unset_foreground() {
    let col = Color::parse("#ffffff");
    let s = Style::new().foreground(col);
    assert_eq!(s.get_foreground(), col);
    let s = s.unset_foreground();
    assert_ne!(s.get_foreground(), col);
}

#[test]
fn style_unset_margin() {
    let s = Style::new()
        .margin_top(1)
        .margin_right(2)
        .margin_bottom(3)
        .margin_left(4);
    assert_eq!(s.get_margin_top(), 1);
    let s = s.unset_margin_top();
    assert_eq!(s.get_margin_top(), 0);
    assert_eq!(s.get_margin_right(), 2);
    let s = s.unset_margin_right();
    assert_eq!(s.get_margin_right(), 0);
}

#[test]
fn style_unset_padding() {
    let s = Style::new()
        .padding_top(1)
        .padding_right(2)
        .padding_bottom(3)
        .padding_left(4)
        .padding_char('x');
    assert_eq!(s.get_padding_top(), 1);
    let s = s.unset_padding_top();
    assert_eq!(s.get_padding_top(), 0);
    assert_eq!(s.get_padding_char(), 'x');
    let s = s.unset_padding_char();
    assert_eq!(s.get_padding_char(), ' ');
}

// style_test.go: TestWidth / TestHeight (behavioral)
#[test]
fn style_width_with_borders() {
    use lipgloss::border::normal_border;
    let content = "The quick brown fox jumps over the lazy dog.";
    let style = Style::new()
        .padding_left(2)
        .padding_right(2)
        .border(normal_border(), &[true]);
    let content_width = 40 - style.get_horizontal_frame_size();
    let rendered = style.clone().width(content_width).render(&[content]);
    assert_eq!(width(&rendered), content_width as usize);
}

#[test]
fn style_width_no_borders() {
    let content = "The quick brown fox jumps over the lazy dog.";
    let style = Style::new().padding_left(2).padding_right(2);
    let content_width = 40 - style.get_horizontal_frame_size();
    let rendered = style.clone().width(content_width).render(&[content]);
    assert_eq!(width(&rendered), content_width as usize);
}

#[test]
fn style_height_with_borders() {
    use lipgloss::border::normal_border;
    let content = "The quick brown fox. ".repeat(15);
    let style = Style::new()
        .width(80)
        .padding_left(2)
        .padding_right(2)
        .border(normal_border(), &[true]);
    let content_height = 10 - style.get_vertical_frame_size();
    let rendered = style.clone().height(content_height).render(&[&content]);
    assert_eq!(height(&rendered), content_height as usize);
}

// style_test.go: TestHyperlink
#[test]
fn style_hyperlink_basic() {
    let s = Style::new()
        .hyperlink("https://example.com", &[])
        .set_string(&["https://example.com"])
        .render(&[]);
    assert_eq!(
        s,
        "\x1b]8;;https://example.com\x07https://example.com\x1b]8;;\x07"
    );
}

#[test]
fn style_hyperlink_with_id() {
    let s = Style::new()
        .hyperlink("https://example.com", &["id=123"])
        .set_string(&["example"])
        .render(&[]);
    assert_eq!(
        s,
        "\x1b]8;id=123;https://example.com\x07example\x1b]8;;\x07"
    );
}

#[test]
fn style_hyperlink_with_style() {
    let s = Style::new()
        .hyperlink("https://example.com", &["id=123"])
        .set_string(&["example"])
        .bold(true)
        .foreground(Color::parse("234"))
        .render(&[]);
    assert_eq!(
        s,
        "\x1b]8;id=123;https://example.com\x07\x1b[1;38;5;234mexample\x1b[m\x1b]8;;\x07"
    );
}

// ---------------------------------------------------------------------------
// size.rs: basic width/height measurement
// ---------------------------------------------------------------------------

#[test]
fn size_width_plain() {
    assert_eq!(width("ab"), 2);
    assert_eq!(width("abcdef"), 6);
}

#[test]
fn size_width_ansi() {
    // Width ignores ANSI sequences.
    assert_eq!(width("\x1b[1mhello\x1b[m"), 5);
}

#[test]
fn size_height_single_line() {
    assert_eq!(height("foo"), 1);
}

#[test]
fn size_height_multi_line() {
    assert_eq!(height("foo\nbar\nbaz"), 3);
}

// ---------------------------------------------------------------------------
// ranges_test.go: TestStyleRanges (simple bold/italic cases)
// ---------------------------------------------------------------------------

#[test]
fn style_ranges_empty() {
    let result = style_ranges("hello world", &[]);
    assert_eq!(result, "hello world");
}

#[test]
fn style_ranges_single_bold() {
    let r = new_range(6, 11, Style::new().bold(true));
    let result = style_ranges("hello world", &[r]);
    assert_eq!(result, "hello \x1b[1mworld\x1b[m");
}

#[test]
fn style_ranges_multiple() {
    let ranges = vec![
        new_range(0, 5, Style::new().bold(true)),
        new_range(6, 11, Style::new().italic(true)),
    ];
    let result = style_ranges("hello world", &ranges);
    assert_eq!(result, "\x1b[1mhello\x1b[m \x1b[3mworld\x1b[m");
}

#[test]
fn style_ranges_start() {
    let r = new_range(0, 5, Style::new().bold(true));
    let result = style_ranges("hello world", &[r]);
    assert_eq!(result, "\x1b[1mhello\x1b[m world");
}

#[test]
fn style_ranges_end() {
    let r = new_range(6, 11, Style::new().bold(true));
    let result = style_ranges("hello world", &[r]);
    assert_eq!(result, "hello \x1b[1mworld\x1b[m");
}

#[test]
fn style_ranges_wide_chars() {
    let ranges = vec![
        new_range(0, 5, Style::new().bold(true)),
        new_range(7, 10, Style::new().italic(true)),
        new_range(11, 50, Style::new().bold(true)),
    ];
    let result = style_ranges("Hello 你好 世界", &ranges);
    assert_eq!(
        result,
        "\x1b[1mHello\x1b[m \x1b[3m你好\x1b[m \x1b[1m世界\x1b[m"
    );
}

// ---------------------------------------------------------------------------
// runes_test.go: TestStyleRunes
// ---------------------------------------------------------------------------

#[test]
fn style_runes_first() {
    let matched = Style::new().reverse(true);
    let unmatched = Style::new();
    let result = style_runes("hello", &[0], &matched, &unmatched);
    assert_eq!(result, "\x1b[7mh\x1b[mello");
}

#[test]
fn style_runes_chinese() {
    let matched = Style::new().reverse(true);
    let unmatched = Style::new();
    let result = style_runes("你好", &[1], &matched, &unmatched);
    assert_eq!(result, "你\x1b[7m好\x1b[m");
}

#[test]
fn style_runes_mixed() {
    let matched = Style::new().reverse(true);
    let unmatched = Style::new();
    let result = style_runes("hello 你好", &[6, 7], &matched, &unmatched);
    assert_eq!(result, "hello \x1b[7m你好\x1b[m");
}

#[test]
fn style_runes_two_of_five() {
    let matched = Style::new().reverse(true);
    let unmatched = Style::new();
    let result = style_runes("hello", &[1, 3], &matched, &unmatched);
    assert_eq!(result, "h\x1b[7me\x1b[ml\x1b[7ml\x1b[mo");
}

#[test]
fn style_runes_all_chinese() {
    let matched = Style::new().reverse(true);
    let unmatched = Style::new();
    let result = style_runes("你好", &[0, 1], &matched, &unmatched);
    assert_eq!(result, "\x1b[7m你好\x1b[m");
}

// ---------------------------------------------------------------------------
// wrap fidelity: basic wrap behavior
// ---------------------------------------------------------------------------

#[test]
fn wrap_basic() {
    use lipgloss::wrap;
    let wrapped = wrap("hello world foo bar", 11, "");
    assert_eq!(wrapped, "hello world\nfoo bar");
}

#[test]
fn wrap_preserves_existing_newlines() {
    use lipgloss::wrap;
    let wrapped = wrap("hello\nworld foo", 11, "");
    assert_eq!(wrapped, "hello\nworld foo");
}

#[test]
fn wrap_long_word() {
    use lipgloss::wrap;
    let wrapped = wrap("superlongword", 5, "");
    assert_eq!(wrapped, "super\nlongw\nord");
}

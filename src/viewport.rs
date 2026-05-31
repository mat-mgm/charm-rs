//! Scrollable viewport component. Port of `bubbles/viewport/viewport.go`.
//!
//! Renders a scrollable window into a block of text (ANSI OK). Supports
//! vertical and horizontal scrolling, soft-wrap, mouse wheel, a configurable
//! gutter, and highlight ranges.

use bubbletea_rs::{Cmd, KeyPressMsg, MouseButton, MouseWheelMsg, Msg};
use lipgloss_rs::{ansi::{string_width, cut}, Style};

use crate::key::{matches_binding, Binding};

const DEFAULT_HORIZONTAL_STEP: usize = 6;

// --- Key map ------------------------------------------------------------------

/// Keybindings for navigating the viewport.
#[derive(Clone)]
pub struct KeyMap {
    pub page_down:      Binding,
    pub page_up:        Binding,
    pub half_page_up:   Binding,
    pub half_page_down: Binding,
    pub down:           Binding,
    pub up:             Binding,
    pub left:           Binding,
    pub right:          Binding,
}

impl Default for KeyMap {
    fn default() -> Self {
        Self {
            page_down: Binding::new()
                .with_keys(["pgdown", "space", "f"])
                .with_help("f/pgdn", "page down"),
            page_up: Binding::new()
                .with_keys(["pgup", "b"])
                .with_help("b/pgup", "page up"),
            half_page_up: Binding::new()
                .with_keys(["u", "ctrl+u"])
                .with_help("u", "½ page up"),
            half_page_down: Binding::new()
                .with_keys(["d", "ctrl+d"])
                .with_help("d", "½ page down"),
            up: Binding::new()
                .with_keys(["up", "k"])
                .with_help("↑/k", "up"),
            down: Binding::new()
                .with_keys(["down", "j"])
                .with_help("↓/j", "down"),
            left: Binding::new()
                .with_keys(["left", "h"])
                .with_help("←/h", "move left"),
            right: Binding::new()
                .with_keys(["right", "l"])
                .with_help("→/l", "move right"),
        }
    }
}

// --- GutterFunc ---------------------------------------------------------------

/// Context passed to a left-gutter function.
#[derive(Debug, Clone, Copy)]
pub struct GutterContext {
    pub index:       usize,
    pub total_lines: usize,
    pub soft:        bool,
}

/// A function that renders the left gutter for a line.
pub type GutterFunc = Box<dyn Fn(GutterContext) -> String + Send>;

#[allow(dead_code)]
fn no_gutter(_: GutterContext) -> String { String::new() }

// --- Model --------------------------------------------------------------------

/// Scrollable text viewport.
pub struct Model {
    pub key_map: KeyMap,

    /// Enable soft-wrap. When `true` lines are wrapped; horizontal scroll is
    /// disabled.
    pub soft_wrap: bool,

    /// Pad to the viewport height with blank lines.
    pub fill_height: bool,

    /// Enable mouse-wheel scrolling. Default `true`.
    pub mouse_wheel_enabled: bool,

    /// Lines to scroll per mouse wheel tick. Default `3`.
    pub mouse_wheel_delta: usize,

    /// Style applied to the entire rendered viewport.
    pub style: Style,

    /// Highlight style for non-selected highlights.
    pub highlight_style: Style,

    /// Highlight style for the selected/focused highlight.
    pub selected_highlight_style: Style,

    /// Optional per-line style function.
    pub style_line_func: Option<Box<dyn Fn(usize) -> Style + Send>>,

    /// Optional left gutter function.
    pub left_gutter_func: Option<GutterFunc>,

    /// Y position of the viewport in the terminal (for high-performance rendering).
    pub y_position: usize,

    width:  usize,
    height: usize,

    lines: Vec<String>,
    longest_line_width: usize,

    y_offset: usize,
    x_offset: usize,

    horizontal_step: usize,
}

impl Default for Model {
    fn default() -> Self { Self::new() }
}

impl Model {
    pub fn new() -> Self {
        Self {
            key_map: KeyMap::default(),
            soft_wrap: false,
            fill_height: false,
            mouse_wheel_enabled: true,
            mouse_wheel_delta: 3,
            style: Style::new(),
            highlight_style: Style::new(),
            selected_highlight_style: Style::new(),
            style_line_func: None,
            left_gutter_func: None,
            y_position: 0,
            width: 0,
            height: 0,
            lines: Vec::new(),
            longest_line_width: 0,
            y_offset: 0,
            x_offset: 0,
            horizontal_step: DEFAULT_HORIZONTAL_STEP,
        }
    }

    // --- Dimensions -----------------------------------------------------------

    pub fn width(&self) -> usize { self.width }
    pub fn height(&self) -> usize { self.height }
    pub fn set_width(&mut self, w: usize) { self.width = w; }
    pub fn set_height(&mut self, h: usize) { self.height = h; }

    // --- Content --------------------------------------------------------------

    pub fn set_content(&mut self, s: &str) {
        let lines: Vec<String> = s.replace("\r\n", "\n")
            .split('\n')
            .map(String::from)
            .collect();
        self.set_content_lines(lines);
    }

    pub fn set_content_lines(&mut self, lines: Vec<String>) {
        self.lines = if lines.len() == 1 && string_width(&lines[0]) == 0 {
            Vec::new()
        } else {
            // Expand embedded newlines.
            let mut expanded = Vec::new();
            for l in lines {
                if l.contains('\n') {
                    for sub in l.replace("\r\n", "\n").split('\n') {
                        expanded.push(sub.to_string());
                    }
                } else {
                    expanded.push(l);
                }
            }
            expanded
        };
        self.longest_line_width = self.lines.iter()
            .map(|l| string_width(l))
            .max()
            .unwrap_or(0);
        if self.y_offset > self.max_y_offset() {
            self.goto_bottom();
        }
    }

    pub fn get_content(&self) -> String {
        self.lines.join("\n")
    }

    // --- Scroll position ------------------------------------------------------

    pub fn y_offset(&self) -> usize { self.y_offset }

    pub fn set_y_offset(&mut self, n: usize) {
        self.y_offset = n.min(self.max_y_offset());
    }

    pub fn x_offset(&self) -> usize { self.x_offset }

    pub fn set_x_offset(&mut self, n: usize) {
        if self.soft_wrap { return; }
        self.x_offset = n.min(self.max_x_offset());
    }

    pub fn at_top(&self) -> bool { self.y_offset == 0 }

    pub fn at_bottom(&self) -> bool { self.y_offset >= self.max_y_offset() }

    pub fn past_bottom(&self) -> bool { self.y_offset > self.max_y_offset() }

    pub fn scroll_percent(&self) -> f64 {
        let total = self.total_line_count();
        if self.height >= total { return 1.0; }
        let y = self.y_offset as f64;
        let h = self.height as f64;
        let t = total as f64;
        (y / (t - h)).clamp(0.0, 1.0)
    }

    pub fn horizontal_scroll_percent(&self) -> f64 {
        let max_x = self.max_x_offset();
        if max_x == 0 { return 1.0; }
        (self.x_offset as f64 / max_x as f64).clamp(0.0, 1.0)
    }

    pub fn total_line_count(&self) -> usize { self.lines.len() }

    // --- Navigation -----------------------------------------------------------

    pub fn page_down(&mut self) {
        if !self.at_bottom() { self.scroll_down(self.height); }
    }

    pub fn page_up(&mut self) {
        if !self.at_top() { self.scroll_up(self.height); }
    }

    pub fn half_page_down(&mut self) {
        if !self.at_bottom() { self.scroll_down(self.height / 2); }
    }

    pub fn half_page_up(&mut self) {
        if !self.at_top() { self.scroll_up(self.height / 2); }
    }

    pub fn scroll_down(&mut self, n: usize) {
        if self.at_bottom() || n == 0 || self.lines.is_empty() { return; }
        self.set_y_offset(self.y_offset.saturating_add(n));
    }

    pub fn scroll_up(&mut self, n: usize) {
        if self.at_top() || n == 0 || self.lines.is_empty() { return; }
        self.set_y_offset(self.y_offset.saturating_sub(n));
    }

    pub fn scroll_left(&mut self, n: usize) {
        self.set_x_offset(self.x_offset.saturating_sub(n));
    }

    pub fn scroll_right(&mut self, n: usize) {
        self.set_x_offset(self.x_offset.saturating_add(n));
    }

    pub fn goto_top(&mut self) {
        self.set_y_offset(0);
    }

    pub fn goto_bottom(&mut self) {
        self.set_y_offset(self.max_y_offset());
    }

    pub fn set_horizontal_step(&mut self, n: usize) {
        self.horizontal_step = n;
    }

    // --- Update ---------------------------------------------------------------

    pub fn update(&mut self, msg: &Msg) -> Option<Cmd> {
        if let Some(kp) = msg.downcast_ref::<KeyPressMsg>() {
            let s = kp.to_string();
            let km = self.key_map.clone();
            if matches_binding(&s, &km.page_down) {
                self.page_down();
            } else if matches_binding(&s, &km.page_up) {
                self.page_up();
            } else if matches_binding(&s, &km.half_page_down) {
                self.half_page_down();
            } else if matches_binding(&s, &km.half_page_up) {
                self.half_page_up();
            } else if matches_binding(&s, &km.down) {
                self.scroll_down(1);
            } else if matches_binding(&s, &km.up) {
                self.scroll_up(1);
            } else if matches_binding(&s, &km.left) {
                self.scroll_left(self.horizontal_step);
            } else if matches_binding(&s, &km.right) {
                self.scroll_right(self.horizontal_step);
            }
        }

        if let Some(wheel) = msg.downcast_ref::<MouseWheelMsg>() {
            if self.mouse_wheel_enabled {
                match wheel.0.button {
                    MouseButton::WheelDown  => self.scroll_down(self.mouse_wheel_delta),
                    MouseButton::WheelUp    => self.scroll_up(self.mouse_wheel_delta),
                    MouseButton::WheelLeft  => self.scroll_left(self.horizontal_step),
                    MouseButton::WheelRight => self.scroll_right(self.horizontal_step),
                    _ => {}
                }
            }
        }

        None
    }

    // --- View -----------------------------------------------------------------

    pub fn view(&self) -> String {
        if self.width == 0 || self.height == 0 {
            return String::new();
        }

        let content = self.visible_lines().join("\n");
        let rendered = Style::new()
            .width(self.width as i32)
            .height(self.height as i32)
            .render(&[&content]);
        self.style.clone().render(&[&rendered])
    }

    // --- Internal helpers -----------------------------------------------------

    fn max_y_offset(&self) -> usize {
        self.lines.len().saturating_sub(self.height)
    }

    fn max_x_offset(&self) -> usize {
        self.longest_line_width.saturating_sub(self.width)
    }

    fn visible_lines(&self) -> Vec<String> {
        if self.height == 0 || self.lines.is_empty() {
            return Vec::new();
        }

        let start = self.y_offset.min(self.lines.len());
        let end = (start + self.height).min(self.lines.len());
        let mut lines: Vec<String> = self.lines[start..end].to_vec();

        // Apply per-line style function.
        if let Some(ref sf) = self.style_line_func {
            for (i, line) in lines.iter_mut().enumerate() {
                *line = sf(i + start).render(&[line.as_str()]);
            }
        }

        let gutter_width = self.gutter_width();
        let max_w = self.width.saturating_sub(gutter_width);

        if self.soft_wrap && max_w > 0 {
            lines = self.apply_soft_wrap(lines, start, max_w);
        } else if self.x_offset > 0 || self.longest_line_width > self.width {
            // Hard truncation with horizontal scroll.
            for line in &mut lines {
                *line = cut(line, self.x_offset, self.x_offset + max_w.max(self.width));
            }
        }

        // Left gutter.
        if self.left_gutter_func.is_some() {
            let total = self.lines.len();
            for (i, line) in lines.iter_mut().enumerate() {
                let ctx = GutterContext {
                    index: i + start,
                    total_lines: total,
                    soft: false,
                };
                let gutter = self.left_gutter_func.as_ref().unwrap()(ctx);
                *line = format!("{}{}", gutter, line);
            }
        }

        if self.fill_height {
            while lines.len() < self.height {
                lines.push(String::new());
            }
        }

        lines
    }

    fn apply_soft_wrap(&self, lines: Vec<String>, start: usize, max_w: usize) -> Vec<String> {
        let mut result = Vec::new();
        let total = self.lines.len();
        for (i, line) in lines.into_iter().enumerate() {
            let lw = string_width(&line);
            if lw <= max_w {
                if let Some(ref gf) = self.left_gutter_func {
                    let ctx = GutterContext { index: i + start, total_lines: total, soft: false };
                    result.push(format!("{}{}", gf(ctx), line));
                } else {
                    result.push(line);
                }
                continue;
            }
            let mut offset = 0usize;
            let mut first = true;
            while offset < lw {
                let chunk = cut(&line, offset, offset + max_w);
                if let Some(ref gf) = self.left_gutter_func {
                    let ctx = GutterContext { index: i + start, total_lines: total, soft: !first };
                    result.push(format!("{}{}", gf(ctx), chunk));
                } else {
                    result.push(chunk);
                }
                offset += max_w;
                first = false;
            }
        }
        result
    }

    fn gutter_width(&self) -> usize {
        if let Some(ref gf) = self.left_gutter_func {
            string_width(&gf(GutterContext { index: 0, total_lines: 0, soft: false }))
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_and_scroll() {
        let mut m = Model::new();
        m.set_width(40);
        m.set_height(5);
        m.set_content("line1\nline2\nline3\nline4\nline5\nline6\nline7");
        assert!(!m.lines.is_empty());
        assert!(m.at_top());
        assert!(!m.at_bottom());
        m.scroll_down(2);
        assert_eq!(m.y_offset(), 2);
        m.goto_bottom();
        assert!(m.at_bottom());
        m.goto_top();
        assert!(m.at_top());
    }

    #[test]
    fn view_renders() {
        let mut m = Model::new();
        m.set_width(20);
        m.set_height(3);
        m.set_content("hello\nworld");
        let v = m.view();
        assert!(v.contains("hello"));
        assert!(v.contains("world"));
    }

    #[test]
    fn scroll_percent() {
        let mut m = Model::new();
        m.set_width(40);
        m.set_height(5);
        let content = (0..20).map(|i| format!("line {}", i)).collect::<Vec<_>>().join("\n");
        m.set_content(&content);
        assert_eq!(m.scroll_percent(), 0.0);
        m.goto_bottom();
        assert_eq!(m.scroll_percent(), 1.0);
    }
}


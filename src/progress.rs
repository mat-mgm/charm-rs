//! Progress bar component. Port of `bubbles/progress/progress.go`.
//!
//! Supports solid fill, gradient fill, and an optional spring-animated mode.
//! Use [`Model::view_as`] for a static render at an arbitrary percentage, or
//! [`Model::set_percent`] + [`Model::update`] for animated transitions.

use std::fmt::Write as FmtWrite;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use bubbletea_rs::{tick, Cmd, Msg};
use lipgloss_rs::{blend_1d, ansi::string_width, Color, Style};

use crate::internal::harmonica::Spring;

static LAST_ID: AtomicU64 = AtomicU64::new(0);

fn next_id() -> u64 {
    LAST_ID.fetch_add(1, Ordering::Relaxed) + 1
}

const FPS: u32 = 60;
const DEFAULT_WIDTH: i32 = 40;
const DEFAULT_FREQUENCY: f64 = 18.0;
const DEFAULT_DAMPING: f64 = 1.0;

/// Default filled char — half-block allows higher resolution color blending.
pub const DEFAULT_FULL_CHAR: char = '▌';
/// Alternative full block fill char.
pub const FULL_BLOCK: char = '█';
/// Default empty char.
pub const DEFAULT_EMPTY_CHAR: char = '░';

fn default_blend_start() -> Color { Color::parse("#5A56E0") }
fn default_blend_end()   -> Color { Color::parse("#EE6FF8") }
fn default_full_color()  -> Color { Color::parse("#7571F9") }
fn default_empty_color() -> Color { Color::parse("#606060") }

/// Animation tick for the animated progress bar.
#[derive(Debug, Clone, Copy)]
pub struct FrameMsg {
    id: u64,
    tag: u64,
}

/// A function that returns a fill color based on total and current percentage.
pub type ColorFunc = Box<dyn Fn(f64, f64) -> Color + Send>;

/// Animated progress bar.
///
/// Call [`Model::view_as`] to render a static bar, or use
/// [`Model::set_percent`] + [`Model::update`] for animated transitions.
pub struct Model {
    id: u64,
    tag: u64,

    /// Total width including the percentage readout (if shown).
    width: i32,

    /// Filled section character.
    pub full: char,
    /// Color for the filled section (solid fill).
    pub full_color: Color,

    /// Empty section character.
    pub empty: char,
    /// Color for the empty section.
    pub empty_color: Color,

    /// Show numeric percentage. Default `true`.
    pub show_percentage: bool,
    /// printf-style format for the percentage. Default `" %3.0f%%"`.
    pub percent_format: String,
    /// Style applied to the percentage text.
    pub percentage_style: Style,

    spring: Spring,
    spring_customized: bool,
    percent_shown: f64,
    target_percent: f64,
    velocity: f64,

    /// Colors to blend across the filled section. Empty → solid fill.
    blend: Vec<Color>,
    /// Scale the gradient to the filled width rather than the full bar width.
    scale_blend: bool,

    color_func: Option<ColorFunc>,
}

impl Model {
    pub fn new() -> Self {
        let mut m = Self {
            id: next_id(),
            tag: 0,
            width: DEFAULT_WIDTH,
            full: DEFAULT_FULL_CHAR,
            full_color: default_full_color(),
            empty: DEFAULT_EMPTY_CHAR,
            empty_color: default_empty_color(),
            show_percentage: true,
            percent_format: " %3.0f%%".into(),
            percentage_style: Style::new(),
            spring: Spring::new(FPS as f64, DEFAULT_FREQUENCY, DEFAULT_DAMPING),
            spring_customized: false,
            percent_shown: 0.0,
            target_percent: 0.0,
            velocity: 0.0,
            blend: vec![],
            scale_blend: false,
            color_func: None,
        };
        m.set_spring_options(DEFAULT_FREQUENCY, DEFAULT_DAMPING);
        m
    }

    // --- Builder options -------------------------------------------------------

    pub fn with_default_blend(self) -> Self {
        self.with_colors(&[default_blend_start(), default_blend_end()])
    }

    pub fn with_colors(mut self, colors: &[Color]) -> Self {
        match colors.len() {
            0 => {
                self.full_color = default_full_color();
                self.blend.clear();
                self.color_func = None;
            }
            1 => {
                self.full_color = colors[0].clone();
                self.blend.clear();
                self.color_func = None;
            }
            _ => {
                self.blend = colors.to_vec();
            }
        }
        self
    }

    pub fn with_color_func<F: Fn(f64, f64) -> Color + Send + 'static>(
        mut self,
        f: F,
    ) -> Self {
        self.color_func = Some(Box::new(f));
        self.blend.clear();
        self
    }

    pub fn with_fill_characters(mut self, full: char, empty: char) -> Self {
        self.full = full;
        self.empty = empty;
        self
    }

    pub fn without_percentage(mut self) -> Self {
        self.show_percentage = false;
        self
    }

    pub fn with_width(mut self, w: i32) -> Self {
        self.width = w;
        self
    }

    pub fn with_spring_options(mut self, frequency: f64, damping: f64) -> Self {
        self.set_spring_options(frequency, damping);
        self.spring_customized = true;
        self
    }

    pub fn with_scaled(mut self, enabled: bool) -> Self {
        self.scale_blend = enabled;
        self
    }

    // --- Mutable setters -------------------------------------------------------

    pub fn set_spring_options(&mut self, frequency: f64, damping: f64) {
        self.spring = Spring::new(FPS as f64, frequency, damping);
    }

    pub fn set_width(&mut self, w: i32) { self.width = w; }
    pub fn width(&self) -> i32 { self.width }

    // --- Animation API ---------------------------------------------------------

    /// Current target percentage.
    pub fn percent(&self) -> f64 { self.target_percent }

    /// Set the target percentage, returning a command to start/continue
    /// the animation.
    pub fn set_percent(&mut self, p: f64) -> Cmd {
        self.target_percent = p.clamp(0.0, 1.0);
        self.tag = self.tag.wrapping_add(1);
        self.next_frame()
    }

    pub fn incr_percent(&mut self, v: f64) -> Cmd {
        let t = self.target_percent + v;
        self.set_percent(t)
    }

    pub fn decr_percent(&mut self, v: f64) -> Cmd {
        let t = self.target_percent - v;
        self.set_percent(t)
    }

    /// Handle a [`FrameMsg`] to advance the animation.
    pub fn update(&mut self, msg: &Msg) -> Option<Cmd> {
        if let Some(f) = msg.downcast_ref::<FrameMsg>() {
            if f.id != self.id || f.tag != self.tag {
                return None;
            }
            if !self.is_animating() {
                return None;
            }
            let (np, nv) = self.spring.update(self.percent_shown, self.velocity, self.target_percent);
            self.percent_shown = np;
            self.velocity = nv;
            return Some(self.next_frame());
        }
        None
    }

    /// Render the animated bar at the current (interpolated) percentage.
    pub fn view(&self) -> String {
        self.view_as(self.percent_shown)
    }

    /// Render a static bar at the given `percent` (0.0–1.0).
    pub fn view_as(&self, percent: f64) -> String {
        let mut b = String::new();
        let pct_str = self.percentage_view(percent);
        self.bar_view(&mut b, percent, string_width(&pct_str));
        b.push_str(&pct_str);
        b
    }

    /// `false` once the bar reaches equilibrium and stops animating.
    pub fn is_animating(&self) -> bool {
        let dist = (self.percent_shown - self.target_percent).abs();
        !(dist < 0.001 && self.velocity.abs() < 0.01)
    }

    // --- Internal helpers -------------------------------------------------------

    fn next_frame(&self) -> Cmd {
        let id = self.id;
        let tag = self.tag;
        tick(
            Duration::from_nanos(1_000_000_000u64 / FPS as u64),
            move || FrameMsg { id, tag },
        )
    }

    fn percentage_view(&self, percent: f64) -> String {
        if !self.show_percentage {
            return String::new();
        }
        let p = percent.clamp(0.0, 1.0);
        let raw = format_percentage(&self.percent_format, p * 100.0);
        self.percentage_style
            .clone()
            .inline(true)
            .render(&[raw.as_str()])
    }

    fn bar_view(&self, b: &mut String, percent: f64, text_width: usize) {
        let tw = (self.width - text_width as i32).max(0) as usize;
        let fw = ((tw as f64 * percent).round() as usize).min(tw);

        let is_half_block = self.full == DEFAULT_FULL_CHAR;

        if let Some(ref cf) = self.color_func {
            let half_block_perc = 0.5 / tw.max(1) as f64;
            for i in 0..fw {
                let current = i as f64 / tw.max(1) as f64;
                let mut s = Style::new().foreground(cf(percent, current));
                if is_half_block {
                    s = s.background(cf(percent, (current + half_block_perc).min(1.0)));
                }
                let ch = self.full.to_string();
                b.push_str(&s.render(&[&ch]));
            }
        } else if !self.blend.is_empty() {
            let multiplier = if is_half_block { 2 } else { 1 };
            let blend_len = if self.scale_blend { fw * multiplier } else { tw * multiplier };
            let blend = blend_1d(blend_len.max(1), &self.blend);

            let mut bi = 0usize;
            let ch = self.full.to_string();
            for _ in 0..fw {
                if !is_half_block {
                    let s = Style::new().foreground(blend[bi].clone());
                    b.push_str(&s.render(&[&ch]));
                    bi += 1;
                } else if bi + 1 < blend.len() {
                    let s = Style::new()
                        .foreground(blend[bi].clone())
                        .background(blend[bi + 1].clone());
                    b.push_str(&s.render(&[&ch]));
                    bi += 2;
                }
            }
        } else {
            // Solid fill
            let filled: String = std::iter::repeat(self.full).take(fw).collect();
            let s = Style::new().foreground(self.full_color.clone());
            b.push_str(&s.render(&[&filled]));
        }

        // Empty fill
        let n = tw.saturating_sub(fw);
        let empty: String = std::iter::repeat(self.empty).take(n).collect();
        let s = Style::new().foreground(self.empty_color.clone());
        b.push_str(&s.render(&[&empty]));
    }
}

impl Default for Model {
    fn default() -> Self {
        Self::new()
    }
}

/// Format a percentage value using a simple printf-like format string.
/// Only supports `%{width}.{prec}f` and `%%`.
fn format_percentage(fmt: &str, val: f64) -> String {
    // Fast path for the common default format " %3.0f%%"
    if fmt == " %3.0f%%" {
        return format!(" {:3.0}%", val);
    }
    // Fallback: treat fmt as a literal with %% → %
    let s = fmt.replace("%%", "%");
    // Replace first %*f pattern with the formatted value
    if let Some(pct_pos) = s.find('%') {
        let rest = &s[pct_pos + 1..];
        // parse optional width.precision
        let (formatted, consumed) = parse_float_fmt(rest, val);
        let mut out = s[..pct_pos].to_string();
        out.push_str(&formatted);
        out.push_str(&rest[consumed..]);
        out
    } else {
        s
    }
}

fn parse_float_fmt(s: &str, val: f64) -> (String, usize) {
    let mut i = 0;
    let mut prec = 0usize;
    // skip optional width
    while i < s.len() && (s.as_bytes()[i].is_ascii_digit() || s.as_bytes()[i] == b'.') {
        if s.as_bytes()[i] == b'.' {
            i += 1;
            while i < s.len() && s.as_bytes()[i].is_ascii_digit() {
                prec = prec * 10 + (s.as_bytes()[i] - b'0') as usize;
                i += 1;
            }
            break;
        }
        i += 1;
    }
    // consume 'f'
    if i < s.len() && s.as_bytes()[i] == b'f' {
        i += 1;
    }
    let mut out = String::new();
    let _ = write!(out, "{:.prec$}", val, prec = prec);
    (out, i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_as_returns_string() {
        let m = Model::new();
        let s = m.view_as(0.5);
        assert!(!s.is_empty());
    }

    #[test]
    fn view_as_zero_and_full() {
        let m = Model::new().without_percentage().with_fill_characters('█', '░');
        let zero = m.view_as(0.0);
        let full = m.view_as(1.0);
        // zero: all empty; full: all filled
        assert!(full.contains('█'));
        assert!(zero.contains('░'));
    }

    #[test]
    fn gradient_fill() {
        let m = Model::new()
            .without_percentage()
            .with_fill_characters(FULL_BLOCK, '░')
            .with_colors(&[Color::parse("#ff0000"), Color::parse("#0000ff")]);
        let s = m.view_as(0.5);
        assert!(!s.is_empty());
    }

    #[test]
    fn set_percent_clamps() {
        let mut m = Model::new();
        let _ = m.set_percent(1.5);
        assert_eq!(m.percent(), 1.0);
        let _ = m.set_percent(-0.5);
        assert_eq!(m.percent(), 0.0);
    }
}

//! # lipgloss-rs
//!
//! A Rust port of [Lip Gloss](https://charm.land/lipgloss), style definitions
//! for nice terminal layouts. Lip Gloss is a declarative, CSS-like API for
//! styling and laying out terminal text; this port mirrors its public surface.
//!
//! ```
//! use lipgloss_rs as lipgloss;
//! use lipgloss::{Style, Color, border};
//!
//! let style = Style::new()
//!     .bold(true)
//!     .foreground(Color::parse("#FAFAFA"))
//!     .background(Color::parse("#7D56F4"))
//!     .padding(&[1, 2])
//!     .border(border::rounded_border(), &[]);
//!
//! let out = style.render(&["Hello, kitty"]);
//! assert!(out.contains("Hello, kitty"));
//! ```
//!
//! Like Lip Gloss, this crate produces ANSI-encoded strings; it does not own
//! the terminal. Rendered strings can be printed directly or fed to a TUI
//! runtime such as `bubbletea-rs`.

pub mod align;
pub mod ansi;
pub mod border;
pub mod canvas;
pub mod cellbuf;
pub mod color;
pub mod join;
pub mod layer;
pub mod list;
pub mod position;
pub mod ranges;
pub mod runes;
pub mod size;
pub mod style;
pub mod table;
pub mod tree;
pub mod whitespace;
pub mod wrap;

// --- Flat re-exports mirroring the `lipgloss.X` Go API ----------------------

pub use align::{align_text_horizontal, align_text_vertical};
pub use ansi::Underline;
pub use color::{
    alpha, blend_1d, blend_2d, complementary, complete, darken, detect_profile, is_dark_color,
    light_dark, lighten, Color, ColorProfile,
};
pub use join::{join_horizontal, join_vertical};
pub use position::{
    place, place_horizontal, place_vertical, Position, BOTTOM, CENTER, LEFT, RIGHT, TOP,
};
pub use ranges::{new_range, style_ranges, Range};
pub use runes::style_runes;
pub use size::{height, size, width};
pub use style::{Style, NBSP, NO_TAB_CONVERSION};
pub use whitespace::{with_whitespace_chars, with_whitespace_style, WhitespaceOption};
pub use wrap::wrap;

// Border presets are namespaced under `border::` (e.g. `border::rounded_border()`).
pub use border::Border;

// Compositing: Layer/Canvas/Compositor are namespaced under their modules.
pub use canvas::Canvas;
pub use layer::{Bounds, Compositor, Layer, LayerHit};

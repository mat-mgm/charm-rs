//! # bubbles-rs
//!
//! A Rust port of [Bubbles](https://github.com/charmbracelet/bubbles), the
//! official component library for [Bubble Tea](https://charm.land/bubbletea).
//! Built on top of the sibling `bubbletea-rs` runtime and `lipgloss-rs`
//! styling crates.
//!
//! Each module mirrors one Go sub-package; the flat re-exports below mirror
//! the `bubbles.X` Go surface (e.g. `bubbles::spinner::Model`).

pub mod cursor;
pub mod filepicker;
pub mod help;
pub mod key;
pub mod list;
pub mod paginator;
pub mod progress;
pub mod spinner;
pub mod stopwatch;
pub mod table;
pub mod textarea;
pub mod textinput;
pub mod timer;
pub mod viewport;

pub(crate) mod internal;

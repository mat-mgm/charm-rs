//! Virtual cursor model used by `textinput` and `textarea`.
//! Port of `bubbles/cursor/cursor.go`.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use bubbletea_rs::{cmd, msg, tick, BlurMsg, Cmd, FocusMsg, Msg};
use lipgloss_rs::Style;

const DEFAULT_BLINK_SPEED: Duration = Duration::from_millis(530);

static LAST_ID: AtomicU64 = AtomicU64::new(0);

fn next_id() -> u64 {
    LAST_ID.fetch_add(1, Ordering::Relaxed) + 1
}

/// Initialization message produced by [`blink`]. Internal.
#[derive(Debug, Clone, Copy)]
struct InitialBlinkMsg;

/// Message that drives a single blink transition.
///
/// Carries the originating cursor's `id` and a per-cursor `tag` so stale
/// messages from a previous `blink` cycle are ignored.
#[derive(Debug, Clone, Copy)]
pub struct BlinkMsg {
    pub id: u64,
    pub tag: u64,
}

/// Cursor behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Blink,
    Static,
    Hide,
}

impl std::fmt::Display for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Mode::Blink => "blink",
            Mode::Static => "static",
            Mode::Hide => "hidden",
        })
    }
}

/// Virtual cursor.
#[derive(Clone)]
pub struct Model {
    /// Style used when the cursor is visible (drawn in reverse).
    pub style: Style,
    /// Style used when the cursor is hidden (just the underlying char).
    pub text_style: Style,
    /// Time between blink transitions.
    pub blink_speed: Duration,
    /// `true` while the cursor is in its hidden phase of the blink cycle.
    pub is_blinked: bool,
    char: String,
    id: u64,
    focus: bool,
    blink_tag: u64,
    mode: Mode,
}

impl Default for Model {
    fn default() -> Self {
        Self::new()
    }
}

impl Model {
    pub fn new() -> Self {
        Self {
            style: Style::new(),
            text_style: Style::new(),
            blink_speed: DEFAULT_BLINK_SPEED,
            is_blinked: true,
            char: String::new(),
            id: next_id(),
            focus: false,
            blink_tag: 0,
            mode: Mode::Blink,
        }
    }

    pub fn update(&mut self, msg: &Msg) -> Option<Cmd> {
        if msg.downcast_ref::<InitialBlinkMsg>().is_some() {
            if self.mode != Mode::Blink || !self.focus {
                return None;
            }
            return self.blink();
        }
        if msg.downcast_ref::<FocusMsg>().is_some() {
            return self.focus();
        }
        if msg.downcast_ref::<BlurMsg>().is_some() {
            self.blur();
            return None;
        }
        if let Some(b) = msg.downcast_ref::<BlinkMsg>() {
            if self.mode != Mode::Blink || !self.focus {
                return None;
            }
            if b.id != self.id || b.tag != self.blink_tag {
                return None;
            }
            self.is_blinked = !self.is_blinked;
            return self.blink();
        }
        None
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: Mode) -> Option<Cmd> {
        self.mode = mode;
        self.is_blinked = self.mode == Mode::Hide || !self.focus;
        if mode == Mode::Blink {
            return Some(blink());
        }
        None
    }

    pub fn blink(&mut self) -> Option<Cmd> {
        if self.mode != Mode::Blink {
            return None;
        }
        self.blink_tag = self.blink_tag.wrapping_add(1);
        let bm = BlinkMsg {
            id: self.id,
            tag: self.blink_tag,
        };
        Some(tick(self.blink_speed, move || bm))
    }

    pub fn focus(&mut self) -> Option<Cmd> {
        self.focus = true;
        self.is_blinked = self.mode == Mode::Hide;
        if self.mode == Mode::Blink {
            return self.blink();
        }
        None
    }

    pub fn blur(&mut self) {
        self.focus = false;
        self.is_blinked = true;
    }

    pub fn set_char(&mut self, char: impl Into<String>) {
        self.char = char.into();
    }

    pub fn view(&self) -> String {
        if self.is_blinked {
            self.text_style.clone().inline(true).render(&[&self.char])
        } else {
            self.style
                .clone()
                .inline(true)
                .reverse(true)
                .render(&[&self.char])
        }
    }
}

/// Top-level command that kicks off cursor blinking. Equivalent to
/// `cursor.Blink` in Go.
pub fn blink() -> Cmd {
    cmd(async { Some(msg(InitialBlinkMsg)) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_mode_is_blink() {
        let m = Model::new();
        assert_eq!(m.mode(), Mode::Blink);
        assert!(m.is_blinked);
    }

    #[test]
    fn focus_starts_blinking() {
        let mut m = Model::new();
        let cmd = m.focus();
        assert!(cmd.is_some());
        assert!(!m.is_blinked);
    }

    #[test]
    fn set_mode_hide_hides_cursor() {
        let mut m = Model::new();
        m.focus();
        m.set_mode(Mode::Hide);
        assert!(m.is_blinked);
    }

    #[test]
    fn unique_ids() {
        let a = Model::new();
        let b = Model::new();
        assert_ne!(a.id, b.id);
    }
}

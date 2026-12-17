//! Animated spinner component. Port of `bubbles/spinner/spinner.go`.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use bubbletea_rs::{tick, Cmd, Msg};
use lipgloss_rs::Style;

static LAST_ID: AtomicU64 = AtomicU64::new(0);

fn next_id() -> u64 {
    LAST_ID.fetch_add(1, Ordering::Relaxed) + 1
}

/// A set of frames and a frame interval.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spinner {
    pub frames: Vec<&'static str>,
    pub fps: Duration,
}

const fn fps(div: u32) -> Duration {
    Duration::from_nanos(1_000_000_000u64 / div as u64)
}

macro_rules! spinner {
    ($name:ident, $div:expr, [$($f:expr),* $(,)?]) => {
        pub fn $name() -> Spinner {
            Spinner { frames: vec![$($f),*], fps: fps($div) }
        }
    };
}

spinner!(line, 10, ["|", "/", "-", "\\"]);
spinner!(dot, 10, ["⣾ ", "⣽ ", "⣻ ", "⢿ ", "⡿ ", "⣟ ", "⣯ ", "⣷ "]);
spinner!(mini_dot, 12, ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]);
spinner!(jump, 10, ["⢄", "⢂", "⢁", "⡁", "⡈", "⡐", "⡠"]);
spinner!(pulse, 8, ["█", "▓", "▒", "░"]);
spinner!(points, 7, ["∙∙∙", "●∙∙", "∙●∙", "∙∙●"]);
spinner!(globe, 4, ["🌍", "🌎", "🌏"]);
spinner!(moon, 8, ["🌑", "🌒", "🌓", "🌔", "🌕", "🌖", "🌗", "🌘"]);
spinner!(monkey, 3, ["🙈", "🙉", "🙊"]);
spinner!(meter, 7, ["▱▱▱", "▰▱▱", "▰▰▱", "▰▰▰", "▰▰▱", "▰▱▱", "▱▱▱"]);
spinner!(hamburger, 3, ["☱", "☲", "☴", "☲"]);
spinner!(ellipsis, 3, ["", ".", "..", "..."]);

/// Tick message indicating the spinner should render the next frame.
#[derive(Debug, Clone, Copy)]
pub struct TickMsg {
    pub id: u64,
    tag: u64,
}

/// Spinner state.
#[derive(Clone)]
pub struct Model {
    /// Frame set & FPS. Replace via [`Model::with_spinner`] or by assigning.
    pub spinner: Spinner,
    /// Style applied to each rendered frame.
    pub style: Style,
    frame: usize,
    id: u64,
    tag: u64,
}

impl Default for Model {
    fn default() -> Self {
        Self::new()
    }
}

impl Model {
    pub fn new() -> Self {
        Self {
            spinner: line(),
            style: Style::new(),
            frame: 0,
            id: next_id(),
            tag: 0,
        }
    }

    pub fn with_spinner(mut self, s: Spinner) -> Self {
        self.spinner = s;
        self
    }

    pub fn with_style(mut self, s: Style) -> Self {
        self.style = s;
        self
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    /// Drive the spinner with an incoming message. Returns the next tick if
    /// the message advances this spinner.
    pub fn update(&mut self, msg: &Msg) -> Option<Cmd> {
        if let Some(t) = msg.downcast_ref::<TickMsg>() {
            if t.id > 0 && t.id != self.id {
                return None;
            }
            if t.tag > 0 && t.tag != self.tag {
                return None;
            }
            self.frame += 1;
            if self.frame >= self.spinner.frames.len() {
                self.frame = 0;
            }
            self.tag = self.tag.wrapping_add(1);
            return Some(self.tick_cmd());
        }
        None
    }

    /// Render the current frame.
    pub fn view(&self) -> String {
        if self.frame >= self.spinner.frames.len() {
            return "(error)".into();
        }
        self.style.clone().render(&[self.spinner.frames[self.frame]])
    }

    /// Command to start the spinner — call once at init.
    pub fn tick(&self) -> Cmd {
        self.tick_cmd()
    }

    fn tick_cmd(&self) -> Cmd {
        let msg = TickMsg {
            id: self.id,
            tag: self.tag,
        };
        tick(self.spinner.fps, move || msg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_line() {
        let m = Model::new();
        assert_eq!(m.spinner.frames, line().frames);
        assert_eq!(m.spinner.fps, line().fps);
    }

    #[test]
    fn with_spinner_overrides() {
        let custom = Spinner {
            frames: vec!["a", "b"],
            fps: Duration::from_millis(50),
        };
        let m = Model::new().with_spinner(custom.clone());
        assert_eq!(m.spinner, custom);
    }

    #[test]
    fn builtins_present() {
        for s in [
            line(),
            dot(),
            mini_dot(),
            jump(),
            pulse(),
            points(),
            globe(),
            moon(),
            monkey(),
            meter(),
            hamburger(),
            ellipsis(),
        ] {
            assert!(!s.frames.is_empty());
        }
    }

    #[test]
    fn unique_ids() {
        assert_ne!(Model::new().id(), Model::new().id());
    }
}

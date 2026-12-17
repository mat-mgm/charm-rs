//! Countdown timer component. Port of `bubbles/timer/timer.go`.

use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

use bubbletea_rs::{tick, Cmd, Msg};

static LAST_ID: AtomicI64 = AtomicI64::new(0);

fn next_id() -> i64 {
    LAST_ID.fetch_add(1, Ordering::Relaxed) + 1
}

// --- Messages ----------------------------------------------------------------

/// Sent on every timer tick.
#[derive(Debug, Clone, Copy)]
pub struct TickMsg {
    pub id:      i64,
    pub timeout: bool,
    tag: i64,
}

/// Sent once when the timer reaches zero.
#[derive(Debug, Clone, Copy)]
pub struct TimeoutMsg {
    pub id: i64,
}

/// Start or stop the timer.
#[derive(Debug, Clone, Copy)]
pub struct StartStopMsg {
    pub id:      i64,
    pub running: bool,
}

// --- Model -------------------------------------------------------------------

/// Countdown timer.
pub struct Model {
    /// Remaining time.
    pub timeout:  Duration,
    /// Tick interval. Default: 1 second.
    pub interval: Duration,

    id:      i64,
    tag:     i64,
    running: bool,
}

impl Model {
    pub fn new(timeout: Duration) -> Self {
        Self::with_interval(timeout, Duration::from_secs(1))
    }

    pub fn with_interval(timeout: Duration, interval: Duration) -> Self {
        Self {
            timeout,
            interval,
            id:      next_id(),
            tag:     0,
            running: true,
        }
    }

    pub fn id(&self) -> i64 { self.id }

    pub fn running(&self) -> bool {
        !self.timedout() && self.running
    }

    pub fn timedout(&self) -> bool {
        self.timeout.is_zero()
    }

    /// Initial tick command — call once when embedding in an app.
    pub fn init(&self) -> Cmd { self.tick_cmd() }

    /// Start the timer (or resume after stop).
    pub fn start(&mut self) -> Cmd {
        self.start_stop(true)
    }

    /// Stop/pause the timer.
    pub fn stop(&mut self) -> Cmd {
        self.start_stop(false)
    }

    /// Toggle between running and stopped.
    pub fn toggle(&mut self) -> Cmd {
        let r = self.running();
        self.start_stop(!r)
    }

    pub fn update(&mut self, msg: &Msg) -> Option<Cmd> {
        if let Some(m) = msg.downcast_ref::<StartStopMsg>() {
            if m.id != 0 && m.id != self.id { return None; }
            self.running = m.running;
            return Some(self.tick_cmd());
        }

        if let Some(m) = msg.downcast_ref::<TickMsg>() {
            if !self.running() { return None; }
            if m.id != 0 && m.id != self.id { return None; }
            if m.tag > 0 && m.tag != self.tag { return None; }

            self.timeout = self.timeout.checked_sub(self.interval).unwrap_or(Duration::ZERO);

            let cmds: Vec<Option<Cmd>> = vec![
                Some(self.tick_cmd()),
                self.timedout_cmd(),
            ];
            return bubbletea_rs::batch(cmds);
        }

        None
    }

    pub fn view(&self) -> String {
        format!("{:.1}s", self.timeout.as_secs_f64())
    }

    // --- Internal -------------------------------------------------------------

    fn tick_cmd(&self) -> Cmd {
        let id  = self.id;
        let tag = self.tag;
        let timed_out = self.timedout();
        tick(self.interval, move || TickMsg { id, tag, timeout: timed_out })
    }

    fn timedout_cmd(&self) -> Option<Cmd> {
        if !self.timedout() { return None; }
        let id = self.id;
        Some(tick(Duration::ZERO, move || TimeoutMsg { id }))
    }

    fn start_stop(&self, running: bool) -> Cmd {
        let id = self.id;
        tick(Duration::ZERO, move || StartStopMsg { id, running })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_down() {
        let mut m = Model::new(Duration::from_secs(3));
        assert!(!m.timedout());
        assert!(m.running());

        // Simulate three ticks.
        for _ in 0..3 {
            let msg: Msg = Box::new(TickMsg { id: m.id, tag: m.tag, timeout: false });
            m.update(&msg);
        }
        assert!(m.timedout());
    }

    #[test]
    fn stop_prevents_tick() {
        let mut m = Model::with_interval(
            Duration::from_secs(5),
            Duration::from_millis(100),
        );
        m.running = false;
        assert!(!m.running());
        let msg: Msg = Box::new(TickMsg { id: m.id, tag: m.tag, timeout: false });
        m.update(&msg);
        // Timeout should still be 5s since it wasn't running.
        assert_eq!(m.timeout, Duration::from_secs(5));
    }

    #[test]
    fn view_renders() {
        let m = Model::new(Duration::from_secs(10));
        let v = m.view();
        assert!(v.contains("10"));
    }

    #[test]
    fn start_stop_msg_sets_running() {
        let mut m = Model::new(Duration::from_secs(5));
        m.running = false;
        let msg: Msg = Box::new(StartStopMsg { id: m.id, running: true });
        m.update(&msg);
        assert!(m.running);
    }
}

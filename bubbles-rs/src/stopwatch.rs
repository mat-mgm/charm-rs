//! Stopwatch component. Port of `bubbles/stopwatch/stopwatch.go`.

use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

use bubbletea_rs::{tick, Cmd, Msg};

static LAST_ID: AtomicI64 = AtomicI64::new(0);

fn next_id() -> i64 {
    LAST_ID.fetch_add(1, Ordering::Relaxed) + 1
}

// --- Messages ----------------------------------------------------------------

/// Sent on every stopwatch tick.
#[derive(Debug, Clone, Copy)]
pub struct TickMsg {
    pub id: i64,
    tag: i64,
}

/// Start or stop the stopwatch.
#[derive(Debug, Clone, Copy)]
pub struct StartStopMsg {
    pub id:      i64,
    pub running: bool,
}

/// Reset the stopwatch to zero.
#[derive(Debug, Clone, Copy)]
pub struct ResetMsg {
    pub id: i64,
}

// --- Model -------------------------------------------------------------------

/// Elapsed time stopwatch.
pub struct Model {
    elapsed: Duration,
    /// Tick interval. Default: 1 second.
    pub interval: Duration,
    id:      i64,
    tag:     i64,
    running: bool,
}

impl Model {
    pub fn new() -> Self {
        Self::with_interval(Duration::from_secs(1))
    }

    pub fn with_interval(interval: Duration) -> Self {
        Self {
            elapsed: Duration::ZERO,
            interval,
            id:      next_id(),
            tag:     0,
            running: false,
        }
    }

    pub fn id(&self) -> i64 { self.id }

    pub fn running(&self) -> bool { self.running }

    pub fn elapsed(&self) -> Duration { self.elapsed }

    /// Start the stopwatch. Returns a command sequence that sets running and then
    /// fires the first tick.
    pub fn start(&self) -> Option<Cmd> {
        let id      = self.id;
        let tag     = self.tag;
        let interval = self.interval;
        let start_cmd: Cmd = tick(Duration::ZERO, move || StartStopMsg { id, running: true });
        let tick_cmd:  Cmd = tick(interval, move || TickMsg { id, tag });
        bubbletea_rs::sequence(vec![Some(start_cmd), Some(tick_cmd)])
    }

    /// Stop the stopwatch.
    pub fn stop(&self) -> Cmd {
        let id = self.id;
        tick(Duration::ZERO, move || StartStopMsg { id, running: false })
    }

    /// Toggle between running and stopped.
    pub fn toggle(&self) -> Option<Cmd> {
        if self.running { Some(self.stop()) } else { self.start() }
    }

    /// Reset elapsed time to zero.
    pub fn reset(&self) -> Cmd {
        let id = self.id;
        tick(Duration::ZERO, move || ResetMsg { id })
    }

    /// Initial command — start the stopwatch when embedding in an app.
    pub fn init(&self) -> Option<Cmd> { self.start() }

    pub fn update(&mut self, msg: &Msg) -> Option<Cmd> {
        if let Some(m) = msg.downcast_ref::<StartStopMsg>() {
            if m.id != self.id { return None; }
            self.running = m.running;
            return None;
        }

        if let Some(m) = msg.downcast_ref::<ResetMsg>() {
            if m.id != self.id { return None; }
            self.elapsed = Duration::ZERO;
            return None;
        }

        if let Some(m) = msg.downcast_ref::<TickMsg>() {
            if !self.running || m.id != self.id { return None; }
            if m.tag > 0 && m.tag != self.tag { return None; }

            self.elapsed += self.interval;
            self.tag = self.tag.wrapping_add(1);

            let id  = self.id;
            let tag = self.tag;
            let interval = self.interval;
            return Some(tick(interval, move || TickMsg { id, tag }));
        }

        None
    }

    pub fn view(&self) -> String {
        format!("{:.1}s", self.elapsed.as_secs_f64())
    }
}

impl Default for Model {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_increments() {
        let mut m = Model::with_interval(Duration::from_millis(100));
        m.running = true;

        for _ in 0..5 {
            let msg: Msg = Box::new(TickMsg { id: m.id, tag: m.tag, });
            m.update(&msg);
        }
        assert_eq!(m.elapsed(), Duration::from_millis(500));
    }

    #[test]
    fn stopped_does_not_tick() {
        let mut m = Model::with_interval(Duration::from_millis(100));
        // Default running=false.
        let msg: Msg = Box::new(TickMsg { id: m.id, tag: m.tag });
        m.update(&msg);
        assert_eq!(m.elapsed(), Duration::ZERO);
    }

    #[test]
    fn reset_clears_elapsed() {
        let mut m = Model::with_interval(Duration::from_millis(100));
        m.running = true;
        let tick_msg: Msg = Box::new(TickMsg { id: m.id, tag: m.tag });
        m.update(&tick_msg);
        assert!(m.elapsed() > Duration::ZERO);

        let reset_msg: Msg = Box::new(ResetMsg { id: m.id });
        m.update(&reset_msg);
        assert_eq!(m.elapsed(), Duration::ZERO);
    }

    #[test]
    fn start_stop_toggle() {
        let mut m = Model::new();
        assert!(!m.running());
        let msg: Msg = Box::new(StartStopMsg { id: m.id, running: true });
        m.update(&msg);
        assert!(m.running());
        let msg: Msg = Box::new(StartStopMsg { id: m.id, running: false });
        m.update(&msg);
        assert!(!m.running());
    }

    #[test]
    fn view_renders() {
        let mut m = Model::with_interval(Duration::from_secs(1));
        m.running = true;
        let msg: Msg = Box::new(TickMsg { id: m.id, tag: m.tag });
        m.update(&msg);
        let v = m.view();
        assert!(v.contains("1.0"));
    }
}

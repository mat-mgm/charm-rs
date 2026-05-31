//! Animated progress bar. Press 'q' or ctrl+c to quit.

use std::time::Duration;
use bubbles_rs::progress;
use bubbletea_rs as tea;

#[derive(Debug, Clone, Copy)]
struct Tick;

struct App {
    progress: progress::Model,
    pct: f64,
}

impl tea::Model for App {
    fn init(&mut self) -> Option<tea::Cmd> {
        Some(tea::tick(Duration::from_millis(50), || Tick))
    }

    fn update(&mut self, msg: tea::Msg) -> Option<tea::Cmd> {
        if let Some(kp) = msg.downcast_ref::<tea::KeyPressMsg>() {
            let s = kp.to_string();
            if s == "q" || s == "ctrl+c" {
                return Some(tea::quit());
            }
        }
        if msg.downcast_ref::<Tick>().is_some() {
            self.pct = (self.pct + 0.01).min(1.0);
            let cmd = self.progress.set_percent(self.pct);
            if self.pct >= 1.0 {
                return Some(tea::quit());
            }
            return tea::batch(vec![
                Some(cmd),
                Some(tea::tick(Duration::from_millis(50), || Tick)),
            ]);
        }
        self.progress.update(&msg)
    }

    fn view(&self) -> tea::View {
        tea::View::new(format!(
            "\n  {}\n\n  press q to quit\n",
            self.progress.view()
        ))
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    let mut prog = progress::Model::new();
    prog.set_width(40);
    tea::Program::new(App { progress: prog, pct: 0.0 }).run().await?;
    Ok(())
}

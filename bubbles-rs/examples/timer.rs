//! Countdown timer. Press 'q' or ctrl+c to quit.

use std::time::Duration;
use bubbles_rs::timer::{self, TimeoutMsg};
use bubbletea_rs as tea;

struct App {
    timer: timer::Model,
    done:  bool,
}

impl tea::Model for App {
    fn init(&mut self) -> Option<tea::Cmd> {
        Some(self.timer.init())
    }

    fn update(&mut self, msg: tea::Msg) -> Option<tea::Cmd> {
        if let Some(kp) = msg.downcast_ref::<tea::KeyPressMsg>() {
            let s = kp.to_string();
            if s == "q" || s == "ctrl+c" {
                return Some(tea::quit());
            }
        }
        if msg.downcast_ref::<TimeoutMsg>().is_some() {
            self.done = true;
            return Some(tea::quit());
        }
        self.timer.update(&msg)
    }

    fn view(&self) -> tea::View {
        let body = if self.done {
            "Time's up!\n".into()
        } else {
            format!("Time left: {}  (q to quit)\n", self.timer.view())
        };
        tea::View::new(body)
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    let t = timer::Model::with_interval(Duration::from_secs(10), Duration::from_secs(1));
    tea::Program::new(App { timer: t, done: false }).run().await?;
    Ok(())
}

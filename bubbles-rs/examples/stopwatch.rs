//! Stopwatch. Space to toggle start/stop, 'r' to reset, 'q'/ctrl+c to quit.

use bubbles_rs::stopwatch;
use bubbletea_rs as tea;

struct App {
    sw: stopwatch::Model,
}

impl tea::Model for App {
    fn init(&mut self) -> Option<tea::Cmd> {
        self.sw.start()
    }

    fn update(&mut self, msg: tea::Msg) -> Option<tea::Cmd> {
        if let Some(kp) = msg.downcast_ref::<tea::KeyPressMsg>() {
            let s = kp.to_string();
            match s.as_str() {
                "q" | "ctrl+c" => return Some(tea::quit()),
                " " => return self.sw.toggle(),
                "r" => return Some(self.sw.reset()),
                _ => {}
            }
        }
        self.sw.update(&msg)
    }

    fn view(&self) -> tea::View {
        let status = if self.sw.running() { "running" } else { "paused" };
        tea::View::new(format!(
            "Elapsed: {}  [{}]\n  space=toggle  r=reset  q=quit\n",
            self.sw.view(), status
        ))
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    tea::Program::new(App { sw: stopwatch::Model::new() }).run().await?;
    Ok(())
}

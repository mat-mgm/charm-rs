//! Animated spinner. Press 'q' or ctrl+c to quit.

use bubbles_rs::spinner;
use bubbletea_rs as tea;

struct App {
    spinner: spinner::Model,
}

impl tea::Model for App {
    fn init(&mut self) -> Option<tea::Cmd> {
        Some(self.spinner.tick())
    }

    fn update(&mut self, msg: tea::Msg) -> Option<tea::Cmd> {
        if let Some(kp) = msg.downcast_ref::<tea::KeyPressMsg>() {
            let s = kp.to_string();
            if s == "q" || s == "ctrl+c" {
                return Some(tea::quit());
            }
        }
        self.spinner.update(&msg)
    }

    fn view(&self) -> tea::View {
        tea::View::new(format!("{} Working…  press q to quit\n", self.spinner.view()))
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    let mut sp = spinner::Model::new();
    sp.spinner = spinner::dot();
    tea::Program::new(App { spinner: sp }).run().await?;
    Ok(())
}

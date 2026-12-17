//! Scrollable viewport. Press 'q' or ctrl+c to quit.

use bubbles_rs::viewport;
use bubbletea_rs as tea;

struct App {
    vp: viewport::Model,
}

impl tea::Model for App {
    fn init(&mut self) -> Option<tea::Cmd> { None }

    fn update(&mut self, msg: tea::Msg) -> Option<tea::Cmd> {
        if let Some(kp) = msg.downcast_ref::<tea::KeyPressMsg>() {
            let s = kp.to_string();
            if s == "q" || s == "ctrl+c" {
                return Some(tea::quit());
            }
        }
        self.vp.update(&msg)
    }

    fn view(&self) -> tea::View {
        tea::View::new(format!(
            "Viewport  ({:.0}%)  j/k or ↑/↓ to scroll  q to quit\n\n{}\n",
            self.vp.scroll_percent() * 100.0,
            self.vp.view()
        ))
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    let content = (1..=40)
        .map(|i| format!("Line {i:2}: the quick brown fox jumps over the lazy dog"))
        .collect::<Vec<_>>()
        .join("\n");

    let mut vp = viewport::Model::new();
    vp.set_width(60);
    vp.set_height(10);
    vp.set_content(&content);

    tea::Program::new(App { vp }).run().await?;
    Ok(())
}

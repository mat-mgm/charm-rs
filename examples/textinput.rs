//! Single-line text input. Press Enter to submit, Escape or ctrl+c to quit.

use bubbles_rs::textinput;
use bubbletea_rs as tea;

struct App {
    input:    textinput::Model,
    submitted: Option<String>,
}

impl tea::Model for App {
    fn init(&mut self) -> Option<tea::Cmd> {
        self.input.focus()
    }

    fn update(&mut self, msg: tea::Msg) -> Option<tea::Cmd> {
        if let Some(kp) = msg.downcast_ref::<tea::KeyPressMsg>() {
            let s = kp.to_string();
            match s.as_str() {
                "ctrl+c" | "esc" => return Some(tea::quit()),
                "enter" => {
                    self.submitted = Some(self.input.value());
                    return Some(tea::quit());
                }
                _ => {}
            }
        }
        self.input.update(&msg)
    }

    fn view(&self) -> tea::View {
        let body = if let Some(ref val) = self.submitted {
            format!("You typed: {val}\n")
        } else {
            format!("What's your name?\n\n  {}\n\n  (enter to submit, esc to quit)\n",
                self.input.view())
        };
        tea::View::new(body)
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    let mut input = textinput::Model::new();
    input.prompt = "  > ".into();
    input.placeholder = "e.g. Alice".into();
    tea::Program::new(App { input, submitted: None }).run().await?;
    Ok(())
}

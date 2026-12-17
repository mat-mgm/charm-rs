//! Multi-line text editor. ctrl+c or esc to quit.

use bubbles_rs::textarea;
use bubbletea_rs as tea;

struct App {
    editor: textarea::Model,
}

impl tea::Model for App {
    fn init(&mut self) -> Option<tea::Cmd> {
        self.editor.focus();
        None
    }

    fn update(&mut self, msg: tea::Msg) -> Option<tea::Cmd> {
        if let Some(kp) = msg.downcast_ref::<tea::KeyPressMsg>() {
            let s = kp.to_string();
            if s == "ctrl+c" || s == "esc" {
                return Some(tea::quit());
            }
        }
        self.editor.update(&msg)
    }

    fn view(&self) -> tea::View {
        tea::View::new(format!(
            "Type something (ctrl+c to quit):\n\n{}\n",
            self.editor.view()
        ))
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    let mut ed = textarea::Model::new();
    ed.set_width(60);
    ed.set_height(8);
    ed.placeholder = "Start typing…".into();
    tea::Program::new(App { editor: ed }).run().await?;
    Ok(())
}

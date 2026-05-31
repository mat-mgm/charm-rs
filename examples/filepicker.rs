//! File picker. Navigate with j/k, open dirs with Enter/l, go back with h/esc.
//! Press 'q' or ctrl+c to quit. Press Enter on a file to select it.

use bubbles_rs::filepicker;
use bubbletea_rs as tea;

struct App {
    fp:       filepicker::Model,
    selected: Option<String>,
}

impl tea::Model for App {
    fn init(&mut self) -> Option<tea::Cmd> {
        Some(self.fp.init())
    }

    fn update(&mut self, msg: tea::Msg) -> Option<tea::Cmd> {
        if let Some(kp) = msg.downcast_ref::<tea::KeyPressMsg>() {
            let s = kp.to_string();
            if s == "q" || s == "ctrl+c" {
                return Some(tea::quit());
            }
        }

        let (selected, path) = self.fp.did_select_file(&msg);
        if selected {
            self.selected = Some(path.to_string());
            return Some(tea::quit());
        }

        self.fp.update(&msg)
    }

    fn view(&self) -> tea::View {
        let header = format!(
            "  {}\n\n",
            self.fp.current_directory.display()
        );
        let body = if let Some(ref p) = self.selected {
            format!("Selected: {p}\n")
        } else {
            format!("{}{}  j/k=nav  enter=select  h=back  q=quit\n",
                header, self.fp.view())
        };
        tea::View::new(body)
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    let mut fp = filepicker::Model::new();
    fp.set_height(12);
    fp.show_size = false;
    tea::Program::new(App { fp, selected: None }).run().await?;
    Ok(())
}

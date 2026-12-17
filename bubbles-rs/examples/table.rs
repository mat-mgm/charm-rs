//! Table with keyboard navigation. Press 'q' or ctrl+c to quit.

use bubbles_rs::table::{self, Column, Row};
use bubbletea_rs as tea;

struct App {
    table: table::Model,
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
        self.table.update(&msg)
    }

    fn view(&self) -> tea::View {
        let selected = self.table.selected_row()
            .map(|r| format!("Selected: {} ({})", r[0], r[1]))
            .unwrap_or_default();
        tea::View::new(format!(
            "\n{}\n\n  {}\n  j/k to navigate  q to quit\n",
            self.table.view(),
            selected
        ))
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    let cols = vec![
        Column { title: "Name".into(),    width: 15 },
        Column { title: "Language".into(), width: 12 },
        Column { title: "Stars".into(),   width: 8  },
    ];
    let rows: Vec<Row> = vec![
        vec!["Charm".into(),     "Go".into(),   "14k".into()],
        vec!["BubbleTea".into(), "Go".into(),   "28k".into()],
        vec!["Lipgloss".into(),  "Go".into(),   "8k".into()],
        vec!["Bubbletea-rs".into(), "Rust".into(), "★".into()],
    ];
    let t = table::Model::new()
        .with_columns(cols)
        .with_rows(rows)
        .with_height(8)
        .with_width(40)
        .with_focused(true);
    tea::Program::new(App { table: t }).run().await?;
    Ok(())
}

//! Interactive multi-group project scaffolder.
//! Showcases `huh-rs` (`Form`, `Group`, `Input`, `Select`, `MultiSelect`, `Confirm`)
//! embedded inside `bubbletea-rs`, styled with `lipgloss-rs`, and rendered on
//! completion with `glamour-rs`.
//!
//! Run with: `cargo run --example project_wizard`

use std::sync::{Arc, Mutex};

use bubbletea_rs as tea;
use glamour_rs::{Style as GlamourStyle, TermRenderer};
use huh_rs::field::confirm::Confirm;
use huh_rs::field::input::Input;
use huh_rs::field::multiselect::MultiSelect;
use huh_rs::field::select::{FieldOption, Select};
use huh_rs::{field, group, Field, Form, FormState};
use lipgloss_rs::{border, join_horizontal, join_vertical, Color, Style, LEFT, TOP};

#[derive(Clone)]
struct Blueprint {
    name: String,
    template: String,
    crates: Vec<String>,
    nix_flake: bool,
}

impl Default for Blueprint {
    fn default() -> Self {
        Self {
            name: String::new(),
            template: "Elm Dashboard".into(),
            crates: Vec::new(),
            nix_flake: true,
        }
    }
}

struct SyncedInput {
    inner: Input,
    bp: Arc<Mutex<Blueprint>>,
}

impl Field for SyncedInput {
    fn update(&mut self, msg: &tea::Msg) -> Option<tea::Cmd> {
        let cmd = self.inner.update(msg);
        if let Ok(mut bp) = self.bp.lock() {
            bp.name = self.inner.value();
        }
        cmd
    }
    fn view(&self) -> String { self.inner.view() }
    fn focus(&mut self) -> Option<tea::Cmd> { self.inner.focus() }
    fn blur(&mut self) {
        self.inner.blur();
        if let Ok(mut bp) = self.bp.lock() {
            bp.name = self.inner.value();
        }
    }
    fn is_done(&self) -> bool { self.inner.is_done() }
    fn validate(&self) -> Result<(), String> { self.inner.validate() }
    fn key(&self) -> Option<&str> { self.inner.key() }
}

struct SyncedSelect {
    inner: Select<&'static str>,
    bp: Arc<Mutex<Blueprint>>,
}

impl Field for SyncedSelect {
    fn update(&mut self, msg: &tea::Msg) -> Option<tea::Cmd> {
        let cmd = self.inner.update(msg);
        if let Ok(mut bp) = self.bp.lock() {
            bp.template = self.inner.selected_string();
        }
        cmd
    }
    fn view(&self) -> String { self.inner.view() }
    fn focus(&mut self) -> Option<tea::Cmd> { self.inner.focus() }
    fn blur(&mut self) {
        self.inner.blur();
        if let Ok(mut bp) = self.bp.lock() {
            bp.template = self.inner.selected_string();
        }
    }
    fn is_done(&self) -> bool { self.inner.is_done() }
    fn validate(&self) -> Result<(), String> { self.inner.validate() }
    fn key(&self) -> Option<&str> { self.inner.key() }
}

struct SyncedMultiSelect {
    inner: MultiSelect<&'static str>,
    bp: Arc<Mutex<Blueprint>>,
}

impl SyncedMultiSelect {
    fn sync(&self) {
        if let Ok(mut bp) = self.bp.lock() {
            let mut vals: Vec<String> = self.inner.values().into_iter().map(|s| (*s).to_string()).collect();
            vals.sort();
            bp.crates = vals;
        }
    }
}

impl Field for SyncedMultiSelect {
    fn update(&mut self, msg: &tea::Msg) -> Option<tea::Cmd> {
        let cmd = self.inner.update(msg);
        self.sync();
        cmd
    }
    fn view(&self) -> String { self.inner.view() }
    fn focus(&mut self) -> Option<tea::Cmd> { self.inner.focus() }
    fn blur(&mut self) {
        self.inner.blur();
        self.sync();
    }
    fn is_done(&self) -> bool { self.inner.is_done() }
    fn validate(&self) -> Result<(), String> { self.inner.validate() }
    fn key(&self) -> Option<&str> { self.inner.key() }
}

struct SyncedConfirm {
    inner: Confirm,
    bp: Arc<Mutex<Blueprint>>,
}

impl Field for SyncedConfirm {
    fn update(&mut self, msg: &tea::Msg) -> Option<tea::Cmd> {
        let cmd = self.inner.update(msg);
        if let Ok(mut bp) = self.bp.lock() {
            bp.nix_flake = self.inner.value();
        }
        cmd
    }
    fn view(&self) -> String { self.inner.view() }
    fn focus(&mut self) -> Option<tea::Cmd> { self.inner.focus() }
    fn blur(&mut self) {
        self.inner.blur();
        if let Ok(mut bp) = self.bp.lock() {
            bp.nix_flake = self.inner.value();
        }
    }
    fn is_done(&self) -> bool { self.inner.is_done() }
    fn validate(&self) -> Result<(), String> { self.inner.validate() }
    fn key(&self) -> Option<&str> { self.inner.key() }
}

enum Phase {
    Editing,
    Summary(String),
}

struct WizardApp {
    form: Form,
    bp: Arc<Mutex<Blueprint>>,
    phase: Phase,
}

impl WizardApp {
    fn new() -> Self {
        let bp = Arc::new(Mutex::new(Blueprint::default()));

        let name_field = SyncedInput {
            inner: Input::new()
                .with_title("Crate Name")
                .with_description("Lowercase Rust package slug (e.g. nebula-tui)")
                .with_validate(|s: &String| {
                    if s.trim().is_empty() {
                        Err("Crate name cannot be empty".into())
                    } else {
                        Ok(())
                    }
                })
                .with_key("name"),
            bp: Arc::clone(&bp),
        };

        let template_field = SyncedSelect {
            inner: Select::new()
                .with_title("Architecture Template")
                .with_options(vec![
                    FieldOption::new("Elm Dashboard (async ticks + widgets)", "Elm Dashboard"),
                    FieldOption::new("Markdown Reader (glamour + viewport)", "Markdown Reader"),
                    FieldOption::new("Interactive CLI Wizard (huh + forms)", "Interactive CLI Wizard"),
                    FieldOption::new("Log Streamer (table + tail viewport)", "Log Streamer"),
                ])
                .with_key("template"),
            bp: Arc::clone(&bp),
        };

        let crates_field = SyncedMultiSelect {
            inner: MultiSelect::new()
                .with_title("Charm-RS Crates")
                .with_description("Press space/x to toggle, enter to continue")
                .with_options(vec![
                    FieldOption::new("lipgloss-rs  (styling & layout)", "lipgloss-rs"),
                    FieldOption::new("bubbletea-rs (Elm TUI runtime)", "bubbletea-rs"),
                    FieldOption::new("bubbles-rs   (spinner/table/list)", "bubbles-rs"),
                    FieldOption::new("huh-rs       (interactive forms)", "huh-rs"),
                    FieldOption::new("glamour-rs   (markdown renderer)", "glamour-rs"),
                ])
                .with_key("crates"),
            bp: Arc::clone(&bp),
        };

        let nix_field = SyncedConfirm {
            inner: Confirm::new()
                .with_title("Generate Nix Flake?")
                .with_description("Include reproducible flake.nix devShell")
                .with_value(true)
                .with_key("nix"),
            bp: Arc::clone(&bp),
        };

        let form = Form::new(vec![
            group(vec![field!(name_field), field!(template_field)])
                .with_title("Step 1/2  •  Project Identity"),
            group(vec![field!(crates_field), field!(nix_field)])
                .with_title("Step 2/2  •  Stack & Tooling"),
        ]);

        Self {
            form,
            bp,
            phase: Phase::Editing,
        }
    }

    fn build_summary_markdown(&self) -> String {
        let bp = self.bp.lock().map(|g| g.clone()).unwrap_or_default();
        let name = if bp.name.trim().is_empty() {
            "nebula-tui".to_string()
        } else {
            bp.name.trim().to_string()
        };
        let crates = if bp.crates.is_empty() {
            vec!["bubbletea-rs".into(), "lipgloss-rs".into()]
        } else {
            bp.crates
        };

        let deps_toml: String = crates
            .iter()
            .map(|c| format!("{c} = \"0.1.0\""))
            .collect::<Vec<_>>()
            .join("\n");

        let md = format!(
            "# Project `{name}` Ready\n\n\
            Scaffolded with **{template}** architecture{nix}.\n\n\
            ## Generated `Cargo.toml`\n\n\
            ```toml\n\
            [package]\n\
            name = \"{name}\"\n\
            version = \"0.1.0\"\n\
            edition = \"2021\"\n\n\
            [dependencies]\n\
            {deps_toml}\n\
            tokio = {{ version = \"1\", features = [\"full\"] }}\n\
            ```\n\n\
            - [x] Directory layout initialized\n\
            - [x] `Cargo.toml` dependencies resolved\n\
            - [ ] Run `cargo run` to launch `{name}`\n",
            template = bp.template,
            nix = if bp.nix_flake { " and `flake.nix`" } else { "" },
        );

        TermRenderer::new(GlamourStyle::TokyoNight)
            .and_then(|r| r.with_word_wrap(84).render(&md))
            .unwrap_or(md)
    }
}

impl tea::Model for WizardApp {
    fn init(&mut self) -> Option<tea::Cmd> {
        None
    }

    fn update(&mut self, msg: tea::Msg) -> Option<tea::Cmd> {
        match &self.phase {
            Phase::Editing => {
                let cmd = self.form.update(&msg);
                match self.form.state() {
                    FormState::Completed => {
                        let summary = self.build_summary_markdown();
                        self.phase = Phase::Summary(summary);
                        None
                    }
                    FormState::Aborted => Some(tea::quit()),
                    FormState::Normal => cmd,
                }
            }
            Phase::Summary(_) => {
                if let Some(kp) = msg.downcast_ref::<tea::KeyPressMsg>() {
                    let k = kp.to_string();
                    if matches!(k.as_str(), "q" | "enter" | "esc" | "ctrl+c") {
                        return Some(tea::quit());
                    }
                }
                None
            }
        }
    }

    fn view(&self) -> tea::View {
        let purple = Color::parse("#7D56F4");
        let pink = Color::parse("#EE6FF8");
        let mint = Color::parse("#04B575");
        let blue = Color::parse("#89B4FA");
        let muted = Color::parse("#6C7086");

        let header = Style::new()
            .bold(true)
            .foreground(pink)
            .border(border::rounded_border(), &[])
            .border_foreground(&[purple])
            .padding(&[0, 1])
            .width(94)
            .render(&["◈ CHARM-RS PROJECT WIZARD  •  Interactive huh-rs Form + glamour-rs Output"]);

        let body = match &self.phase {
            Phase::Editing => {
                let bp = self.bp.lock().map(|g| g.clone()).unwrap_or_default();
                let left = Style::new()
                    .border(border::rounded_border(), &[])
                    .border_foreground(&[blue])
                    .padding(&[1, 2])
                    .width(54)
                    .height(18)
                    .render(&[&self.form.view()]);

                let crate_display = if bp.crates.is_empty() {
                    "  (select in step 2)".to_string()
                } else {
                    bp.crates
                        .iter()
                        .map(|c| format!("  • {c}"))
                        .collect::<Vec<_>>()
                        .join("\n")
                };

                let preview = format!(
                    "{}\n\n{}\n  {}\n\n{}\n  {}\n\n{}\n{}\n\n{}\n  {}",
                    Style::new().bold(true).foreground(mint).render(&["Live Blueprint"]),
                    Style::new().foreground(muted).render(&["Crate Name"]),
                    if bp.name.is_empty() { "<pending>" } else { &bp.name },
                    Style::new().foreground(muted).render(&["Template"]),
                    bp.template,
                    Style::new().foreground(muted).render(&["Selected Crates"]),
                    crate_display,
                    Style::new().foreground(muted).render(&["Nix Flake"]),
                    if bp.nix_flake { "✓ Yes (flake.nix)" } else { "✗ No" },
                );

                let right = Style::new()
                    .border(border::rounded_border(), &[])
                    .border_foreground(&[mint])
                    .padding(&[1, 2])
                    .width(38)
                    .height(18)
                    .render(&[&preview]);

                join_horizontal(TOP, &[&left, " ", &right])
            }
            Phase::Summary(rendered) => Style::new()
                .border(border::rounded_border(), &[])
                .border_foreground(&[mint])
                .padding(&[0, 1])
                .width(94)
                .render(&[rendered]),
        };

        let help = match &self.phase {
            Phase::Editing => "  ↑/↓ move   space/x toggle   enter/tab next field   shift+tab prev   ctrl+c abort",
            Phase::Summary(_) => "  press enter or q to exit",
        };
        let footer = Style::new().foreground(muted).render(&[help]);

        let content = join_vertical(LEFT, &[&header, &body, &footer]);
        let mut v = tea::View::new(content);
        v.alt_screen = true;
        v.window_title = "charm-rs • Project Wizard".into();
        v
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    tea::Program::new(WizardApp::new()).run().await?;
    Ok(())
}

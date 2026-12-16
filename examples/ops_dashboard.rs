//! Interactive service & deployment telemetry dashboard.
//! Showcases `bubbletea-rs`, `bubbles-rs` (`spinner`, `stopwatch`, `table`,
//! `progress`, `viewport`, `textinput`), and `lipgloss-rs`.
//!
//! Run with: `cargo run --example ops_dashboard`

use std::time::Duration;

use bubbles_rs::table::{Column, Row};
use bubbles_rs::{progress, spinner, stopwatch, table, textinput, viewport};
use bubbletea_rs as tea;
use lipgloss_rs::{border, join_horizontal, join_vertical, Color, Style, LEFT, TOP};

#[derive(Debug, Clone, Copy)]
struct SimTickMsg;

#[derive(Clone)]
struct Service {
    name: &'static str,
    status: &'static str,
    rps: u32,
    p99_ms: u32,
    rolling_ticks: u8,
}

struct Dashboard {
    spinner: spinner::Model,
    stopwatch: stopwatch::Model,
    table: table::Model,
    cpu_bar: progress::Model,
    mem_bar: progress::Model,
    deploy_bar: progress::Model,
    logs: viewport::Model,
    filter: textinput::Model,
    services: Vec<Service>,
    log_lines: Vec<String>,
    filtering: bool,
    focus_logs: bool,
    tick_count: u64,
    cpu_pct: f64,
    mem_pct: f64,
    deploy_pct: f64,
}

impl Dashboard {
    fn new() -> Self {
        let purple = Color::parse("#7D56F4");
        let pink = Color::parse("#EE6FF8");
        let mint = Color::parse("#04B575");
        let blue = Color::parse("#89B4FA");
        let peach = Color::parse("#F5A97F");

        let sp = spinner::Model::new()
            .with_spinner(spinner::mini_dot())
            .with_style(Style::new().foreground(pink));

        let sw = stopwatch::Model::with_interval(Duration::from_secs(1));

        let services = vec![
            Service { name: "api-gateway", status: "● healthy", rps: 1420, p99_ms: 14, rolling_ticks: 0 },
            Service { name: "auth-worker", status: "● healthy", rps: 860, p99_ms: 9, rolling_ticks: 0 },
            Service { name: "search-index", status: "▲ elevated", rps: 530, p99_ms: 48, rolling_ticks: 0 },
            Service { name: "edge-proxy", status: "● healthy", rps: 2190, p99_ms: 6, rolling_ticks: 0 },
            Service { name: "metrics-ingest", status: "● healthy", rps: 1740, p99_ms: 11, rolling_ticks: 0 },
            Service { name: "markdown-cdn", status: "● healthy", rps: 640, p99_ms: 8, rolling_ticks: 0 },
        ];

        let cols = vec![
            Column { title: "Service".into(), width: 17 },
            Column { title: "State".into(), width: 13 },
            Column { title: "Req/s".into(), width: 8 },
            Column { title: "p99".into(), width: 7 },
        ];

        let tbl = table::Model::new()
            .with_columns(cols)
            .with_height(8)
            .with_width(51)
            .with_focused(true);

        let cpu_bar = progress::Model::new()
            .with_colors(&[blue, purple])
            .with_width(32);
        let mem_bar = progress::Model::new()
            .with_colors(&[mint, Color::parse("#94E2D5")])
            .with_width(32);
        let deploy_bar = progress::Model::new()
            .with_colors(&[peach, pink])
            .with_width(32);

        let mut logs = viewport::Model::new();
        logs.set_width(92);
        logs.set_height(5);

        let mut filter = textinput::Model::new();
        filter.prompt = "/ ".into();
        filter.placeholder = "filter services...".into();
        filter.set_width(24);

        let log_lines = vec![
            Self::fmt_log("00:00", "INFO", "Cluster telemetry attached (6 services online)", mint),
            Self::fmt_log("00:00", "INFO", "edge-proxy TLS session cache hit ratio 99.4%", blue),
            Self::fmt_log("00:00", "WARN", "search-index p99 latency spike (48ms)", peach),
        ];

        let mut app = Self {
            spinner: sp,
            stopwatch: sw,
            table: tbl,
            cpu_bar,
            mem_bar,
            deploy_bar,
            logs,
            filter,
            services,
            log_lines,
            filtering: false,
            focus_logs: false,
            tick_count: 0,
            cpu_pct: 0.42,
            mem_pct: 0.61,
            deploy_pct: 1.0,
        };
        app.sync_table_rows();
        app.sync_logs();
        app
    }

    fn fmt_log(ts: &str, level: &str, msg: &str, color: Color) -> String {
        let ts_s = Style::new().foreground(Color::parse("#6C7086")).render(&[ts]);
        let lvl_s = Style::new().bold(true).foreground(color).render(&[level]);
        let msg_s = Style::new().foreground(Color::parse("#CDD6F4")).render(&[msg]);
        format!("{ts_s}  {lvl_s:<5}  {msg_s}")
    }

    fn sync_table_rows(&mut self) {
        let q = self.filter.value().trim().to_lowercase();
        let rows: Vec<Row> = self
            .services
            .iter()
            .filter(|s| q.is_empty() || s.name.contains(&q))
            .map(|s| {
                vec![
                    s.name.to_string(),
                    s.status.to_string(),
                    s.rps.to_string(),
                    format!("{}ms", s.p99_ms),
                ]
            })
            .collect();
        self.table.set_rows(rows);
    }

    fn sync_logs(&mut self) {
        let joined = self.log_lines.join("\n");
        self.logs.set_content(&joined);
        self.logs.goto_bottom();
    }

    fn push_log(&mut self, level: &str, msg: &str, color: Color) {
        let secs = self.stopwatch.elapsed().as_secs();
        let ts = format!("{:02}:{:02}", secs / 60, secs % 60);
        self.log_lines.push(Self::fmt_log(&ts, level, msg, color));
        if self.log_lines.len() > 60 {
            self.log_lines.remove(0);
        }
        self.sync_logs();
    }

    fn trigger_restart(&mut self) {
        let selected_name = self
            .table
            .selected_row()
            .and_then(|r| r.first())
            .cloned();
        if let Some(name) = selected_name {
            if let Some(svc) = self.services.iter_mut().find(|s| s.name == name) {
                svc.status = "▸ rolling";
                svc.rolling_ticks = 8;
            }
            self.deploy_pct = 0.12;
            let _ = self.deploy_bar.set_percent(self.deploy_pct);
            self.sync_table_rows();
            self.push_log(
                "DEPLOY",
                &format!("Rolling restart initiated for {name}"),
                Color::parse("#EE6FF8"),
            );
        }
    }

    fn sim_tick() -> tea::Cmd {
        tea::tick(Duration::from_millis(120), || SimTickMsg)
    }
}

impl tea::Model for Dashboard {
    fn init(&mut self) -> Option<tea::Cmd> {
        let c1 = self.cpu_bar.set_percent(self.cpu_pct);
        let c2 = self.mem_bar.set_percent(self.mem_pct);
        let c3 = self.deploy_bar.set_percent(self.deploy_pct);
        tea::batch(vec![
            Some(self.spinner.tick()),
            self.stopwatch.init(),
            Some(Self::sim_tick()),
            Some(c1),
            Some(c2),
            Some(c3),
        ])
    }

    fn update(&mut self, msg: tea::Msg) -> Option<tea::Cmd> {
        let mut cmds: Vec<Option<tea::Cmd>> = Vec::new();

        if let Some(kp) = msg.downcast_ref::<tea::KeyPressMsg>() {
            let k = kp.to_string();
            if k == "ctrl+c" {
                return Some(tea::quit());
            }

            if self.filtering {
                match k.as_str() {
                    "esc" | "enter" => {
                        self.filtering = false;
                        self.filter.blur();
                        if !self.focus_logs {
                            self.table.focus();
                        }
                        return None;
                    }
                    _ => {
                        cmds.push(self.filter.update(&msg));
                        self.sync_table_rows();
                        return tea::batch(cmds);
                    }
                }
            }

            match k.as_str() {
                "q" => return Some(tea::quit()),
                "/" => {
                    self.filtering = true;
                    self.table.blur();
                    cmds.push(self.filter.focus());
                    return tea::batch(cmds);
                }
                "c" => {
                    self.filter.reset();
                    self.sync_table_rows();
                    return None;
                }
                "tab" => {
                    self.focus_logs = !self.focus_logs;
                    if self.focus_logs {
                        self.table.blur();
                    } else {
                        self.table.focus();
                    }
                    return None;
                }
                "r" => {
                    self.trigger_restart();
                    return None;
                }
                _ => {}
            }
        }

        if msg.is::<SimTickMsg>() {
            self.tick_count += 1;
            let wave = ((self.tick_count as f64) * 0.35).sin();
            self.cpu_pct = (0.48 + 0.16 * wave).clamp(0.15, 0.92);
            self.mem_pct = (0.62 + 0.05 * (wave * 0.5)).clamp(0.30, 0.90);

            cmds.push(Some(self.cpu_bar.set_percent(self.cpu_pct)));
            cmds.push(Some(self.mem_bar.set_percent(self.mem_pct)));

            if self.deploy_pct < 1.0 {
                self.deploy_pct = (self.deploy_pct + 0.11).min(1.0);
                cmds.push(Some(self.deploy_bar.set_percent(self.deploy_pct)));
            }

            let mut changed = false;
            let mut finished_names = Vec::new();
            for svc in &mut self.services {
                let delta = ((self.tick_count as i32 + svc.name.len() as i32) % 5) - 2;
                svc.rps = (svc.rps as i32 + delta * 9).max(120) as u32;
                if svc.rolling_ticks > 0 {
                    svc.rolling_ticks -= 1;
                    if svc.rolling_ticks == 0 {
                        svc.status = "● healthy";
                        svc.p99_ms = svc.p99_ms.min(16);
                        finished_names.push(svc.name);
                    }
                    changed = true;
                }
            }
            if changed || self.tick_count % 3 == 0 {
                self.sync_table_rows();
            }
            for name in finished_names {
                self.push_log(
                    "OK",
                    &format!("{name} rollout complete (ready 3/3 pods)"),
                    Color::parse("#04B575"),
                );
            }

            cmds.push(Some(Self::sim_tick()));
            return tea::batch(cmds);
        }

        cmds.push(self.spinner.update(&msg));
        cmds.push(self.stopwatch.update(&msg));
        cmds.push(self.cpu_bar.update(&msg));
        cmds.push(self.mem_bar.update(&msg));
        cmds.push(self.deploy_bar.update(&msg));

        if !self.filtering {
            if self.focus_logs {
                cmds.push(self.logs.update(&msg));
            } else {
                cmds.push(self.table.update(&msg));
            }
        }

        tea::batch(cmds)
    }

    fn view(&self) -> tea::View {
        let purple = Color::parse("#7D56F4");
        let mint = Color::parse("#04B575");
        let blue = Color::parse("#89B4FA");
        let muted = Color::parse("#6C7086");

        // Top bar
        let title = Style::new()
            .bold(true)
            .foreground(Color::parse("#CDD6F4"))
            .render(&["CHARM-RS OPS"]);
        let live_badge = Style::new()
            .bold(true)
            .foreground(mint)
            .render(&["LIVE"]);
        let uptime = Style::new()
            .foreground(blue)
            .render(&[&format!("uptime {}", self.stopwatch.view())]);
        let filter_pill = if self.filtering {
            Style::new()
                .foreground(Color::parse("#EE6FF8"))
                .render(&[&self.filter.view()])
        } else if !self.filter.value().is_empty() {
            Style::new()
                .foreground(Color::parse("#F5A97F"))
                .render(&[&format!("filter: {}", self.filter.value())])
        } else {
            Style::new().foreground(muted).render(&["filter: all"])
        };

        let header_line = format!(
            " {} {}   {}   {}   {}",
            self.spinner.view(),
            title,
            live_badge,
            uptime,
            filter_pill
        );
        let header = Style::new()
            .border(border::rounded_border(), &[])
            .border_foreground(&[purple])
            .width(94)
            .render(&[&header_line]);

        // Left: Services Table
        let table_border = if !self.focus_logs && !self.filtering {
            blue
        } else {
            Color::parse("#45475A")
        };
        let table_title = Style::new()
            .bold(true)
            .foreground(blue)
            .render(&["Services"]);
        let left_card = Style::new()
            .border(border::rounded_border(), &[])
            .border_foreground(&[table_border])
            .padding(&[0, 1])
            .width(55)
            .render(&[&format!("{table_title}\n{}", self.table.view())]);

        // Right: Resource Gauges
        let gauges_title = Style::new()
            .bold(true)
            .foreground(mint)
            .render(&["Cluster Telemetry"]);
        let selected_label = self
            .table
            .selected_row()
            .map(|r| format!("Selected: {}", r[0]))
            .unwrap_or_else(|| "Selected: none".into());
        let gauges_body = format!(
            "{gauges_title}\n\n{}\n{}\n\n{}\n{}\n\n{}\n{}\n\n{}",
            Style::new().foreground(Color::parse("#BAC2DE")).render(&["CPU Cluster"]),
            self.cpu_bar.view(),
            Style::new().foreground(Color::parse("#BAC2DE")).render(&["Memory Pool"]),
            self.mem_bar.view(),
            Style::new().foreground(Color::parse("#BAC2DE")).render(&["Deploy Rollout"]),
            self.deploy_bar.view(),
            Style::new().foreground(muted).render(&[&selected_label]),
        );
        let right_card = Style::new()
            .border(border::rounded_border(), &[])
            .border_foreground(&[mint])
            .padding(&[0, 1])
            .width(37)
            .render(&[&gauges_body]);

        let mid = join_horizontal(TOP, &[&left_card, " ", &right_card]);

        // Bottom: Event Stream Viewport
        let log_border = if self.focus_logs {
            Color::parse("#EE6FF8")
        } else {
            Color::parse("#45475A")
        };
        let log_title = Style::new()
            .bold(true)
            .foreground(Color::parse("#F5A97F"))
            .render(&[&format!(
                "Event Stream ({:.0}%)",
                self.logs.scroll_percent() * 100.0
            )]);
        let log_card = Style::new()
            .border(border::rounded_border(), &[])
            .border_foreground(&[log_border])
            .padding(&[0, 1])
            .width(94)
            .render(&[&format!("{log_title}\n{}", self.logs.view())]);

        let help = Style::new()
            .foreground(muted)
            .render(&["  ↑/↓ navigate   r rolling restart   / filter   c clear   tab focus logs   q quit"]);

        let content = join_vertical(LEFT, &[&header, &mid, &log_card, &help]);
        let mut v = tea::View::new(content);
        v.alt_screen = true;
        v.window_title = "charm-rs • Ops Dashboard".into();
        v
    }
}

#[tokio::main]
async fn main() -> tea::Result<()> {
    tea::Program::new(Dashboard::new()).run().await?;
    Ok(())
}

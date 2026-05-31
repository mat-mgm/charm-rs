//! Table component for displaying and navigating tabular data.
//! Port of `bubbles/table/table.go`.

use bubbletea_rs::{Cmd, KeyPressMsg, Msg};
use lipgloss_rs::{ansi::{string_width, truncate}, join_horizontal, position::TOP, Color, Style};

use crate::key::{matches_binding, Binding};
use crate::viewport;

// --- Types --------------------------------------------------------------------

/// A table row (list of cell strings).
pub type Row = Vec<String>;

/// A table column (header + width).
#[derive(Debug, Clone)]
pub struct Column {
    pub title: String,
    pub width: usize,
}

// --- Key map ------------------------------------------------------------------

#[derive(Clone)]
pub struct KeyMap {
    pub line_up:        Binding,
    pub line_down:      Binding,
    pub page_up:        Binding,
    pub page_down:      Binding,
    pub half_page_up:   Binding,
    pub half_page_down: Binding,
    pub goto_top:       Binding,
    pub goto_bottom:    Binding,
}

impl Default for KeyMap {
    fn default() -> Self {
        Self {
            line_up:        Binding::new().with_keys(["up", "k"]).with_help("↑/k", "up"),
            line_down:      Binding::new().with_keys(["down", "j"]).with_help("↓/j", "down"),
            page_up:        Binding::new().with_keys(["b", "pgup"]).with_help("b/pgup", "page up"),
            page_down:      Binding::new().with_keys(["f", "pgdown", "space"]).with_help("f/pgdn", "page down"),
            half_page_up:   Binding::new().with_keys(["u", "ctrl+u"]).with_help("u", "½ page up"),
            half_page_down: Binding::new().with_keys(["d", "ctrl+d"]).with_help("d", "½ page down"),
            goto_top:       Binding::new().with_keys(["home", "g"]).with_help("g/home", "go to start"),
            goto_bottom:    Binding::new().with_keys(["end", "G"]).with_help("G/end", "go to end"),
        }
    }
}

// --- Styles -------------------------------------------------------------------

#[derive(Clone)]
pub struct Styles {
    pub header:   Style,
    pub cell:     Style,
    pub selected: Style,
}

impl Default for Styles {
    fn default() -> Self {
        Self {
            header:   Style::new().bold(true).padding(&[0, 1]),
            cell:     Style::new().padding(&[0, 1]),
            selected: Style::new().bold(true).foreground(Color::parse("212")),
        }
    }
}

// --- Model --------------------------------------------------------------------

/// Tabular data display with keyboard navigation.
pub struct Model {
    pub key_map: KeyMap,
    pub styles:  Styles,

    cols:   Vec<Column>,
    rows:   Vec<Row>,
    cursor: i32,
    focus:  bool,

    vp: viewport::Model,
}

impl Default for Model {
    fn default() -> Self { Self::new() }
}

impl Model {
    pub fn new() -> Self {
        let mut vp = viewport::Model::new();
        vp.set_height(20);
        Self {
            key_map: KeyMap::default(),
            styles:  Styles::default(),
            cols:    Vec::new(),
            rows:    Vec::new(),
            cursor:  0,
            focus:   false,
            vp,
        }
    }

    // --- Builder options ------------------------------------------------------

    pub fn with_columns(mut self, cols: Vec<Column>) -> Self {
        self.cols = cols;
        self.update_viewport();
        self
    }

    pub fn with_rows(mut self, rows: Vec<Row>) -> Self {
        self.rows = rows;
        self.update_viewport();
        self
    }

    pub fn with_height(mut self, h: usize) -> Self {
        let header_h = lipgloss_rs::height(&self.headers_view());
        self.vp.set_height(h.saturating_sub(header_h).max(1));
        self.update_viewport();
        self
    }

    pub fn with_width(mut self, w: usize) -> Self {
        self.vp.set_width(w);
        self.update_viewport();
        self
    }

    pub fn with_focused(mut self, f: bool) -> Self {
        self.focus = f;
        self.update_viewport();
        self
    }

    pub fn with_styles(mut self, s: Styles) -> Self {
        self.styles = s;
        self.update_viewport();
        self
    }

    // --- Mutable API ----------------------------------------------------------

    pub fn focused(&self) -> bool { self.focus }

    pub fn focus(&mut self) { self.focus = true; self.update_viewport(); }

    pub fn blur(&mut self) { self.focus = false; self.update_viewport(); }

    pub fn cursor(&self) -> i32 { self.cursor }

    pub fn set_cursor(&mut self, n: i32) {
        let max = (self.rows.len() as i32 - 1).max(0);
        self.cursor = n.clamp(0, max);
        self.update_viewport();
    }

    pub fn selected_row(&self) -> Option<&Row> {
        let i = self.cursor as usize;
        self.rows.get(i)
    }

    pub fn rows(&self) -> &[Row] { &self.rows }
    pub fn columns(&self) -> &[Column] { &self.cols }

    pub fn set_rows(&mut self, rows: Vec<Row>) {
        self.rows = rows;
        if self.cursor as usize >= self.rows.len() && !self.rows.is_empty() {
            self.cursor = self.rows.len() as i32 - 1;
        }
        self.update_viewport();
    }

    pub fn set_columns(&mut self, cols: Vec<Column>) {
        self.cols = cols;
        self.update_viewport();
    }

    pub fn set_width(&mut self, w: usize) {
        self.vp.set_width(w);
        self.update_viewport();
    }

    pub fn set_height(&mut self, h: usize) {
        let hh = lipgloss_rs::height(&self.headers_view());
        self.vp.set_height(h.saturating_sub(hh).max(1));
        self.update_viewport();
    }

    pub fn height(&self) -> usize { self.vp.height() }
    pub fn width(&self) -> usize { self.vp.width() }

    pub fn move_up(&mut self, n: usize) {
        let max = (self.rows.len() as i32 - 1).max(0);
        self.cursor = (self.cursor - n as i32).clamp(0, max);
        // Adjust viewport offset so cursor stays visible.
        let off = self.vp.y_offset() as i32;
        let new_off = off.min(self.cursor).max(0) as usize;
        self.vp.set_y_offset(new_off);
        self.update_viewport();
    }

    pub fn move_down(&mut self, n: usize) {
        let max = (self.rows.len() as i32 - 1).max(0);
        self.cursor = (self.cursor + n as i32).clamp(0, max);
        self.update_viewport();
        // Keep cursor in view.
        let h = self.vp.height() as i32;
        let off = self.vp.y_offset() as i32;
        let visible_bottom = off + h - 1;
        if self.cursor > visible_bottom {
            self.vp.set_y_offset((self.cursor - h + 1).max(0) as usize);
        }
    }

    pub fn goto_top(&mut self) {
        self.move_up(self.cursor as usize);
    }

    pub fn goto_bottom(&mut self) {
        self.move_down(self.rows.len());
    }

    pub fn from_values(&mut self, value: &str, separator: &str) {
        let rows: Vec<Row> = value.split('\n')
            .map(|line| line.split(separator).map(String::from).collect())
            .collect();
        self.set_rows(rows);
    }

    // --- Update ---------------------------------------------------------------

    pub fn update(&mut self, msg: &Msg) -> Option<Cmd> {
        if !self.focus { return None; }
        if let Some(kp) = msg.downcast_ref::<KeyPressMsg>() {
            let s = kp.to_string();
            let km = self.key_map.clone();
            if matches_binding(&s, &km.line_up) {
                self.move_up(1);
            } else if matches_binding(&s, &km.line_down) {
                self.move_down(1);
            } else if matches_binding(&s, &km.page_up) {
                self.move_up(self.vp.height());
            } else if matches_binding(&s, &km.page_down) {
                self.move_down(self.vp.height());
            } else if matches_binding(&s, &km.half_page_up) {
                self.move_up(self.vp.height() / 2);
            } else if matches_binding(&s, &km.half_page_down) {
                self.move_down(self.vp.height() / 2);
            } else if matches_binding(&s, &km.goto_top) {
                self.goto_top();
            } else if matches_binding(&s, &km.goto_bottom) {
                self.goto_bottom();
            }
        }
        None
    }

    // --- View -----------------------------------------------------------------

    pub fn view(&self) -> String {
        format!("{}\n{}", self.headers_view(), self.vp.view())
    }

    // --- Internal helpers -----------------------------------------------------

    fn headers_view(&self) -> String {
        let parts: Vec<String> = self.cols.iter()
            .filter(|c| c.width > 0)
            .map(|c| {
                let cell_style = Style::new()
                    .width(c.width as i32)
                    .max_width(c.width as i32)
                    .inline(true);
                let truncated = truncate(&c.title, c.width, "…");
                let rendered = cell_style.render(&[&truncated]);
                self.styles.header.clone().render(&[&rendered])
            })
            .collect();
        let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
        join_horizontal(TOP, &refs)
    }

    fn render_row(&self, r: usize) -> String {
        let row = &self.rows[r];
        let parts: Vec<String> = self.cols.iter().enumerate()
            .filter(|(_, c)| c.width > 0)
            .map(|(i, c)| {
                let val = row.get(i).map(String::as_str).unwrap_or("");
                let cell_style = Style::new()
                    .width(c.width as i32)
                    .max_width(c.width as i32)
                    .inline(true);
                let truncated = truncate(val, c.width, "…");
                let rendered = cell_style.render(&[&truncated]);
                self.styles.cell.clone().render(&[&rendered])
            })
            .collect();
        let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
        let row_str = join_horizontal(TOP, &refs);
        if r == self.cursor as usize {
            self.styles.selected.clone().render(&[&row_str])
        } else {
            row_str
        }
    }

    fn update_viewport(&mut self) {
        let h = self.vp.height();
        let cursor = self.cursor as usize;
        let start = if cursor >= h { cursor - h } else { 0 };
        let start = start.min(cursor);
        let end = (cursor + h).min(self.rows.len());
        let rendered: Vec<String> = (start..end).map(|i| self.render_row(i)).collect();
        let content = rendered.join("\n");
        self.vp.set_content(&content);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_table() -> Model {
        Model::new()
            .with_columns(vec![
                Column { title: "Name".into(), width: 10 },
                Column { title: "Age".into(),  width: 5  },
            ])
            .with_rows(vec![
                vec!["Alice".into(), "30".into()],
                vec!["Bob".into(),   "25".into()],
                vec!["Carol".into(), "40".into()],
            ])
            .with_height(5)
            .with_width(20)
    }

    #[test]
    fn navigation() {
        let mut m = make_table();
        assert_eq!(m.cursor(), 0);
        m.move_down(1);
        assert_eq!(m.cursor(), 1);
        m.move_up(1);
        assert_eq!(m.cursor(), 0);
        m.goto_bottom();
        assert_eq!(m.cursor(), 2);
        m.goto_top();
        assert_eq!(m.cursor(), 0);
    }

    #[test]
    fn selected_row() {
        let mut m = make_table();
        m.move_down(1);
        let row = m.selected_row().unwrap();
        assert_eq!(row[0], "Bob");
    }

    #[test]
    fn view_renders() {
        let m = make_table();
        let v = m.view();
        assert!(v.contains("Name"));
        assert!(v.contains("Alice"));
    }
}


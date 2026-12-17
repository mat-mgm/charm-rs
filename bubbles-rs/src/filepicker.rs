//! File picker component. Port of `bubbles/filepicker/filepicker.go`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};

use bubbletea_rs::{Cmd, KeyPressMsg, Msg};
use lipgloss_rs::{height as lg_height, Color, Style};

use crate::key::{matches_binding, Binding};

static LAST_ID: AtomicI64 = AtomicI64::new(0);

fn next_id() -> i64 {
    LAST_ID.fetch_add(1, Ordering::Relaxed) + 1
}

const FILE_SIZE_WIDTH: usize = 7;
const PADDING_LEFT:   usize = 2;

// --- Messages ----------------------------------------------------------------

#[derive(Debug)]
pub struct ReadDirMsg {
    pub id:      i64,
    pub entries: Vec<FileEntry>,
}

#[derive(Debug, Clone)]
pub struct ErrorMsg(pub String);

// --- FileEntry ---------------------------------------------------------------

/// A snapshot of a directory entry.
#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name:        String,
    pub path:        PathBuf,
    pub is_dir:      bool,
    pub is_symlink:  bool,
    pub size:        u64,
    pub permissions: String,
    pub symlink_target: Option<PathBuf>,
}

fn read_entries(dir: &Path, show_hidden: bool) -> Vec<FileEntry> {
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    let mut entries: Vec<FileEntry> = rd
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            if !show_hidden && name.starts_with('.') { return None; }

            let meta = match e.metadata() {
                Ok(m) => m,
                Err(_) => return None,
            };
            let path = e.path();
            let is_symlink = meta.file_type().is_symlink();
            let symlink_target = if is_symlink {
                fs::canonicalize(&path).ok()
            } else {
                None
            };
            let is_dir = meta.is_dir()
                || symlink_target.as_ref().map(|t| t.is_dir()).unwrap_or(false);

            Some(FileEntry {
                name,
                path,
                is_dir,
                is_symlink,
                size: meta.len(),
                permissions: format_permissions(&meta),
                symlink_target,
            })
        })
        .collect();

    // Directories first, then alphabetical within each group.
    entries.sort_by(|a, b| {
        b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name))
    });
    entries
}

#[cfg(unix)]
fn format_permissions(meta: &fs::Metadata) -> String {
    use std::os::unix::fs::PermissionsExt;
    let m = meta.permissions().mode();
    let ft = if meta.is_dir() { 'd' } else if meta.file_type().is_symlink() { 'l' } else { '-' };
    format!(
        "{}{}{}{}{}{}{}{}{}{}",
        ft,
        if m & 0o400 != 0 { 'r' } else { '-' },
        if m & 0o200 != 0 { 'w' } else { '-' },
        if m & 0o100 != 0 { 'x' } else { '-' },
        if m & 0o040 != 0 { 'r' } else { '-' },
        if m & 0o020 != 0 { 'w' } else { '-' },
        if m & 0o010 != 0 { 'x' } else { '-' },
        if m & 0o004 != 0 { 'r' } else { '-' },
        if m & 0o002 != 0 { 'w' } else { '-' },
        if m & 0o001 != 0 { 'x' } else { '-' },
    )
}

#[cfg(not(unix))]
fn format_permissions(_meta: &fs::Metadata) -> String {
    String::new()
}

fn humanize_bytes(n: u64) -> String {
    const KB: u64 = 1_000;
    const MB: u64 = 1_000_000;
    const GB: u64 = 1_000_000_000;
    const TB: u64 = 1_000_000_000_000;
    if n < KB     { format!("{}B", n) }
    else if n < MB { format!("{:.1}kB", n as f64 / KB as f64) }
    else if n < GB { format!("{:.1}MB", n as f64 / MB as f64) }
    else if n < TB { format!("{:.1}GB", n as f64 / GB as f64) }
    else            { format!("{:.1}TB", n as f64 / TB as f64) }
}

// --- KeyMap ------------------------------------------------------------------

#[derive(Clone)]
pub struct KeyMap {
    pub go_to_top:  Binding,
    pub go_to_last: Binding,
    pub down:       Binding,
    pub up:         Binding,
    pub page_up:    Binding,
    pub page_down:  Binding,
    pub back:       Binding,
    pub open:       Binding,
    pub select:     Binding,
}

impl Default for KeyMap {
    fn default() -> Self {
        Self {
            go_to_top:  Binding::new().with_keys(["g"]).with_help("g", "first"),
            go_to_last: Binding::new().with_keys(["G"]).with_help("G", "last"),
            down:       Binding::new().with_keys(["j", "down", "ctrl+n"]).with_help("j", "down"),
            up:         Binding::new().with_keys(["k", "up", "ctrl+p"]).with_help("k", "up"),
            page_up:    Binding::new().with_keys(["K", "pgup"]).with_help("pgup", "page up"),
            page_down:  Binding::new().with_keys(["J", "pgdown"]).with_help("pgdown", "page down"),
            back:       Binding::new().with_keys(["h", "backspace", "left", "esc"]).with_help("h", "back"),
            open:       Binding::new().with_keys(["l", "right", "enter"]).with_help("l", "open"),
            select:     Binding::new().with_keys(["enter"]).with_help("enter", "select"),
        }
    }
}

// --- Styles ------------------------------------------------------------------

#[derive(Clone)]
pub struct Styles {
    pub disabled_cursor:   Style,
    pub cursor:            Style,
    pub symlink:           Style,
    pub directory:         Style,
    pub file:              Style,
    pub disabled_file:     Style,
    pub permission:        Style,
    pub selected:          Style,
    pub disabled_selected: Style,
    pub file_size:         Style,
    pub empty_directory:   Style,
}

impl Default for Styles {
    fn default() -> Self {
        let file_size = Style::new()
            .foreground(Color::parse("240"))
            .width(FILE_SIZE_WIDTH as i32)
            .align_horizontal(lipgloss_rs::RIGHT);
        let empty_dir = Style::new()
            .foreground(Color::parse("240"))
            .padding(&[0, 0, 0, PADDING_LEFT as i32]);
        Self {
            disabled_cursor:   Style::new().foreground(Color::parse("247")),
            cursor:            Style::new().foreground(Color::parse("212")),
            symlink:           Style::new().foreground(Color::parse("36")),
            directory:         Style::new().foreground(Color::parse("99")),
            file:              Style::new(),
            disabled_file:     Style::new().foreground(Color::parse("243")),
            disabled_selected: Style::new().foreground(Color::parse("247")),
            permission:        Style::new().foreground(Color::parse("244")),
            selected:          Style::new().foreground(Color::parse("212")).bold(true),
            file_size,
            empty_directory:   empty_dir,
        }
    }
}

// --- Stack -------------------------------------------------------------------

#[derive(Default, Clone)]
struct Stack {
    data: Vec<usize>,
}

impl Stack {
    fn push(&mut self, v: usize) { self.data.push(v); }
    fn pop(&mut self) -> Option<usize> { self.data.pop() }
    fn len(&self) -> usize { self.data.len() }
}

// --- Model -------------------------------------------------------------------

pub struct Model {
    id: i64,

    /// Last selected path (set when user presses Select on an allowed file).
    pub path: String,

    /// The directory currently being browsed.
    pub current_directory: PathBuf,

    /// Extension allowlist. Empty means all files are selectable.
    pub allowed_types: Vec<String>,

    pub key_map: KeyMap,
    pub styles:  Styles,

    pub show_permissions: bool,
    pub show_size:        bool,
    pub show_hidden:      bool,
    pub dir_allowed:      bool,
    pub file_allowed:     bool,
    pub auto_height:      bool,

    pub cursor: String,

    files: Vec<FileEntry>,

    selected:       usize,
    selected_stack: Stack,
    min_idx:        usize,
    max_idx:        usize,
    min_stack:      Stack,
    max_stack:      Stack,

    height: usize,
}

impl Default for Model {
    fn default() -> Self { Self::new() }
}

impl Model {
    pub fn new() -> Self {
        Self {
            id: next_id(),
            path: String::new(),
            current_directory: PathBuf::from("."),
            allowed_types: Vec::new(),
            key_map: KeyMap::default(),
            styles:  Styles::default(),
            show_permissions: true,
            show_size:        true,
            show_hidden:      false,
            dir_allowed:      false,
            file_allowed:     true,
            auto_height:      true,
            cursor: ">".into(),
            files:          Vec::new(),
            selected:       0,
            selected_stack: Stack::default(),
            min_idx:        0,
            max_idx:        0,
            min_stack:      Stack::default(),
            max_stack:      Stack::default(),
            height: 0,
        }
    }

    pub fn set_height(&mut self, h: usize) {
        self.height = h;
        if self.max_idx > h.saturating_sub(1) {
            self.max_idx = self.min_idx + h.saturating_sub(1);
        }
    }

    pub fn height(&self) -> usize { self.height }

    /// Read the current directory — returns a `Cmd` that sends `ReadDirMsg`.
    pub fn init(&self) -> Cmd {
        let id          = self.id;
        let dir         = self.current_directory.clone();
        let show_hidden = self.show_hidden;
        bubbletea_rs::tick(std::time::Duration::ZERO, move || {
            ReadDirMsg { id, entries: read_entries(&dir, show_hidden) }
        })
    }

    pub fn update(&mut self, msg: &Msg) -> Option<Cmd> {
        if let Some(m) = msg.downcast_ref::<ReadDirMsg>() {
            if m.id != self.id { return None; }
            self.files = m.entries.clone();
            if self.max_idx == 0 {
                self.max_idx = self.height.saturating_sub(1);
            }
            return None;
        }

        if let Some(kp) = msg.downcast_ref::<KeyPressMsg>() {
            let km = self.key_map.clone();

            if matches_binding(kp, &km.go_to_top) {
                self.selected = 0;
                self.min_idx  = 0;
                self.max_idx  = self.height.saturating_sub(1);
            } else if matches_binding(kp, &km.go_to_last) {
                let last = self.files.len().saturating_sub(1);
                self.selected = last;
                self.min_idx  = last.saturating_sub(self.height.saturating_sub(1));
                self.max_idx  = last;
            } else if matches_binding(kp, &km.down) {
                if self.selected + 1 < self.files.len() {
                    self.selected += 1;
                }
                if self.selected > self.max_idx {
                    self.min_idx += 1;
                    self.max_idx += 1;
                }
            } else if matches_binding(kp, &km.up) {
                if self.selected > 0 { self.selected -= 1; }
                if self.selected < self.min_idx && self.min_idx > 0 {
                    self.min_idx -= 1;
                    self.max_idx -= 1;
                }
            } else if matches_binding(kp, &km.page_down) {
                let h = self.height;
                self.selected = (self.selected + h).min(self.files.len().saturating_sub(1));
                self.min_idx  = (self.min_idx + h).min(self.files.len().saturating_sub(h));
                self.max_idx  = (self.max_idx + h).min(self.files.len().saturating_sub(1));
                if self.max_idx >= self.files.len() {
                    self.max_idx = self.files.len().saturating_sub(1);
                    self.min_idx = self.max_idx.saturating_sub(h.saturating_sub(1));
                }
            } else if matches_binding(kp, &km.page_up) {
                let h = self.height;
                self.selected = self.selected.saturating_sub(h);
                self.min_idx  = self.min_idx.saturating_sub(h);
                self.max_idx  = if self.min_idx == 0 { h.saturating_sub(1) } else { self.max_idx.saturating_sub(h) };
            } else if matches_binding(kp, &km.back) {
                if let Some(parent) = self.current_directory.parent().map(|p| p.to_path_buf()) {
                    self.current_directory = parent;
                }
                if self.selected_stack.len() > 0 {
                    let sel = self.selected_stack.pop().unwrap_or(0);
                    let mn  = self.min_stack.pop().unwrap_or(0);
                    let mx  = self.max_stack.pop().unwrap_or(self.height.saturating_sub(1));
                    self.selected = sel;
                    self.min_idx  = mn;
                    self.max_idx  = mx;
                } else {
                    self.selected = 0;
                    self.min_idx  = 0;
                    self.max_idx  = self.height.saturating_sub(1);
                }
                return Some(self.read_dir_cmd());
            } else if matches_binding(kp, &km.open) {
                if self.files.is_empty() { return None; }
                let f = &self.files[self.selected];

                let can_select  = self.can_select(&f.name);
                let is_dir = f.is_dir;
                let name   = f.name.clone();

                if (!is_dir && self.file_allowed) || (is_dir && self.dir_allowed) {
                    if matches_binding(kp, &km.select) {
                        self.path = self.current_directory.join(&name).to_string_lossy().into_owned();
                    }
                }

                if is_dir {
                    let new_dir = self.current_directory.join(&name);
                    self.selected_stack.push(self.selected);
                    self.min_stack.push(self.min_idx);
                    self.max_stack.push(self.max_idx);
                    self.current_directory = new_dir;
                    self.selected = 0;
                    self.min_idx  = 0;
                    self.max_idx  = self.height.saturating_sub(1);
                    return Some(self.read_dir_cmd());
                }
                let _ = can_select;
            }
        }

        None
    }

    pub fn view(&self) -> String {
        if self.files.is_empty() {
            let empty = self.styles.empty_directory.clone()
                .height(self.height as i32)
                .max_height(self.height as i32)
                .render(&["Bummer. No Files Found."]);
            return empty;
        }

        let mut lines: Vec<String> = Vec::new();

        for (i, f) in self.files.iter().enumerate() {
            if i < self.min_idx || i > self.max_idx { continue; }

            let size_str = humanize_bytes(f.size);
            let disabled = !self.can_select(&f.name) && !f.is_dir;

            if self.selected == i {
                let mut sel = String::new();
                if self.show_permissions {
                    sel.push(' ');
                    sel.push_str(&f.permissions);
                }
                if self.show_size {
                    let w = self.styles.file_size.get_width() as usize;
                    sel.push_str(&format!("{:>width$}", size_str, width = w));
                }
                sel.push(' ');
                sel.push_str(&f.name);
                if let Some(ref target) = f.symlink_target {
                    sel.push_str(" → ");
                    sel.push_str(&target.to_string_lossy());
                }
                let line = if disabled {
                    format!(
                        "{}{}",
                        self.styles.disabled_cursor.clone().render(&[&self.cursor]),
                        self.styles.disabled_selected.clone().render(&[&sel]),
                    )
                } else {
                    format!(
                        "{}{}",
                        self.styles.cursor.clone().render(&[&self.cursor]),
                        self.styles.selected.clone().render(&[&sel]),
                    )
                };
                lines.push(line);
                continue;
            }

            let style = if f.is_dir { self.styles.directory.clone() }
                else if f.is_symlink { self.styles.symlink.clone() }
                else if disabled { self.styles.disabled_file.clone() }
                else { self.styles.file.clone() };

            let mut line = self.styles.cursor.clone().render(&[" "]);

            if self.show_permissions {
                line.push(' ');
                line.push_str(&self.styles.permission.clone().render(&[&f.permissions]));
            }
            if self.show_size {
                line.push_str(&self.styles.file_size.clone().render(&[&size_str]));
            }
            let mut name = style.render(&[&f.name]);
            if let Some(ref target) = f.symlink_target {
                name.push_str(" → ");
                name.push_str(&target.to_string_lossy());
            }
            line.push(' ');
            line.push_str(&name);
            lines.push(line);
        }

        // Pad to height.
        let rendered = lines.join("\n");
        let rendered_h = lg_height(&rendered);
        let padding_lines = self.height.saturating_sub(rendered_h);
        if padding_lines > 0 {
            let mut out = rendered;
            for _ in 0..padding_lines {
                out.push('\n');
            }
            out
        } else {
            rendered
        }
    }

    /// Returns whether the user just selected a valid file.
    pub fn did_select_file(&self, msg: &Msg) -> (bool, &str) {
        let (did, path) = self.did_select(msg);
        if did && self.can_select(path) {
            return (true, path);
        }
        (false, "")
    }

    /// Returns whether the user tried to select a disabled file.
    pub fn did_select_disabled_file(&self, msg: &Msg) -> (bool, &str) {
        let (did, path) = self.did_select(msg);
        if did && !self.can_select(path) {
            return (true, path);
        }
        (false, "")
    }

    /// Highlighted path (not necessarily selected).
    pub fn highlighted_path(&self) -> String {
        if self.files.is_empty() { return String::new(); }
        self.current_directory.join(&self.files[self.selected].name).to_string_lossy().into_owned()
    }

    // --- Internal helpers -----------------------------------------------------

    fn did_select(&self, msg: &Msg) -> (bool, &str) {
        if self.files.is_empty() { return (false, ""); }
        let Some(kp) = msg.downcast_ref::<KeyPressMsg>() else { return (false, ""); };
        let km = &self.key_map;
        if !matches_binding(kp, &km.select) { return (false, ""); }

        let f = &self.files[self.selected];
        if f.is_dir { return (false, ""); }

        if (self.file_allowed && !f.is_dir) || (self.dir_allowed && f.is_dir) {
            if !self.path.is_empty() {
                return (true, &self.path);
            }
        }
        (false, "")
    }

    fn can_select(&self, name: &str) -> bool {
        if self.allowed_types.is_empty() { return true; }
        self.allowed_types.iter().any(|ext| name.ends_with(ext.as_str()))
    }

    fn read_dir_cmd(&self) -> Cmd {
        let id          = self.id;
        let dir         = self.current_directory.clone();
        let show_hidden = self.show_hidden;
        bubbletea_rs::tick(std::time::Duration::ZERO, move || {
            ReadDirMsg { id, entries: read_entries(&dir, show_hidden) }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bubbletea_rs::key::{Key, KeyCode, KeyMod};

    fn key_press(ch: char) -> Msg {
        Box::new(KeyPressMsg(Key {
            code: KeyCode::Char(ch),
            modifiers: KeyMod::default(),
            text: ch.to_string(),
            is_repeat: false,
        }))
    }

    #[test]
    fn humanize_bytes_correct() {
        assert_eq!(humanize_bytes(0),              "0B");
        assert_eq!(humanize_bytes(999),            "999B");
        assert_eq!(humanize_bytes(1_000),          "1.0kB");
        assert_eq!(humanize_bytes(1_500_000),      "1.5MB");
        assert_eq!(humanize_bytes(2_000_000_000),  "2.0GB");
    }

    #[test]
    fn new_model_defaults() {
        let m = Model::new();
        assert!(m.file_allowed);
        assert!(!m.dir_allowed);
        assert!(!m.show_hidden);
        assert_eq!(m.cursor, ">");
    }

    #[test]
    fn read_dir_msg_populates_files() {
        let mut m = Model::new();
        m.set_height(10);
        let entries = read_entries(Path::new("."), false);
        let msg: Msg = Box::new(ReadDirMsg { id: m.id, entries });
        m.update(&msg);
        // Current dir (bubbles-rs project root) should have files.
        assert!(!m.files.is_empty());
    }

    #[test]
    fn navigation_clamps() {
        let mut m = Model::new();
        m.set_height(5);
        let entries = read_entries(Path::new("."), false);
        let msg: Msg = Box::new(ReadDirMsg { id: m.id, entries });
        m.update(&msg);

        if m.files.len() > 1 {
            m.update(&key_press('j'));
            assert_eq!(m.selected, 1);
        }
    }

    #[test]
    fn view_renders_nonempty() {
        let mut m = Model::new();
        m.set_height(10);
        let entries = read_entries(Path::new("."), false);
        let rde: Msg = Box::new(ReadDirMsg { id: m.id, entries });
        m.update(&rde);

        if !m.files.is_empty() {
            let v = m.view();
            assert!(v.contains(&m.files[0].name));
        }
    }
}

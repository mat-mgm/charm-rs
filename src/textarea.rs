//! Multi-line text area component. Port of `bubbles/textarea/textarea.go`.
//!
//! Supports unicode, multi-line editing with cursor navigation (character,
//! word, line, page), deletion, focus/blur, configurable prompt, optional
//! line numbers, and a viewport that scrolls when the content exceeds the
//! visible height.

use bubbletea_rs::{BlurMsg, Cmd, FocusMsg, KeyPressMsg, Msg, PasteMsg};
use lipgloss_rs::{Color, Style};

use crate::cursor::{self, Mode as CursorMode};
use crate::key::{matches_binding, Binding};

const DEFAULT_HEIGHT: usize = 6;
const DEFAULT_WIDTH: usize = 40;
const DEFAULT_MAX_HEIGHT: usize = 99;
const DEFAULT_MAX_WIDTH: usize = 500;
const MAX_LINES: usize = 10_000;

// --- Key map ------------------------------------------------------------------

/// All keybindings for the text area.
#[derive(Clone)]
pub struct KeyMap {
    pub character_backward:        Binding,
    pub character_forward:         Binding,
    pub delete_after_cursor:       Binding,
    pub delete_before_cursor:      Binding,
    pub delete_character_backward: Binding,
    pub delete_character_forward:  Binding,
    pub delete_word_backward:      Binding,
    pub delete_word_forward:       Binding,
    pub insert_newline:            Binding,
    pub line_end:                  Binding,
    pub line_next:                 Binding,
    pub line_previous:             Binding,
    pub line_start:                Binding,
    pub page_up:                   Binding,
    pub page_down:                 Binding,
    pub word_backward:             Binding,
    pub word_forward:              Binding,
    pub input_begin:               Binding,
    pub input_end:                 Binding,
    pub uppercase_word_forward:    Binding,
    pub lowercase_word_forward:    Binding,
    pub capitalize_word_forward:   Binding,
    pub transpose_character_backward: Binding,
}

impl Default for KeyMap {
    fn default() -> Self {
        Self {
            character_forward:         Binding::new().with_keys(["right", "ctrl+f"]),
            character_backward:        Binding::new().with_keys(["left", "ctrl+b"]),
            word_forward:              Binding::new().with_keys(["alt+right", "alt+f"]),
            word_backward:             Binding::new().with_keys(["alt+left", "alt+b"]),
            line_next:                 Binding::new().with_keys(["down", "ctrl+n"]),
            line_previous:             Binding::new().with_keys(["up", "ctrl+p"]),
            delete_word_backward:      Binding::new().with_keys(["alt+backspace", "ctrl+w"]),
            delete_word_forward:       Binding::new().with_keys(["alt+delete", "alt+d"]),
            delete_after_cursor:       Binding::new().with_keys(["ctrl+k"]),
            delete_before_cursor:      Binding::new().with_keys(["ctrl+u"]),
            insert_newline:            Binding::new().with_keys(["enter", "ctrl+m"]),
            delete_character_backward: Binding::new().with_keys(["backspace", "ctrl+h"]),
            delete_character_forward:  Binding::new().with_keys(["delete", "ctrl+d"]),
            line_start:                Binding::new().with_keys(["home", "ctrl+a"]),
            line_end:                  Binding::new().with_keys(["end", "ctrl+e"]),
            page_up:                   Binding::new().with_keys(["pgup"]),
            page_down:                 Binding::new().with_keys(["pgdown"]),
            input_begin:               Binding::new().with_keys(["alt+<", "ctrl+home"]),
            input_end:                 Binding::new().with_keys(["alt+>", "ctrl+end"]),
            uppercase_word_forward:    Binding::new().with_keys(["alt+u"]),
            lowercase_word_forward:    Binding::new().with_keys(["alt+l"]),
            capitalize_word_forward:   Binding::new().with_keys(["alt+c"]),
            transpose_character_backward: Binding::new().with_keys(["ctrl+t"]),
        }
    }
}

// --- Styles -------------------------------------------------------------------

/// Style set for a single focus state.
#[derive(Clone)]
pub struct StyleState {
    pub base:               Style,
    pub text:               Style,
    pub line_number:        Style,
    pub cursor_line_number: Style,
    pub cursor_line:        Style,
    pub end_of_buffer:      Style,
    pub placeholder:        Style,
    pub prompt:             Style,
}

impl Default for StyleState {
    fn default() -> Self {
        Self {
            base:               Style::new(),
            text:               Style::new(),
            line_number:        Style::new().foreground(Color::parse("240")),
            cursor_line_number: Style::new().foreground(Color::parse("7")),
            cursor_line:        Style::new(),
            end_of_buffer:      Style::new().foreground(Color::parse("240")),
            placeholder:        Style::new().foreground(Color::parse("240")),
            prompt:             Style::new().foreground(Color::parse("7")),
        }
    }
}

/// Styles for focused and blurred states.
#[derive(Clone)]
pub struct Styles {
    pub focused: StyleState,
    pub blurred: StyleState,
    pub cursor_color: Color,
}

impl Default for Styles {
    fn default() -> Self {
        Self {
            focused: StyleState::default(),
            blurred: StyleState {
                text: Style::new().foreground(Color::parse("245")),
                ..StyleState::default()
            },
            cursor_color: Color::parse("7"),
        }
    }
}

// --- Model --------------------------------------------------------------------

/// Multi-line text area.
///
/// Internal representation: lines are stored as a `Vec<Vec<char>>`. Cursor
/// position is `(row, col)` — both are zero-based char indices.
pub struct Model {
    /// Optional validation error.
    pub err: Option<String>,

    /// Prompt string shown before each line. Default `"> "`.
    pub prompt:             String,
    /// Character shown for end-of-buffer lines. Default `'~'`.
    pub end_of_buffer_char: char,
    /// Show line numbers. Default `false`.
    pub show_line_numbers:  bool,
    /// Placeholder text shown when value is empty.
    pub placeholder:        String,
    /// Maximum number of characters across all lines (0 = unlimited).
    pub char_limit:         usize,
    /// Maximum height in rows. Default 99.
    pub max_height:         usize,
    /// Maximum width in columns. Default 500.
    pub max_width:          usize,

    pub styles:  Styles,
    pub key_map: KeyMap,

    width:  usize,
    height: usize,

    lines: Vec<Vec<char>>,
    row:   usize,
    col:   usize,

    viewport_offset: usize,

    focus: bool,

    validate: Option<Box<dyn Fn(&str) -> Result<(), String> + Send>>,

    cursor: cursor::Model,
}

impl Default for Model {
    fn default() -> Self { Self::new() }
}

impl Model {
    pub fn new() -> Self {
        let mut m = Self {
            err: None,
            prompt: "> ".into(),
            end_of_buffer_char: '~',
            show_line_numbers: false,
            placeholder: String::new(),
            char_limit: 0,
            max_height: DEFAULT_MAX_HEIGHT,
            max_width: DEFAULT_MAX_WIDTH,
            styles: Styles::default(),
            key_map: KeyMap::default(),
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            lines: vec![vec![]],
            row: 0,
            col: 0,
            viewport_offset: 0,
            focus: false,
            validate: None,
            cursor: cursor::Model::new(),
        };
        m.cursor.style = Style::new().foreground(m.styles.cursor_color.clone());
        m
    }

    pub fn width(&self) -> usize { self.width }
    pub fn height(&self) -> usize { self.height }
    pub fn set_width(&mut self, w: usize) { self.width = w.min(self.max_width); }
    pub fn set_height(&mut self, h: usize) { self.height = h.min(self.max_height).max(1); }

    pub fn set_validate<F: Fn(&str) -> Result<(), String> + Send + 'static>(&mut self, f: F) {
        self.validate = Some(Box::new(f));
    }

    pub fn value(&self) -> String {
        self.lines.iter()
            .map(|l| l.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn set_value(&mut self, s: &str) {
        let lines: Vec<Vec<char>> = s.split('\n')
            .take(MAX_LINES)
            .map(sanitize_line)
            .collect();
        self.lines = if lines.is_empty() { vec![vec![]] } else { lines };
        self.row = 0;
        self.col = 0;
        self.run_validate();
        self.clamp_cursor();
    }

    pub fn insert_string(&mut self, s: &str) {
        for c in s.chars() {
            if c == '\n' {
                self.split_line();
            } else if c != '\r' && c != '\t' {
                self.insert_char(c);
            }
        }
    }

    pub fn focused(&self) -> bool { self.focus }

    pub fn focus(&mut self) -> Option<Cmd> {
        self.focus = true;
        self.cursor.focus()
    }

    pub fn blur(&mut self) {
        self.focus = false;
        self.cursor.blur();
    }

    pub fn reset(&mut self) {
        self.lines = vec![vec![]];
        self.row = 0;
        self.col = 0;
        self.viewport_offset = 0;
    }

    pub fn update(&mut self, msg: &Msg) -> Option<Cmd> {
        if msg.downcast_ref::<FocusMsg>().is_some()
            || msg.downcast_ref::<BlurMsg>().is_some()
        {
            return self.cursor.update(msg);
        }

        if !self.focus {
            return self.cursor.update(msg);
        }

        let old_pos = (self.row, self.col);

        if let Some(kp) = msg.downcast_ref::<KeyPressMsg>() {
            let s = kp.to_string();
            let km = self.key_map.clone();

            if matches_binding(&s, &km.insert_newline) {
                self.split_line();
            } else if matches_binding(&s, &km.delete_character_backward) {
                self.delete_char_backward();
            } else if matches_binding(&s, &km.delete_character_forward) {
                self.delete_char_forward();
            } else if matches_binding(&s, &km.character_backward) {
                self.move_left();
            } else if matches_binding(&s, &km.character_forward) {
                self.move_right();
            } else if matches_binding(&s, &km.line_previous) {
                self.move_up(1);
            } else if matches_binding(&s, &km.line_next) {
                self.move_down(1);
            } else if matches_binding(&s, &km.word_backward) {
                self.word_backward();
            } else if matches_binding(&s, &km.word_forward) {
                self.word_forward();
            } else if matches_binding(&s, &km.line_start) {
                self.col = 0;
            } else if matches_binding(&s, &km.line_end) {
                self.col = self.lines[self.row].len();
            } else if matches_binding(&s, &km.delete_after_cursor) {
                self.delete_after_cursor();
            } else if matches_binding(&s, &km.delete_before_cursor) {
                self.delete_before_cursor();
            } else if matches_binding(&s, &km.delete_word_backward) {
                self.delete_word_backward();
            } else if matches_binding(&s, &km.delete_word_forward) {
                self.delete_word_forward();
            } else if matches_binding(&s, &km.page_up) {
                self.move_up(self.height);
            } else if matches_binding(&s, &km.page_down) {
                self.move_down(self.height);
            } else if matches_binding(&s, &km.input_begin) {
                self.row = 0; self.col = 0;
            } else if matches_binding(&s, &km.input_end) {
                self.row = self.lines.len().saturating_sub(1);
                self.col = self.lines[self.row].len();
            } else if matches_binding(&s, &km.uppercase_word_forward) {
                self.transform_word_forward(|c| c.to_uppercase().next().unwrap_or(c));
            } else if matches_binding(&s, &km.lowercase_word_forward) {
                self.transform_word_forward(|c| c.to_lowercase().next().unwrap_or(c));
            } else if matches_binding(&s, &km.capitalize_word_forward) {
                self.capitalize_word_forward();
            } else if matches_binding(&s, &km.transpose_character_backward) {
                self.transpose_char_backward();
            } else if !kp.0.text.is_empty() && !kp.0.modifiers.ctrl && !kp.0.modifiers.alt {
                for c in kp.0.text.chars() {
                    self.insert_char(c);
                }
            }
        }

        if let Some(paste) = msg.downcast_ref::<PasteMsg>() {
            self.insert_string(&paste.0);
        }

        self.clamp_cursor();
        self.update_viewport();
        self.run_validate();

        let cursor_cmd = self.cursor.update(msg);

        if (self.row, self.col) != old_pos && self.cursor.mode() == CursorMode::Blink {
            self.cursor.is_blinked = false;
            let blink_cmd = self.cursor.blink();
            return match (cursor_cmd, blink_cmd) {
                (Some(a), Some(b)) => bubbletea_rs::batch(vec![Some(a), Some(b)]),
                (c, None) | (None, c) => c,
            };
        }
        cursor_cmd
    }

    pub fn view(&self) -> String {
        if self.all_empty() && !self.placeholder.is_empty() {
            return self.placeholder_view();
        }

        let active = self.active_style();
        let prompt_w = lipgloss_rs::width(&self.prompt);
        let text_w = if self.width > prompt_w { self.width - prompt_w } else { 0 };

        let mut out = String::new();
        let end = (self.viewport_offset + self.height).min(self.lines.len());

        for (vi, li) in (self.viewport_offset..end).enumerate() {
            if vi > 0 { out.push('\n'); }

            let is_cursor_line = li == self.row;

            if self.show_line_numbers {
                let lnum = format!("{:2} ", li + 1);
                let num_style = if is_cursor_line {
                    &active.cursor_line_number
                } else {
                    &active.line_number
                };
                out.push_str(&num_style.clone().render(&[&lnum]));
            }
            out.push_str(&active.prompt.clone().render(&[&self.prompt]));

            let line_str: String = self.lines[li].iter().collect();
            let display_str = if text_w > 0 && line_str.chars().count() > text_w {
                line_str.chars().take(text_w).collect::<String>()
            } else {
                line_str.clone()
            };

            if is_cursor_line {
                let col = self.col.min(display_str.chars().count());
                let before: String = display_str.chars().take(col).collect();
                let rest: String = display_str.chars().skip(col).collect();
                out.push_str(&active.cursor_line.clone().render(&[&before]));

                let mut cur = self.cursor.clone();
                if col < display_str.chars().count() {
                    let ch: String = display_str.chars().nth(col).into_iter().collect();
                    cur.set_char(&ch);
                    out.push_str(&cur.view());
                    let after: String = rest.chars().skip(1).collect();
                    out.push_str(&active.cursor_line.clone().render(&[&after]));
                } else {
                    cur.set_char(" ");
                    out.push_str(&cur.view());
                }
            } else {
                out.push_str(&active.text.clone().render(&[&display_str]));
            }
        }

        let shown = end - self.viewport_offset;
        for i in shown..self.height {
            out.push('\n');
            if i == shown {
                let ch = self.end_of_buffer_char.to_string();
                out.push_str(&active.end_of_buffer.clone().render(&[&ch]));
            }
        }

        active.base.clone().render(&[&out])
    }

    fn move_left(&mut self) {
        if self.col > 0 {
            self.col -= 1;
        } else if self.row > 0 {
            self.row -= 1;
            self.col = self.lines[self.row].len();
        }
    }

    fn move_right(&mut self) {
        if self.col < self.lines[self.row].len() {
            self.col += 1;
        } else if self.row + 1 < self.lines.len() {
            self.row += 1;
            self.col = 0;
        }
    }

    fn move_up(&mut self, n: usize) {
        self.row = self.row.saturating_sub(n);
        self.col = self.col.min(self.lines[self.row].len());
    }

    fn move_down(&mut self, n: usize) {
        self.row = (self.row + n).min(self.lines.len().saturating_sub(1));
        self.col = self.col.min(self.lines[self.row].len());
    }

    fn word_backward(&mut self) {
        if self.col == 0 && self.row == 0 { return; }
        if self.col == 0 {
            self.row -= 1;
            self.col = self.lines[self.row].len();
            return;
        }
        let line = &self.lines[self.row];
        // Skip whitespace then non-whitespace going left (mirrors Go textinput).
        let mut i = self.col - 1;
        while line[i].is_whitespace() {
            if i == 0 { self.col = 0; return; }
            i -= 1;
        }
        while !line[i].is_whitespace() {
            if i == 0 { self.col = 0; return; }
            i -= 1;
        }
        // i is now the space before the word
        self.col = i + 1;
    }

    fn word_forward(&mut self) {
        let line_len = self.lines[self.row].len();
        if self.col == line_len {
            if self.row + 1 < self.lines.len() {
                self.row += 1;
                self.col = 0;
            }
            return;
        }
        let line = &self.lines[self.row];
        // Skip whitespace then non-whitespace going right (mirrors Go).
        let mut i = self.col;
        while i < line.len() && line[i].is_whitespace() { i += 1; }
        while i < line.len() && !line[i].is_whitespace() { i += 1; }
        self.col = i;
    }

    fn insert_char(&mut self, c: char) {
        if self.char_limit > 0 && self.total_chars() >= self.char_limit { return; }
        self.lines[self.row].insert(self.col, c);
        self.col += 1;
    }

    fn split_line(&mut self) {
        if self.lines.len() >= MAX_LINES { return; }
        let tail = self.lines[self.row][self.col..].to_vec();
        self.lines[self.row].truncate(self.col);
        self.row += 1;
        self.lines.insert(self.row, tail);
        self.col = 0;
    }

    fn delete_char_backward(&mut self) {
        if self.col > 0 {
            self.lines[self.row].remove(self.col - 1);
            self.col -= 1;
        } else if self.row > 0 {
            let line = self.lines.remove(self.row);
            self.row -= 1;
            let prev_len = self.lines[self.row].len();
            self.lines[self.row].extend_from_slice(&line);
            self.col = prev_len;
        }
    }

    fn delete_char_forward(&mut self) {
        let line_len = self.lines[self.row].len();
        if self.col < line_len {
            self.lines[self.row].remove(self.col);
        } else if self.row + 1 < self.lines.len() {
            let next = self.lines.remove(self.row + 1);
            self.lines[self.row].extend_from_slice(&next);
        }
    }

    fn delete_after_cursor(&mut self) {
        self.lines[self.row].truncate(self.col);
    }

    fn delete_before_cursor(&mut self) {
        let line = self.lines[self.row][self.col..].to_vec();
        self.lines[self.row] = line;
        self.col = 0;
    }

    fn delete_word_backward(&mut self) {
        if self.col == 0 { return; }
        let old_col = self.col;
        let line = &self.lines[self.row];
        let mut i = old_col;
        while i > 0 && line[i - 1].is_whitespace() { i -= 1; }
        while i > 0 && !line[i - 1].is_whitespace() { i -= 1; }
        let line = self.lines[self.row].clone();
        self.lines[self.row] = line[..i].iter().chain(line[old_col..].iter()).copied().collect();
        self.col = i;
    }

    fn delete_word_forward(&mut self) {
        let line_len = self.lines[self.row].len();
        if self.col >= line_len { return; }
        let old_col = self.col;
        let line = &self.lines[self.row];
        let mut i = old_col;
        while i < line.len() && !line[i].is_whitespace() { i += 1; }
        while i < line.len() && line[i].is_whitespace() { i += 1; }
        let line = self.lines[self.row].clone();
        self.lines[self.row] = line[..old_col].iter().chain(line[i..].iter()).copied().collect();
    }

    fn transform_word_forward<F: Fn(char) -> char>(&mut self, f: F) {
        let line_len = self.lines[self.row].len();
        let mut i = self.col;
        while i < line_len && self.lines[self.row][i].is_whitespace() { i += 1; }
        while i < line_len && !self.lines[self.row][i].is_whitespace() {
            self.lines[self.row][i] = f(self.lines[self.row][i]);
            i += 1;
        }
        self.col = i;
    }

    fn capitalize_word_forward(&mut self) {
        let line_len = self.lines[self.row].len();
        let mut i = self.col;
        while i < line_len && self.lines[self.row][i].is_whitespace() { i += 1; }
        let mut first = true;
        while i < line_len && !self.lines[self.row][i].is_whitespace() {
            self.lines[self.row][i] = if first {
                first = false;
                self.lines[self.row][i].to_uppercase().next().unwrap_or(self.lines[self.row][i])
            } else {
                self.lines[self.row][i].to_lowercase().next().unwrap_or(self.lines[self.row][i])
            };
            i += 1;
        }
        self.col = i;
    }

    fn transpose_char_backward(&mut self) {
        let len = self.lines[self.row].len();
        if self.col == 0 || len < 2 { return; }
        let p = self.col - 1;
        let q = self.col.min(len - 1);
        self.lines[self.row].swap(p, q);
        if self.col < len { self.col += 1; }
    }

    fn clamp_cursor(&mut self) {
        self.row = self.row.min(self.lines.len().saturating_sub(1));
        self.col = self.col.min(self.lines[self.row].len());
    }

    fn update_viewport(&mut self) {
        if self.row < self.viewport_offset {
            self.viewport_offset = self.row;
        } else if self.row >= self.viewport_offset + self.height {
            self.viewport_offset = self.row + 1 - self.height;
        }
    }

    fn all_empty(&self) -> bool {
        self.lines.len() == 1 && self.lines[0].is_empty()
    }

    fn total_chars(&self) -> usize {
        self.lines.iter().map(|l| l.len()).sum::<usize>()
            + self.lines.len().saturating_sub(1)
    }

    fn placeholder_view(&self) -> String {
        let active = self.active_style();
        let prompt = active.prompt.clone().render(&[&self.prompt]);
        let ph: Vec<char> = self.placeholder.chars().collect();

        let mut cur = self.cursor.clone();
        cur.text_style = active.placeholder.clone();
        let first_char = ph.first().map(|c| c.to_string()).unwrap_or_else(|| " ".to_string());
        cur.set_char(&first_char);

        let mut out = format!("{}{}", prompt, cur.view());
        if ph.len() > 1 {
            let rest: String = ph[1..].iter().collect();
            out.push_str(&active.placeholder.clone().render(&[&rest]));
        }
        for i in 1..self.height {
            out.push('\n');
            if i == 1 {
                let ch = self.end_of_buffer_char.to_string();
                out.push_str(&active.end_of_buffer.clone().render(&[&ch]));
            }
        }
        active.base.clone().render(&[&out])
    }

    fn active_style(&self) -> &StyleState {
        if self.focus { &self.styles.focused } else { &self.styles.blurred }
    }

    fn run_validate(&mut self) {
        if let Some(ref vf) = self.validate {
            let v = self.value();
            self.err = vf(&v).err();
        }
    }
}

fn sanitize_line(s: &str) -> Vec<char> {
    s.chars().filter(|&c| c != '\r').collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_and_get_value() {
        let mut m = Model::new();
        m.set_value("hello\nworld");
        assert_eq!(m.value(), "hello\nworld");
    }

    #[test]
    fn insert_newline_splits() {
        let mut m = Model::new();
        m.set_value("hello");
        m.row = 0;
        m.col = 5;
        m.split_line();
        assert_eq!(m.value(), "hello\n");
        assert_eq!(m.row, 1);
        assert_eq!(m.col, 0);
    }

    #[test]
    fn delete_backward_across_line() {
        let mut m = Model::new();
        m.set_value("a\nb");
        m.row = 1;
        m.col = 0;
        m.delete_char_backward();
        assert_eq!(m.value(), "ab");
        assert_eq!(m.row, 0);
        assert_eq!(m.col, 1);
    }

    #[test]
    fn word_nav() {
        let mut m = Model::new();
        m.set_value("hello world");
        m.word_forward();
        assert_eq!(m.col, 5);
        m.word_forward();
        assert_eq!(m.col, 11);
        m.word_backward();
        assert_eq!(m.col, 6);
    }

    #[test]
    fn view_renders() {
        let mut m = Model::new();
        m.set_value("hello");
        let v = m.view();
        assert!(v.contains("hello"));
    }
}


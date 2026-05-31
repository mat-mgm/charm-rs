//! Single-line text input component. Port of `bubbles/textinput/textinput.go`.
//!
//! Supports unicode, cursor navigation, word movement/deletion, echo modes,
//! suggestions (prefix completion), a validation callback, and a horizontal
//! scroll viewport when [`Model::width`] is set.

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthChar;

use bubbletea_rs::{BlurMsg, Cmd, FocusMsg, KeyPressMsg, Msg, PasteMsg};
use lipgloss_rs::{width as lg_width, Color, Style};

use crate::cursor::{self, Mode as CursorMode};
use crate::key::{matches_binding, Binding};

// --- Key map ------------------------------------------------------------------

/// All keybindings for the text input.
#[derive(Clone)]
pub struct KeyMap {
    pub character_forward:         Binding,
    pub character_backward:        Binding,
    pub word_forward:              Binding,
    pub word_backward:             Binding,
    pub delete_word_backward:      Binding,
    pub delete_word_forward:       Binding,
    pub delete_after_cursor:       Binding,
    pub delete_before_cursor:      Binding,
    pub delete_character_backward: Binding,
    pub delete_character_forward:  Binding,
    pub line_start:                Binding,
    pub line_end:                  Binding,
    pub accept_suggestion:         Binding,
    pub next_suggestion:           Binding,
    pub prev_suggestion:           Binding,
}

impl Default for KeyMap {
    fn default() -> Self {
        Self {
            character_forward:         Binding::new().with_keys(["right", "ctrl+f"]),
            character_backward:        Binding::new().with_keys(["left", "ctrl+b"]),
            word_forward:              Binding::new().with_keys(["alt+right", "ctrl+right", "alt+f"]),
            word_backward:             Binding::new().with_keys(["alt+left", "ctrl+left", "alt+b"]),
            delete_word_backward:      Binding::new().with_keys(["alt+backspace", "ctrl+w"]),
            delete_word_forward:       Binding::new().with_keys(["alt+delete", "alt+d"]),
            delete_after_cursor:       Binding::new().with_keys(["ctrl+k"]),
            delete_before_cursor:      Binding::new().with_keys(["ctrl+u"]),
            delete_character_backward: Binding::new().with_keys(["backspace", "ctrl+h"]),
            delete_character_forward:  Binding::new().with_keys(["delete", "ctrl+d"]),
            line_start:                Binding::new().with_keys(["home", "ctrl+a"]),
            line_end:                  Binding::new().with_keys(["end", "ctrl+e"]),
            accept_suggestion:         Binding::new().with_keys(["tab"]),
            next_suggestion:           Binding::new().with_keys(["down", "ctrl+n"]),
            prev_suggestion:           Binding::new().with_keys(["up", "ctrl+p"]),
        }
    }
}

// --- Echo mode ----------------------------------------------------------------

/// Controls how typed characters are displayed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EchoMode {
    /// Display input as typed (default).
    #[default]
    Normal,
    /// Replace each character with [`Model::echo_character`].
    Password,
    /// Show nothing.
    None,
}

// --- Styles -------------------------------------------------------------------

/// Style set for a single focus state.
#[derive(Clone)]
pub struct StyleState {
    pub text:        Style,
    pub placeholder: Style,
    pub suggestion:  Style,
    pub prompt:      Style,
}

impl Default for StyleState {
    fn default() -> Self {
        Self {
            text:        Style::new(),
            placeholder: Style::new().foreground(Color::parse("240")),
            suggestion:  Style::new().foreground(Color::parse("240")),
            prompt:      Style::new().foreground(Color::parse("7")),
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

// --- Validation ---------------------------------------------------------------

/// Optional validation callback. Return `Err(msg)` if input is invalid.
pub type ValidateFunc = Box<dyn Fn(&str) -> Result<(), String> + Send>;

// --- Model --------------------------------------------------------------------

/// Single-line text input.
///
/// Call [`Model::focus`] to begin accepting input, and wire [`Model::update`]
/// into your parent model's `update` function.
pub struct Model {
    /// Optional error (set when [`validate`](Model::validate) fails).
    pub err: Option<String>,

    /// Prompt string displayed before the input. Default `"> "`.
    pub prompt: String,
    /// Placeholder text shown when value is empty.
    pub placeholder: String,
    /// Echo mode. Default `EchoMode::Normal`.
    pub echo_mode: EchoMode,
    /// Character used in `EchoPassword` mode. Default `'*'`.
    pub echo_character: char,

    /// Maximum number of characters (0 = unlimited).
    pub char_limit: usize,

    /// Whether to show auto-completion suggestions. Default `false`.
    pub show_suggestions: bool,

    pub styles: Styles,

    /// Maximum visible width. 0 = unlimited (no horizontal scrolling).
    width: usize,

    pub key_map: KeyMap,

    // Text value as a char vec.
    value: Vec<char>,
    // Cursor position in `value`.
    pos: usize,
    // Viewport offsets for horizontal scrolling.
    offset: usize,
    offset_right: usize,

    focus: bool,

    validate: Option<ValidateFunc>,

    suggestions:              Vec<Vec<char>>,
    matched_suggestions:      Vec<Vec<char>>,
    current_suggestion_index: usize,

    cursor: cursor::Model,
}

impl Default for Model {
    fn default() -> Self {
        Self::new()
    }
}

impl Model {
    pub fn new() -> Self {
        let mut m = Self {
            err: None,
            prompt: "> ".into(),
            placeholder: String::new(),
            echo_mode: EchoMode::Normal,
            echo_character: '*',
            char_limit: 0,
            show_suggestions: false,
            styles: Styles::default(),
            width: 0,
            key_map: KeyMap::default(),
            value: Vec::new(),
            pos: 0,
            offset: 0,
            offset_right: 0,
            focus: false,
            validate: None,
            suggestions: Vec::new(),
            matched_suggestions: Vec::new(),
            current_suggestion_index: 0,
            cursor: cursor::Model::new(),
        };
        m.update_cursor_style();
        m
    }

    // --- Configuration --------------------------------------------------------

    pub fn width(&self) -> usize { self.width }

    pub fn set_width(&mut self, w: usize) { self.width = w; }

    pub fn set_validate<F: Fn(&str) -> Result<(), String> + Send + 'static>(&mut self, f: F) {
        self.validate = Some(Box::new(f));
    }

    pub fn set_suggestions(&mut self, suggestions: Vec<String>) {
        self.suggestions = suggestions.into_iter().map(|s| s.chars().collect()).collect();
        self.update_suggestions();
    }

    // --- State accessors -------------------------------------------------------

    pub fn value(&self) -> String { self.value.iter().collect() }

    pub fn set_value(&mut self, s: &str) {
        let runes: Vec<char> = sanitize_input(s);
        let err = self.run_validate(&runes);
        self.set_value_internal(runes, err);
    }

    pub fn position(&self) -> usize { self.pos }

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
        self.value.clear();
        self.set_cursor(0);
    }

    // --- Update ---------------------------------------------------------------

    pub fn update(&mut self, msg: &Msg) -> Option<Cmd> {
        if let Some(_) = msg.downcast_ref::<FocusMsg>() {
            return self.cursor.update(msg);
        }
        if let Some(_) = msg.downcast_ref::<BlurMsg>() {
            return self.cursor.update(msg);
        }

        if !self.focus {
            return self.cursor.update(msg);
        }

        // Accept suggestion before handling other keys (may share keybind).
        if let Some(kp) = msg.downcast_ref::<KeyPressMsg>() {
            let s = kp.to_string();
            if matches_binding(&s, &self.key_map.accept_suggestion)
                && self.can_accept_suggestion()
            {
                let sug = self.matched_suggestions[self.current_suggestion_index].clone();
                let extra: Vec<char> = sug[self.value.len()..].to_vec();
                self.value.extend_from_slice(&extra);
                self.set_cursor(self.value.len());
            }
        }

        let old_pos = self.pos;

        if let Some(kp) = msg.downcast_ref::<KeyPressMsg>() {
            let s = kp.to_string();
            let km = &self.key_map;

            if matches_binding(&s, &km.delete_word_backward) {
                self.delete_word_backward();
            } else if matches_binding(&s, &km.delete_character_backward) {
                self.err = None;
                if !self.value.is_empty() && self.pos > 0 {
                    self.value.remove(self.pos - 1);
                    self.err = self.run_validate(&self.value.clone());
                    self.set_cursor(self.pos - 1);
                }
            } else if matches_binding(&s, &km.word_backward) {
                self.word_backward();
            } else if matches_binding(&s, &km.character_backward) {
                if self.pos > 0 { self.set_cursor(self.pos - 1); }
            } else if matches_binding(&s, &km.word_forward) {
                self.word_forward();
            } else if matches_binding(&s, &km.character_forward) {
                if self.pos < self.value.len() { self.set_cursor(self.pos + 1); }
            } else if matches_binding(&s, &km.line_start) {
                self.cursor_start();
            } else if matches_binding(&s, &km.delete_character_forward) {
                if !self.value.is_empty() && self.pos < self.value.len() {
                    self.value.remove(self.pos);
                    self.err = self.run_validate(&self.value.clone());
                }
            } else if matches_binding(&s, &km.line_end) {
                self.cursor_end();
            } else if matches_binding(&s, &km.delete_after_cursor) {
                self.delete_after_cursor();
            } else if matches_binding(&s, &km.delete_before_cursor) {
                self.delete_before_cursor();
            } else if matches_binding(&s, &km.delete_word_forward) {
                self.delete_word_forward();
            } else if matches_binding(&s, &km.next_suggestion) {
                self.next_suggestion();
            } else if matches_binding(&s, &km.prev_suggestion) {
                self.prev_suggestion();
            } else if !kp.0.text.is_empty() && !kp.0.modifiers.ctrl && !kp.0.modifiers.alt {
                // Regular character input
                self.insert_chars(kp.0.text.chars().collect());
            }
        }

        if let Some(paste) = msg.downcast_ref::<PasteMsg>() {
            self.insert_chars(sanitize_input(&paste.0));
        }

        self.update_suggestions();

        let cursor_cmd = self.cursor.update(msg);

        // Reset blink when cursor moves.
        if old_pos != self.pos && self.cursor.mode() == CursorMode::Blink {
            self.cursor.is_blinked = false;
            let blink_cmd = self.cursor.blink();
            return match (cursor_cmd, blink_cmd) {
                (Some(a), Some(b)) => bubbletea_rs::batch(vec![Some(a), Some(b)]),
                (c, None) | (None, c) => c,
            };
        }
        self.handle_overflow();
        cursor_cmd
    }

    // --- View -----------------------------------------------------------------

    pub fn view(&self) -> String {
        if self.value.is_empty() && !self.placeholder.is_empty() {
            return self.placeholder_view();
        }
        let active = self.active_style();
        let render = |s: &str| active.text.clone().inline(true).render(&[s]);

        let value = &self.value[self.offset..self.offset_right.min(self.value.len())];
        let pos = self.pos.saturating_sub(self.offset).min(value.len());

        let before: String = value[..pos].iter().collect();
        let mut out = render(&self.echo_transform(&before));

        let mut cursor_clone = self.cursor.clone();

        if pos < value.len() {
            let char_s: String = std::iter::once(value[pos]).collect();
            let ch = self.echo_transform(&char_s);
            cursor_clone.set_char(&ch);
            out.push_str(&cursor_clone.view());

            let after: String = value[pos + 1..].iter().collect();
            out.push_str(&render(&self.echo_transform(&after)));
            out.push_str(&self.completion_view(0));
        } else {
            if self.focus && self.can_accept_suggestion() {
                let sug = &self.matched_suggestions[self.current_suggestion_index];
                if self.value.len() < sug.len() {
                    let next_c: String = std::iter::once(sug[pos]).collect();
                    cursor_clone.text_style = active.suggestion.clone();
                    cursor_clone.set_char(&self.echo_transform(&next_c));
                    out.push_str(&cursor_clone.view());
                    out.push_str(&self.completion_view(1));
                } else {
                    cursor_clone.set_char(" ");
                    out.push_str(&cursor_clone.view());
                }
            } else {
                cursor_clone.set_char(" ");
                out.push_str(&cursor_clone.view());
            }
        }

        // Pad to width if set.
        if self.width > 0 {
            let val_w = value.iter().map(|c| c.width().unwrap_or(1)).sum::<usize>();
            let padding = if val_w <= self.width {
                let mut p = self.width - val_w;
                if pos < value.len() { p = p.saturating_add(1); }
                p
            } else { 0 };
            if padding > 0 {
                out.push_str(&render(&" ".repeat(padding)));
            }
        }

        format!("{}{}", self.prompt_view(), out)
    }

    // --- Internal navigation --------------------------------------------------

    pub fn set_cursor(&mut self, pos: usize) {
        self.pos = pos.min(self.value.len());
        self.handle_overflow();
    }

    pub fn cursor_start(&mut self) { self.set_cursor(0); }
    pub fn cursor_end(&mut self)   { self.set_cursor(self.value.len()); }

    fn word_backward(&mut self) {
        if self.pos == 0 || self.value.is_empty() { return; }
        if self.echo_mode != EchoMode::Normal { self.cursor_start(); return; }
        // Skip whitespace then non-whitespace going left.
        let mut i = self.pos - 1;
        while self.value[i].is_whitespace() {
            if i == 0 { self.set_cursor(0); return; }
            i -= 1;
        }
        while !self.value[i].is_whitespace() {
            if i == 0 { self.set_cursor(0); return; }
            i -= 1;
        }
        self.set_cursor(i + 1);
    }

    fn word_forward(&mut self) {
        if self.pos >= self.value.len() || self.value.is_empty() { return; }
        if self.echo_mode != EchoMode::Normal { self.cursor_end(); return; }
        // Skip whitespace then non-whitespace going right.
        let mut i = self.pos;
        while i < self.value.len() && self.value[i].is_whitespace() { i += 1; }
        while i < self.value.len() && !self.value[i].is_whitespace() { i += 1; }
        self.set_cursor(i);
    }

    fn delete_before_cursor(&mut self) {
        self.value = self.value[self.pos..].to_vec();
        self.err = self.run_validate(&self.value.clone());
        self.offset = 0;
        self.set_cursor(0);
    }

    fn delete_after_cursor(&mut self) {
        self.value.truncate(self.pos);
        self.err = self.run_validate(&self.value.clone());
        self.set_cursor(self.value.len());
    }

    fn delete_word_backward(&mut self) {
        if self.pos == 0 || self.value.is_empty() { return; }
        if self.echo_mode != EchoMode::Normal { self.delete_before_cursor(); return; }
        let old_pos = self.pos;
        let mut i = self.pos - 1;
        while i > 0 && self.value[i].is_whitespace() { i -= 1; }
        while i > 0 && !self.value[i].is_whitespace() { i -= 1; }
        if i > 0 { i += 1; } // keep space before word
        let new_val: Vec<char> = self.value[..i].iter()
            .chain(self.value[old_pos..].iter())
            .copied().collect();
        self.err = self.run_validate(&new_val);
        self.value = new_val;
        self.set_cursor(i);
    }

    fn delete_word_forward(&mut self) {
        if self.pos >= self.value.len() || self.value.is_empty() { return; }
        if self.echo_mode != EchoMode::Normal { self.delete_after_cursor(); return; }
        let old_pos = self.pos;
        let mut i = old_pos;
        while i < self.value.len() && self.value[i].is_whitespace() { i += 1; }
        while i < self.value.len() && !self.value[i].is_whitespace() { i += 1; }
        let new_val: Vec<char> = self.value[..old_pos].iter()
            .chain(self.value[i..].iter())
            .copied().collect();
        self.err = self.run_validate(&new_val);
        self.value = new_val;
        self.set_cursor(old_pos);
    }

    fn insert_chars(&mut self, mut chars: Vec<char>) {
        // Collapse newlines and tabs to spaces (same as Go runeutil sanitizer).
        chars = sanitize_input(&chars.into_iter().collect::<String>());
        if self.char_limit > 0 {
            let avail = self.char_limit.saturating_sub(self.value.len());
            if avail == 0 { return; }
            chars.truncate(avail);
        }
        let pos = self.pos;
        let tail = self.value[pos..].to_vec();
        self.value.truncate(pos);
        self.value.extend_from_slice(&chars);
        self.value.extend_from_slice(&tail);
        self.err = self.run_validate(&self.value.clone());
        self.set_cursor(pos + chars.len());
    }

    fn handle_overflow(&mut self) {
        if self.width == 0 {
            self.offset = 0;
            self.offset_right = self.value.len();
            return;
        }
        let val_w: usize = self.value.iter().map(|c| c.width().unwrap_or(1)).sum();
        if val_w <= self.width {
            self.offset = 0;
            self.offset_right = self.value.len();
            return;
        }
        self.offset_right = self.offset_right.min(self.value.len());
        if self.pos < self.offset {
            self.offset = self.pos;
            let mut w = 0;
            let mut i = self.offset;
            while i < self.value.len() && w <= self.width {
                w += self.value[i].width().unwrap_or(1);
                if w <= self.width + 1 { i += 1; }
            }
            self.offset_right = i;
        } else if self.pos >= self.offset_right {
            self.offset_right = self.pos;
            let mut w = 0;
            let mut i = self.offset_right;
            while i > 0 && w < self.width {
                i -= 1;
                w += self.value[i].width().unwrap_or(1);
            }
            self.offset = i;
        }
    }

    fn can_accept_suggestion(&self) -> bool {
        !self.matched_suggestions.is_empty()
            && self.value.len() < self.matched_suggestions[self.current_suggestion_index].len()
    }

    fn update_suggestions(&mut self) {
        if !self.show_suggestions || self.value.is_empty() || self.suggestions.is_empty() {
            self.matched_suggestions.clear();
            return;
        }
        let val_lower: String = self.value.iter().collect::<String>().to_lowercase();
        let prev = self.matched_suggestions.clone();
        self.matched_suggestions = self.suggestions.iter()
            .filter(|s| {
                let sl: String = s.iter().collect::<String>().to_lowercase();
                sl.starts_with(&val_lower)
            })
            .cloned()
            .collect();
        if self.matched_suggestions != prev {
            self.current_suggestion_index = 0;
        }
    }

    fn next_suggestion(&mut self) {
        if self.matched_suggestions.is_empty() { return; }
        self.current_suggestion_index =
            (self.current_suggestion_index + 1) % self.matched_suggestions.len();
    }

    fn prev_suggestion(&mut self) {
        if self.matched_suggestions.is_empty() { return; }
        let n = self.matched_suggestions.len();
        self.current_suggestion_index =
            (self.current_suggestion_index + n - 1) % n;
    }

    fn completion_view(&self, offset: usize) -> String {
        if !self.can_accept_suggestion() { return String::new(); }
        let sug = &self.matched_suggestions[self.current_suggestion_index];
        let from = self.value.len() + offset;
        if from < sug.len() {
            let rest: String = sug[from..].iter().collect();
            self.active_style().suggestion.clone().inline(true).render(&[&rest])
        } else {
            String::new()
        }
    }

    fn prompt_view(&self) -> String {
        self.active_style().prompt.clone().render(&[&self.prompt])
    }

    fn placeholder_view(&self) -> String {
        let active = self.active_style();
        let p: Vec<char> = self.placeholder.chars().collect();
        let mut out = String::new();

        let mut cur = self.cursor.clone();
        cur.text_style = active.placeholder.clone();
        if p.is_empty() {
            cur.set_char(" ");
        } else {
            cur.set_char(&p[0].to_string());
        }
        out.push_str(&cur.view());

        if self.width > 0 {
            let min_w = lg_width(&self.placeholder);
            let avail = if min_w <= self.width + 1 { self.width - min_w + 1 } else { 0 };
            if p.len() > 1 {
                let rest: String = p[1..min_w.min(p.len())].iter().collect();
                out.push_str(&active.placeholder.clone().render(&[&rest]));
            }
            out.push_str(&active.placeholder.clone().render(&[&" ".repeat(avail)]));
        } else if p.len() > 1 {
            let rest: String = p[1..].iter().collect();
            out.push_str(&active.placeholder.clone().render(&[&rest]));
        }

        format!("{}{}", self.prompt_view(), out)
    }

    fn echo_transform<'a>(&self, s: &'a str) -> String {
        match self.echo_mode {
            EchoMode::Password => {
                let w: usize = s.graphemes(true).count();
                std::iter::repeat(self.echo_character).take(w).collect()
            }
            EchoMode::None => String::new(),
            EchoMode::Normal => s.to_string(),
        }
    }

    fn active_style(&self) -> &StyleState {
        if self.focus { &self.styles.focused } else { &self.styles.blurred }
    }

    fn set_value_internal(&mut self, runes: Vec<char>, err: Option<String>) {
        self.err = err;
        let empty = self.value.is_empty();
        let runes = if self.char_limit > 0 && runes.len() > self.char_limit {
            runes[..self.char_limit].to_vec()
        } else {
            runes
        };
        if (self.pos == 0 && empty) || self.pos > runes.len() {
            self.pos = runes.len();
        }
        self.value = runes;
        self.handle_overflow();
    }

    fn run_validate(&self, v: &[char]) -> Option<String> {
        if let Some(ref vf) = self.validate {
            let s: String = v.iter().collect();
            vf(&s).err()
        } else {
            None
        }
    }

    fn update_cursor_style(&mut self) {
        self.cursor.style = Style::new().foreground(self.styles.cursor_color.clone());
    }
}

// Collapse tabs and newlines to spaces (mirrors Go's runeutil sanitizer).
fn sanitize_input(s: &str) -> Vec<char> {
    s.chars().map(|c| if c == '\t' || c == '\n' || c == '\r' { ' ' } else { c }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_value_and_get() {
        let mut m = Model::new();
        m.set_value("hello");
        assert_eq!(m.value(), "hello");
        assert_eq!(m.position(), 5);
    }

    #[test]
    fn char_limit() {
        let mut m = Model::new();
        m.char_limit = 3;
        m.set_value("hello");
        assert_eq!(m.value(), "hel");
    }

    #[test]
    fn cursor_start_end() {
        let mut m = Model::new();
        m.set_value("hello");
        m.cursor_start();
        assert_eq!(m.position(), 0);
        m.cursor_end();
        assert_eq!(m.position(), 5);
    }

    #[test]
    fn reset_clears_value() {
        let mut m = Model::new();
        m.set_value("foo");
        m.reset();
        assert_eq!(m.value(), "");
        assert_eq!(m.position(), 0);
    }

    #[test]
    fn echo_password_masks() {
        let m = Model { echo_mode: EchoMode::Password, echo_character: '*', ..Model::new() };
        assert_eq!(m.echo_transform("hello"), "*****");
    }

    #[test]
    fn suggestions() {
        let mut m = Model::new();
        m.show_suggestions = true;
        m.set_suggestions(vec!["hello".into(), "help".into(), "world".into()]);
        m.set_value("hel");
        m.update_suggestions();
        let s = m.matched_suggestions.iter().map(|v| v.iter().collect::<String>()).collect::<Vec<_>>();
        assert!(s.contains(&"hello".to_string()));
        assert!(s.contains(&"help".to_string()));
        assert!(!s.contains(&"world".to_string()));
    }
}

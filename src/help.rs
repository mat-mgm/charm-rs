//! Simple help view for Bubble Tea applications. Port of `bubbles/help/help.go`.
//!
//! Wire a [`KeyMap`] (any type implementing the trait) into [`Model::view`] to
//! render either a short single-line summary or the full grouped help.

use lipgloss_rs::{
    join_horizontal, light_dark, position::TOP, size::width as lg_width, Color, Style,
};

use crate::key::Binding;

/// Map of keybindings used to generate help. Implement on whatever type carries
/// your component's keymap.
pub trait KeyMap {
    /// Short, single-line help bindings (rendered in order).
    fn short_help(&self) -> Vec<&Binding>;
    /// Full help: each inner slice becomes a column.
    fn full_help(&self) -> Vec<Vec<&Binding>>;
}

/// Style set for the help view.
#[derive(Clone)]
pub struct Styles {
    pub ellipsis: Style,
    pub short_key: Style,
    pub short_desc: Style,
    pub short_separator: Style,
    pub full_key: Style,
    pub full_desc: Style,
    pub full_separator: Style,
}

impl Styles {
    /// Default styles. `is_dark` selects between light/dark palettes.
    pub fn default_styles(is_dark: bool) -> Self {
        let key_style = Style::new().foreground(light_dark(
            is_dark,
            Color::parse("#909090"),
            Color::parse("#626262"),
        ));
        let desc_style = Style::new().foreground(light_dark(
            is_dark,
            Color::parse("#B2B2B2"),
            Color::parse("#4A4A4A"),
        ));
        let sep_style = Style::new().foreground(light_dark(
            is_dark,
            Color::parse("#DADADA"),
            Color::parse("#3C3C3C"),
        ));
        Self {
            ellipsis: sep_style.clone(),
            short_key: key_style.clone(),
            short_desc: desc_style.clone(),
            short_separator: sep_style.clone(),
            full_key: key_style,
            full_desc: desc_style,
            full_separator: sep_style,
        }
    }
}

impl Default for Styles {
    fn default() -> Self {
        Self::default_styles(true)
    }
}

/// Help view state.
#[derive(Clone)]
pub struct Model {
    /// When `true`, [`Model::view`] renders the full grouped help.
    pub show_all: bool,
    pub short_separator: String,
    pub full_separator: String,
    /// Symbol shown when the short help is truncated by width. Default `…`.
    pub ellipsis: String,
    pub styles: Styles,
    width: i32,
}

impl Default for Model {
    fn default() -> Self {
        Self::new()
    }
}

impl Model {
    pub fn new() -> Self {
        Self {
            show_all: false,
            short_separator: " • ".into(),
            full_separator: "    ".into(),
            ellipsis: "…".into(),
            styles: Styles::default(),
            width: 0,
        }
    }

    /// Maximum render width. `0` means unlimited.
    pub fn set_width(&mut self, w: i32) {
        self.width = w;
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    /// Render the help (full or short, depending on [`Model::show_all`]).
    pub fn view<K: KeyMap>(&self, k: &K) -> String {
        if self.show_all {
            self.full_help_view(&k.full_help())
        } else {
            self.short_help_view(&k.short_help())
        }
    }

    /// Render the short, single-line help.
    pub fn short_help_view(&self, bindings: &[&Binding]) -> String {
        if bindings.is_empty() {
            return String::new();
        }
        let separator = self
            .styles
            .short_separator
            .clone()
            .inline(true)
            .render(&[&self.short_separator]);

        let mut out = String::new();
        let mut total_width: i32 = 0;

        for kb in bindings {
            if !kb.enabled() {
                continue;
            }
            let sep = if total_width > 0 { separator.as_str() } else { "" };
            let key_part = self
                .styles
                .short_key
                .clone()
                .inline(true)
                .render(&[&kb.help().key]);
            let desc_part = self
                .styles
                .short_desc
                .clone()
                .inline(true)
                .render(&[&kb.help().desc]);
            let item = format!("{sep}{key_part} {desc_part}");
            let w = lg_width(&item) as i32;
            match self.should_add_item(total_width, w) {
                (tail, false) => {
                    if !tail.is_empty() {
                        out.push_str(&tail);
                    }
                    break;
                }
                _ => {
                    total_width += w;
                    out.push_str(&item);
                }
            }
        }
        out
    }

    /// Render the full, multi-column help.
    pub fn full_help_view(&self, groups: &[Vec<&Binding>]) -> String {
        if groups.is_empty() {
            return String::new();
        }
        let separator = self
            .styles
            .full_separator
            .clone()
            .inline(true)
            .render(&[&self.full_separator]);

        let mut out: Vec<String> = Vec::new();
        let mut total_width: i32 = 0;

        for group in groups {
            if group.is_empty() || !should_render_column(group) {
                continue;
            }
            let sep = if total_width > 0 { separator.as_str() } else { "" };
            let mut keys: Vec<String> = Vec::new();
            let mut descs: Vec<String> = Vec::new();
            for kb in group {
                if !kb.enabled() {
                    continue;
                }
                keys.push(kb.help().key.clone());
                descs.push(kb.help().desc.clone());
            }
            let key_col = self.styles.full_key.clone().render(&[&keys.join("\n")]);
            let desc_col = self.styles.full_desc.clone().render(&[&descs.join("\n")]);
            let col = join_horizontal(TOP, &[sep, &key_col, " ", &desc_col]);
            let w = lg_width(&col) as i32;
            match self.should_add_item(total_width, w) {
                (tail, false) => {
                    if !tail.is_empty() {
                        out.push(tail);
                    }
                    break;
                }
                _ => {
                    total_width += w;
                    out.push(col);
                }
            }
        }
        let refs: Vec<&str> = out.iter().map(String::as_str).collect();
        join_horizontal(TOP, &refs)
    }

    fn should_add_item(&self, total_width: i32, w: i32) -> (String, bool) {
        if self.width > 0 && total_width + w > self.width {
            let rendered = self
                .styles
                .ellipsis
                .clone()
                .inline(true)
                .render(&[&self.ellipsis]);
            let tail = format!(" {rendered}");
            if total_width + (lg_width(&tail) as i32) < self.width {
                return (tail, false);
            }
        }
        (String::new(), true)
    }
}

fn should_render_column(b: &[&Binding]) -> bool {
    b.iter().any(|v| v.enabled())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Km {
        up: Binding,
        down: Binding,
    }
    impl KeyMap for Km {
        fn short_help(&self) -> Vec<&Binding> {
            vec![&self.up, &self.down]
        }
        fn full_help(&self) -> Vec<Vec<&Binding>> {
            vec![vec![&self.up, &self.down]]
        }
    }

    fn sample_keymap() -> Km {
        Km {
            up: Binding::new()
                .with_keys(["up", "k"])
                .with_help("↑/k", "move up"),
            down: Binding::new()
                .with_keys(["down", "j"])
                .with_help("↓/j", "move down"),
        }
    }

    #[test]
    fn short_view_contains_keys() {
        let m = Model::new();
        let km = sample_keymap();
        let v = m.short_help_view(&km.short_help());
        assert!(v.contains("↑/k"));
        assert!(v.contains("↓/j"));
        assert!(v.contains("move down"));
    }

    #[test]
    fn full_view_contains_descs() {
        let m = Model::new();
        let km = sample_keymap();
        let v = m.full_help_view(&km.full_help());
        assert!(v.contains("move up"));
        assert!(v.contains("move down"));
    }

    #[test]
    fn empty_returns_empty() {
        let m = Model::new();
        assert_eq!(m.short_help_view(&[]), "");
        assert_eq!(m.full_help_view(&[]), "");
    }
}

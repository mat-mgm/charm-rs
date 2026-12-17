//! Pagination state + rendering (no actual page rendering).
//! Port of `bubbles/paginator/paginator.go`.

use bubbletea_rs::{Cmd, KeyPressMsg, Msg};

use crate::key::{matches_binding, Binding};

/// Rendering style for the paginator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Arabic,
    Dots,
}

/// Keymap for the paginator.
#[derive(Clone)]
pub struct KeyMap {
    pub prev_page: Binding,
    pub next_page: Binding,
}

impl Default for KeyMap {
    fn default() -> Self {
        Self {
            prev_page: Binding::new().with_keys(["pgup", "left", "h"]),
            next_page: Binding::new().with_keys(["pgdown", "right", "l"]),
        }
    }
}

/// Paginator state.
#[derive(Clone)]
pub struct Model {
    pub r#type: Type,
    pub page: usize,
    pub per_page: usize,
    pub total_pages: usize,
    pub active_dot: String,
    pub inactive_dot: String,
    /// `{cur}/{tot}`-style format string. Two `{}` placeholders, e.g. `"%d/%d"`
    /// from Go becomes `"{}/{}"` here.
    pub arabic_format: String,
    pub keymap: KeyMap,
}

impl Default for Model {
    fn default() -> Self {
        Self::new()
    }
}

impl Model {
    pub fn new() -> Self {
        Self {
            r#type: Type::Arabic,
            page: 0,
            per_page: 1,
            total_pages: 1,
            active_dot: "•".into(),
            inactive_dot: "○".into(),
            arabic_format: "{}/{}".into(),
            keymap: KeyMap::default(),
        }
    }

    pub fn with_per_page(mut self, per_page: usize) -> Self {
        self.per_page = per_page;
        self
    }

    pub fn with_total_pages(mut self, total_pages: usize) -> Self {
        self.total_pages = total_pages;
        self
    }

    /// Recompute `total_pages` from a total item count. No-op if `items < 1`.
    /// Returns the new total.
    pub fn set_total_pages(&mut self, items: usize) -> usize {
        if items < 1 || self.per_page == 0 {
            return self.total_pages;
        }
        let mut n = items / self.per_page;
        if items % self.per_page > 0 {
            n += 1;
        }
        self.total_pages = n;
        n
    }

    /// Items visible on the current page given a total count.
    pub fn items_on_page(&self, total_items: usize) -> usize {
        if total_items < 1 {
            return 0;
        }
        let (start, end) = self.get_slice_bounds(total_items);
        end - start
    }

    /// `(start, end)` slice bounds for the current page against a slice of
    /// length `length`.
    pub fn get_slice_bounds(&self, length: usize) -> (usize, usize) {
        let start = self.page * self.per_page;
        let end = (self.page * self.per_page + self.per_page).min(length);
        (start, end)
    }

    pub fn prev_page(&mut self) {
        if self.page > 0 {
            self.page -= 1;
        }
    }

    pub fn next_page(&mut self) {
        if !self.on_last_page() {
            self.page += 1;
        }
    }

    pub fn on_last_page(&self) -> bool {
        self.total_pages > 0 && self.page == self.total_pages - 1
    }

    pub fn on_first_page(&self) -> bool {
        self.page == 0
    }

    /// Process a key press. Returns `None` (no commands).
    pub fn update(&mut self, msg: &Msg) -> Option<Cmd> {
        if let Some(k) = msg.downcast_ref::<KeyPressMsg>() {
            if matches_binding(k, &self.keymap.next_page) {
                self.next_page();
            } else if matches_binding(k, &self.keymap.prev_page) {
                self.prev_page();
            }
        }
        None
    }

    pub fn view(&self) -> String {
        match self.r#type {
            Type::Dots => self.dots_view(),
            Type::Arabic => self.arabic_view(),
        }
    }

    fn dots_view(&self) -> String {
        let mut s = String::new();
        for i in 0..self.total_pages {
            if i == self.page {
                s.push_str(&self.active_dot);
            } else {
                s.push_str(&self.inactive_dot);
            }
        }
        s
    }

    fn arabic_view(&self) -> String {
        // Render with a tiny scanner that fills the first two `{}` placeholders.
        let cur = self.page + 1;
        let tot = self.total_pages;
        let mut out = String::with_capacity(self.arabic_format.len() + 4);
        let mut idx = 0;
        let bytes = self.arabic_format.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if i + 1 < bytes.len() && bytes[i] == b'{' && bytes[i + 1] == b'}' {
                if idx == 0 {
                    out.push_str(&cur.to_string());
                } else if idx == 1 {
                    out.push_str(&tot.to_string());
                } else {
                    out.push_str("{}");
                }
                idx += 1;
                i += 2;
                continue;
            }
            out.push(bytes[i] as char);
            i += 1;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let m = Model::new();
        assert_eq!(m.per_page, 1);
        assert_eq!(m.total_pages, 1);
    }

    #[test]
    fn builder() {
        let m = Model::new().with_per_page(42).with_total_pages(42);
        assert_eq!(m.per_page, 42);
        assert_eq!(m.total_pages, 42);
    }

    #[test]
    fn set_total_pages_cases() {
        let cases = [
            // items, expected
            (5usize, 5usize),
            (10, 10),
            (15, 15),
        ];
        for (items, expected) in cases {
            let mut m = Model::new();
            m.set_total_pages(items);
            assert_eq!(m.total_pages, expected, "items={items}");
        }
        // negative → preserve. Use 0 as the analogous "less than one".
        let mut m = Model::new();
        m.set_total_pages(0);
        assert_eq!(m.total_pages, 1);
    }

    #[test]
    fn prev_next_clamp() {
        let mut m = Model::new();
        m.set_total_pages(2);
        m.next_page();
        assert_eq!(m.page, 1);
        m.next_page();
        assert_eq!(m.page, 1);
        m.prev_page();
        assert_eq!(m.page, 0);
        m.prev_page();
        assert_eq!(m.page, 0);
    }

    #[test]
    fn on_first_last() {
        let mut m = Model::new();
        m.set_total_pages(2);
        assert!(m.on_first_page());
        m.page = 1;
        assert!(m.on_last_page());
    }

    #[test]
    fn arabic_view_renders() {
        let mut m = Model::new();
        m.set_total_pages(7);
        m.page = 2;
        assert_eq!(m.view(), "3/7");
    }
}

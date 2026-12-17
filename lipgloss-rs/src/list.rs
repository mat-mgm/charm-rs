//! List renderer. Port of `lipgloss/list`. Built on [crate::tree].

use std::sync::Arc;

use crate::style::Style;
use crate::tree::{EnumFn, IndentFn, StyleFn, Tree, TreeNode};

// ---------------------------------------------------------------------------
// Enumerators
// ---------------------------------------------------------------------------

/// `•` bullet for every item.
pub fn bullet(_: &[TreeNode], _: usize) -> String {
    "•".to_string()
}

/// Asterisk `*` for every item.
pub fn asterisk(_: &[TreeNode], _: usize) -> String {
    "*".to_string()
}

/// Dash `-` for every item.
pub fn dash(_: &[TreeNode], _: usize) -> String {
    "-".to_string()
}

/// Arabic numerals: `1.`, `2.`, …
pub fn arabic(_: &[TreeNode], i: usize) -> String {
    format!("{}.", i + 1)
}

const ABC_LEN: usize = 26;

/// Alphabetic: `A.`, `B.`, …, `Z.`, `AA.`, …
pub fn alphabet(_: &[TreeNode], i: usize) -> String {
    if i >= ABC_LEN * ABC_LEN + ABC_LEN {
        let a = (b'A' + (i / ABC_LEN / ABC_LEN) as u8 - 1) as char;
        let b = (b'A' + ((i / ABC_LEN) % ABC_LEN) as u8 - 1) as char;
        let c = (b'A' + (i % ABC_LEN) as u8) as char;
        return format!("{}{}{}", a, b, c);
    }
    if i >= ABC_LEN {
        let a = (b'A' + (i / ABC_LEN) as u8 - 1) as char;
        let b = (b'A' + (i % ABC_LEN) as u8) as char;
        return format!("{}{}", a, b);
    }
    format!("{}.", (b'A' + i as u8) as char)
}

/// Roman numerals: `I.`, `II.`, `III.`, `IV.`, …
pub fn roman(_: &[TreeNode], i: usize) -> String {
    const ROMAN: &[&str] = &[
        "M", "CM", "D", "CD", "C", "XC", "L", "XL", "X", "IX", "V", "IV", "I",
    ];
    const ARABIC: &[usize] = &[1000, 900, 500, 400, 100, 90, 50, 40, 10, 9, 5, 4, 1];
    let mut result = String::new();
    let mut n = i + 1;
    for (v, &value) in ARABIC.iter().enumerate() {
        while n >= value {
            n -= value;
            result.push_str(ROMAN[v]);
        }
    }
    result.push('.');
    result
}

// ---------------------------------------------------------------------------
// List
// ---------------------------------------------------------------------------

/// A bulleted or enumerated list built on top of [Tree].  Port of `list.List`.
pub struct List {
    tree: Tree,
}

impl List {
    /// Create a new empty list.
    pub fn new() -> Self {
        List {
            tree: Tree::new()
                .enumerator(Arc::new(bullet))
                .indenter(Arc::new(|_, _| " ".to_string())),
        }
    }

    /// Append a string item.
    pub fn item(mut self, value: impl Into<String>) -> Self {
        self.tree = self.tree.child(vec![TreeNode::Leaf {
            value: value.into(),
            hidden: false,
        }]);
        self
    }

    /// Append a sublist as a nested item.
    pub fn sublist(mut self, sub: List) -> Self {
        self.tree = self.tree.child(vec![TreeNode::Tree(Box::new(sub.tree))]);
        self
    }

    /// Append multiple string items.
    pub fn items(mut self, items: Vec<impl Into<String>>) -> Self {
        for item in items {
            self = self.item(item);
        }
        self
    }

    /// Set the enumerator.
    pub fn enumerator(mut self, f: EnumFn) -> Self {
        self.tree = self.tree.enumerator(f);
        self
    }

    /// Set the indenter.
    pub fn indenter(mut self, f: IndentFn) -> Self {
        self.tree = self.tree.indenter(f);
        self
    }

    /// Set a static enumerator style.
    pub fn enumerator_style(mut self, style: Style) -> Self {
        self.tree = self.tree.enumerator_style(style);
        self
    }

    /// Set the enumerator style function.
    pub fn enumerator_style_fn(mut self, f: StyleFn) -> Self {
        self.tree = self.tree.enumerator_style_fn(f);
        self
    }

    /// Set a static indenter style.
    pub fn indenter_style(mut self, style: Style) -> Self {
        self.tree = self.tree.indenter_style(style);
        self
    }

    /// Set a static item style.
    pub fn item_style(mut self, style: Style) -> Self {
        self.tree = self.tree.item_style(style);
        self
    }

    /// Set the item style function.
    pub fn item_style_fn(mut self, f: StyleFn) -> Self {
        self.tree = self.tree.item_style_fn(f);
        self
    }

    /// Hide or show the list.
    pub fn hide(mut self, hide: bool) -> Self {
        self.tree = self.tree.hide(hide);
        self
    }

    /// Render the list to an ANSI string.
    pub fn render(&self) -> String {
        self.tree.render()
    }
}

impl Default for List {
    fn default() -> Self {
        List::new()
    }
}

impl std::fmt::Display for List {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.render())
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bullet_list() {
        let l = List::new().item("Foo").item("Bar").item("Baz");
        let s = l.render();
        assert_eq!(s, "• Foo\n• Bar\n• Baz");
    }

    #[test]
    fn arabic_list() {
        let l = List::new()
            .enumerator(Arc::new(arabic))
            .item("Foo")
            .item("Bar")
            .item("Baz");
        let s = l.render();
        assert!(s.contains("1."));
        assert!(s.contains("2."));
        assert!(s.contains("3."));
    }

    #[test]
    fn roman_numerals() {
        assert_eq!(roman(&[], 0), "I.");
        assert_eq!(roman(&[], 1), "II.");
        assert_eq!(roman(&[], 3), "IV.");
        assert_eq!(roman(&[], 8), "IX.");
    }

    #[test]
    fn alphabet_list() {
        assert_eq!(alphabet(&[], 0), "A.");
        assert_eq!(alphabet(&[], 25), "Z.");
    }
}

//! Tree renderer. Port of `lipgloss/tree`.

use std::sync::Arc;

use crate::join::{join_horizontal, join_vertical};
use crate::size::{height as str_height, width as str_width};
use crate::style::Style;
use crate::{LEFT, TOP};

// ---------------------------------------------------------------------------
// Function-type aliases
// ---------------------------------------------------------------------------

pub type EnumFn = Arc<dyn Fn(&[TreeNode], usize) -> String + Send + Sync>;
pub type IndentFn = Arc<dyn Fn(&[TreeNode], usize) -> String + Send + Sync>;
pub type StyleFn = Arc<dyn Fn(&[TreeNode], usize) -> Style + Send + Sync>;

// ---------------------------------------------------------------------------
// TreeNode
// ---------------------------------------------------------------------------

/// A node in the tree — either a leaf (no children) or a subtree.
pub enum TreeNode {
    Leaf { value: String, hidden: bool },
    Tree(Box<Tree>),
}

impl TreeNode {
    pub fn value(&self) -> &str {
        match self {
            TreeNode::Leaf { value, .. } => value,
            TreeNode::Tree(t) => &t.value,
        }
    }

    pub fn is_hidden(&self) -> bool {
        match self {
            TreeNode::Leaf { hidden, .. } => *hidden,
            TreeNode::Tree(t) => t.hidden,
        }
    }

    /// Children of a Leaf are always empty.
    pub fn children(&self) -> &[TreeNode] {
        match self {
            TreeNode::Leaf { .. } => &[],
            TreeNode::Tree(t) => &t.children,
        }
    }
}

// ---------------------------------------------------------------------------
// Tree
// ---------------------------------------------------------------------------

/// A tree of [TreeNode]s with configurable rendering.  Port of `tree.Tree`.
pub struct Tree {
    pub(crate) value: String,
    hidden: bool,
    offset_start: usize,
    offset_end: usize,
    children: Vec<TreeNode>,

    /// `None` = inherit from parent (or use defaults at the root).
    enumerator: Option<EnumFn>,
    indenter: Option<IndentFn>,
    enumerator_style: Option<StyleFn>,
    indenter_style: Option<StyleFn>,
    item_style: Option<StyleFn>,
    pub(crate) root_style: Style,
    width: usize,
}

impl Tree {
    /// Create a new empty tree.
    pub fn new() -> Self {
        Tree {
            value: String::new(),
            hidden: false,
            offset_start: 0,
            offset_end: 0,
            children: Vec::new(),
            enumerator: None,
            indenter: None,
            enumerator_style: None,
            indenter_style: None,
            item_style: None,
            root_style: Style::new(),
            width: 0,
        }
    }

    /// Set the root value (displayed at top when non-empty).
    pub fn root(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    /// Hide or show the tree.
    pub fn hide(mut self, hide: bool) -> Self {
        self.hidden = hide;
        self
    }

    /// Set the start and end offset for visible children.
    pub fn offset(mut self, start: usize, end: usize) -> Self {
        let (s, e) = if start > end {
            (end, start)
        } else {
            (start, end)
        };
        self.offset_start = s;
        self.offset_end = e;
        self
    }

    /// Append child nodes.  Accepts `&str`, `String`, or `Tree` (boxed into `TreeNode`).
    pub fn child(mut self, children: Vec<TreeNode>) -> Self {
        for child in children {
            self.add_child(child);
        }
        self
    }

    fn add_child(&mut self, child: TreeNode) {
        // Auto-nesting: if child is a Tree with no root value, parent it to the
        // last sibling (matching Go's `ensureParent`).
        if let TreeNode::Tree(ref ct) = child {
            if ct.value.is_empty() && !self.children.is_empty() {
                let last = self.children.len() - 1;
                match &mut self.children[last] {
                    TreeNode::Tree(parent) => {
                        let grandchildren = match child {
                            TreeNode::Tree(t) => t.children,
                            _ => unreachable!(),
                        };
                        for gc in grandchildren {
                            parent.add_child(gc);
                        }
                        return;
                    }
                    TreeNode::Leaf { value, .. } => {
                        // Promote leaf into a Tree that owns the leaf's value.
                        let leaf_val = value.clone();
                        let mut new_tree = Box::new(Tree::new());
                        new_tree.value = leaf_val;
                        let grandchildren = match child {
                            TreeNode::Tree(t) => t.children,
                            _ => unreachable!(),
                        };
                        for gc in grandchildren {
                            new_tree.add_child(gc);
                        }
                        self.children[last] = TreeNode::Tree(new_tree);
                        return;
                    }
                }
            }
        }
        self.children.push(child);
    }

    /// Set the enumerator function.
    pub fn enumerator(mut self, f: EnumFn) -> Self {
        self.enumerator = Some(f);
        self
    }

    /// Set the indenter function.
    pub fn indenter(mut self, f: IndentFn) -> Self {
        self.indenter = Some(f);
        self
    }

    /// Set a static enumerator style.
    pub fn enumerator_style(mut self, style: Style) -> Self {
        self.enumerator_style = Some(Arc::new(move |_, _| style.clone()));
        self
    }

    /// Set the enumerator style function.
    pub fn enumerator_style_fn(mut self, f: StyleFn) -> Self {
        self.enumerator_style = Some(f);
        self
    }

    /// Set a static indenter style.
    pub fn indenter_style(mut self, style: Style) -> Self {
        self.indenter_style = Some(Arc::new(move |_, _| style.clone()));
        self
    }

    /// Set the indenter style function.
    pub fn indenter_style_fn(mut self, f: StyleFn) -> Self {
        self.indenter_style = Some(f);
        self
    }

    /// Set a static item style.
    pub fn item_style(mut self, style: Style) -> Self {
        self.item_style = Some(Arc::new(move |_, _| style.clone()));
        self
    }

    /// Set the item style function.
    pub fn item_style_fn(mut self, f: StyleFn) -> Self {
        self.item_style = Some(f);
        self
    }

    /// Set the root element style.
    pub fn root_style(mut self, style: Style) -> Self {
        self.root_style = style;
        self
    }

    /// Set the overall width (items are padded to fill it).
    pub fn width(mut self, w: usize) -> Self {
        self.width = w;
        self
    }

    /// Visible children (offset applied).
    fn visible_children(&self) -> &[TreeNode] {
        let start = self.offset_start.min(self.children.len());
        let end = if self.offset_end < self.children.len() {
            self.children.len() - self.offset_end
        } else {
            start
        };
        let end = end.max(start);
        &self.children[start..end]
    }

    /// Render the tree to an ANSI string.
    pub fn render(&self) -> String {
        // Resolve defaults for the root renderer.
        let default_enum: EnumFn = Arc::new(default_enumerator);
        let default_indent: IndentFn = Arc::new(default_indenter);
        let default_enum_style: StyleFn = Arc::new(|_, _| Style::new().padding_right(1));
        let default_indent_style: StyleFn = Arc::new(|_, _| Style::new().padding_right(1));
        let default_item_style: StyleFn = Arc::new(|_, _| Style::new());
        render_node_impl(
            self.value.as_str(),
            self.hidden,
            self.visible_children(),
            self.enumerator.as_ref().unwrap_or(&default_enum),
            self.indenter.as_ref().unwrap_or(&default_indent),
            self.enumerator_style
                .as_ref()
                .unwrap_or(&default_enum_style),
            self.indenter_style
                .as_ref()
                .unwrap_or(&default_indent_style),
            self.item_style.as_ref().unwrap_or(&default_item_style),
            &self.root_style,
            self.width,
            true, // root
            "",   // parent_prefix
        )
    }
}

impl Default for Tree {
    fn default() -> Self {
        Tree::new()
    }
}

impl std::fmt::Display for Tree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.render())
    }
}

// ---------------------------------------------------------------------------
// Core render function
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn render_node_impl(
    node_value: &str,
    node_hidden: bool,
    visible_children: &[TreeNode],
    enumerator: &EnumFn,
    indenter: &IndentFn,
    enumerator_style: &StyleFn,
    indenter_style: &StyleFn,
    item_style: &StyleFn,
    root_style: &Style,
    width: usize,
    is_root: bool,
    parent_prefix: &str,
) -> String {
    if node_hidden {
        return String::new();
    }

    // Filter out hidden children for correct "is-last" detection.
    let children: Vec<&TreeNode> = visible_children.iter().filter(|c| !c.is_hidden()).collect();

    let mut strs: Vec<String> = Vec::new();

    // Render root label.
    if !node_value.is_empty() && is_root {
        let mut line = root_style.render(&[node_value]);
        if width > 0 {
            let pad = width as i32 - str_width(&line) as i32;
            if pad > 0 {
                line = root_style.render(&[&format!("{}{}", node_value, " ".repeat(pad as usize))]);
            }
        }
        strs.push(line);
    }

    // First pass: compute max enum prefix width.
    let mut max_enum_width = 0usize;
    for (i, _) in children.iter().enumerate() {
        let enum_str = enumerator(
            &children.iter().map(|n| dummy_node(n)).collect::<Vec<_>>(),
            i,
        );
        let styled = enumerator_style(
            &children.iter().map(|n| dummy_node(n)).collect::<Vec<_>>(),
            i,
        )
        .render(&[&enum_str]);
        max_enum_width = max_enum_width.max(str_width(&styled));
    }

    // Build a stable slice of visible children as TreeNode slice for style funcs.
    // We pass a view of the original slice (filtered indices via index).
    let n = children.len();

    // Second pass: render each child.
    for (i, child) in children.iter().enumerate() {
        // Build a fake &[TreeNode] using the filtered children's values for style functions.
        // Since StyleFn / EnumFn receive &[TreeNode] to allow conditional styling,
        // but we only use the length and index in all predefined funcs, we use the
        // original slice (with hidden already filtered).
        let dummy_children: Vec<TreeNode> = (0..n).map(|j| dummy_node(children[j])).collect();

        let enum_str = enumerator(&dummy_children, i);
        let enum_style = enumerator_style(&dummy_children, i);
        let indent_style = indenter_style(&dummy_children, i);
        let indent_str = indenter(&dummy_children, i);
        let child_item_style = item_style(&dummy_children, i);

        let node_prefix_raw = enum_style.render(&[&enum_str]);
        let indent_rendered = indent_style.render(&[&indent_str]);

        // Background color of enum for padding.
        let enum_bg_style = Style::new().background(enum_style.get_background());

        // Pad to max width.
        let node_prefix = {
            let l = max_enum_width as i32 - str_width(&node_prefix_raw) as i32;
            if l > 0 {
                format!(
                    "{}{}",
                    enum_bg_style.render(&[&" ".repeat(l as usize)]),
                    node_prefix_raw
                )
            } else {
                node_prefix_raw
            }
        };

        let item_str = child_item_style.render(&[child.value()]);

        // Multiline prefix: the parent's accumulated prefix (already rendered).
        let mut multiline_prefix = enum_bg_style.render(&[parent_prefix]);
        let mut node_prefix_multiline = node_prefix.clone();

        // Grow node_prefix_multiline to match item height.
        while str_height(&item_str) > str_height(&node_prefix_multiline) {
            node_prefix_multiline =
                join_vertical(LEFT, &[&node_prefix_multiline, &indent_rendered]);
        }
        // Grow multiline_prefix to match node_prefix height.
        while str_height(&node_prefix_multiline) > str_height(&multiline_prefix) {
            multiline_prefix = join_vertical(LEFT, &[&multiline_prefix, parent_prefix]);
        }

        let mut line =
            join_horizontal(TOP, &[&multiline_prefix, &node_prefix_multiline, &item_str]);

        // Pad to width.
        if width > 0 {
            let pad = width as i32 - str_width(&line) as i32;
            if pad > 0 {
                line = format!(
                    "{}{}",
                    line,
                    child_item_style.render(&[&" ".repeat(pad as usize)])
                );
            }
        }
        strs.push(line);

        // Recurse into subtrees.
        if let TreeNode::Tree(subtree) = child {
            // Inherit parent renderer for any field the child left as None.
            let child_enum = subtree.enumerator.as_ref().unwrap_or(enumerator);
            let child_indent = subtree.indenter.as_ref().unwrap_or(indenter);
            let child_enum_style = subtree
                .enumerator_style
                .as_ref()
                .unwrap_or(enumerator_style);
            let child_indent_style = subtree.indenter_style.as_ref().unwrap_or(indenter_style);
            let child_item_style_fn = subtree.item_style.as_ref().unwrap_or(item_style);
            let child_width = subtree.width;

            let new_parent_prefix = format!("{}{}", parent_prefix, indent_rendered);

            let sub = render_node_impl(
                &subtree.value,
                subtree.hidden,
                subtree.visible_children(),
                child_enum,
                child_indent,
                child_enum_style,
                child_indent_style,
                child_item_style_fn,
                &subtree.root_style,
                child_width,
                false,
                &new_parent_prefix,
            );
            if !sub.is_empty() {
                strs.push(sub);
            }
        }
    }

    strs.join("\n")
}

/// Build a minimal dummy TreeNode from a reference for use in StyleFn callbacks.
fn dummy_node(n: &TreeNode) -> TreeNode {
    match n {
        TreeNode::Leaf { value, hidden } => TreeNode::Leaf {
            value: value.clone(),
            hidden: *hidden,
        },
        TreeNode::Tree(t) => TreeNode::Leaf {
            value: t.value.clone(),
            hidden: t.hidden,
        },
    }
}

// ---------------------------------------------------------------------------
// Built-in enumerators and indenters
// ---------------------------------------------------------------------------

/// Default tree enumerator: `├──` / `└──`.
pub fn default_enumerator(children: &[TreeNode], index: usize) -> String {
    if children.len().saturating_sub(1) == index {
        "└──".to_string()
    } else {
        "├──".to_string()
    }
}

/// Rounded tree enumerator: `├──` / `╰──`.
pub fn rounded_enumerator(children: &[TreeNode], index: usize) -> String {
    if children.len().saturating_sub(1) == index {
        "╰──".to_string()
    } else {
        "├──".to_string()
    }
}

/// Default indenter: `│  ` for non-last, `   ` for last.
pub fn default_indenter(children: &[TreeNode], index: usize) -> String {
    if children.len().saturating_sub(1) == index {
        "   ".to_string()
    } else {
        "│  ".to_string()
    }
}

// ---------------------------------------------------------------------------
// Convenience constructors
// ---------------------------------------------------------------------------

/// Convenience: `Tree::new().root(value)`.
pub fn root(value: impl Into<String>) -> Tree {
    Tree::new().root(value)
}

/// Convenience: leaf node from a string.
pub fn leaf(value: impl Into<String>) -> TreeNode {
    TreeNode::Leaf {
        value: value.into(),
        hidden: false,
    }
}

/// Convenience: subtree node.
pub fn subtree(t: Tree) -> TreeNode {
    TreeNode::Tree(Box::new(t))
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn plain_tree() -> Tree {
        Tree::new().child(vec![
            leaf("Foo"),
            subtree(Tree::new().root("Bar").child(vec![
                    leaf("Qux"),
                    subtree(
                        Tree::new().root("Quux").child(vec![leaf("Foo"), leaf("Bar")]),
                    ),
                    leaf("Quuux"),
                ])),
            leaf("Baz"),
        ])
    }

    #[test]
    fn default_enumerator_output() {
        let expected = "\
├── Foo
├── Bar
│   ├── Qux
│   ├── Quux
│   │   ├── Foo
│   │   └── Bar
│   └── Quuux
└── Baz";
        assert_eq!(plain_tree().render(), expected);
    }

    #[test]
    fn rounded_enumerator_output() {
        let t = plain_tree().enumerator(Arc::new(rounded_enumerator));
        let expected = "\
├── Foo
├── Bar
│   ├── Qux
│   ├── Quux
│   │   ├── Foo
│   │   ╰── Bar
│   ╰── Quuux
╰── Baz";
        assert_eq!(t.render(), expected);
    }

    #[test]
    fn tree_with_root() {
        let t = Tree::new().root("Root").child(vec![
            leaf("Foo"),
            subtree(
                Tree::new()
                    .root("Bar")
                    .child(vec![leaf("Qux"), leaf("Quuux")]),
            ),
            leaf("Baz"),
        ]);
        let s = t.render();
        assert!(s.starts_with("Root\n"));
        assert!(s.contains("├── Foo"));
    }

    #[test]
    fn hidden_tree_is_empty() {
        let t = Tree::new().hide(true).child(vec![leaf("A")]);
        assert_eq!(t.render(), "");
    }
}

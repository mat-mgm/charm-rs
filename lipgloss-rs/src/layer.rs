//! Layer hierarchy and compositor. Port of `layer.go`.

use crate::size::{height as str_height, width as str_width};

// ---------------------------------------------------------------------------
// Bounds (replaces `image.Rectangle`)
// ---------------------------------------------------------------------------

/// Axis-aligned integer bounding rectangle.  `max` is exclusive (past-the-end).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bounds {
    pub min_x: i32,
    pub min_y: i32,
    pub max_x: i32,
    pub max_y: i32,
}

impl Bounds {
    pub fn new(min_x: i32, min_y: i32, max_x: i32, max_y: i32) -> Self {
        Bounds {
            min_x,
            min_y,
            max_x,
            max_y,
        }
    }

    pub fn width(&self) -> i32 {
        (self.max_x - self.min_x).max(0)
    }

    pub fn height(&self) -> i32 {
        (self.max_y - self.min_y).max(0)
    }

    pub fn is_empty(&self) -> bool {
        self.min_x >= self.max_x || self.min_y >= self.max_y
    }

    /// Smallest rectangle containing both `self` and `other`.
    pub fn union(self, other: Bounds) -> Bounds {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }
        Bounds {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }

    pub fn overlaps(&self, other: &Bounds) -> bool {
        !self.is_empty()
            && !other.is_empty()
            && self.min_x < other.max_x
            && other.min_x < self.max_x
            && self.min_y < other.max_y
            && other.min_y < self.max_y
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.min_x && x < self.max_x && y >= self.min_y && y < self.max_y
    }
}

// ---------------------------------------------------------------------------
// Layer
// ---------------------------------------------------------------------------

/// A visual layer with ANSI-encoded content and positioning.  Pure data —
/// all computation happens in [Compositor].  Port of `lipgloss.Layer`.
pub struct Layer {
    id: String,
    content: String,
    x: i32,
    y: i32,
    z: i32,
    /// Cached extent of content + all descendants (relative to this layer's origin).
    width: i32,
    height: i32,
    children: Vec<Layer>,
}

impl Layer {
    /// Create a new layer with the given content and optional children.
    pub fn new(content: impl Into<String>, children: Vec<Layer>) -> Self {
        let mut l = Layer {
            id: String::new(),
            content: content.into(),
            x: 0,
            y: 0,
            z: 0,
            width: 0,
            height: 0,
            children: Vec::new(),
        };
        l.add_layers(children);
        l
    }

    /// Set the layer's ID for hit-testing and lookup.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    /// Set the x-coordinate relative to the parent.
    pub fn x(mut self, x: i32) -> Self {
        self.x = x;
        self.recalc_size();
        self
    }

    /// Set the y-coordinate relative to the parent.
    pub fn y(mut self, y: i32) -> Self {
        self.y = y;
        self.recalc_size();
        self
    }

    /// Set the z-index relative to the parent.
    pub fn z(mut self, z: i32) -> Self {
        self.z = z;
        self
    }

    pub fn get_id(&self) -> &str {
        &self.id
    }
    pub fn get_x(&self) -> i32 {
        self.x
    }
    pub fn get_y(&self) -> i32 {
        self.y
    }
    pub fn get_z(&self) -> i32 {
        self.z
    }
    pub fn get_content(&self) -> &str {
        &self.content
    }
    pub fn width(&self) -> i32 {
        self.width
    }
    pub fn height(&self) -> i32 {
        self.height
    }
    pub fn children_ref(&self) -> &[Layer] {
        &self.children
    }

    /// Append child layers and recalculate the cached extent.
    pub fn add_layers(&mut self, layers: Vec<Layer>) {
        for l in layers {
            self.children.push(l);
        }
        self.recalc_size();
    }

    /// Search descendants by ID (depth-first).  Returns `None` if not found or if
    /// `id` is empty.
    pub fn get_layer(&self, id: &str) -> Option<&Layer> {
        if id.is_empty() {
            return None;
        }
        if self.id == id {
            return Some(self);
        }
        for child in &self.children {
            if let Some(found) = child.get_layer(id) {
                return Some(found);
            }
        }
        None
    }

    /// Maximum z-index among self and all descendants.
    pub fn max_z(&self) -> i32 {
        let mut max = self.z;
        for child in &self.children {
            max = max.max(child.max_z());
        }
        max
    }

    fn recalc_size(&mut self) {
        let b = self.bounds_with_offset(0, 0);
        self.width = b.width();
        self.height = b.height();
    }

    /// Recursive bounds calculation with accumulated parent offset.
    pub(crate) fn bounds_with_offset(&self, parent_x: i32, parent_y: i32) -> Bounds {
        let abs_x = self.x + parent_x;
        let abs_y = self.y + parent_y;
        let w = str_width(&self.content) as i32;
        let h = str_height(&self.content) as i32;
        let mut b = Bounds::new(abs_x, abs_y, abs_x + w, abs_y + h);
        for child in &self.children {
            b = b.union(child.bounds_with_offset(abs_x, abs_y));
        }
        b
    }
}

// ---------------------------------------------------------------------------
// LayerHit
// ---------------------------------------------------------------------------

/// Result of a hit test on a [Compositor].
pub struct LayerHit<'a> {
    layer: Option<&'a Layer>,
    bounds: Bounds,
}

impl<'a> LayerHit<'a> {
    fn empty() -> Self {
        LayerHit {
            layer: None,
            bounds: Bounds::default(),
        }
    }

    /// True if no layer was hit.
    pub fn is_empty(&self) -> bool {
        self.layer.is_none()
    }

    /// ID of the hit layer, or `""` if no hit.
    pub fn id(&self) -> &str {
        self.layer.map(|l| l.id.as_str()).unwrap_or("")
    }

    /// The hit layer, or `None`.
    pub fn layer(&self) -> Option<&Layer> {
        self.layer
    }

    /// Absolute bounds of the hit layer.
    pub fn bounds(&self) -> Bounds {
        self.bounds
    }
}

// ---------------------------------------------------------------------------
// Compositor
// ---------------------------------------------------------------------------

/// Internal: a layer reference with its computed absolute bounds.
struct FlatLayer<'a> {
    layer: &'a Layer,
    bounds: Bounds,
}

/// Manages composition of a [Layer] hierarchy.  Flattens the tree on mutation,
/// sorts by z-index, and exposes efficient rendering and hit testing.
///
/// Port of `lipgloss.Compositor`.
pub struct Compositor {
    root: Layer,
    pub bounds: Bounds,
}

impl Compositor {
    /// Create a compositor from a list of root-level layers.
    pub fn new(layers: Vec<Layer>) -> Self {
        let mut root = Layer::new("", vec![]);
        root.add_layers(layers);
        let bounds = root.bounds_with_offset(0, 0);
        Compositor { root, bounds }
    }

    /// Add more layers to the compositor root and refresh.
    pub fn add_layers(&mut self, layers: Vec<Layer>) {
        self.root.add_layers(layers);
        self.bounds = self.root.bounds_with_offset(0, 0);
    }

    /// Re-compute bounds after external structural changes.
    pub fn refresh(&mut self) {
        self.bounds = self.root.bounds_with_offset(0, 0);
    }

    /// Borrow the internal root layer (used by [crate::canvas::Canvas]).
    pub fn root_ref(&self) -> &Layer {
        &self.root
    }

    /// Collect all layers in z-ascending draw order with absolute bounds.
    fn flat_layers(&self) -> Vec<FlatLayer<'_>> {
        let mut out: Vec<FlatLayer<'_>> = Vec::new();
        Self::collect_flat(&self.root, 0, 0, &mut out);
        out.sort_by_key(|fl| fl.layer.z);
        out
    }

    fn collect_flat<'a>(
        layer: &'a Layer,
        parent_x: i32,
        parent_y: i32,
        out: &mut Vec<FlatLayer<'a>>,
    ) {
        let abs_x = layer.x + parent_x;
        let abs_y = layer.y + parent_y;
        let w = str_width(&layer.content) as i32;
        let h = str_height(&layer.content) as i32;
        let bounds = Bounds::new(abs_x, abs_y, abs_x + w, abs_y + h);
        out.push(FlatLayer { layer, bounds });
        for child in &layer.children {
            Self::collect_flat(child, abs_x, abs_y, out);
        }
    }

    /// Hit test at `(x, y)`.  Returns the top-most named layer (highest z-index)
    /// whose bounds contain the point.
    pub fn hit(&self, x: i32, y: i32) -> LayerHit<'_> {
        let flat = self.flat_layers();
        // Walk highest z first (flat is z-ascending, so reverse).
        for fl in flat.iter().rev() {
            if fl.layer.id.is_empty() {
                continue;
            }
            if fl.bounds.contains(x, y) {
                return LayerHit {
                    layer: Some(fl.layer),
                    bounds: fl.bounds,
                };
            }
        }
        LayerHit::empty()
    }

    /// Look up a named layer by ID.
    pub fn get_layer(&self, id: &str) -> Option<&Layer> {
        self.root.get_layer(id)
    }

    /// Render all layers in z-order into an ANSI string.
    pub fn render(&self) -> String {
        use crate::canvas::Canvas;
        let w = self.bounds.width().max(0) as usize;
        let h = self.bounds.height().max(0) as usize;
        if w == 0 || h == 0 {
            return String::new();
        }
        let mut canvas = Canvas::new(w, h);
        canvas.compose(self);
        canvas.render()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layer_bounds_single() {
        let l = Layer::new("AB\nCD", vec![]);
        // "AB\nCD" → width=2, height=2
        assert_eq!(l.width(), 2);
        assert_eq!(l.height(), 2);
    }

    #[test]
    fn layer_bounds_with_offset_child() {
        // Parent at (0,0) with "AB" (2×1); child at (3,1) with "XY" (2×1).
        // Union bounds: x [0..5], y [0..2] → width=5, height=2.
        let child = Layer::new("XY", vec![]).x(3).y(1);
        let parent = Layer::new("AB", vec![child]);
        assert_eq!(parent.width(), 5);
        assert_eq!(parent.height(), 2);
    }

    #[test]
    fn compositor_render_z_order() {
        // Two layers at (0,0): "AAA" (z=0) overwritten by "B" at position (1,0) (z=1).
        // Result: "ABA" — higher z wins on overlap.
        let base = Layer::new("AAA", vec![]);
        let top = Layer::new("B", vec![]).x(1).z(1).id("top");
        let c = Compositor::new(vec![base, top]);
        let rendered = c.render();
        assert_eq!(rendered, "ABA");
    }

    #[test]
    fn compositor_render_positions() {
        // "AB" at (0,0) and "CD" at (3,0) → "AB CD" (3 cols between them = space fill).
        // Our buffer fills spaces by default, so gap is spaces.
        let left = Layer::new("AB", vec![]);
        let right = Layer::new("CD", vec![]).x(3);
        let c = Compositor::new(vec![left, right]);
        let rendered = c.render();
        assert_eq!(rendered, "AB CD");
    }

    #[test]
    fn compositor_hit_top_layer() {
        // Two overlapping named layers; higher z should be hit.
        let bottom = Layer::new("AAA", vec![]).id("bottom");
        let top = Layer::new("BBB", vec![]).id("top").z(1);
        let c = Compositor::new(vec![bottom, top]);
        let hit = c.hit(1, 0);
        assert!(!hit.is_empty());
        assert_eq!(hit.id(), "top");
    }

    #[test]
    fn compositor_hit_no_overlap() {
        // Hit a point outside all layers → empty.
        let l = Layer::new("AB", vec![]).id("l");
        let c = Compositor::new(vec![l]);
        assert!(c.hit(5, 5).is_empty());
    }

    #[test]
    fn compositor_get_layer() {
        let l = Layer::new("Hi", vec![]).id("myid");
        let c = Compositor::new(vec![l]);
        assert!(c.get_layer("myid").is_some());
        assert!(c.get_layer("nope").is_none());
    }
}

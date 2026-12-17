//! Cell-buffer canvas for compositing layers. Port of `canvas.go`.

use crate::cellbuf::ScreenBuffer;
use crate::layer::Compositor;

/// A cell-buffer canvas onto which [Compositor]s (and by extension [Layer]s)
/// can be drawn.  Port of `lipgloss.Canvas`.
pub struct Canvas {
    buf: ScreenBuffer,
}

impl Canvas {
    /// Create a blank canvas of the given size.
    pub fn new(width: usize, height: usize) -> Self {
        Canvas {
            buf: ScreenBuffer::new(width, height),
        }
    }

    /// Resize the canvas, discarding existing content.
    pub fn resize(&mut self, width: usize, height: usize) {
        self.buf = ScreenBuffer::new(width, height);
    }

    /// Clear all cells to default (space, no style).
    pub fn clear(&mut self) {
        self.buf.clear();
    }

    pub fn width(&self) -> usize {
        self.buf.width
    }
    pub fn height(&self) -> usize {
        self.buf.height
    }

    /// Draw all layers from the compositor onto this canvas in z-index order.
    ///
    /// Each layer's content is drawn at its absolute position offset by the
    /// compositor's minimum bounds, so the top-left of the overall composition
    /// maps to canvas cell (0, 0).
    pub fn compose(&mut self, c: &Compositor) {
        let origin_x = c.bounds.min_x;
        let origin_y = c.bounds.min_y;

        // Re-collect flat layers in z-order so we can borrow their content.
        // We call the public render path only; internal flat_layers isn't pub.
        // Instead we walk the compositor's pre-sorted flat index.
        // Use the compositor's public surface: bounds + get_layer + root access.
        // Since Compositor doesn't expose flat_layers publicly, we collect here.
        let mut flat: Vec<(i32, i32, i32, &str)> = Vec::new(); // z, abs_x, abs_y, content
        collect(c.root_ref(), 0, 0, &mut flat);
        flat.sort_by_key(|e| e.0);

        for (_, abs_x, abs_y, content) in &flat {
            let cx = (abs_x - origin_x) as usize;
            let cy = (abs_y - origin_y) as usize;
            self.buf.draw_string(cx, cy, content);
        }
    }

    /// Render the canvas to an ANSI-encoded string.
    pub fn render(&self) -> String {
        self.buf.render()
    }
}

fn collect<'a>(
    layer: &'a crate::layer::Layer,
    px: i32,
    py: i32,
    out: &mut Vec<(i32, i32, i32, &'a str)>,
) {
    let ax = layer.get_x() + px;
    let ay = layer.get_y() + py;
    out.push((layer.get_z(), ax, ay, layer.get_content()));
    for child in layer.children_ref() {
        collect(child, ax, ay, out);
    }
}

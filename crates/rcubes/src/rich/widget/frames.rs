//! Draws what a paragraph has around its text: its shading and the lines of its
//! frame, which neighbours with the same share.

use iced_core::text::Renderer;
use iced_core::{Font, Rectangle, Vector};
use iced_widget::graphics::text::Paragraph;

use super::{Pane, draw::fill};
use crate::look::RichStyle;
use crate::rich::{
    doc::{Block, Edges},
    view::Row,
};

/// Where a row is painted: the rows of one frame a little over each other, so that no seam is
/// between them at any scale.
pub(super) fn paper(row: &Row) -> Rectangle {
    let frame = row.frame();
    let more = if row.ends.last { 0.0 } else { 1.0 };
    Rectangle {
        height: frame.height + more,
        ..frame
    }
}

impl<Message, R> Pane<'_, Message, R>
where
    R: Renderer<Font = Font, Paragraph = Paragraph>,
{
    /// The lines of the frame of `block`, in the theme's own as a table's are.
    pub(super) fn frame(
        &self,
        renderer: &mut R,
        style: &RichStyle,
        (row, block): (&Row, &Block),
        shift: Vector,
        clip: Rectangle,
    ) {
        let edges = block.shape.para.edges;
        if block.cell().is_some() || !edges.any() {
            return;
        }
        let frame = row.frame() + shift;
        // Never thinner than a pixel of the window, however small the text is seen.
        let thick = (1.0 / self.editor.zoom).max(1.0);
        // Whole pixels, so that the rows of one frame meet.
        let pixel = |at: f32| (at + 0.01).floor();
        let (left, top) = (pixel(frame.x), pixel(frame.y));
        let right = pixel(frame.x + frame.width);
        let bottom = pixel(frame.y + frame.height);
        let line = |x, y, width, height| Rectangle {
            x,
            y,
            width,
            height,
        };
        let across = right - left;
        for (edge, there, line) in [
            (Edges::TOP, row.ends.first, line(left, top, across, thick)),
            (
                Edges::BOTTOM,
                row.ends.last,
                line(left, bottom - thick, across, thick),
            ),
            (Edges::LEFT, true, line(left, top, thick, bottom - top)),
            (
                Edges::RIGHT,
                true,
                line(right - thick, top, thick, bottom - top),
            ),
        ] {
            if there && edges.has(edge) {
                fill(renderer, line, clip, style.line.scale_alpha(0.9));
            }
        }
    }
}

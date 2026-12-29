//! Knobs beside and below each other.

use iced_core::widget::{Operation, Tree};
use iced_core::{
    Clipboard, Event, Layout, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget, layout,
    mouse, overlay, renderer,
};

use crate::Element;

const MOST: usize = 4;
/// Further apart they do not look as one group any more.
const WIDEST: f32 = 170.0;
/// Between two rows.
const SPACING: f32 = 14.0;

/// How many knobs lie beside each other if each needs at least so much, and the room of each. At
/// most four do. Four with room for three lie two and two, so none of them is alone.
pub fn knob_grid(count: usize, width: f32, least: f32) -> (usize, f32) {
    let fit = ((width / least) as usize).clamp(1, MOST).min(count.max(1));
    let columns = if (count, fit) == (4, 3) { 2 } else { fit };
    (columns, (width / columns as f32).min(WIDEST))
}

/// Puts [knobs](super::knob) beside each other and into more rows where there is no room, as
/// [`knob_grid`] says. A knob with its name needs at least so much. They stand on one line, so a
/// name of two lines moves no knob out of its row.
pub fn knobs<'a, Message, R>(
    knobs: impl IntoIterator<Item = Element<'a, Message, R>>,
    least: f32,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    Element::new(Grid {
        knobs: knobs.into_iter().collect(),
        least,
    })
}

struct Grid<'a, Message, R> {
    knobs: Vec<Element<'a, Message, R>>,
    least: f32,
}

impl<Message, R: iced_core::Renderer> Widget<Message, Theme, R> for Grid<'_, Message, R> {
    fn children(&self) -> Vec<Tree> {
        self.knobs.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.knobs);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let limits = limits.width(Length::Fill);
        let width = limits.max().width;
        let (columns, cell) = knob_grid(self.knobs.len(), width, self.least);
        let room = layout::Limits::new(Size::ZERO, Size::new(cell, f32::INFINITY));
        let nodes = self.knobs.iter_mut().zip(&mut tree.children);
        let nodes = nodes.map(|(knob, tree)| knob.as_widget_mut().layout(tree, renderer, &room));
        let mut nodes: Vec<_> = nodes.collect();
        let mut below = 0.0;
        for row in nodes.chunks_mut(columns) {
            let heights = row.iter().map(|node| node.size().height);
            let foot = below + heights.fold(0.0, f32::max);
            let left = (width - cell * row.len() as f32) / 2.0;
            for (at, node) in row.iter_mut().enumerate() {
                let size = node.size();
                let x = left + cell * at as f32 + (cell - size.width) / 2.0;
                node.move_to_mut(Point::new(x, foot - size.height));
            }
            below = foot + SPACING;
        }
        let size = Size::new(width, (below - SPACING).max(0.0));
        layout::Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            let parts = self.knobs.iter_mut().zip(&mut tree.children);
            for ((knob, tree), place) in parts.zip(layout.children()) {
                let knob = knob.as_widget_mut();
                knob.operate(tree, place, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let parts = self.knobs.iter_mut().zip(&mut tree.children);
        for ((knob, tree), place) in parts.zip(layout.children()) {
            let knob = knob.as_widget_mut();
            knob.update(
                tree, event, place, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &R,
    ) -> mouse::Interaction {
        let parts = self.knobs.iter().zip(&tree.children);
        let parts = parts.zip(layout.children()).map(|((knob, tree), place)| {
            let knob = knob.as_widget();
            knob.mouse_interaction(tree, place, cursor, viewport, renderer)
        });
        parts.max().unwrap_or_default()
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let parts = self.knobs.iter().zip(&tree.children);
        for ((knob, tree), place) in parts.zip(layout.children()) {
            let knob = knob.as_widget();
            knob.draw(tree, renderer, theme, style, place, cursor, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        overlay::from_children(&mut self.knobs, tree, layout, renderer, viewport, moved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_many_lie_in_a_row_as_fit() {
        let columns = |count, width| knob_grid(count, width, 120.0).0;
        assert_eq!([1, 2, 3, 4].map(|count| columns(count, 206.0)), [1; 4]);
        assert_eq!(knob_grid(3, 206.0, 100.0), (2, 103.0));
        assert_eq!([2, 3, 4].map(|count| columns(count, 270.0)), [2; 3]);
        assert_eq!([2, 3, 4].map(|count| columns(count, 400.0)), [2, 3, 2]);
        assert_eq!([2, 3, 4].map(|count| columns(count, 500.0)), [2, 3, 4]);
        assert_eq!(knob_grid(4, 2000.0, 120.0), (4, WIDEST));
    }
}

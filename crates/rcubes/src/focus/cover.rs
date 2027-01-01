//! What keeps a key from the shortcuts of a window.

use std::any::Any;

use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree};
use iced_core::{Layout, Rectangle, Size};

use super::area::Edge;
use super::window::everywhere;
use crate::Element;

/// Says right after a control that has the focus that nobody writes a text there. Without it a control counts
/// as a text field, because those of iced and of programs say nothing of themselves.
pub(crate) struct NoText;

/// Tells an operation of a control that takes the focus and no text.
pub(crate) fn no_text(
    operation: &mut dyn Operation,
    id: Option<&Id>,
    bounds: Rectangle,
    state: &mut dyn Focusable,
) {
    operation.focusable(id, bounds, state);
    if state.is_focused() {
        operation.custom(None, bounds, &mut NoText);
    }
}

#[derive(Debug, Default)]
pub(crate) struct Cover {
    /// A dialog, a popover or something like them is open in the content, and the keys belong to it.
    pub area: bool,
    /// Somebody can write in a text field.
    pub field: bool,
    /// The same without what was reported last.
    before: bool,
}

impl Cover {
    /// Of a content, with what lies above it in an overlay of a window of this size.
    pub fn of<Message, R: iced_core::Renderer>(
        content: &mut Element<'_, Message, R>,
        tree: &mut Tree,
        place: (Layout<'_>, Size),
        renderer: &R,
    ) -> Self {
        let mut cover = Self::default();
        everywhere(content, tree, place, renderer, &mut cover);
        cover
    }
}

impl Operation for Cover {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        self.before = self.field;
        self.field |= state.is_focused();
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        if let Some(Edge::Begin { .. }) = state.downcast_ref::<Edge>() {
            self.area = true;
        } else if state.is::<NoText>() {
            self.field = self.before;
        }
    }
}

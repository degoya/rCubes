//! What the content of a dialog or a popover has to hear before that takes a key for itself.

use std::any::Any;

use iced_core::widget::{Id, Operation, Tree};
use iced_core::{Layout, Rectangle};

use crate::Element;
use crate::shortcut::Recording;

/// Something is held, and Escape puts it back.
pub(crate) struct Held;

#[derive(Debug, Default)]
pub(crate) struct Wants {
    /// A shortcut is being recorded, so every key is the content's.
    pub keys: bool,
    /// Escape ends the recording or a drag.
    pub escape: bool,
}

impl Wants {
    pub fn of<Message, R: iced_core::Renderer>(
        content: &mut Element<'_, Message, R>,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
    ) -> Self {
        let mut wants = Self::default();
        let content = content.as_widget_mut();
        content.operate(tree, layout, renderer, &mut wants);
        wants
    }
}

impl Operation for Wants {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        self.keys |= state.is::<Recording>();
        self.escape |= state.is::<Recording>() || state.is::<Held>();
    }
}

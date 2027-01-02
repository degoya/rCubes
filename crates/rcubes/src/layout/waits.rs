//! Something that waits for an answer from elsewhere, until Escape.

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Layout, Rectangle, Shell, Theme, Widget, mouse};

use crate::Element;
use crate::focus::{Edge, Focused, Held};

/// Goes round a row that can wait. While it does, Escape sends `on_cancel`, if nothing else has used it. What had
/// the keyboard before is another control then, so the first one that is there now gets it.
pub(super) struct Waits<'a, Message, Renderer> {
    pub content: Element<'a, Message, Renderer>,
    /// `None` while it does not wait.
    pub on_cancel: Option<Message>,
}

#[derive(Default)]
struct State {
    waits: bool,
    /// The keyboard was in it when somebody looked last.
    had: bool,
    /// Its controls are others now.
    turned: bool,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Waits<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    pass_on!(children, size, layout, mouse_interaction, draw, overlay);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            waits: self.on_cancel.is_some(),
            ..State::default()
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        let waits = self.on_cancel.is_some();
        state.turned |= std::mem::replace(&mut state.waits, waits) != waits;
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        if self.on_cancel.is_some() {
            // So a dialog round it leaves Escape to it.
            operation.custom(None, bounds, &mut Held);
        }
        if state.turned && state.had {
            operation.custom(None, bounds, &mut Edge::Heir);
        }
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let child = &mut tree.children[0];
        let content = self.content.as_widget_mut();
        // The window has read it by now.
        state.turned = false;
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        // A move of the pointer gives nobody the keyboard.
        if !matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. })) {
            let mut focused = Focused(false);
            content.operate(child, layout, renderer, &mut focused);
            state.had = focused.0;
        }
        let is_escape = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Escape),
            modifiers,
            repeat: false,
            ..
        }) if modifiers.is_empty());
        if is_escape
            && !shell.is_event_captured()
            && let Some(message) = &self.on_cancel
        {
            shell.publish(message.clone());
            shell.capture_event();
        }
    }
}

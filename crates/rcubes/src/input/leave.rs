//! Says when somebody leaves a text field, which the one of iced does not.

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::widget::{Operation, Tree};
use iced_core::{Clipboard, Event, Layout, Rectangle, Shell, Theme, Widget, mouse, touch};

use crate::Element;
use crate::focus::{Held, has_focus};

/// Goes round a field that has the keyboard itself.
pub(super) struct Leave<'a, Message, Renderer> {
    pub content: Element<'a, Message, Renderer>,
    pub on_leave: Option<Message>,
    pub on_cancel: Option<Message>,
    /// Escape empties the field, so a dialog round it does not take the key before.
    pub empties: bool,
}

impl<Message: Clone, Renderer> Leave<'_, Message, Renderer> {
    /// What a key says that the field shall not see.
    fn ends(&self, event: &Event) -> Option<&Message> {
        let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event else {
            return None;
        };
        match key {
            Key::Named(Named::Enter | Named::Tab) => self.on_leave.as_ref(),
            Key::Named(Named::Escape) => self.on_cancel.as_ref(),
            _ => None,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Leave<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    pass_on!(children, size, layout, mouse_interaction, draw, overlay);

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let child = &mut tree.children[0];
        let content = self.content.as_widget_mut();
        content.operate(child, layout, renderer, operation);
        if self.empties && has_focus(&mut self.content, child, layout, renderer) {
            operation.custom(None, layout.bounds(), &mut Held);
        }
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
        let child = &mut tree.children[0];
        // Nothing else takes the focus from a field of iced while it handles an event.
        let may_end = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed { .. })
                | Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        let before = may_end && has_focus(&mut self.content, child, layout, renderer);
        if before && let Some(message) = self.ends(event) {
            shell.publish(message.clone());
            shell.capture_event();
            return;
        }
        self.content.as_widget_mut().update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        if before
            && let Some(on_leave) = &self.on_leave
            && !has_focus(&mut self.content, child, layout, renderer)
        {
            shell.publish(on_leave.clone());
        }
    }
}

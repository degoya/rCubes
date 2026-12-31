//! Says when somebody leaves a text field, which the one of iced does not.

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Layout, Rectangle, Shell, Theme, Widget, mouse, touch};

use crate::Element;
use crate::focus::{Ask, Held, has_focus};

/// Goes round a field that has the keyboard itself.
pub(super) struct Leave<'a, Message, Renderer> {
    pub content: Element<'a, Message, Renderer>,
    pub on_leave: Option<Message>,
    pub on_cancel: Option<Message>,
    /// Escape empties the field, so a dialog round it does not take the key before.
    pub empties: bool,
}

/// It had the keyboard, and the window may have given that away since. The next event tells.
#[derive(Default)]
struct Had(bool);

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

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Had>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Had::default())
    }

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
        let mut ask = Ask::default();
        operation.custom(None, layout.bounds(), &mut ask);
        if ask.0 {
            let had = has_focus(&mut self.content, child, layout, renderer);
            *tree.state.downcast_mut() = Had(had);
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
        let Had(had) = tree.state.downcast_mut();
        if std::mem::take(had)
            && let Some(on_leave) = &self.on_leave
            && !has_focus(&mut self.content, child, layout, renderer)
        {
            shell.publish(on_leave.clone());
        }
        // A field of iced itself gives the focus up only with these.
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
        if !before {
            return;
        }
        if has_focus(&mut self.content, child, layout, renderer) {
            // With the right button the window takes it away, once all have seen the event.
            *had = *event == Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
        } else if let Some(on_leave) = &self.on_leave {
            shell.publish(on_leave.clone());
        }
    }
}

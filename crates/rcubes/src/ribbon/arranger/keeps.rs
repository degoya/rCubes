//! Keeps a click from answering a question that nobody has read yet, and hears Escape while one is open.

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::time::Instant;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{Clipboard, Event, Layout, Rectangle, Shell, Theme, Widget, mouse, touch};

use crate::Element;
use crate::focus::{Held, PAUSE, Wants};

pub(super) struct Keeps<'a, Message, Renderer> {
    pub content: Element<'a, Message, Renderer>,
    /// What tells the question that is open from another one.
    pub asks: Option<u64>,
    /// What Escape sends while a question or a name is open.
    pub on_escape: Option<Message>,
}

struct Kept {
    asks: Option<u64>,
    since: Option<Instant>,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Keeps<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    pass_on!(children, size, layout, mouse_interaction, draw, overlay);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept {
            asks: self.asks,
            since: None,
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let kept = tree.state.downcast_mut::<Kept>();
        // Other buttons stand at the same place then, also when it goes.
        if std::mem::replace(&mut kept.asks, self.asks) != self.asks {
            kept.since = Some(crate::clock::now());
        }
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.on_escape.is_some() {
            operation.custom(None, layout.bounds(), &mut Held);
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
        let is_press = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        let since = tree.state.downcast_ref::<Kept>().since;
        let is_early = since.is_some_and(|since| crate::clock::now() - since < PAUSE);
        if is_press && is_early && cursor.is_over(layout.bounds()) {
            shell.capture_event();
            return;
        }
        let child = &mut tree.children[0];
        let escapes = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                modifiers,
                repeat: false,
                ..
            }) if modifiers.is_empty()
        );
        // Before the content, because a field of iced would only give up the focus.
        if let Some(message) = self.on_escape.as_ref().filter(|_| escapes)
            && !Wants::of(&mut self.content, child, layout, renderer).escape
        {
            shell.publish(message.clone());
            shell.capture_event();
            return;
        }
        let content = self.content.as_widget_mut();
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }
}

impl<'a, Message, Renderer> From<Keeps<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(keeps: Keeps<'a, Message, Renderer>) -> Self {
        Self::new(keeps)
    }
}

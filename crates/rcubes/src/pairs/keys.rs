//! Alt with an arrow moves the rows of a table, as it does in a list.

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::widget::Tree;
use iced_core::{Clipboard, Event, Layout, Rectangle, Shell, Theme, Widget, mouse};

use crate::Element;
use crate::focus::has_focus;

/// A table whose rows move.
pub(super) struct Moving<'a, Message, Renderer> {
    pub content: Element<'a, Message, Renderer>,
    /// Up and down, where there is a way.
    pub steps: [Option<Message>; 2],
}

impl<Message: Clone, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Moving<'_, Message, Renderer>
{
    pass_on!(
        children,
        size,
        layout,
        operate,
        mouse_interaction,
        draw,
        overlay
    );

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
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
        let content = self.content.as_widget_mut();
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        if shell.is_event_captured() {
            return;
        }
        let step = match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(key),
                modifiers: Modifiers::ALT,
                ..
            }) => match key {
                Named::ArrowUp => &self.steps[0],
                Named::ArrowDown => &self.steps[1],
                _ => return,
            },
            _ => return,
        };
        if has_focus(&mut self.content, child, layout, renderer) {
            // At the end it is no key for anything else either.
            shell.capture_event();
            if let Some(step) = step {
                shell.publish(step.clone());
            }
        }
    }
}

impl<'a, Message, Renderer> From<Moving<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(moving: Moving<'a, Message, Renderer>) -> Self {
        Self::new(moving)
    }
}

//! Takes the next shortcut that is pressed.

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::widget::{Operation, Tree};
use iced_core::{Clipboard, Event, Layout, Rectangle, Shell, Theme, Widget, mouse, touch};

use super::Chord;
use crate::Element;

/// What a window hears of a recording: all keys belong to it, also the letters with Alt and Tab.
pub(crate) struct Recording;

/// Goes round anything, such as a table of shortcuts, and takes all keys while it records. Without
/// it, a key would do what it always does.
///
/// Each chord goes to the program, which ends the recording or goes on. Escape alone cancels. What is
/// no shortcut, such as Shift alone, does nothing, and neither does a key that is still held from
/// before.
pub struct Record<'a, Message, R = iced_widget::Renderer> {
    content: Element<'a, Message, R>,
    records: bool,
    on_chord: Box<dyn Fn(Chord) -> Message + 'a>,
    on_cancel: Message,
    pub(super) leaves: bool,
}

impl<'a, Message, R> Record<'a, Message, R> {
    /// Records while `records` is true. Leave it round the content also when it is not, so that
    /// the content stays what it is.
    pub fn new(
        content: impl Into<Element<'a, Message, R>>,
        records: bool,
        on_chord: impl Fn(Chord) -> Message + 'a,
        on_cancel: Message,
    ) -> Self {
        Self {
            content: content.into(),
            records,
            on_chord: Box::new(on_chord),
            on_cancel,
            leaves: false,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Record<'_, Message, Renderer>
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
        if self.records {
            operation.custom(None, layout.bounds(), &mut Recording);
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
        if self.records
            && let Event::Keyboard(event) = event
            && let keyboard::Event::KeyPressed {
                key,
                modifiers,
                repeat,
                ..
            } = event
        {
            if *key == Key::Named(Named::Escape) && modifiers.is_empty() {
                if !repeat {
                    shell.publish(self.on_cancel.clone());
                }
            } else if let Some(chord) = Chord::of(event) {
                shell.publish((self.on_chord)(chord));
            }
            shell.capture_event();
            return;
        }
        let press = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        if self.records && self.leaves && press && !cursor.is_over(layout.bounds()) {
            shell.publish(self.on_cancel.clone());
        }
        let content = self.content.as_widget_mut();
        let child = &mut tree.children[0];
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }
}

impl<'a, Message, R> From<Record<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: iced_core::Renderer + 'a,
{
    fn from(record: Record<'a, Message, R>) -> Self {
        Self::new(record)
    }
}

//! Hears that the pointer goes down in a line, also when a control in it takes the press.

use iced_core::mouse::{self, Button};
use iced_core::widget::{Tree, tree};
use iced_core::{Clipboard, Event, Layout, Rectangle, Shell, Theme, Widget, touch};

use crate::Element;

/// A tree of rows shows only the controls in the row of its cursor to the keyboard. So the cursor has to be in a
/// line before a field in it can be left with Tab.
pub(super) struct Touched<'a, Message, Renderer> {
    pub content: Element<'a, Message, Renderer>,
    /// What is sent when a press in it ends. Before that the list would scroll a line that is only half in
    /// sight away from under the pointer, and a button in it would hear of no click.
    pub on_press: Option<Message>,
}

/// It was pressed, and the press has not ended yet.
#[derive(Default)]
struct Pressed(bool);

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Touched<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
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

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Pressed>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Pressed::default())
    }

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
        let Pressed(pressed) = tree.state.downcast_mut();
        let is_over = cursor.is_over(layout.bounds());
        let ends = match event {
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                *pressed = is_over && !shell.is_event_captured();
                false
            }
            // Who marks a text may let go elsewhere, and is in the field nevertheless.
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) => std::mem::take(pressed),
            Event::Touch(touch::Event::FingerLifted { .. }) => std::mem::take(pressed) && is_over,
            Event::Touch(touch::Event::FingerLost { .. }) => {
                *pressed = false;
                false
            }
            _ => false,
        };
        // First of all, because the line may be gone with what the control says.
        if ends && let Some(message) = &self.on_press {
            shell.publish(message.clone());
        }
        let content = self.content.as_widget_mut();
        content.update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }
}

impl<'a, Message, Renderer> From<Touched<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(touched: Touched<'a, Message, Renderer>) -> Self {
        Self::new(touched)
    }
}

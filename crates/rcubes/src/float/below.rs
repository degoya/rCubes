//! A list that opens at a field.

use iced_core::text::Renderer;
use iced_core::widget::Operation;
use iced_core::{
    Clipboard, Event, Font, Layout, Overlay, Shell, Size, Theme, layout, mouse, renderer,
};

use super::Open;
use super::popover::{Inside, is_tab};
use crate::input::turns;

/// The open list, which has all keys as a menu has. The field gets the focus back.
pub(crate) struct Below<'a, 'b, Message, R> {
    pub list: Open<'b, Message>,
    /// Whether the field knows it to be open.
    pub open: &'b mut bool,
    /// The whole text of the field is marked when the list closes.
    pub marks: bool,
    pub control: Inside<'a, 'b, Message, R>,
    pub place: Layout<'b>,
}

impl<Message, R> Below<'_, '_, Message, R> {
    /// The list as iced sees it.
    fn list(&self) -> &dyn Overlay<Message, Theme, R>
    where
        Message: Clone,
        R: Renderer<Font = Font>,
    {
        &self.list
    }

    fn list_mut(&mut self) -> &mut dyn Overlay<Message, Theme, R>
    where
        Message: Clone,
        R: Renderer<Font = Font>,
    {
        &mut self.list
    }
}

impl<Message, R> Overlay<Message, Theme, R> for Below<'_, '_, Message, R>
where
    Message: Clone,
    R: Renderer<Font = Font>,
{
    fn layout(&mut self, renderer: &R, window: Size) -> layout::Node {
        self.list_mut().layout(renderer, window)
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &R, operation: &mut dyn Operation) {
        self.list_mut().operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let tab = is_tab(event);
        if tab || turns(event) {
            self.list.state.close();
            self.list.state.closed.note(event);
            if !tab {
                // With Tab it goes on from the field.
                shell.capture_event();
            }
        } else {
            self.list_mut()
                .update(event, layout, cursor, renderer, clipboard, shell);
        }
        if !self.list.state.open {
            *self.open = false;
            self.control.gets_back(self.place, self.marks, renderer);
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
    ) -> mouse::Interaction {
        self.list().mouse_interaction(layout, cursor, renderer)
    }

    fn draw(
        &self,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.list().draw(renderer, theme, style, layout, cursor);
    }
}

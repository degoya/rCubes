//! What lies above a window in the overlay of iced.

use iced_core::widget::{Id, Operation};
use iced_core::{Clipboard, Event, Layout, Shell, Size, Theme, layout, mouse, overlay, renderer};

use super::held::Held;
use super::one::One;

/// What lies above the content, under the name of its window, so that [`within`] finds it. It has the
/// keys before the window.
pub(super) struct Above<'a, Message, Renderer> {
    pub above: overlay::Element<'a, Message, Theme, Renderer>,
    pub id: Option<&'a Id>,
    pub held: &'a mut Held,
    /// The window leads the focus, and not the program.
    pub leads: bool,
}

impl<Message, Renderer> overlay::Overlay<Message, Theme, Renderer> for Above<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn layout(&mut self, renderer: &Renderer, window: Size) -> layout::Node {
        self.above.as_overlay_mut().layout(renderer, window)
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let above = self.above.as_overlay_mut();
        if self.id.is_none() {
            above.operate(layout, renderer, operation);
            return;
        }
        operation.container(self.id, layout.bounds());
        operation.traverse(&mut |operation| above.operate(layout, renderer, operation));
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let above = self.above.as_overlay_mut();
        if !self.leads {
            above.update(event, layout, cursor, renderer, clipboard, shell);
            return;
        }
        let mut run = |operation: &mut dyn Operation| above.operate(layout, renderer, operation);
        if self.held.is_late(event, &mut run) {
            shell.capture_event();
            return;
        }
        let one = One::before(event, &mut run);
        above.update(event, layout, cursor, renderer, clipboard, shell);
        if let Some(one) = one
            && one.after(&mut |operation| above.operate(layout, renderer, operation))
        {
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let above = self.above.as_overlay();
        above.mouse_interaction(layout, cursor, renderer)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let above = self.above.as_overlay();
        above.draw(renderer, theme, style, layout, cursor);
    }

    fn overlay<'b>(
        &'b mut self,
        layout: Layout<'b>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.above.as_overlay_mut().overlay(layout, renderer)
    }

    fn index(&self) -> f32 {
        self.above.as_overlay().index()
    }
}

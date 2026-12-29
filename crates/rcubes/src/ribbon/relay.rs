//! What the parts of a ribbon say, made into the messages of the program.

use std::rc::Rc;

use iced_core::widget::Operation;
use iced_core::{
    Clipboard, Event, Layout, Overlay, Shell, Size, Theme, layout, mouse, overlay, renderer,
};

/// Lets a part send its own messages, and `say` turn each into any number of others.
pub(super) fn relay<Own, Message>(
    shell: &mut Shell<'_, Message>,
    run: impl FnOnce(&mut Shell<'_, Own>),
    mut say: impl FnMut(Own, &mut Shell<'_, Message>),
) {
    let mut own = Vec::new();
    let mut inner = Shell::new(&mut own);
    if shell.is_event_captured() {
        inner.capture_event();
    }
    run(&mut inner);
    if inner.is_event_captured() {
        shell.capture_event();
    }
    if inner.is_layout_invalid() {
        shell.invalidate_layout();
    }
    if inner.are_widgets_invalid() {
        shell.invalidate_widgets();
    }
    shell.request_redraw_at(inner.redraw_request());
    shell.input_method_mut().merge(inner.input_method());
    for message in own {
        say(message, shell);
    }
}

/// Says one message in others.
type Say<'b, Own, Message> = Rc<dyn Fn(Own, &mut Shell<'_, Message>) + 'b>;

/// What the parts opened, with their messages.
pub(super) struct Above<'b, Own, Message, R> {
    pub above: overlay::Element<'b, Own, Theme, R>,
    pub say: Say<'b, Own, Message>,
}

impl<Own, Message, R: iced_core::Renderer> Overlay<Message, Theme, R>
    for Above<'_, Own, Message, R>
{
    fn layout(&mut self, renderer: &R, bounds: Size) -> layout::Node {
        self.above.as_overlay_mut().layout(renderer, bounds)
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &R, operation: &mut dyn Operation) {
        let above = self.above.as_overlay_mut();
        above.operate(layout, renderer, operation);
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
        let above = self.above.as_overlay_mut();
        let run = |shell: &mut Shell<'_, Own>| {
            above.update(event, layout, cursor, renderer, clipboard, shell);
        };
        relay(shell, run, |own, shell| (self.say)(own, shell));
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
    ) -> mouse::Interaction {
        let above = self.above.as_overlay();
        above.mouse_interaction(layout, cursor, renderer)
    }

    fn draw(
        &self,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let above = self.above.as_overlay();
        above.draw(renderer, theme, style, layout, cursor);
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &R,
    ) -> Option<overlay::Element<'c, Message, Theme, R>> {
        let above = self.above.as_overlay_mut().overlay(layout, renderer)?;
        let say = Rc::clone(&self.say);
        Some(overlay::Element::new(Box::new(Above { above, say })))
    }

    fn index(&self) -> f32 {
        self.above.as_overlay().index()
    }
}

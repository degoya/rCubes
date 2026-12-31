//! A menu that opens at a field while something of the field is open already.

use iced_core::widget::Operation;
use iced_core::{
    Clipboard, Event, Layout, Overlay, Rectangle, Shell, Size, Theme, layout, mouse, overlay,
    renderer,
};

use super::is_press;

/// Both, with the menu above. One alone is only that one. `field` is where the field stands.
pub(super) fn over<'b, Message, Renderer>(
    below: Option<overlay::Element<'b, Message, Theme, Renderer>>,
    menu: Option<overlay::Element<'b, Message, Theme, Renderer>>,
    field: Rectangle,
) -> Option<overlay::Element<'b, Message, Theme, Renderer>>
where
    Message: 'b,
    Renderer: iced_core::Renderer + 'b,
{
    match (below, menu) {
        (Some(below), Some(menu)) => Some(overlay::Element::new(Box::new(Over {
            parts: [below, menu],
            field,
        }))),
        (below, menu) => below.or(menu),
    }
}

struct Over<'b, Message, Renderer> {
    parts: [overlay::Element<'b, Message, Theme, Renderer>; 2],
    field: Rectangle,
}

impl<Message, Renderer: iced_core::Renderer> Overlay<Message, Theme, Renderer>
    for Over<'_, Message, Renderer>
{
    fn layout(&mut self, renderer: &Renderer, window: Size) -> layout::Node {
        let parts = self.parts.iter_mut();
        let parts = parts.map(|part| part.as_overlay_mut().layout(renderer, window));
        layout::Node::with_children(window, parts.collect())
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        for (part, place) in self.parts.iter_mut().zip(layout.children()) {
            part.as_overlay_mut().operate(place, renderer, operation);
        }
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
        let [below, menu] = &mut self.parts;
        let menu = menu.as_overlay_mut();
        menu.update(event, layout.child(1), cursor, renderer, clipboard, shell);
        if shell.is_event_captured() {
            return;
        }
        // The pointer reaches nothing below a menu, also no row beside it. But a press that closed the
        // menu and goes on is told when it was in the field: there it closes nothing else.
        let cursor = if is_press(event) && cursor.is_over(self.field) {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };
        let below = below.as_overlay_mut();
        below.update(event, layout.child(0), cursor, renderer, clipboard, shell);
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let menu = self.parts[1].as_overlay();
        menu.mouse_interaction(layout.child(1), cursor, renderer)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let [below, menu] = &self.parts;
        let nowhere = mouse::Cursor::Unavailable;
        let below = below.as_overlay();
        below.draw(renderer, theme, style, layout.child(0), nowhere);
        renderer.with_layer(layout.bounds(), |renderer| {
            let menu = menu.as_overlay();
            menu.draw(renderer, theme, style, layout.child(1), cursor);
        });
    }
}

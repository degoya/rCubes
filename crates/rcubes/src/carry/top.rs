//! Keeps the sign above all that lies above a window.

use iced_core::widget::Operation;
use iced_core::{
    Clipboard, Event, Font, Layout, Shell, Size, Theme, layout, mouse, overlay, renderer, text,
};

use super::{Sign, Watch, Words};

/// What lies above a window, with the sign above it. A dialog has its events for itself, so they are heard here.
pub(crate) struct Top<'a, Message, Renderer> {
    pub above: overlay::Element<'a, Message, Theme, Renderer>,
    pub watch: &'a mut Watch,
    pub words: Option<&'a Words>,
}

impl<'a, Message: 'a, Renderer> Top<'a, Message, Renderer>
where
    Renderer: text::Renderer<Font = Font> + 'a,
{
    /// With the sign, if there is one and when there is nothing else, too.
    pub fn over(
        above: Option<overlay::Element<'a, Message, Theme, Renderer>>,
        watch: &'a mut Watch,
        words: Option<&'a Words>,
    ) -> Option<overlay::Element<'a, Message, Theme, Renderer>> {
        let looks = mouse::Interaction::None;
        Self::with(above, watch, words, looks)
    }

    /// `looks`: what the pointer shows over what is right below the sign.
    fn with(
        above: Option<overlay::Element<'a, Message, Theme, Renderer>>,
        watch: &'a mut Watch,
        words: Option<&'a Words>,
        looks: mouse::Interaction,
    ) -> Option<overlay::Element<'a, Message, Theme, Renderer>> {
        if let Some(above) = above {
            let top = Self {
                above,
                watch,
                words,
            };
            return Some(overlay::Element::new(Box::new(top)));
        }
        let shown = watch
            .shown
            .as_ref()
            .filter(|shown| !watch.hidden && !shown.hand.is_quiet())?;
        Some(overlay::Element::new(Box::new(Sign {
            shown,
            words,
            look: watch.look.as_ref(),
            looks,
        })))
    }
}

impl<Message, Renderer> overlay::Overlay<Message, Theme, Renderer> for Top<'_, Message, Renderer>
where
    Renderer: text::Renderer<Font = Font>,
{
    fn layout(&mut self, renderer: &Renderer, window: Size) -> layout::Node {
        self.above.as_overlay_mut().layout(renderer, window)
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let above = self.above.as_overlay_mut();
        above.operate(layout, renderer, operation);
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
        above.update(event, layout, cursor, renderer, clipboard, shell);
        // The window does not get it any more. It looks with the next picture, when all is laid out again.
        if shell.is_event_captured() && self.watch.hears(event) {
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
        let looks = above.mouse_interaction(layout, cursor, renderer);
        match &self.watch.shown {
            Some(shown) if looks != mouse::Interaction::None && !self.watch.hidden => shown.looks(),
            _ => looks,
        }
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
        // iced asks only the topmost what the pointer shows, and the sign has to answer for what it covers. Else
        // whatever lies below all of it would have the pointer.
        let at = self.watch.shown.as_ref().map(|shown| shown.at);
        let looks = at.map_or(mouse::Interaction::None, |at| {
            self.mouse_interaction(layout, mouse::Cursor::Available(at), renderer)
        });
        let above = self.above.as_overlay_mut().overlay(layout, renderer);
        Top::with(above, self.watch, self.words, looks)
    }

    fn index(&self) -> f32 {
        self.above.as_overlay().index()
    }
}

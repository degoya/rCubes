//! A text field of iced that hides its words or shows them, as somebody wants it.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::text::Renderer;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, InputMethod, Layout, Length, Rectangle, Shell, Size, Theme, Widget,
    input_method::Purpose, layout, mouse, renderer,
};
use iced_widget::TextInput;

use crate::Element;

/// It is the field of iced in every way, so its state is that of the field.
pub(super) struct Veil<'a, Message, R: Renderer> {
    input: TextInput<'a, Message, Theme, R>,
    /// Whether the words are to be seen. The button beside it says so.
    shown: Rc<Cell<bool>>,
    /// How the field is now.
    shows: bool,
}

impl<'a, Message: Clone, R: Renderer> Veil<'a, Message, R> {
    pub fn new(input: TextInput<'a, Message, Theme, R>, shown: Rc<Cell<bool>>) -> Self {
        Self {
            input: input.secure(true),
            shown,
            shows: false,
        }
    }

    fn follow(&mut self) {
        if self.shows != self.shown.get() {
            self.shows = self.shown.get();
            // no-label: only until the next line
            let input = std::mem::replace(&mut self.input, TextInput::new("", ""));
            self.input = input.secure(!self.shows);
        }
    }

    fn widget(&mut self) -> &mut dyn Widget<Message, Theme, R> {
        self.follow();
        &mut self.input
    }

    fn seen(&self) -> &dyn Widget<Message, Theme, R> {
        &self.input
    }
}

impl<Message: Clone, R: Renderer> Widget<Message, Theme, R> for Veil<'_, Message, R> {
    fn tag(&self) -> tree::Tag {
        self.seen().tag()
    }

    fn state(&self) -> tree::State {
        self.seen().state()
    }

    fn diff(&self, tree: &mut Tree) {
        self.seen().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.seen().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        self.widget().layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        self.widget().operate(tree, layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let others = shell.input_method().is_enabled();
        self.widget().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        // It stays a password while it is seen, so no keyboard shall learn it.
        if !others && let InputMethod::Enabled { purpose, .. } = shell.input_method_mut() {
            *purpose = Purpose::Secure;
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &R,
    ) -> mouse::Interaction {
        self.seen()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.seen()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }
}

impl<'a, Message, R> From<Veil<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer + 'a,
{
    fn from(veil: Veil<'a, Message, R>) -> Self {
        Self::new(veil)
    }
}

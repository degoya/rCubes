//! A mark of iced and its words, which act as one.

use iced_core::widget::Tree;
use iced_core::{
    Clipboard, Color, Element, Event, Layout, Length, Rectangle, Shell, Size, Theme, Widget,
    layout, mouse, renderer,
};
use iced_widget::Row;

/// The colour of the words, for whether the pointer is on them.
pub(super) type Ink = Box<dyn Fn(&Theme, bool) -> Option<Color>>;

/// A checkbox of iced with words of its own knows no letter for Alt. So the words stand beside it, and
/// the pointer on them is on the mark, too.
pub(super) struct Whole<'a, Message, Renderer> {
    /// The mark is the first in it.
    pub content: Row<'a, Message, Theme, Renderer>,
    pub ink: Ink,
    /// Told with the place of all of it, as iced does for a checkbox with words of its own.
    pub told: Option<String>,
}

impl<Message, Renderer: iced_core::Renderer> Whole<'_, Message, Renderer> {
    fn on_mark(layout: Layout<'_>, cursor: mouse::Cursor) -> mouse::Cursor {
        match layout.children().next() {
            Some(mark) if cursor.is_over(layout.bounds()) => {
                mouse::Cursor::Available(mark.bounds().center())
            }
            _ => cursor,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Whole<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn children(&self) -> Vec<Tree> {
        self.content.children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        match &self.told {
            Some(words) => operation.text(None, layout.bounds(), words),
            None => self.content.operate(tree, layout, renderer, operation),
        }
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
        let cursor = Self::on_mark(layout, cursor);
        self.content.update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let cursor = Self::on_mark(layout, cursor);
        self.content
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let ink = (self.ink)(theme, cursor.is_over(layout.bounds()));
        let style = renderer::Style {
            text_color: ink.unwrap_or(style.text_color),
        };
        self.content
            .draw(tree, renderer, theme, &style, layout, cursor, viewport);
    }
}

impl<'a, Message, Renderer> From<Whole<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(whole: Whole<'a, Message, Renderer>) -> Self {
        Self::new(whole)
    }
}

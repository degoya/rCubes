//! The edges and corners of a window that has no frame of the system.

use iced_core::layout::Layout;
use iced_core::mouse::{self, Button, Interaction};
use iced_core::widget::Tree;
use iced_core::window::Direction;
use iced_core::{
    Border, Clipboard, Color, Event, Font, Length, Padding, Point, Rectangle, Shell, Size, Theme,
    Widget, renderer, text, touch,
};
use iced_widget::container;

use super::TitleEvent;
use crate::Element;
use crate::look::{self, Paint};

/// How close to the edge a press takes it, and how far a corner goes along both edges.
const EDGE: f32 = 5.0;
const CORNER: f32 = 14.0;

/// The edges round a window, made by [`window_frame`].
pub struct WindowFrame<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    on_event: Box<dyn Fn(TitleEvent) -> Message + 'a>,
    maximized: bool,
    resizable: bool,
    look: Option<look::WindowFrame>,
}

/// Puts edges round all of a window that has no frame of the system: a thin line, and at the edges and
/// corners the pointer changes the size of the window.
///
/// On a Mac it does neither, because the window keeps its edges there.
pub fn window_frame<'a, Message, Renderer>(
    content: impl Into<Element<'a, Message, Renderer>>,
    on_event: impl Fn(TitleEvent) -> Message + 'a,
) -> WindowFrame<'a, Message, Renderer> {
    WindowFrame {
        content: content.into(),
        on_event: Box::new(on_event),
        maximized: false,
        resizable: true,
        look: None,
    }
}

impl<Message, Renderer> WindowFrame<'_, Message, Renderer> {
    /// Whether the window has the whole screen now. It has no edges then.
    #[must_use]
    pub fn maximized(mut self, maximized: bool) -> Self {
        self.maximized = maximized;
        self
    }

    /// For a window whose size stays: only the line.
    #[must_use]
    pub fn fixed(mut self) -> Self {
        self.resizable = false;
        self
    }

    /// Draws the line as the program does.
    #[must_use]
    pub fn look(mut self, look: look::WindowFrame) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<WindowFrame<'a, Message, R>> for Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(frame: WindowFrame<'a, Message, R>) -> Self {
        let has = !frame.maximized && !crate::MAC;
        let paint = frame.look.unwrap_or_default().paint;
        // Nothing lies under the line.
        let inside = if has {
            Padding::new(1.0)
        } else {
            Padding::ZERO
        };
        let content = container(frame.content)
            .padding(inside)
            .width(Length::Fill)
            .height(Length::Fill);
        Element::new(Edges {
            content: content.into(),
            on_event: frame.on_event,
            takes: has && frame.resizable,
            line: has.then_some(paint),
        })
    }
}

struct Edges<'a, Message, Renderer> {
    content: Element<'a, Message, Renderer>,
    on_event: Box<dyn Fn(TitleEvent) -> Message + 'a>,
    takes: bool,
    line: Option<Paint<(), Border>>,
}

/// The edge or corner of `bounds` at `at`.
fn edge(bounds: Rectangle, at: Point) -> Option<Direction> {
    if !bounds.contains(at) {
        return None;
    }
    let (left, top) = (at.x - bounds.x, at.y - bounds.y);
    let (right, below) = (bounds.width - left, bounds.height - top);
    if left.min(top).min(right).min(below) > EDGE {
        return None;
    }
    let close = |side: f32| side <= CORNER;
    Some(
        match (close(left), close(right), close(top), close(below)) {
            (true, _, true, _) => Direction::NorthWest,
            (_, true, true, _) => Direction::NorthEast,
            (true, _, _, true) => Direction::SouthWest,
            (_, true, _, true) => Direction::SouthEast,
            (true, ..) => Direction::West,
            (_, true, ..) => Direction::East,
            (_, _, true, _) => Direction::North,
            _ => Direction::South,
        },
    )
}

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Edges<'_, Message, Renderer>
{
    pass_on!(children, layout, operate, overlay);

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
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
        let bounds = layout.bounds();
        let at = match event {
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => cursor.position(),
            Event::Touch(touch::Event::FingerPressed { position, .. }) => Some(*position),
            _ => None,
        };
        // The edge goes before what is in the window, else a list at its side would take the press.
        if let Some(edge) = at.filter(|_| self.takes).and_then(|at| edge(bounds, at)) {
            shell.publish((self.on_event)(TitleEvent::Resize(edge)));
            shell.capture_event();
            return;
        }
        self.content.as_widget_mut().update(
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

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> Interaction {
        let at = cursor.position().filter(|_| self.takes);
        match at.and_then(|at| edge(layout.bounds(), at)) {
            Some(Direction::North | Direction::South) => Interaction::ResizingVertically,
            Some(Direction::East | Direction::West) => Interaction::ResizingHorizontally,
            Some(Direction::NorthEast | Direction::SouthWest) => Interaction::ResizingDiagonallyUp,
            Some(Direction::NorthWest | Direction::SouthEast) => {
                Interaction::ResizingDiagonallyDown
            }
            None => {
                let content = self.content.as_widget();
                content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
            }
        }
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
        let content = self.content.as_widget();
        content.draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        if let Some(line) = &self.line {
            let quad = renderer::Quad {
                bounds: layout.bounds(),
                border: line.style(theme, ()),
                ..renderer::Quad::default()
            };
            renderer.with_layer(*viewport, |renderer| {
                renderer.fill_quad(quad, Color::TRANSPARENT);
            });
        }
    }
}

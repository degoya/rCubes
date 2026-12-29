//! The entries of a palette that are in sight.

use iced_core::layout::{Limits, Node};
use iced_core::widget::{Operation, Tree};
use iced_core::{
    Clipboard, Event as Input, Layout, Length, Point, Rectangle, Shell, Size, Theme, Widget, mouse,
    renderer, window,
};

use super::Event;
use super::block::Tell;
use crate::Element;
use crate::access::{self, Info, Role, State};

pub(super) enum Part<'a, Message, Renderer> {
    Entry(Element<'a, Message, Renderer>),
    /// Also what says below the entries how many follow.
    Heading(Element<'a, Message, Renderer>),
}

impl<'a, Message, Renderer> Part<'a, Message, Renderer> {
    fn element(&self) -> &Element<'a, Message, Renderer> {
        let (Self::Entry(element) | Self::Heading(element)) = self;
        element
    }

    fn element_mut(&mut self) -> &mut Element<'a, Message, Renderer> {
        let (Self::Entry(element) | Self::Heading(element)) = self;
        element
    }
}

/// The entries below each other. It tells how many have room, so that none is cut off.
pub(super) struct Page<'a, Message, Renderer> {
    pub label: String,
    pub parts: Vec<Part<'a, Message, Renderer>>,
    /// Of an entry, of a heading, and between two of them.
    pub heights: (f32, f32, f32),
    /// So many headings keep their room also when they are out of sight. Else the number of entries
    /// would change it, and with it itself.
    pub reserved: usize,
    pub wanted: usize,
    pub size: usize,
    pub on_event: Tell<'a, Message>,
}

impl<Message, Renderer> Page<'_, Message, Renderer> {
    /// How many entries have room.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "a cast of f32 ends at the limits, and there are few headings"
    )]
    fn fits(&self, height: f32) -> usize {
        let (entry, heading, gap) = self.heights;
        let room = height - self.reserved as f32 * (heading + gap) + gap;
        // Half a dot, so that rounding takes none away.
        (((room + 0.5) / (entry + gap)) as usize).clamp(1, self.wanted)
    }
}

/// How many entries had room when it was laid out last.
struct Fits(usize);

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Page<'_, Message, Renderer>
{
    fn tag(&self) -> iced_core::widget::tree::Tag {
        iced_core::widget::tree::Tag::of::<Fits>()
    }

    fn state(&self) -> iced_core::widget::tree::State {
        iced_core::widget::tree::State::new(Fits(self.size))
    }

    fn children(&self) -> Vec<Tree> {
        let parts = self.parts.iter();
        parts.map(|part| Tree::new(part.element())).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let parts: Vec<_> = self.parts.iter().map(Part::element).collect();
        tree.diff_children(&parts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &Limits) -> Node {
        let room = limits.max();
        tree.state.downcast_mut::<Fits>().0 = self.fits(room.height);
        let (entry, heading, gap) = self.heights;
        let mut y = 0.0;
        let nodes = self.parts.iter_mut().zip(&mut tree.children);
        let nodes = nodes.map(|(part, tree)| {
            let height = match part {
                Part::Entry(_) => entry,
                Part::Heading(_) => heading,
            };
            let size = Size::new(room.width, height);
            let part = part.element_mut().as_widget_mut();
            let node = part.layout(tree, renderer, &Limits::new(size, size));
            let node = node.move_to(Point::new(0.0, y));
            y += height + gap;
            node
        });
        let nodes: Vec<_> = nodes.collect();
        let size = Size::new(room.width, (y - gap).max(0.0));
        Node::with_children(limits.resolve(Length::Fill, Length::Shrink, size), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.parts.is_empty() {
            return;
        }
        let info = Info {
            role: Role::List,
            label: self.label.clone(),
            description: None,
            state: State::default(),
        };
        access::report(operation, None, layout.bounds(), &info, false);
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            let parts = self.parts.iter_mut().zip(&mut tree.children);
            for ((part, tree), layout) in parts.zip(layout.children()) {
                let part = part.element_mut().as_widget_mut();
                part.operate(tree, layout, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Input,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let fits = tree.state.downcast_ref::<Fits>().0;
        if fits != self.size && matches!(event, Input::Window(window::Event::RedrawRequested(_))) {
            shell.publish((self.on_event)(Event::Room(fits)));
        }
        let parts = self.parts.iter_mut().zip(&mut tree.children);
        for ((part, tree), layout) in parts.zip(layout.children()) {
            let part = part.element_mut().as_widget_mut();
            part.update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let parts = self.parts.iter().zip(&tree.children);
        let all = parts.zip(layout.children()).map(|((part, tree), layout)| {
            let part = part.element().as_widget();
            part.mouse_interaction(tree, layout, cursor, viewport, renderer)
        });
        all.max().unwrap_or_default()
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
        let parts = self.parts.iter().zip(&tree.children);
        for ((part, tree), layout) in parts.zip(layout.children()) {
            let part = part.element().as_widget();
            part.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }
}

impl<'a, Message, Renderer> From<Page<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(page: Page<'a, Message, Renderer>) -> Self {
        Self::new(page)
    }
}

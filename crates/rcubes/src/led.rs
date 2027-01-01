//! A field for a search that keeps the keyboard, and what it leads through below.

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::layout::{Limits, Node};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Layout, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget, mouse,
    overlay, renderer, touch,
};

use crate::Element;
use crate::access;
use crate::focus::Live;

/// What one of the keys that belong to no text does. The size is that of the part that the keys lead
/// through. `None` leaves the key to the field.
type Leads<'a, Message> = Box<dyn Fn(Named, bool, Size) -> Option<Option<Message>> + 'a>;

/// The field, what it leads through, and what stands below both.
pub(crate) struct Led<'a, Message, Renderer> {
    pub parts: [Element<'a, Message, Renderer>; 3],
    /// How high the part in the middle is, unless there is less room.
    pub height: f32,
    /// As wide as its room, or at least this and what is asked for.
    pub width: Option<f32>,
    pub spacing: f32,
    /// Hears a key that is held with no other one, and whether that is only the repeat of one that is held.
    pub leads: Leads<'a, Message>,
    /// What the field is told: whether a row has the keys.
    pub live: Rc<Live>,
    /// What the rows are told: whether the field has the keyboard.
    pub led: Rc<Cell<bool>>,
}

const FIELD: usize = 0;
const BODY: usize = 1;

/// The field had the keyboard when an event was here last.
#[derive(Default)]
struct Had(bool);

/// Gives the keyboard to the first that takes it.
struct Give(bool);

impl Operation for Give {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        if std::mem::take(&mut self.0) {
            state.focus();
        }
    }
}

/// Whether the first has the keyboard: the text, and not the cross behind it.
struct First(Option<bool>);

impl Operation for First {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        self.0.get_or_insert(state.is_focused());
    }
}

/// Whether one of them says that it has the keys.
struct Told(bool);

impl Operation for Told {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        self.0 |= state
            .downcast_ref::<access::Node>()
            .is_some_and(|node| node.focused);
    }
}

impl<Message, Renderer: iced_core::Renderer> Led<'_, Message, Renderer> {
    fn ask(
        &mut self,
        part: usize,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let (tree, layout) = (&mut tree.children[part], layout.child(part));
        let part = self.parts[part].as_widget_mut();
        part.operate(tree, layout, renderer, operation);
    }

    fn is_focused(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer) -> bool {
        let mut first = First(None);
        self.ask(FIELD, tree, layout, renderer, &mut first);
        first.0 == Some(true)
    }
}

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Led<'_, Message, Renderer>
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Had>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Had::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.parts);
    }

    fn size(&self) -> Size<Length> {
        let width = match self.width {
            Some(_) => Length::Shrink,
            None => Length::Fill,
        };
        Size::new(width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &Limits) -> Node {
        let mut room = limits.max();
        if let Some(least) = self.width {
            room.width = least.max(limits.min().width).min(room.width);
        }
        let mut taken = 0.0;
        let mut nodes: [Node; 3] = Default::default();
        for at in [FIELD, 2, BODY] {
            let left = (room.height - taken).max(0.0);
            let limits = if at == BODY {
                let size = Size::new(room.width, self.height.min(left));
                Limits::new(size, size)
            } else {
                Limits::new(Size::ZERO, Size::new(room.width, left))
            };
            let part = self.parts[at].as_widget_mut();
            nodes[at] = part.layout(&mut tree.children[at], renderer, &limits);
            let height = nodes[at].size().height;
            if at != BODY && height > 0.0 {
                taken += height + self.spacing;
            }
        }
        let (mut y, mut end) = (0.0, 0.0);
        for node in &mut nodes {
            node.move_to_mut(Point::new(0.0, y));
            let height = node.size().height;
            if height > 0.0 {
                end = y + height;
                y = end + self.spacing;
            }
        }
        Node::with_children(Size::new(room.width, end), nodes.into())
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let focused = self.is_focused(tree, layout, renderer);
        self.led.set(focused);
        // The row that the keys are on speaks for the field, but only one in sight is there.
        let mut told = Told(false);
        if focused {
            self.ask(BODY, tree, layout, renderer, &mut told);
        }
        self.live.below.set(told.0);
        operation.traverse(&mut |operation| {
            let parts = self.parts.iter_mut().zip(&mut tree.children);
            for ((part, tree), layout) in parts.zip(layout.children()) {
                let part = part.as_widget_mut();
                part.operate(tree, layout, renderer, operation);
            }
        });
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
        let event = &*crate::focus::keypad::meant(event);
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(key),
            modifiers,
            repeat,
            ..
        }) = event
            && modifiers.is_empty()
            && !shell.is_event_captured()
            && let Some(does) = (self.leads)(*key, *repeat, layout.child(BODY).bounds().size())
            && self.is_focused(tree, layout, renderer)
        {
            if let Some(message) = does {
                shell.publish(message);
            }
            shell.capture_event();
            return;
        }
        // A press below the field leaves the keyboard there, and a click with the mouse brings it.
        let click = matches!(event, Event::Mouse(mouse::Event::ButtonPressed(_)));
        let press = click || matches!(event, Event::Touch(touch::Event::FingerPressed { .. }));
        let is_over = |bounds| cursor.is_over(bounds) && cursor.is_over(*viewport);
        let below = press && is_over(layout.bounds()) && !is_over(layout.child(FIELD).bounds());
        let keeps = below && self.is_focused(tree, layout, renderer);
        let parts = self.parts.iter_mut().zip(&mut tree.children).enumerate();
        for ((at, (part, tree)), layout) in parts.zip(layout.children()) {
            if keeps && at == FIELD {
                continue;
            }
            part.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
        if below && click && !keeps {
            self.ask(FIELD, tree, layout, renderer, &mut Give(true));
        }
        let focused = self.is_focused(tree, layout, renderer);
        self.led.set(focused);
        if std::mem::replace(&mut tree.state.downcast_mut::<Had>().0, focused) != focused {
            shell.request_redraw();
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
        let parts = self.parts.iter().zip(&tree.children).zip(layout.children());
        let each = parts.map(|((part, tree), layout)| {
            let part = part.as_widget();
            part.mouse_interaction(tree, layout, cursor, viewport, renderer)
        });
        each.max().unwrap_or_default()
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
        let parts = self.parts.iter().zip(&tree.children).zip(layout.children());
        for ((part, tree), layout) in parts {
            let part = part.as_widget();
            part.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        overlay::from_children(&mut self.parts, tree, layout, renderer, viewport, moved)
    }
}

impl<'a, Message, Renderer> From<Led<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(led: Led<'a, Message, Renderer>) -> Self {
        Self::new(led)
    }
}

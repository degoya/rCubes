//! An element of the program at which a choice with a search opens.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use iced_core::text::Renderer;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Length, Padding, Rectangle, Shell, Size, Theme, Vector, Widget,
    layout, mouse, overlay, renderer,
};
use iced_widget::container;

use super::combo::{list_is_open, opens};
use super::popover::{Close, Focuses, Inside, Panel};
use super::{ClosedBy, is_press};
use crate::Element;
use crate::focus::{HasKeys, Live, Stop, has_focus};
use crate::input::quietly;
use crate::look;

/// The element, and the field with its list that opens there.
pub(super) struct At<'a, Message, R> {
    face: Element<'a, Message, R>,
    pressed: Rc<Cell<bool>>,
    live: Rc<Live>,
    panel: Element<'a, Message, R>,
    label: String,
    enabled: bool,
    card: look::Popover,
    /// The list has closed.
    done: Rc<Cell<bool>>,
    /// How wide the element is.
    least: Rc<Cell<f32>>,
}

#[derive(Default)]
struct Kept {
    open: bool,
    fresh: bool,
    closed: ClosedBy,
}

impl<'a, Message, R> At<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// `field` is the field with its list, `gap` lies between it and the element.
    pub fn new(
        face: Stop<'a, (), R>,
        field: Element<'a, Message, R>,
        width: Length,
        gap: f32,
    ) -> Self {
        let (live, pressed) = (Rc::<Live>::default(), Rc::default());
        let (done, least) = (Rc::default(), Rc::default());
        let panel = Searched {
            content: field,
            width,
            done: Rc::clone(&done),
            least: Rc::clone(&least),
        };
        let mut card = look::Popover::new(|_| container::Style::default()).padding(Padding::ZERO);
        card.gap = gap;
        Self {
            label: face.info.label.clone(),
            enabled: !face.info.state.disabled,
            face: Element::new(Pressed {
                content: face.live(Some(Rc::clone(&live))).into(),
                pressed: Rc::clone(&pressed),
            }),
            pressed,
            live,
            panel: Element::new(panel),
            card,
            done,
            least,
        }
    }
}

impl<'a, Message, R> Widget<Message, Theme, R> for At<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.face), Tree::new(&self.panel)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.children.resize_with(2, Tree::empty);
        tree.children[0].diff(&self.face);
        tree.children[1].diff(&self.panel);
        tree.state.downcast_mut::<Kept>().open &= self.enabled;
    }

    fn size(&self) -> Size<Length> {
        self.face.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let face = self.face.as_widget_mut();
        let face = face.layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(face.size(), vec![face])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let open = tree.state.downcast_ref::<Kept>().open;
        if open {
            operation.custom(None, layout.bounds(), &mut HasKeys);
        }
        self.live.open.set(Some(open));
        let tree = &mut tree.children[0];
        let face = self.face.as_widget_mut();
        face.operate(tree, layout.child(0), renderer, operation);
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
        let event = &*crate::focus::keypad::meant(event);
        let kept = tree.state.downcast_mut::<Kept>();
        if kept.closed.swallows(event) {
            shell.capture_event();
            return;
        }
        let (child, place) = (&mut tree.children[0], layout.child(0));
        self.face.as_widget_mut().update(
            child, event, place, cursor, renderer, clipboard, shell, viewport,
        );
        let pressed = self.pressed.take();
        if !self.enabled || kept.open {
            return;
        }
        let other = matches!(event, Event::Mouse(mouse::Event::ButtonPressed(button)) if *button != mouse::Button::Left);
        let press = is_press(event)
            && !other
            && !shell.is_event_captured()
            && cursor.is_over(place.bounds())
            && cursor.is_over(*viewport);
        let mut key = || {
            !shell.is_event_captured()
                && opens(event)
                && has_focus(&mut self.face, child, place, renderer)
        };
        if pressed || press || key() {
            // It begins anew each time.
            tree.children[1] = Tree::new(&self.panel);
            (kept.open, kept.fresh) = (true, true);
            shell.capture_event();
            shell.invalidate_layout();
            shell.request_redraw();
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
        if self.enabled && cursor.is_over(layout.bounds()) {
            return mouse::Interaction::Pointer;
        }
        let (tree, place) = (&tree.children[0], layout.child(0));
        let face = self.face.as_widget();
        face.mouse_interaction(tree, place, cursor, viewport, renderer)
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
        let (tree, place) = (&tree.children[0], layout.child(0));
        let face = self.face.as_widget();
        face.draw(tree, renderer, theme, style, place, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _: &R,
        _: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let kept = tree.state.downcast_mut::<Kept>();
        let [face, panel] = &mut tree.children[..] else {
            return None;
        };
        if !kept.open {
            return None;
        }
        Some(overlay::Element::new(Box::new(Panel {
            inside: RefCell::new(Inside {
                panel: &mut self.panel,
                tree: panel,
            }),
            face: layout.bounds() + moved,
            close: Close::Here {
                open: &mut kept.open,
                fresh: &mut kept.fresh,
                closed: &mut kept.closed,
                done: &self.done,
                label: &self.label,
                marks: false,
                control: Inside {
                    panel: &mut self.face,
                    tree: face,
                },
                place: layout.child(0),
            },
            look: &self.card,
            least: Some(&self.least),
        })))
    }
}

#[derive(Default)]
struct Begun {
    /// The field got the keyboard.
    focused: bool,
    /// The list was open when somebody looked last.
    open: bool,
}

/// The field with its list. It says when that has closed.
struct Searched<'a, Message, Renderer> {
    content: Element<'a, Message, Renderer>,
    width: Length,
    done: Rc<Cell<bool>>,
    least: Rc<Cell<f32>>,
}

impl<Message, Renderer> Searched<'_, Message, Renderer> {
    fn look(&self, tree: &mut Tree) {
        let is_open = list_is_open(&tree.children[0]);
        let begun = tree.state.downcast_mut::<Begun>();
        if std::mem::replace(&mut begun.open, is_open) && !is_open {
            self.done.set(true);
        }
    }
}

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Searched<'_, Message, Renderer>
{
    pass_on!(children, size, mouse_interaction, draw);
    pass_on!(overlay);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Begun>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Begun::default())
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let least = self.least.get();
        let width = match self.width {
            Length::Fixed(width) => width.max(least),
            _ => least,
        };
        let limits = limits.max_width(width).min_width(width);
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, &limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
        self.look(tree);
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
        let child = &mut tree.children[0];
        let content = self.content.as_widget_mut();
        if !std::mem::replace(&mut tree.state.downcast_mut::<Begun>().focused, true) {
            content.operate(child, layout, renderer, &mut Focuses);
        }
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        self.look(tree);
    }
}

/// Keeps for whoever lies round it that it was pressed, because it has no message of the program.
struct Pressed<'a, Renderer> {
    content: Element<'a, (), Renderer>,
    pressed: Rc<Cell<bool>>,
}

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Pressed<'_, Renderer>
{
    pass_on!(children, size, layout, operate);
    pass_on!(mouse_interaction, draw);

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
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
        let pressed = quietly(shell, |shell| {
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
        });
        self.pressed.set(pressed);
    }
}

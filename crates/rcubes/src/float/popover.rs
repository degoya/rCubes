//! Any content that opens at a control.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::widget::operation::{Focusable, TextInput};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Layout, Overlay, Rectangle, Shell, Size, Theme, Vector, Widget, layout,
    mouse, overlay, renderer,
};
use iced_widget::Container;

use super::place::{self, Side, room};
use super::{ClosedBy, is_press, paint};
use crate::Element;
use crate::access::{self, Info};
use crate::focus::{self, Area, Wants};
use crate::input::edits::menu_open;
use crate::input::turns;
use crate::look;
use crate::theme::{Colors, Role};

/// Opens any content at a control, above everything else. It is an [`Area`]: the focus goes
/// inside, stays there, and comes back to the control afterwards. Escape and a click beside it
/// send `on_close`, and that click does nothing else.
///
/// The program keeps whether it is open. Content that can be higher than the window goes into a
/// `scrollable`.
pub struct Popover<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    panel: Option<Element<'a, Message, Renderer>>,
    label: String,
    on_close: Message,
    look: look::Popover,
    led: bool,
    /// The least width of what stands in the panel, for one as wide as its control.
    least: Option<Rc<Cell<f32>>>,
}

impl<'a, Message, Renderer> Popover<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    /// `content` is the control, `panel` what is open there now. The label names the panel for
    /// whoever cannot see it.
    pub fn new(
        content: impl Into<Element<'a, Message, Renderer>>,
        label: impl Into<String>,
        panel: Option<Element<'a, Message, Renderer>>,
        on_close: Message,
    ) -> Self {
        Self {
            content: content.into(),
            panel,
            label: label.into(),
            on_close,
            look: look::Popover::default(),
            led: false,
            least: None,
        }
    }

    /// At least as wide as the control. The panel is laid out with that as its least width, which most
    /// widgets then have.
    #[must_use]
    pub fn as_wide(mut self) -> Self {
        self.least = Some(Rc::default());
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Popover) -> Self {
        self.look = look;
        self
    }

    /// The program leads the keyboard: the focus stays where it is, and the panel uses no key, not even
    /// Escape. The program hands the keys out itself, for a list below a field in which somebody
    /// types, or a grid that it moves about in. What stands in the panel can have the focus when the
    /// program gives it, such as a field for a search, and then gets its keys as anywhere. When such a
    /// panel closes, the program also gives the focus back.
    ///
    /// Pointer and finger work as ever, and a click beside it sends `on_close` and does nothing else.
    /// Only where the control is a field that is being typed in, a click there sets the caret.
    #[must_use]
    pub fn led(mut self) -> Self {
        self.led = true;
        self
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Popover<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    pass_on!(size, layout, operate, mouse_interaction, draw);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ClosedBy>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ClosedBy::default())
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
        // What the open panel left goes on to the program.
        if self.panel.is_none() && tree.state.downcast_mut::<ClosedBy>().swallows(event) {
            shell.capture_event();
            return;
        }
        let tree = &mut tree.children[0];
        self.content.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }

    fn children(&self) -> Vec<Tree> {
        let parts = std::iter::once(&self.content).chain(&self.panel);
        parts.map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let parts: Vec<_> = std::iter::once(&self.content).chain(&self.panel).collect();
        tree.diff_children(&parts);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let closed = tree.state.downcast_mut();
        let [content, rest @ ..] = &mut tree.children[..] else {
            return None;
        };
        // A panel that the program leads lets somebody write in the field it stands at, and needs that itself.
        // So it waits while the menu of the field is open.
        let covers = self.led && self.panel.is_some() && menu_open(content);
        if let (Some(panel), [tree], false) = (&mut self.panel, rest, covers) {
            let close = if self.led {
                Close::Led {
                    message: &self.on_close,
                    label: &self.label,
                    control: Inside {
                        panel: &mut self.content,
                        tree: content,
                    },
                    place: layout,
                    moved,
                    seen: *viewport,
                }
            } else {
                Close::Send(&self.on_close, closed)
            };
            return Some(overlay::Element::new(Box::new(Panel {
                inside: RefCell::new(Inside { panel, tree }),
                face: layout.bounds() + moved,
                close,
                look: &self.look,
                least: self.least.as_deref(),
            })));
        }
        let widget = self.content.as_widget_mut();
        widget.overlay(content, layout, renderer, viewport, moved)
    }
}

pub(crate) struct Inside<'a, 'b, Message, Renderer> {
    pub panel: &'b mut Element<'a, Message, Renderer>,
    pub tree: &'b mut Tree,
}

impl<Message, Renderer: iced_core::Renderer> Inside<'_, '_, Message, Renderer> {
    /// Gives it the focus after something that it opened has closed. With `marks` its whole text is
    /// marked then.
    pub fn gets_back(&mut self, place: Layout<'_>, marks: bool, renderer: &Renderer) {
        let widget = self.panel.as_widget_mut();
        widget.operate(self.tree, place, renderer, &mut Focuses);
        if marks {
            // After it, because the focus sets the caret.
            widget.operate(self.tree, place, renderer, &mut Marks);
        }
    }

    /// What the content has opened itself, such as a list or a tooltip.
    fn above<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &Renderer,
    ) -> Option<overlay::Nested<'c, Message, Theme, Renderer>> {
        let panel = self.panel.as_widget_mut();
        let bounds = layout.bounds();
        let above = panel.overlay(self.tree, layout, renderer, &bounds, Vector::ZERO)?;
        Some(overlay::Nested::new(above))
    }
}

/// Lays its content out at least this wide.
struct Least<'a, Message, Renderer> {
    content: Element<'a, Message, Renderer>,
    width: Rc<Cell<f32>>,
}

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Least<'_, Message, Renderer>
{
    pass_on!(children, size, operate, update, mouse_interaction, draw);
    pass_on!(overlay);

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits = limits.min_width(self.width.get());
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, &limits)
    }
}

/// How an open panel closes.
pub(crate) enum Close<'a, 'b, Message, Renderer> {
    /// The program keeps whether it is open.
    Send(&'b Message, &'b mut ClosedBy),
    /// The control keeps it, and the panel has all keys, as a menu.
    Here {
        open: &'b mut bool,
        /// It has just opened.
        fresh: &'b mut bool,
        closed: &'b mut ClosedBy,
        /// Its name for whoever cannot see it.
        label: &'b str,
        /// The whole text of the control is marked then.
        marks: bool,
        /// The content is done, so it closes.
        done: &'b Cell<bool>,
        /// What gets the focus back.
        control: Inside<'a, 'b, Message, Renderer>,
        place: Layout<'b>,
    },
    /// The program keeps it and has all keys.
    Led {
        message: &'b Message,
        label: &'b str,
        /// Where it stands.
        control: Inside<'a, 'b, Message, Renderer>,
        place: Layout<'b>,
        /// How far the control is drawn from its place.
        moved: Vector,
        /// The part of the control's surroundings that is in sight.
        seen: Rectangle,
    },
}

impl<Message, Renderer: iced_core::Renderer> Close<'_, '_, Message, Renderer> {
    /// Whether the panel stands at a field that takes text, and the pointer is on that.
    fn types(&self, cursor: mouse::Cursor, renderer: &Renderer) -> bool {
        let Self::Led {
            control,
            place,
            moved,
            seen,
            ..
        } = self
        else {
            return false;
        };
        let cursor = cursor - *moved;
        cursor.is_over(place.bounds())
            && control.panel.as_widget().mouse_interaction(
                control.tree,
                *place,
                cursor,
                seen,
                renderer,
            ) == mouse::Interaction::Text
    }

    /// The name of a panel that is no area and so has nobody else to say it.
    fn label(&self) -> Option<&str> {
        match self {
            Self::Send(..) => None,
            Self::Here { label, .. } | Self::Led { label, .. } => Some(label),
        }
    }
}

impl<Message: Clone, Renderer: iced_core::Renderer> Close<'_, '_, Message, Renderer> {
    fn close(&mut self, event: &Event, renderer: &Renderer, shell: &mut Shell<'_, Message>) {
        match self {
            Self::Send(message, _) | Self::Led { message, .. } => {
                shell.publish((*message).clone());
            }
            Self::Here {
                open,
                closed,
                marks,
                control,
                place,
                ..
            } => {
                **open = false;
                closed.note(event);
                control.gets_back(*place, *marks, renderer);
                shell.invalidate_layout();
                shell.request_redraw();
            }
        }
    }
}

/// Gives the focus to a control.
pub(super) struct Focuses;

/// Marks the whole text of a control.
struct Marks;

impl Operation for Focuses {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        state.focus();
    }
}

impl Operation for Marks {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn text_input(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn TextInput) {
        state.select_all();
    }
}

/// The open panel. It is as large as the window, with the panel as the first part of its layout.
///
/// What the content opens is the second part and stays in here. iced asks only the topmost overlay
/// where the pointer is, and a tooltip says nowhere: then what lies below the panel had the pointer.
pub(crate) struct Panel<'a, 'b, Message, Renderer> {
    /// iced draws an overlay without lending it for a change, but asks that of what it opened.
    pub inside: RefCell<Inside<'a, 'b, Message, Renderer>>,
    pub face: Rectangle,
    pub close: Close<'a, 'b, Message, Renderer>,
    pub look: &'b look::Popover,
    /// Where the panel finds its least width, which is that of the control.
    pub least: Option<&'b Cell<f32>>,
}

pub(super) fn is_tab(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Tab),
            ..
        })
    )
}

fn parts(layout: Layout<'_>) -> (Layout<'_>, Option<Layout<'_>>) {
    (layout.child(0), layout.children().nth(1))
}

impl<Message, Renderer> Overlay<Message, Theme, Renderer> for Panel<'_, '_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    fn layout(&mut self, renderer: &Renderer, window: Size) -> layout::Node {
        if let Some(least) = self.least {
            least.set((self.face.width - self.look.padding.x()).max(0.0));
        }
        let inside = self.inside.get_mut();
        let mut lay_out = |most| {
            let limits = layout::Limits::new(Size::ZERO, most);
            let panel = inside.panel.as_widget_mut();
            panel.layout(inside.tree, renderer, &limits)
        };
        let free = Size::new(window.width, (window.height - self.look.bottom).max(0.0));
        let node = lay_out(room(free));
        let side = if self.look.above {
            Side::Above
        } else {
            Side::Below
        };
        let (side, centred) = ((side, self.look.gap), self.look.centred);
        let find = |size: Size| {
            let mut face = self.face;
            if self.look.right {
                face.x += face.width - size.width;
            }
            place::at(face, size, free, side, centred)
        };
        let place = find(node.size());
        let (node, place) = if node.size().height > place.height {
            // A scroll bar that shows only now makes it wider.
            let node = lay_out(Size::new(room(free).width, place.height));
            let place = find(node.size());
            (node, place)
        } else {
            (node, place)
        };
        let node = node.move_to(place.position());
        let above = inside.above(Layout::new(&node), renderer);
        let above = above.map(|mut above| above.layout(renderer, window));
        layout::Node::with_children(window, std::iter::once(node).chain(above).collect())
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let (panel, above) = parts(layout);
        if let Some(label) = self.close.label() {
            let info = Info {
                role: access::Role::Dialog,
                label: label.to_owned(),
                description: None,
                state: access::State::default(),
            };
            access::report(operation, None, panel.bounds(), &info, false);
        }
        let inside = self.inside.get_mut();
        let widget = inside.panel.as_widget_mut();
        widget.operate(inside.tree, panel, renderer, operation);
        if let (Some(mut opened), Some(above)) = (inside.above(panel, renderer), above) {
            opened.operate(above, renderer, operation);
        }
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        mut cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Close::Send(_, closed) = &mut self.close {
            closed.follow(event);
        }
        let (panel, above) = parts(layout);
        let bounds = panel.bounds();
        let inside = self.inside.get_mut();
        if let (Some(mut opened), Some(above)) = (inside.above(panel, renderer), above) {
            opened.update(event, above, cursor, renderer, clipboard, shell);
            if !shell.is_event_captured()
                && opened.mouse_interaction(above, cursor, renderer) != mouse::Interaction::None
            {
                cursor = mouse::Cursor::Unavailable;
            }
        }
        if shell.is_event_captured() {
            if let Close::Here { done, .. } = &self.close {
                // Maybe the panel was there only for what has closed.
                done.set(false);
                Wants::of(inside.panel, inside.tree, panel, renderer);
                if done.take() {
                    self.close.close(event, renderer, shell);
                }
            }
            return;
        }
        let escape = match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                repeat,
                ..
            }) => Some(*repeat),
            _ => None,
        };
        let is_menu = matches!(self.close, Close::Here { .. });
        let led = matches!(self.close, Close::Led { .. });
        let escape = escape.filter(|_| !led);
        let alt = !is_menu && focus::pressed(event).is_some_and(|letter| letter.alt);
        let wants = if escape.is_some() || alt {
            Wants::of(inside.panel, inside.tree, panel, renderer)
        } else {
            Wants::default()
        };
        let escape = escape.filter(|_| !wants.escape);
        if escape == Some(true) {
            // Still held from before, when it ended something in here.
            shell.capture_event();
            return;
        }
        let press = is_press(event);
        // Below something that the content opened the pointer is unknown, which is not beside.
        let beside = cursor.position().is_some_and(|at| !bounds.contains(at));
        if press && beside && self.close.types(cursor, renderer) {
            return;
        }
        if escape.is_some() || press && beside {
            self.close.close(event, renderer, shell);
            shell.capture_event();
            return;
        }
        if is_menu && turns(event) {
            self.close.close(event, renderer, shell);
            shell.capture_event();
            return;
        }
        if is_menu && is_tab(event) {
            // It goes on from the control.
            self.close.close(event, renderer, shell);
            return;
        }
        if let Close::Here { done, .. } = &self.close {
            done.set(false);
        }
        if alt && !wants.keys {
            // The window leads there, before a field takes it for text.
            return;
        }
        inside.panel.as_widget_mut().update(
            inside.tree,
            event,
            panel,
            cursor,
            renderer,
            clipboard,
            shell,
            &bounds,
        );
        if matches!(&self.close, Close::Here { done, .. } if done.get()) {
            self.close.close(event, renderer, shell);
        }
        let fresh = match &mut self.close {
            Close::Here { fresh, .. } => std::mem::take(*fresh),
            Close::Send(..) | Close::Led { .. } => false,
        };
        if fresh || focus::goes(event) {
            focus::follow(&mut |operation| {
                let widget = inside.panel.as_widget_mut();
                widget.operate(inside.tree, panel, renderer, operation);
            });
            shell.request_redraw();
        }
        let wheel = matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. }));
        if press || wheel {
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let (panel, above) = parts(layout);
        let mut inside = self.inside.borrow_mut();
        if let (Some(mut opened), Some(above)) = (inside.above(panel, renderer), above) {
            let over = opened.mouse_interaction(above, cursor, renderer);
            if over != mouse::Interaction::None {
                return over;
            }
        }
        let bounds = panel.bounds();
        if !cursor.is_over(bounds) && self.close.types(cursor, renderer) {
            return mouse::Interaction::None;
        }
        let widget = inside.panel.as_widget();
        // Also beside it, so that nothing below reacts to the pointer.
        widget
            .mouse_interaction(inside.tree, panel, cursor, &bounds, renderer)
            .max(mouse::Interaction::Idle)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let (panel, above) = parts(layout);
        let bounds = panel.bounds();
        let card = self.look.paint.style(theme, ());
        let usual = || Colors::of(theme).get(Role::Text).into();
        let style = renderer::Style {
            text_color: card.text_color.unwrap_or_else(usual),
        };
        let mut inside = self.inside.borrow_mut();
        let covered = match (inside.above(panel, renderer), above) {
            (Some(mut opened), Some(above)) => {
                opened.mouse_interaction(above, cursor, renderer) != mouse::Interaction::None
            }
            _ => false,
        };
        let below = if covered {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        paint::card(renderer, bounds, &card);
        renderer.with_layer(bounds, |renderer| {
            let widget = inside.panel.as_widget();
            widget.draw(inside.tree, renderer, theme, &style, panel, below, &bounds);
        });
        if let (Some(mut opened), Some(above)) = (inside.above(panel, renderer), above) {
            renderer.with_layer(layout.bounds(), |renderer| {
                opened.draw(renderer, theme, &style, above, cursor);
            });
        }
    }
}

impl<'a, Message, Renderer> From<Popover<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(mut popover: Popover<'a, Message, Renderer>) -> Self {
        let padding = popover.look.padding;
        let area = (!popover.led).then(|| popover.label.clone());
        let least = popover.least.clone();
        popover.panel = popover.panel.map(|panel| {
            let panel = match &least {
                Some(width) => Element::new(Least {
                    content: panel,
                    width: Rc::clone(width),
                }),
                None => panel,
            };
            let inside = Container::new(panel).padding(padding);
            match area {
                Some(label) => Area::new(inside, label).into(),
                None => inside.into(),
            }
        });
        Self::new(popover)
    }
}

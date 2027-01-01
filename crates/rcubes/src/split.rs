//! Two parts beside or above each other, with a border between them that can be moved.
//!
//! The program keeps where the border is, as an [`At`], and gives it in again. A window that is too
//! small makes the parts narrower for as long as it is small, and nobody is told: when there is room
//! again, they are as before.
//!
//! What stands [before](Split::before) or [behind](Split::behind) the border keeps its size and moves
//! with it, such as an upright bar of buttons between two lists.
//!
//! The border moves with the mouse, a finger and the arrows. Shift makes the steps of the arrows
//! small, Page up and Page down large, Home and End go as far as possible. A double click and
//! Delete bring it back to its [usual place](Split::usual). Escape ends a drag as if it had not been.

#[cfg(test)]
mod tests;

use std::ops::RangeInclusive;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::layout::{self, Limits, Node};
use iced_core::mouse::{self, Button};
use iced_core::touch::{self, Finger};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Border, Clipboard, Color, Event, Layout, Length, Padding, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, overlay, renderer, window,
};
use iced_widget::Space;

use crate::Element;
use crate::access::{self, Info, Role};
use crate::clock::Click;
use crate::focus;
use crate::input::Ends;
use crate::look::{self, Focus, SplitStatus};
use crate::theme::{self, Colors};

/// A finger takes the border also this far from its middle.
const FINGER: f32 = 12.0;

/// Where the border is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum At {
    /// The first part has so much of the room, from 0 to 1, and both grow with the window.
    Share(f32),
    /// The first part is so wide or high, and the second one has the rest.
    First(f32),
    /// The second part is so wide or high, and the first one has the rest.
    Second(f32),
}

impl At {
    /// The number alone, for whoever stores it.
    pub fn value(self) -> f32 {
        match self {
            Self::Share(value) | Self::First(value) | Self::Second(value) => value,
        }
    }

    /// The same kind with another number.
    fn with(self, value: f32) -> Self {
        match self {
            Self::Share(_) => Self::Share(value),
            Self::First(_) => Self::First(value),
            Self::Second(_) => Self::Second(value),
        }
    }

    /// How large the first part would be in this room.
    fn first(self, room: f32) -> f32 {
        let first = match self {
            Self::Share(share) => share * room,
            Self::First(first) => first,
            Self::Second(second) => room - second,
        };
        // No number is the middle.
        if first.is_finite() { first } else { room / 2.0 }
    }

    /// The same kind for a first part of this size, in whole dots or thousandths.
    fn of(self, first: f32, room: f32) -> Self {
        self.with(match self {
            Self::Share(_) => (first / room.max(1.0) * 1000.0).round() / 1000.0,
            Self::First(_) => first.round(),
            Self::Second(_) => (room - first).round(),
        })
    }

    /// What an arrow adds, towards the end.
    fn step(self, fine: bool) -> f32 {
        match (self, fine) {
            (Self::Share(_), true) => 0.001,
            (Self::Share(_), false) => 0.01,
            (Self::First(_), true) => 1.0,
            (Self::First(_), false) => 8.0,
            (Self::Second(_), true) => -1.0,
            (Self::Second(_), false) => -8.0,
        }
    }

    fn told(self) -> String {
        match self {
            Self::Share(share) => format!("{:.0} %", share * 100.0),
            Self::First(size) | Self::Second(size) => format!("{size:.0}"),
        }
    }
}

/// The least and the most that the first of two parts may have in this room.
fn limits(room: f32, [first, second]: [f32; 2], most: [f32; 2]) -> (f32, f32) {
    let both = first + second;
    if room < both {
        let shared = room * first / both;
        return (shared, shared);
    }
    let low = first.max(room - most[1]);
    (low, most[0].min(room - second).max(low))
}

/// How large the first part is with this share of the room, as a [`Split`] shows it.
pub(crate) fn shared(share: f32, room: f32, least: [f32; 2]) -> f32 {
    let (low, high) = limits(room, least, [f32::INFINITY; 2]);
    At::Share(share).first(room).clamp(low, high)
}

/// Two parts with a border between them.
pub struct Split<'a, Message, R = iced_widget::Renderer> {
    /// The first and the second one, and when there is any, what keeps its size before and behind the
    /// border.
    parts: Vec<Element<'a, Message, R>>,
    fixed: [f32; 2],
    label: String,
    at: At,
    on_change: Box<dyn Fn(At) -> Message + 'a>,
    on_end: Option<Message>,
    stacked: bool,
    least: [f32; 2],
    most: [f32; 2],
    shares: Option<RangeInclusive<f32>>,
    usual: Option<At>,
    id: Option<Id>,
    /// Which border it is, else its label says so.
    who: Option<String>,
    look: look::Split,
}

impl<'a, Message, R> Split<'a, Message, R> {
    /// The first part at the left, the second one at the right. The label says what the border is
    /// between. `on_change` comes with each step of a move, in the same kind as `at`.
    pub fn new(
        label: impl Into<String>,
        first: impl Into<Element<'a, Message, R>>,
        second: impl Into<Element<'a, Message, R>>,
        at: At,
        on_change: impl Fn(At) -> Message + 'a,
    ) -> Self {
        Self {
            parts: vec![first.into(), second.into()],
            fixed: [0.0; 2],
            label: label.into(),
            at,
            on_change: Box::new(on_change),
            on_end: None,
            stacked: false,
            least: [0.0; 2],
            most: [f32::INFINITY; 2],
            shares: None,
            usual: None,
            id: None,
            who: None,
            look: look::Split::default(),
        }
    }

    /// It stays the same border when its label changes, as long as this does not.
    pub(crate) fn known_as(mut self, who: String) -> Self {
        self.who = Some(who);
        self
    }

    fn who(&self) -> &str {
        self.who.as_ref().unwrap_or(&self.label)
    }

    /// The first part above the second one.
    #[must_use]
    pub fn stacked(mut self) -> Self {
        self.stacked = true;
        self
    }

    /// How small the parts may become. Where there is no room for both, they share it as these
    /// numbers do.
    #[must_use]
    pub fn least(mut self, first: f32, second: f32) -> Self {
        self.least = [first, second];
        self
    }

    /// How large the parts may become, `f32::INFINITY` for as large as there is room.
    #[must_use]
    pub fn most(mut self, first: f32, second: f32) -> Self {
        self.most = [first, second];
        self
    }

    /// The least and the most that the first part may have as a share of the room, such as
    /// `0.1..=0.9`. The second part has the rest. Where the sizes of [`least`](Self::least) and
    /// [`most`](Self::most) say something else, they win.
    #[must_use]
    pub fn shares(mut self, shares: RangeInclusive<f32>) -> Self {
        self.shares = Some(shares);
        self
    }

    /// Where a double click and Delete bring the border.
    #[must_use]
    pub fn usual(mut self, at: At) -> Self {
        self.usual = Some(at);
        self
    }

    /// Comes once behind the last change of a move, to store it.
    #[must_use]
    pub fn on_end(mut self, message: Message) -> Self {
        self.on_end = Some(message);
        self
    }

    /// Lets an operation find the border.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Draws the border as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Split) -> Self {
        self.look = look;
        self
    }

    /// The part of a size or a place that counts here.
    fn along(&self, across: f32, down: f32) -> f32 {
        if self.stacked { down } else { across }
    }

    /// What keeps its size has so much before and behind the border. It gives way last.
    fn fixed(&self, size: Size) -> [f32; 2] {
        let room = (self.along(size.width, size.height) - self.look.gap).max(0.0);
        // Half of the largest number, so that both together still are one.
        let [before, behind] = self.fixed.map(|size| {
            if size > 0.0 {
                size.min(f32::MAX / 2.0)
            } else {
                0.0
            }
        });
        let both = before + behind;
        if both > room {
            let before = before / both * room;
            return [before, room - before];
        }
        [before, behind]
    }

    /// What the two parts have together.
    fn room(&self, size: Size) -> f32 {
        let [before, behind] = self.fixed(size);
        let all = self.along(size.width, size.height);
        (all - self.look.gap - before - behind).max(0.0)
    }

    /// The least and the most that the first part may have.
    fn limits(&self, room: f32) -> (f32, f32) {
        let (low, high) = limits(room, self.least, self.most);
        let Some(shares) = &self.shares else {
            return (low, high);
        };
        let of = |share: f32, other: f32| {
            let size = share * room;
            // No number is no limit.
            if size.is_nan() {
                other
            } else {
                size.clamp(low, high)
            }
        };
        let least = of(*shares.start(), low);
        (least, of(*shares.end(), high).max(least))
    }

    /// How large the first part is.
    fn first(&self, at: At, room: f32) -> f32 {
        let (low, high) = self.limits(room);
        at.first(room).clamp(low, high)
    }

    /// The gap between the parts, where the border is dragged.
    fn grip(&self, at: At, bounds: Rectangle) -> Rectangle {
        let [before, _] = self.fixed(bounds.size());
        let first = self.first(at, self.room(bounds.size())) + before;
        if self.stacked {
            Rectangle {
                y: bounds.y + first,
                height: self.look.gap.min(bounds.height),
                ..bounds
            }
        } else {
            Rectangle {
                x: bounds.x + first,
                width: self.look.gap.min(bounds.width),
                ..bounds
            }
        }
    }

    /// Where a finger takes the border: also beside the gap, but not on what keeps its size, because
    /// that is small and mostly buttons.
    fn reach(&self, grip: Rectangle) -> Rectangle {
        let more = (FINGER - self.look.gap / 2.0).max(0.0);
        let [before, behind] = self.fixed.map(|size| if size > 0.0 { 0.0 } else { more });
        grip.expand(if self.stacked {
            Padding::ZERO.top(before).bottom(behind)
        } else {
            Padding::ZERO.left(before).right(behind)
        })
    }

    fn takes_keys(&self) -> bool {
        !matches!(self.look.focus, Focus::Program)
    }

    /// Where a key leads.
    fn leads(&self, now: At, key: &Key, modifiers: Modifiers, room: f32) -> Option<At> {
        let Key::Named(key) = key else {
            return None;
        };
        if !(modifiers - Modifiers::SHIFT).is_empty() {
            return None;
        }
        let (low, high) = self.limits(room);
        // From where it is seen, so that the first step is seen, too.
        let from = now.of(self.first(now, room), room);
        // What is stored stays when nothing moves, also when it has no room now.
        let seen = self.first(now, room);
        let go = |first: f32| {
            Some(if first == seen {
                now
            } else {
                now.of(first, room)
            })
        };
        let by = |steps: f32| {
            let to = from.with(from.value() + steps * now.step(modifiers.shift()));
            go(self.first(to, room))
        };
        match (key, self.stacked) {
            (Named::ArrowLeft, false) | (Named::ArrowUp, true) => by(-1.0),
            (Named::ArrowRight, false) | (Named::ArrowDown, true) => by(1.0),
            (Named::PageUp, _) => by(-10.0),
            (Named::PageDown, _) => by(10.0),
            (Named::Home, _) => go(low),
            (Named::End, _) => go(high),
            (Named::Delete, _) => self.usual,
            _ => None,
        }
    }
}

impl<'a, Message: 'a, R: iced_core::Renderer + 'a> Split<'a, Message, R> {
    /// Stands between the first part and the border, always so wide, or so high when the parts are
    /// stacked. It moves with the border and is no part of the room that the two parts share. In a
    /// window that is too small it gives way last.
    #[must_use]
    pub fn before(self, part: impl Into<Element<'a, Message, R>>, size: f32) -> Self {
        self.keeps(0, part.into(), size)
    }

    /// The same between the border and the second part.
    #[must_use]
    pub fn behind(self, part: impl Into<Element<'a, Message, R>>, size: f32) -> Self {
        self.keeps(1, part.into(), size)
    }

    fn keeps(mut self, side: usize, part: Element<'a, Message, R>, size: f32) -> Self {
        // Both have their place, so that one keeps its state when the other comes or goes.
        while self.parts.len() < 4 {
            self.parts.push(Space::new().into());
        }
        self.parts[2 + side] = part;
        self.fixed[side] = size;
        self
    }
}

impl<Message: Clone, R> Split<'_, Message, R> {
    fn set(&self, hand: &mut Hand, at: At, shell: &mut Shell<'_, Message>) {
        if at != hand.at {
            hand.at = at;
            hand.ends.change();
            shell.publish((self.on_change)(at));
        }
    }

    fn end(&self, hand: &mut Hand, shell: &mut Shell<'_, Message>) {
        hand.ends.end(self.on_end.as_ref(), shell);
    }

    fn press(
        &self,
        hand: &mut Hand,
        at: Point,
        finger: Option<(Finger, Point)>,
        room: f32,
        shell: &mut Shell<'_, Message>,
    ) {
        let click = Click::new(at, Button::Left, hand.click);
        hand.click = Some(click);
        if let Some(usual) = self.usual
            && click.is_double
        {
            self.set(hand, usual, shell);
            self.end(hand, shell);
        } else {
            hand.held = Some(Held {
                from: self.along(at.x, at.y),
                first: self.first(hand.at, room),
                was: hand.at,
                finger: finger.map(|(id, _)| id),
                moved: finger.map_or(Vector::ZERO, |(_, from)| at - from),
            });
        }
        shell.capture_event();
        shell.request_redraw();
    }

    /// The hand is at `to` while it holds the border.
    fn drag(&self, hand: &mut Hand, to: Point, room: f32, shell: &mut Shell<'_, Message>) {
        let Some(held) = &hand.held else {
            return;
        };
        let by = self.along(to.x, to.y) - held.from;
        if by == 0.0 && hand.at == held.was {
            return;
        }
        // To take it again at once is no double click.
        hand.click = None;
        let (low, high) = self.limits(room);
        let first = (held.first + by).clamp(low, high);
        // Back where it was taken, also when the window shows less than what is stored.
        let to = if by == 0.0 || first == held.first {
            held.was
        } else {
            hand.at.of(first, room)
        };
        self.set(hand, to, shell);
    }
}

/// What holds the border.
struct Held {
    /// Where it was taken, and how large the first part was.
    from: f32,
    first: f32,
    was: At,
    finger: Option<Finger>,
    /// From where the event was to where that is in here, because of what is scrolled.
    moved: Vector,
}

/// Whether the border of this tree has moved without an end so far.
pub(crate) fn is_moving(tree: &Tree) -> bool {
    tree.tag == tree::Tag::of::<Hand>() && tree.state.downcast_ref::<Hand>().ends.is_open()
}

struct Hand {
    /// Which border it is, so that another one at this place does not go on with it.
    who: String,
    focused: bool,
    /// Where the program knows it, or will after the messages that are under way.
    at: At,
    held: Option<Held>,
    over: bool,
    click: Option<Click>,
    ends: Ends,
}

impl Hand {
    fn new(who: &str, at: At) -> Self {
        Self {
            who: who.to_owned(),
            focused: false,
            at,
            held: None,
            over: false,
            click: None,
            ends: Ends::default(),
        }
    }
}

impl Focusable for Hand {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

impl<Message, R> Widget<Message, Theme, R> for Split<'_, Message, R>
where
    Message: Clone,
    R: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Hand>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Hand::new(self.who(), self.at))
    }

    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let hand = tree.state.downcast_mut::<Hand>();
        if hand.who != self.who() {
            *hand = Hand::new(self.who(), self.at);
        }
        hand.at = self.at;
        hand.focused &= self.takes_keys();
        tree.diff_children(&self.parts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let size = limits.resolve(Length::Fill, Length::Fill, Size::ZERO);
        let all = self.along(size.width, size.height);
        let [before, behind] = self.fixed(size);
        let first = self.first(self.at, self.room(size));
        let below = first + before + self.look.gap.min(all);
        let rest = below + behind;
        // In the order of the parts.
        let places = [
            (0.0, first),
            (rest, (all - rest).max(0.0)),
            (first, before),
            (below, behind),
        ];
        let stacked = self.stacked;
        let parts = self.parts.iter_mut().zip(&mut tree.children).zip(places);
        let nodes = parts.map(|((part, child), (from, long))| {
            let (place, limits) = if stacked {
                let limits = Limits::new(Size::ZERO, Size::new(size.width, long));
                (Point::new(0.0, from), limits.height(long))
            } else {
                let limits = Limits::new(Size::ZERO, Size::new(long, size.height));
                (Point::new(from, 0.0), limits.width(long))
            };
            let node = part.as_widget_mut().layout(child, renderer, &limits);
            node.move_to(place)
        });
        layout::Node::with_children(size, nodes.collect())
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let grip = self.grip(self.at, layout.bounds());
        let takes_keys = self.takes_keys();
        let hand = tree.state.downcast_mut::<Hand>();
        if hand.held.is_some() {
            operation.custom(None, grip, &mut focus::Held);
        }
        let at = if self.shares.is_some() {
            // As it is seen, because the stored one may lie beyond its limits.
            let room = self.room(layout.bounds().size());
            self.at.of(self.first(self.at, room), room)
        } else {
            self.at
        };
        let info = Info {
            role: Role::Splitter,
            label: self.label.clone(),
            description: None,
            state: access::State {
                value: Some(at.told()),
                ..access::State::default()
            },
        };
        let parts = &mut self.parts;
        let children = &mut tree.children;
        let mut operate = |one: usize, operation: &mut dyn Operation| {
            if let (Some(part), Some(child)) = (parts.get_mut(one), children.get_mut(one)) {
                let part = part.as_widget_mut();
                part.operate(child, layout.child(one), renderer, operation);
            }
        };
        operation.traverse(&mut |operation| {
            operate(0, operation);
            operate(2, operation);
        });
        // Between the two parts, as it is seen.
        if takes_keys {
            crate::focus::no_text(operation, self.id.as_ref(), grip, hand);
        }
        access::report(operation, self.id.as_ref(), grip, &info, hand.focused);
        operation.traverse(&mut |operation| {
            operate(3, operation);
            operate(1, operation);
        });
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
        let bounds = layout.bounds();
        let hand = tree.state.downcast_mut::<Hand>();
        let grip = self.grip(hand.at, bounds);
        let taken = match event {
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => {
                cursor.position_over(grip).map(|at| (at, None))
            }
            Event::Touch(touch::Event::FingerPressed { id, position }) => {
                let wide = self.reach(grip);
                let at = cursor.position_over(wide.intersection(&bounds).unwrap_or(grip));
                at.map(|at| (at, Some((*id, *position))))
            }
            _ => None,
        };
        let taken = taken.filter(|(at, _)| hand.held.is_none() && viewport.contains(*at));
        // The parts hear of everything, but the pointer is the border's while that is held.
        let theirs = if taken.is_some() || hand.held.is_some() {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        let parts = self.parts.iter_mut().zip(&mut tree.children);
        for ((part, child), place) in parts.zip(layout.children()) {
            let part = part.as_widget_mut();
            part.update(
                child, event, place, theirs, renderer, clipboard, shell, viewport,
            );
        }
        let room = self.room(bounds.size());
        let over = cursor.is_over(grip) && cursor.is_over(*viewport);
        if over != hand.over {
            hand.over = over;
            shell.request_redraw();
        }
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) {
            // What the keys did before is a thing of its own.
            self.end(hand, shell);
            if std::mem::take(&mut hand.focused) {
                shell.request_redraw();
            }
        }
        if let Some((at, finger)) = taken {
            if !shell.is_event_captured() {
                self.press(hand, at, finger, room, shell);
            }
            return;
        }
        let holds = |id: Option<Finger>| hand.held.as_ref().is_some_and(|held| held.finger == id);
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. }) if holds(None) => {
                if let Some(at) = cursor.land().position() {
                    self.drag(hand, at, room, shell);
                }
                shell.capture_event();
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) if holds(Some(*id)) => {
                // The pointer may be at another finger.
                let moved = hand.held.as_ref().map(|held| held.moved);
                let at = *position + moved.unwrap_or(Vector::ZERO);
                self.drag(hand, at, room, shell);
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) if holds(None) => {
                hand.held = None;
                self.end(hand, shell);
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Touch(
                touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
            ) if holds(Some(*id)) => {
                hand.held = None;
                self.end(hand, shell);
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if !shell.is_event_captured() =>
            {
                if *key == Key::Named(Named::Escape)
                    && let Some(held) = hand.held.take()
                {
                    // As if nothing had happened.
                    self.set(hand, held.was, shell);
                    self.end(hand, shell);
                    shell.capture_event();
                    shell.request_redraw();
                } else if hand.focused
                    && hand.held.is_none()
                    && let Some(to) = self.leads(hand.at, key, *modifiers, room)
                {
                    self.set(hand, to, shell);
                    hand.ends.wait(shell);
                    shell.capture_event();
                } else if *key != Key::Named(Named::Shift) && hand.held.is_none() {
                    // Another key begins another thing.
                    self.end(hand, shell);
                }
            }
            Event::Window(window::Event::Unfocused) if hand.held.is_some() => {
                hand.held = None;
                self.end(hand, shell);
                shell.request_redraw();
            }
            Event::Window(event) if hand.held.is_none() => {
                hand.ends.rest(event, self.on_end.as_ref(), shell);
            }
            _ => {}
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
        let hand = tree.state.downcast_ref::<Hand>();
        if hand.held.is_some() || cursor.is_over(self.grip(hand.at, layout.bounds())) {
            return if self.stacked {
                mouse::Interaction::ResizingVertically
            } else {
                mouse::Interaction::ResizingHorizontally
            };
        }
        let parts = self.parts.iter().zip(&tree.children);
        let shown = parts.zip(layout.children()).map(|((part, child), place)| {
            let part = part.as_widget();
            part.mouse_interaction(child, place, cursor, viewport, renderer)
        });
        shown.max().unwrap_or_default()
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
        let hand = tree.state.downcast_ref::<Hand>();
        let theirs = if hand.held.is_some() {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        let parts = self.parts.iter().zip(&tree.children);
        let parts: Vec<_> = parts.zip(layout.children()).collect();
        // As they are seen, so that what is too wide goes below its neighbour as in a row.
        for ((part, child), place) in [0, 2, 3, 1].iter().filter_map(|one| parts.get(*one)) {
            let part = part.as_widget();
            part.draw(child, renderer, theme, style, *place, theirs, viewport);
        }
        let grip = self.grip(self.at, layout.bounds());
        let status = SplitStatus {
            hovered: hand.over,
            held: hand.held.is_some(),
        };
        let mut fill = |bounds, border, color: Color| {
            let quad = renderer::Quad {
                bounds,
                border,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, color);
        };
        if let Some(color) = self.look.paint.style(theme, status) {
            let beside = (self.look.gap - self.look.line).max(0.0) / 2.0;
            let line = grip.shrink(if self.stacked {
                [beside, 0.0]
            } else {
                [0.0, beside]
            });
            fill(line, Border::default(), color);
        }
        if let Focus::Ring(ring) = self.look.focus
            && hand.focused
        {
            let color = ring.color.map_or_else(
                || Colors::of(theme).get(theme::Role::Text).into(),
                |color| color(theme),
            );
            let border = Border {
                color,
                width: ring.width,
                radius: ring.radius.into(),
            };
            let bounds = grip.expand(ring.gap + ring.width);
            fill(bounds, border, Color::TRANSPARENT);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        overlay::from_children(&mut self.parts, tree, layout, renderer, viewport, moved)
    }
}

impl<'a, Message, R> From<Split<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: iced_core::Renderer + 'a,
{
    fn from(split: Split<'a, Message, R>) -> Self {
        Self::new(split)
    }
}

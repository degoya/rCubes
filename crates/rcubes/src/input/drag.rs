//! What the hand moves on a line or in an area, for the slider and the colour picker.

mod face;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Layout, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget, layout,
    renderer,
    touch::{self, Finger},
};

use super::ends::Ends;
use super::steps::{Steps, Wheel, dragged};
use super::tick::MARK;
use crate::Element;
use crate::clock::Click;
use crate::focus::has_focus;
pub(super) use face::Face;

/// To the right and upwards. A line has no way upwards.
pub(super) type Pair<T> = [T; 2];

/// So near to the middle, in points, the hand is at the middle.
const CATCH: f64 = 4.0;

/// What a new value sends, and whether it is a change that needs an end.
type OnChange<'a, Message> = Box<dyn Fn(Pair<f64>) -> (Message, bool) + 'a>;

/// The place for a knob. The stop in it has the focus and draws the ring, nothing else.
pub(super) struct Drag<'a, Message, R> {
    pub content: Element<'a, Message, R>,
    pub face: Face,
    pub who: u64,
    pub value: Pair<f64>,
    pub steps: Pair<Steps>,
    pub fine: Pair<Steps>,
    /// To the right.
    pub usual: Option<f64>,
    pub on_change: Option<OnChange<'a, Message>>,
    pub on_end: Option<Message>,
    /// The way to the right goes upwards. Only for a line.
    pub upright: bool,
    /// The low end is where the high one would be. Only for a line.
    pub reversed: bool,
    /// How far Page up and Page down go, else about a tenth of the way.
    pub page: Option<f64>,
}

/// What the hand does with it.
#[derive(Default)]
struct Hand {
    /// Which slider it is, so that another one at this place does not go on with it.
    who: u64,
    /// The value as the program knows it, or will after the messages that are under way.
    now: Pair<f64>,
    /// While it is held: where the pointer was last, and the parts of the way without steps.
    held: Option<(Point, Pair<f64>)>,
    /// What holds it when it is no mouse, and the way from where its events are to where that is in
    /// here, because of what is scrolled.
    finger: Option<(Finger, Vector)>,
    click: Option<Click>,
    shift: bool,
    over: bool,
    wheel: Wheel,
    ends: Ends,
}

impl<Message: Clone, R> Drag<'_, Message, R> {
    fn set(&self, hand: &mut Hand, value: Pair<f64>, shell: &mut Shell<'_, Message>) {
        if let Some(on_change) = &self.on_change
            && value != hand.now
        {
            hand.now = value;
            let (message, counts) = on_change(value);
            if counts {
                hand.ends.change();
            }
            shell.publish(message);
        }
    }

    /// A change by wheel or key.
    fn turn(&self, hand: &mut Hand, value: Pair<f64>, shell: &mut Shell<'_, Message>) {
        self.set(hand, value, shell);
        hand.ends.wait(shell);
    }

    fn end(&self, hand: &mut Hand, shell: &mut Shell<'_, Message>) {
        hand.ends.end(self.on_end.as_ref(), shell);
    }

    fn up(&self) -> usize {
        up(&self.steps)
    }

    fn steps(&self, fine: bool) -> &Pair<Steps> {
        if fine { &self.fine } else { &self.steps }
    }

    /// The value at a part of the way under the hand.
    fn at(&self, parts: Pair<f64>, shift: bool) -> Pair<f64> {
        // Nobody wants to see steps between colours.
        let steps = self.steps(shift || !matches!(self.face, Face::Line { .. }));
        [0, 1].map(|axis| steps[axis].at(parts[axis]))
    }

    /// The same, but near the middle of a line that has one it is the middle.
    fn caught(&self, parts: Pair<f64>, shift: bool, way: f32) -> Pair<f64> {
        match self.face {
            Face::Line {
                zero: Some(zero), ..
            } if !shift
                && zero > 0.0
                && zero < 1.0
                && (parts[0] - zero).abs() * f64::from(way) <= CATCH =>
            {
                let Steps { low, high, .. } = self.steps[0];
                [self.steps[0].tidied(low + zero * (high - low)), 0.0]
            }
            _ => self.at(parts, shift),
        }
    }

    /// The pointer and the place as if the line lay: from here on nobody knows that it stands.
    fn laid(&self, at: Point, bounds: Rectangle) -> (Point, Rectangle) {
        let (mut at, bounds) = if self.upright {
            let at = Point::new(bounds.y + bounds.height - at.y, at.x - bounds.x);
            (at, laid(bounds))
        } else {
            (at, bounds)
        };
        if self.reversed {
            at.x = 2.0 * bounds.center_x() - at.x;
        }
        (at, bounds)
    }

    fn parts(&self, value: Pair<f64>) -> Pair<f64> {
        [0, 1].map(|axis| self.steps[axis].part(value[axis]))
    }

    /// The knob at the value.
    fn knob(&self, value: Pair<f64>, bounds: Rectangle) -> Rectangle {
        let ([x, y], way) = (self.parts(value), way(bounds));
        let y = if self.up() == 1 { 1.0 - y } else { 0.5 };
        Rectangle {
            x: bounds.x + x as f32 * way.width,
            y: bounds.y + y as f32 * way.height,
            width: MARK,
            height: MARK,
        }
    }

    /// Where the pointer is. On a line it does not matter how high.
    fn point(&self, at: Point, bounds: Rectangle) -> Point {
        if self.up() == 1 {
            at
        } else {
            Point::new(at.x, bounds.center_y())
        }
    }

    fn press(&self, hand: &mut Hand, at: Point, bounds: Rectangle, shell: &mut Shell<'_, Message>) {
        let click = Click::new(at, Button::Left, hand.click);
        let (at, bounds) = self.laid(at, bounds);
        let usual = self.usual.filter(|_| click.is_double);
        hand.click = Some(click);
        let at = self.point(at, bounds);
        let parts = if let Some(usual) = usual {
            let usual = [self.steps[0].within(usual), hand.now[1]];
            self.set(hand, usual, shell);
            self.parts(usual)
        } else if self.knob(hand.now, bounds).contains(at) {
            // Taking the knob beside its middle must not move it.
            self.parts(hand.now)
        } else {
            let (from, way) = (bounds.shrink(MARK / 2.0), way(bounds));
            let x = f64::from((at.x - from.x) / way.width.max(1.0));
            let y = f64::from((at.y - from.y) / way.height.max(1.0));
            let parts = [x, 1.0 - y].map(|part| part.clamp(0.0, 1.0));
            self.set(hand, self.caught(parts, hand.shift, way.width), shell);
            parts
        };
        hand.held = Some((at, parts));
    }
}

/// Where a key leads from `now`. `usual` is what Delete brings back.
pub(super) fn leads(
    steps: &Pair<Steps>,
    fine: &Pair<Steps>,
    usual: Option<f64>,
    now: Pair<f64>,
    key: &Key,
    modifiers: Modifiers,
) -> Option<Pair<f64>> {
    let Key::Named(key) = key else {
        return None;
    };
    if !(modifiers - Modifiers::SHIFT).is_empty() {
        return None;
    }
    let up = up(steps);
    let whole = steps;
    let steps = if modifiers.shift() { fine } else { steps };
    let page = whole[up].page();
    let (axis, value) = match key {
        Named::ArrowRight => (0, steps[0].moved(now[0], 1.0)),
        Named::ArrowLeft => (0, steps[0].moved(now[0], -1.0)),
        Named::ArrowUp => (up, steps[up].moved(now[up], 1.0)),
        Named::ArrowDown => (up, steps[up].moved(now[up], -1.0)),
        Named::PageUp => (up, whole[up].moved(now[up], page)),
        Named::PageDown => (up, whole[up].moved(now[up], -page)),
        Named::Home => (0, steps[0].low),
        Named::End => (0, steps[0].high),
        Named::Delete => (0, steps[0].within(usual?)),
        _ => return None,
    };
    let mut to = now;
    to[axis] = value;
    Some(to)
}

/// The key that goes the other way, for a line with its low end at the other side.
fn turned(key: &Key) -> Key {
    let Key::Named(named) = key else {
        return key.clone();
    };
    Key::Named(match named {
        Named::ArrowUp => Named::ArrowDown,
        Named::ArrowDown => Named::ArrowUp,
        Named::ArrowLeft => Named::ArrowRight,
        Named::ArrowRight => Named::ArrowLeft,
        Named::PageUp => Named::PageDown,
        Named::PageDown => Named::PageUp,
        other => *other,
    })
}

/// The axis for the keys that go up and down.
fn up(steps: &Pair<Steps>) -> usize {
    usize::from(steps[1].has_way())
}

pub(super) fn of_finger(event: &touch::Event) -> (Finger, Point) {
    match *event {
        touch::Event::FingerPressed { id, position }
        | touch::Event::FingerMoved { id, position }
        | touch::Event::FingerLifted { id, position }
        | touch::Event::FingerLost { id, position } => (id, position),
    }
}

/// A place that stands, as one that lies and begins at nothing.
fn laid(bounds: Rectangle) -> Rectangle {
    Rectangle::with_size(Size::new(bounds.height, bounds.width))
}

/// How far the knob can go.
fn way(bounds: Rectangle) -> Size {
    let less = |whole: f32| (whole - MARK).max(0.0);
    Size::new(less(bounds.width), less(bounds.height))
}

impl<Message, R> Widget<Message, Theme, R> for Drag<'_, Message, R>
where
    Message: Clone,
    R: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Hand>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Hand {
            who: self.who,
            now: self.value,
            ..Hand::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        let hand = tree.state.downcast_mut::<Hand>();
        if hand.who != self.who {
            *hand = Hand {
                who: self.who,
                ..Hand::default()
            };
        }
        hand.now = self.value;
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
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
        let child = &mut tree.children[0];
        self.content.as_widget_mut().update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        let hand = tree.state.downcast_mut::<Hand>();
        if self.on_change.is_none() {
            // It was disabled in the middle of a change.
            hand.held = None;
            self.end(hand, shell);
            return;
        }
        let bounds = layout.bounds();
        let over = cursor.is_over(bounds);
        if over != hand.over {
            hand.over = over;
            shell.request_redraw();
        }
        let cursor = match event {
            // The pointer may be at another finger.
            Event::Touch(event) if hand.held.is_some() => {
                let (id, position) = of_finger(event);
                let Some((_, moved)) = hand.finger.filter(|(finger, _)| *finger == id) else {
                    if matches!(event, touch::Event::FingerPressed { .. }) && over {
                        shell.capture_event();
                    }
                    return;
                };
                mouse::Cursor::Available(position + moved)
            }
            // Some systems move the pointer along with the first finger.
            Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::ButtonReleased(_))
                if hand.held.is_some() && hand.finger.is_some() =>
            {
                return;
            }
            _ => cursor,
        };
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                hand.shift = modifiers.shift();
            }
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                // What the wheel did before is a thing of its own.
                self.end(hand, shell);
                if let Some(at) = cursor.position_over(bounds)
                    && !shell.is_event_captured()
                {
                    hand.finger = match event {
                        Event::Touch(event) => {
                            let (id, position) = of_finger(event);
                            Some((id, at - position))
                        }
                        _ => None,
                    };
                    self.press(hand, at, bounds, shell);
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                if hand.held.take().is_some() {
                    self.end(hand, shell);
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. }) => {
                if let Some((last, [x, y])) = hand.held
                    && let Some(at) = cursor.land().position()
                {
                    let (at, bounds) = self.laid(at, bounds);
                    let at = self.point(at, bounds);
                    if at != last {
                        let way = way(bounds);
                        let parts = [
                            dragged(x, at.x - last.x, way.width, hand.shift),
                            dragged(y, last.y - at.y, way.height, hand.shift),
                        ];
                        hand.held = Some((at, parts));
                        // To take it again at once is no double click.
                        hand.click = None;
                        self.set(hand, self.caught(parts, hand.shift, way.width), shell);
                    }
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                // Over an area the wheel scrolls the page: nobody knows which way it would go.
                if self.up() == 0 && hand.held.is_none() && over && !shell.is_event_captured() {
                    let steps = hand.wheel.turn(*delta, hand.shift);
                    let steps = if self.reversed { -steps } else { steps };
                    if steps != 0.0 {
                        let [now, still] = hand.now;
                        let value = self.steps(hand.shift)[0].moved(now, steps);
                        self.turn(hand, [value, still], shell);
                    }
                    shell.capture_event();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if hand.held.is_none() =>
            {
                let used = shell.is_event_captured();
                let now = hand.now;
                let key = if self.reversed { &turned(key) } else { key };
                let page = |to: f64| {
                    let page = self.page.filter(|page| *page > 0.0 && page.is_finite())?;
                    let steps = self.steps[0];
                    Some([steps.within(steps.tidied(now[0] + to * page)), now[1]])
                };
                let leads = match key {
                    Key::Named(Named::PageUp) if (*modifiers - Modifiers::SHIFT).is_empty() => {
                        page(1.0)
                    }
                    Key::Named(Named::PageDown) if (*modifiers - Modifiers::SHIFT).is_empty() => {
                        page(-1.0)
                    }
                    _ => None,
                };
                let leads = leads.or_else(|| {
                    self::leads(&self.steps, &self.fine, self.usual, now, key, *modifiers)
                });
                if let Some(value) = leads
                    && !used
                    && has_focus(&mut self.content, child, layout, renderer)
                {
                    self.turn(hand, value, shell);
                    shell.capture_event();
                } else if *key != Key::Named(Named::Shift) {
                    // Another key begins another thing.
                    self.end(hand, shell);
                }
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
        _: &Rectangle,
        _: &R,
    ) -> mouse::Interaction {
        let held = tree.state.downcast_ref::<Hand>().held.is_some();
        if held || self.on_change.is_some() && cursor.is_over(layout.bounds()) {
            match (self.up(), held) {
                (1, _) => mouse::Interaction::Crosshair,
                (_, true) => mouse::Interaction::Grabbing,
                _ => mouse::Interaction::Grab,
            }
        } else {
            mouse::Interaction::default()
        }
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
        let real = layout.bounds();
        let bounds = if self.upright { laid(real) } else { real };
        let place = face::Place {
            bounds,
            knob: self.knob(hand.now, bounds),
            stands: self.upright.then_some(real),
            reversed: self.reversed,
            near: hand.over || hand.held.is_some(),
            disabled: self.on_change.is_none(),
        };
        self.face.draw(hand.now, &place, renderer, theme);
        let (child, content) = (&tree.children[0], self.content.as_widget());
        content.draw(child, renderer, theme, style, layout, cursor, viewport);
    }
}

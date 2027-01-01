//! Two values on one line.

use std::ops::RangeInclusive;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::text::{Alignment, Renderer};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Border, Clipboard, Color, Event, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, border, layout, renderer,
    touch::{self, Finger},
};
use iced_widget::{Column, Row, Space, Text, container};

use super::dots;
use super::drag::{leads, of_finger};
use super::ends::Ends;
use super::steps::{Steps, Wheel, dragged};
use crate::Element;
use crate::access::Role;
use crate::clock::Click;
use crate::focus::{Label, Marked, Stop, has_focus, key};
use crate::look::{self, RangeStatus, RangeStyle};
use crate::theme::{Colors, Density, space};

type OnChange<'a, Message> = Box<dyn Fn([f64; 2]) -> Message + 'a>;

/// Two values on one line under their label, made by [`range`].
pub struct Range<'a, Message> {
    label: Marked,
    names: [String; 2],
    value: [f64; 2],
    steps: Steps,
    words: Box<dyn Fn(f64) -> String + 'a>,
    shows: Option<String>,
    fine: Option<f64>,
    usual: Option<[f64; 2]>,
    crossing: bool,
    now: Option<f64>,
    on_change: Option<OnChange<'a, Message>>,
    on_end: Option<Message>,
    ids: Option<[Id; 2]>,
    density: Density,
    width: Length,
    look: Option<look::Range>,
}

/// A slider with two ends, such as a lowest and a highest price. `names` say to whoever cannot see it
/// what each end is, and `words` say a value, such as "40 €". It is disabled until
/// [`Range::on_change`] gives it a message.
///
/// Each end is a stop of its own with the keys of a [`slider`](super::slider()). With Ctrl, on a Mac
/// the command key, a key moves both ends, and so do the wheel and a drag of the part between them.
/// They keep their distance then. A click takes the closer end.
///
/// The ends do not pass each other, unless they are [`crossing`](Range::crossing).
pub fn range<'a, Message>(
    label: impl Into<Marked>,
    names: [impl Into<String>; 2],
    value: [f64; 2],
    limits: RangeInclusive<f64>,
    words: impl Fn(f64) -> String + 'a,
) -> Range<'a, Message> {
    let (low, high) = limits.into_inner();
    Range {
        label: label.into(),
        names: names.map(Into::into),
        value,
        steps: Steps {
            low,
            high,
            step: 1.0,
        },
        words: Box::new(words),
        shows: None,
        fine: None,
        usual: None,
        crossing: false,
        now: None,
        on_change: None,
        on_end: None,
        ids: None,
        density: Density::default(),
        width: Length::Fill,
        look: None,
    }
}

impl<'a, Message> Range<'a, Message> {
    /// How far one step goes, else 1. It is ignored when it is not above 0.
    #[must_use]
    pub fn step(mut self, step: f64) -> Self {
        self.steps = self.steps.by(step);
        self
    }

    /// How far one step goes while Shift is held, else as far as without it.
    #[must_use]
    pub fn fine(mut self, step: f64) -> Self {
        self.fine = Some(step);
        self
    }

    /// What a double click brings back, and the key Delete for its end.
    #[must_use]
    pub fn usual(mut self, value: [f64; 2]) -> Self {
        self.usual = Some(value);
        self
    }

    /// The words beside the label, else those of both values with a dash between them.
    #[must_use]
    pub fn shows(mut self, words: impl Into<String>) -> Self {
        self.shows = Some(words.into());
        self
    }

    /// The ends have a direction, from the first to the second, and may pass each other. The second
    /// knob is a ring then, so that the direction is seen.
    #[must_use]
    pub fn crossing(mut self) -> Self {
        self.crossing = true;
        self
    }

    /// Shows a dot at the value that is there now, for something that moves between both ends.
    #[must_use]
    pub fn now(mut self, value: Option<f64>) -> Self {
        self.now = value;
        self
    }

    /// What is sent with both values whenever one is new, also in the middle of a drag.
    #[must_use]
    pub fn on_change(mut self, on_change: impl Fn([f64; 2]) -> Message + 'a) -> Self {
        self.on_change = Some(Box::new(on_change));
        self
    }

    /// What is sent once after a drag that changed something, and after wheel or keys have come to
    /// rest, as with a [`Slider`](super::Slider::on_end).
    #[must_use]
    pub fn on_end(mut self, on_end: Message) -> Self {
        self.on_end = Some(on_end);
        self
    }

    /// The names of both ends for iced's `focus`, and for operations that look for them.
    #[must_use]
    pub fn ids(mut self, ids: [impl Into<Id>; 2]) -> Self {
        self.ids = Some(ids.map(Into::into));
        self
    }

    /// How high the part is that can be clicked.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// How wide it is, else as wide as its room.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density), and without the
    /// label and the words.
    #[must_use]
    pub fn look(mut self, look: look::Range) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<Range<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(range: Range<'a, Message>) -> Self {
        let Range {
            label,
            names,
            value,
            steps,
            words,
            shows,
            fine,
            usual,
            crossing,
            now,
            on_change,
            on_end,
            ids,
            density,
            width,
            look,
        } = range;
        let on_change = on_change.filter(|_| steps.has_way());
        let ordered = |value| if crossing { value } else { sorted(value) };
        let value = ordered(value);
        let is_painted = look.is_some();
        let look = look.unwrap_or_else(|| look::Range::usual(density.control()));
        let who = ids.as_ref().map_or_else(|| key((&label.text, &names)), key);
        let mut ids = ids.map(|ids| ids.map(Some)).unwrap_or_default();
        let mut stops = Vec::with_capacity(2);
        for (at, name) in names.into_iter().enumerate() {
            let place = Space::new().width(look.knob).height(look.knob);
            let mut stop = Stop::choice(place, name, None, None)
                .role(Role::Slider)
                .value(words(value[at]))
                .amount(steps.amount(value[at]))
                .description(label.text.clone())
                .enabled(on_change.is_some())
                .letter(label.letter.filter(|_| at == 0))
                .look(look.focus);
            if let Some(id) = ids[at].take() {
                stop = stop.id(id);
            }
            stops.push(stop.into());
        }
        let shows = shows.unwrap_or_else(|| value.map(&words).join("\u{a0}– "));
        let line = Element::new(Line {
            stops,
            who,
            value,
            steps,
            fine: steps.by(fine.unwrap_or(steps.step)),
            usual: usual.map(ordered),
            crossing,
            now,
            on_change,
            on_end,
            width: if is_painted { width } else { Length::Fill },
            look,
        });
        if is_painted {
            return line;
        }
        let label = container(Label::new(label).wrap(Alignment::Default)).width(Length::Fill);
        let above = Row::new().push(label).push(Text::new(shows));
        Column::new()
            .push(above.spacing(space::SMALL))
            .push(line)
            // The ring needs it.
            .spacing(space::TINY)
            .width(width)
            .into()
    }
}

fn sorted([one, two]: [f64; 2]) -> [f64; 2] {
    if two < one { [two, one] } else { [one, two] }
}

/// Moves both ends by so much, as far as the first of them can go.
fn shifted(value: [f64; 2], by: f64, steps: Steps) -> [f64; 2] {
    let value = value.map(|end| steps.within(end));
    let [least, most] = sorted(value);
    let by = by.clamp(steps.low - least, steps.high - most);
    // One step of this size, so that the sum stays tidy.
    let one = Steps {
        step: by.abs(),
        ..steps
    };
    value.map(|end| one.moved(end, if by < 0.0 { -1.0 } else { 1.0 }))
}

/// The end for a click: the closer one, and of two in one place the one on that side.
fn closer(at: f32, [first, second]: [f32; 2]) -> usize {
    if first == second {
        return usize::from(at > second);
    }
    usize::from((at - second).abs() < (at - first).abs())
}

/// The line with a stop at each knob.
struct Line<'a, Message, R> {
    stops: Vec<Element<'a, Message, R>>,
    who: u64,
    value: [f64; 2],
    steps: Steps,
    fine: Steps,
    usual: Option<[f64; 2]>,
    crossing: bool,
    now: Option<f64>,
    on_change: Option<OnChange<'a, Message>>,
    on_end: Option<Message>,
    width: Length,
    look: look::Range,
}

/// What a hand holds.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Grip {
    /// One end, and which part of the way it is at, without steps.
    End(usize, f64),
    /// Both ends lie at one place. The first move says which one it is.
    Either(f64),
    /// The part between them: where they were, and how far the hand is from there, as a part of
    /// the way. When it is let go at once, this end comes there.
    Whole {
        from: [f64; 2],
        way: f64,
        click: Option<(usize, f64)>,
    },
}

#[derive(Default)]
struct Hand {
    /// Which range it is, so that another one at this place does not go on with it.
    who: u64,
    /// The values as the program knows them, or will after the messages that are under way.
    now: [f64; 2],
    held: Option<(f32, Grip)>,
    /// What holds it when it is no mouse, and the way from its events to where that is in here.
    finger: Option<(Finger, Vector)>,
    click: Option<Click>,
    shift: bool,
    over: bool,
    wheel: Wheel,
    ends: Ends,
}

impl<Message: Clone, R> Line<'_, Message, R> {
    fn set(&self, hand: &mut Hand, value: [f64; 2], shell: &mut Shell<'_, Message>) {
        if let Some(on_change) = &self.on_change
            && value != hand.now
        {
            hand.now = value;
            hand.ends.change();
            shell.publish(on_change(value));
            // The knobs have other places.
            shell.invalidate_layout();
        }
    }

    /// Brings one end there, as far as the other one lets it.
    fn put(&self, hand: &mut Hand, end: usize, to: f64, shell: &mut Shell<'_, Message>) {
        let mut value = hand.now;
        value[end] = match (self.crossing, end) {
            (true, _) => to,
            (false, 0) => to.min(value[1]),
            (false, _) => to.max(value[0]),
        };
        self.set(hand, value, shell);
    }

    fn end(&self, hand: &mut Hand, shell: &mut Shell<'_, Message>) {
        hand.ends.end(self.on_end.as_ref(), shell);
    }

    fn steps(&self, fine: bool) -> Steps {
        if fine { self.fine } else { self.steps }
    }

    /// How far a knob can go.
    fn way(&self, bounds: Rectangle) -> f32 {
        (bounds.width - self.look.knob).max(0.0)
    }

    /// The middle of the knob at a value.
    fn x(&self, value: f64, bounds: Rectangle) -> f32 {
        bounds.x + self.look.knob / 2.0 + self.steps.part(value) as f32 * self.way(bounds)
    }

    fn knob(&self, value: f64, bounds: Rectangle) -> Rectangle {
        let side = self.look.knob;
        Rectangle {
            x: self.x(value, bounds) - side / 2.0,
            y: bounds.center_y() - side / 2.0,
            width: side,
            height: side,
        }
    }

    fn press(&self, hand: &mut Hand, at: Point, bounds: Rectangle, shell: &mut Shell<'_, Message>) {
        let click = Click::new(at, Button::Left, hand.click);
        hand.click = Some(click);
        if let Some(usual) = self.usual.filter(|_| click.is_double) {
            self.set(hand, usual, shell);
            // It has ended already, so what the hand does until it goes up moves nothing.
            self.end(hand, shell);
            return;
        }
        let places = hand.now.map(|end| self.x(end, bounds));
        let end = closer(at.x, places);
        let part = (at.x - bounds.x - self.look.knob / 2.0) / self.way(bounds).max(1.0);
        let part = f64::from(part.clamp(0.0, 1.0));
        let between =
            places[0].min(places[1]) < at.x && at.x < places[0].max(places[1]) && self.look.whole;
        let grip = if (at.x - places[end]).abs() <= self.look.knob / 2.0 {
            // Taking the knob beside its middle must not move it.
            let part = self.steps.part(hand.now[end]);
            if places[0] == places[1] {
                Grip::Either(part)
            } else {
                Grip::End(end, part)
            }
        } else if between {
            Grip::Whole {
                from: hand.now,
                way: 0.0,
                click: Some((end, part)),
            }
        } else {
            self.put(hand, end, self.steps(hand.shift).at(part), shell);
            Grip::End(end, part)
        };
        hand.held = Some((at.x, grip));
    }

    /// The hand has moved on to here.
    fn drag(&self, hand: &mut Hand, x: f32, bounds: Rectangle, shell: &mut Shell<'_, Message>) {
        let Some((last, grip)) = hand.held.filter(|(last, _)| *last != x) else {
            return;
        };
        let steps = self.steps(hand.shift);
        let go = |part| dragged(part, x - last, self.way(bounds), hand.shift);
        let grip = match grip {
            Grip::End(end, part) => Grip::End(end, go(part)),
            Grip::Either(part) => Grip::End(usize::from(x > last), go(part)),
            Grip::Whole { from, way, .. } => Grip::Whole {
                from,
                way: go(way),
                click: None,
            },
        };
        hand.held = Some((x, grip));
        // To take it again at once is no double click.
        hand.click = None;
        match grip {
            Grip::End(end, part) => self.put(hand, end, steps.at(part), shell),
            Grip::Whole { from, way, .. } => {
                let by = way * (steps.high - steps.low);
                // In whole steps, or both ends would leave their places on the first dot.
                let by = (by / steps.step).round() * steps.step;
                self.set(hand, shifted(from, by, steps), shell);
            }
            Grip::Either(_) => {}
        }
    }

    /// Where a key leads for this end, or for both.
    fn led(
        &self,
        now: [f64; 2],
        end: usize,
        key: &Key,
        modifiers: keyboard::Modifiers,
    ) -> Option<[f64; 2]> {
        let both = modifiers.command();
        let modifiers = if both {
            modifiers - keyboard::Modifiers::COMMAND
        } else {
            modifiers
        };
        if both && *key == Key::Named(Named::Delete) {
            return self.usual;
        }
        let usual = self.usual.map(|usual| usual[end]);
        let (steps, fine) = ([self.steps, Steps::NONE], [self.fine, Steps::NONE]);
        let [to, _] = leads(&steps, &fine, usual, [now[end], 0.0], key, modifiers)?;
        if both {
            return Some(shifted(now, to - now[end], self.steps));
        }
        let mut value = now;
        value[end] = match (self.crossing, end) {
            (true, _) => to,
            (false, 0) => to.min(now[1]),
            (false, _) => to.max(now[0]),
        };
        Some(value)
    }
}

impl<Message, R> Widget<Message, Theme, R> for Line<'_, Message, R>
where
    Message: Clone,
    R: Renderer<Font = Font>,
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
        self.stops.iter().map(Tree::new).collect()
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
        tree.diff_children(&self.stops);
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let high = Size::new(0.0, self.look.thick);
        let size = limits.resolve(self.width, Length::Shrink, high);
        let now = tree.state.downcast_ref::<Hand>().now;
        let bounds = Rectangle::with_size(size);
        let room = layout::Limits::new(Size::ZERO, size);
        let stops = self.stops.iter_mut().zip(&mut tree.children).zip(now);
        let stops = stops.map(|((stop, tree), value)| {
            let place = self.look.knob;
            let node = stop.as_widget_mut().layout(tree, renderer, &room);
            let x = place / 2.0 + self.steps.part(value) as f32 * (bounds.width - place).max(0.0)
                - place / 2.0;
            node.move_to(Point::new(x, bounds.center_y() - place / 2.0))
        });
        layout::Node::with_children(size, stops.collect())
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let children = tree.children.iter_mut().zip(layout.children());
        for (stop, (tree, layout)) in self.stops.iter_mut().zip(children) {
            let stop = stop.as_widget_mut();
            stop.operate(tree, layout, renderer, operation);
        }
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
        let children = tree.children.iter_mut().zip(layout.children());
        for (stop, (tree, layout)) in self.stops.iter_mut().zip(children) {
            stop.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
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
                if let Some((_, grip)) = hand.held.take() {
                    let lost = matches!(event, Event::Touch(touch::Event::FingerLost { .. }));
                    if let Grip::Whole {
                        click: Some((end, part)),
                        ..
                    } = grip
                        && !lost
                    {
                        self.put(hand, end, self.steps(hand.shift).at(part), shell);
                    }
                    self.end(hand, shell);
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. })
                if hand.held.is_some() =>
            {
                if let Some(at) = cursor.land().position() {
                    self.drag(hand, at.x, bounds, shell);
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta })
                if hand.held.is_none() && over && !shell.is_event_captured() =>
            {
                let steps = hand.wheel.turn(*delta, hand.shift);
                if steps != 0.0 {
                    let by = steps * self.steps(hand.shift).step;
                    self.set(hand, shifted(hand.now, by, self.steps), shell);
                    hand.ends.wait(shell);
                }
                shell.capture_event();
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if hand.held.is_none() =>
            {
                let used = shell.is_event_captured();
                let children = tree.children.iter_mut().zip(layout.children());
                let mut stops = self.stops.iter_mut().zip(children);
                let focused = stops
                    .position(|(stop, (tree, layout))| has_focus(stop, tree, layout, renderer));
                let led = focused.and_then(|end| self.led(hand.now, end, key, *modifiers));
                if let Some(value) = led.filter(|_| !used) {
                    self.set(hand, value, shell);
                    hand.ends.wait(shell);
                    shell.capture_event();
                } else if !matches!(
                    key,
                    Key::Named(Named::Shift | Named::Control | Named::Super | Named::Meta)
                ) {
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
        if tree.state.downcast_ref::<Hand>().held.is_some() {
            mouse::Interaction::Grabbing
        } else if self.on_change.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Grab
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
        let status = match hand {
            _ if self.on_change.is_none() => RangeStatus::Disabled,
            hand if hand.held.is_some() => RangeStatus::Dragged,
            hand if hand.over => RangeStatus::Hovered,
            _ => RangeStatus::Resting,
        };
        let paint = self.look.paint.style(theme, status);
        self.draw_line(hand, &paint, layout.bounds(), renderer);
        // The one that is held lies on top, else the first one.
        let last = match hand.held {
            Some((_, Grip::End(end, _))) => end,
            _ => 0,
        };
        for end in [1 - last, last] {
            let place = self.knob(hand.now[end], layout.bounds());
            if status == RangeStatus::Disabled {
                dots::draw(renderer, &Colors::of(theme), place, place.width / 2.0);
            } else {
                self.draw_knob(end, place, &paint, renderer);
            }
        }
        if let Some(now) = self.now.filter(|_| status != RangeStatus::Disabled) {
            let middle = Point::new(self.x(now, layout.bounds()), layout.bounds().center_y());
            for (radius, color) in [(4.5, paint.now.1), (3.3, paint.now.0)] {
                disc(renderer, middle, radius, color, Border::default());
            }
        }
        let children = tree.children.iter().zip(layout.children());
        for (stop, (tree, layout)) in self.stops.iter().zip(children) {
            let stop = stop.as_widget();
            stop.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }
}

impl<Message, R: iced_core::Renderer> Line<'_, Message, R>
where
    Message: Clone,
{
    fn draw_line(&self, hand: &Hand, paint: &RangeStyle, bounds: Rectangle, renderer: &mut R) {
        let mut line = |from: f32, to: f32, (color, thick): (Color, f32)| {
            if to <= from {
                return;
            }
            let quad = renderer::Quad {
                bounds: Rectangle {
                    x: from,
                    y: bounds.center_y() - thick / 2.0,
                    width: to - from,
                    height: thick,
                },
                border: border::rounded(thick / 2.0),
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, color);
        };
        let half = self.look.knob / 2.0;
        let [one, two] = sorted(hand.now).map(|end| self.x(end, bounds));
        let inset = if self.look.inset { half } else { 0.0 };
        let (left, right) = (bounds.x + inset, bounds.x + bounds.width - inset);
        if self.on_change.is_some() {
            line(left, right, paint.line);
            line(one, two, paint.between);
        } else {
            // A gap at the disabled knobs, because they are empty.
            line(left, one - half, paint.line);
            line(one + half, two - half, paint.between);
            line(two + half, right, paint.line);
        }
    }

    fn draw_knob(&self, end: usize, place: Rectangle, paint: &RangeStyle, renderer: &mut R) {
        let radius = place.width / 2.0 - paint.smaller;
        let edge = Border::default().color(paint.edge.0).width(paint.edge.1);
        disc(renderer, place.center(), radius, paint.knob, edge);
        // The end where it goes to is a ring, so the direction can be seen.
        if self.crossing && end == 1 {
            let (ground, width) = paint.ring;
            let hole = Border::default();
            disc(renderer, place.center(), radius - width, ground, hole);
        }
        if let Some((color, width, gap)) = paint.around {
            let around = Border::default().color(color).width(width);
            let radius = place.width / 2.0 + gap + width;
            disc(renderer, place.center(), radius, Color::TRANSPARENT, around);
        }
    }
}

fn disc<R: iced_core::Renderer>(
    renderer: &mut R,
    middle: Point,
    radius: f32,
    color: Color,
    edge: Border,
) {
    let radius = radius.max(0.0);
    let corner = middle - Vector::new(radius, radius);
    let quad = renderer::Quad {
        bounds: Rectangle::new(corner, Size::new(2.0 * radius, 2.0 * radius)),
        border: edge.rounded(radius),
        ..renderer::Quad::default()
    };
    renderer.fill_quad(quad, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    const HUNDRED: Steps = Steps {
        low: 0.0,
        high: 100.0,
        step: 1.0,
    };

    #[test]
    fn a_range_moves_as_a_whole() {
        for (value, by, wanted) in [
            ([80.0, 20.0], 50.0, [100.0, 40.0]),
            ([80.0, 20.0], -50.0, [60.0, 0.0]),
            ([20.0, 80.0], 5.0, [25.0, 85.0]),
            ([0.0, 100.0], 5.0, [0.0, 100.0]),
            ([0.1, 0.2], 0.1, [0.2, 0.3]),
        ] {
            assert_eq!(shifted(value, by, HUNDRED), wanted);
        }
    }

    #[test]
    fn a_click_takes_the_closer_end() {
        for (at, ends, wanted) in [
            (70.0, [20.0, 80.0], 1),
            (70.0, [80.0, 20.0], 0),
            (70.0, [50.0, 50.0], 1),
            (30.0, [50.0, 50.0], 0),
        ] {
            assert_eq!(closer(at, ends), wanted);
        }
    }
}

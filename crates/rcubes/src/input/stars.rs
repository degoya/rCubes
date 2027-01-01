//! Stars to rate something with.

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::text::{Alignment, LineHeight, Renderer, Shaping, Wrapping};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Event, Font, Layout, Length, Pixels, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, alignment, renderer, text, touch, window,
};
use iced_widget::{Column, Row, Space, Text};

use super::dots;
use super::drag::of_finger;
use super::steps::Steps;
use crate::Element;
use crate::access::{self, Info};
use crate::clock::Click;
use crate::focus::{Label, Marked, Stop, has_focus, key};
use crate::icon::{Glyph, Icon};
use crate::theme::{Colors, Density, EDGE, RADIUS, Rgb, Role, space};

/// So far above or below the stars a hand that holds them may go. Further away it changes nothing.
const AWAY: f32 = 44.0;

/// Stars under their label, made by [`stars`].
pub struct Stars<'a, Message> {
    label: Marked,
    words: String,
    value: f64,
    count: usize,
    halves: bool,
    on_change: Option<Box<dyn Fn(f64) -> Message + 'a>>,
    read_only: bool,
    id: Option<Id>,
    density: Density,
    size: Option<f32>,
    tint: Option<Rgb>,
    bare: bool,
}

/// Five stars, of which `value` are full: 0 is none, 3.5 three and a half. `words` say it, such as
/// "3.5 of 5", and stand beside them. They are disabled until [`Stars::on_change`] gives them a
/// message, or [`Stars::read_only`] says that they only show.
///
/// A press on a star gives so many. A press on the last full one takes all back, and so does a drag to the
/// left out of them; the second click of a double click does not. With the keyboard the arrows give one more
/// or less, a digit gives so many, End gives all, and Home, Delete, Backspace and 0 take all back.
///
/// Each thing that is rated needs an [`Stars::id`] of its own, unless the labels differ. The first star is always at
/// the left, also beside a script that is written from right to left.
///
/// Any value can be shown and is drawn to the nearest half, such as the 4.3 that many people gave on average.
pub fn stars<'a, Message>(
    label: impl Into<Marked>,
    value: f64,
    words: impl Into<String>,
) -> Stars<'a, Message> {
    Stars {
        label: label.into(),
        words: words.into(),
        value,
        count: 5,
        halves: false,
        on_change: None,
        read_only: false,
        id: None,
        density: Density::default(),
        size: None,
        tint: None,
        bare: false,
    }
}

impl<'a, Message> Stars<'a, Message> {
    /// How many stars there are, from 1 to 100, else 5.
    #[must_use]
    pub fn count(mut self, count: usize) -> Self {
        self.count = count.clamp(1, 100);
        self
    }

    /// The left half of a star gives half of it, and the arrows go by halves.
    #[must_use]
    pub fn halves(mut self) -> Self {
        self.halves = true;
        self
    }

    /// What is sent when somebody gives another number of stars, 0 for none. A drag sends it once, when the
    /// hand lets go.
    #[must_use]
    pub fn on_change(mut self, on_change: impl Fn(f64) -> Message + 'a) -> Self {
        self.on_change = Some(Box::new(on_change));
        self
    }

    /// They only show, as a picture: the keyboard passes them over, and they are not pale. They stand closer
    /// together, because nobody has to hit one.
    #[must_use]
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    /// The name for iced's `focus`, and for operations that look for the stars.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How large the part of each star is that can be pressed, and the star in it.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// How large a star is, instead of what the [`density`](Self::density) says. The part that can be pressed
    /// grows with it: with 36 it has the 44 points that a finger needs. In a room that is too narrow all of
    /// them get smaller.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    /// Another colour for full stars than the accent, such as a gold. It is moved towards black or white
    /// until it can be seen.
    #[must_use]
    pub fn tint(mut self, tint: Rgb) -> Self {
        self.tint = Some(tint);
        self
    }

    /// Leaves the label and the words out, because the program shows them elsewhere. A screen reader still
    /// says them.
    #[must_use]
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }
}

impl<'a, Message, R> From<Stars<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(stars: Stars<'a, Message>) -> Self {
        let Stars {
            label,
            words,
            value,
            count,
            halves,
            on_change,
            read_only,
            id,
            density,
            size,
            tint,
            bare,
        } = stars;
        let on_change = on_change.filter(|_| !read_only);
        // Three quarters of a control, in whole points: 18, 21 and 24.
        let size = size.unwrap_or(density.control() * 0.75).max(1.0);
        let cell = if read_only {
            size
        } else {
            (size * 1.25).max(density.control())
        };
        let steps = Steps {
            low: 0.0,
            high: count as f64,
            step: if halves { 0.5 } else { 1.0 },
        };
        let room = Space::new().width(cell * count as f32).height(cell);
        let mut who = key(&label.text);
        let content = if read_only {
            Element::from(room)
        } else {
            let mut stop = Stop::choice(room, &label.text, None, None)
                .role(access::Role::Slider)
                .value(&words)
                .amount(steps.amount(value))
                .enabled(on_change.is_some())
                .letter(label.letter);
            if let Some(id) = id.clone() {
                who = key(&id);
                stop = stop.id(id);
            }
            stop.into()
        };
        let told = read_only.then(|| {
            let mut info = Info::new(access::Role::Image, label.text.clone());
            info.state.value = Some(words.clone());
            (id, info)
        });
        let row = Element::new(Sky {
            content,
            who,
            told,
            value: steps.within(value),
            count,
            steps,
            size,
            tint,
            on_change,
        });
        if bare {
            return row;
        }
        let row = Row::new()
            .push(row)
            .push(Text::new(words))
            .spacing(space::SMALL)
            .align_y(alignment::Vertical::Center)
            .wrap();
        Column::new()
            .push(Label::new(label).wrap(Alignment::Default))
            .push(row)
            // The ring needs it.
            .spacing(space::TINY)
            .into()
    }
}

/// All stars. The stop in it has the focus and draws the ring, nothing else.
struct Sky<'a, Message, R> {
    content: Element<'a, Message, R>,
    who: u64,
    /// What is told of stars that only show, which have no stop.
    told: Option<(Option<Id>, Info)>,
    value: f64,
    count: usize,
    steps: Steps,
    size: f32,
    tint: Option<Rgb>,
    on_change: Option<Box<dyn Fn(f64) -> Message + 'a>>,
}

struct Held {
    /// What holds them when it is no mouse, and the way from where its events are to where that is in here,
    /// because of what is scrolled.
    finger: Option<(touch::Finger, Vector)>,
    /// What letting go gives. Nothing while the hand is too far away.
    gives: Option<f64>,
    /// The hand went to another star or away since the press, so it takes nothing back.
    moved: bool,
    /// The press was on the last full star. Noted then, because the program may change the value until the hand
    /// lets go.
    takes_back: bool,
}

/// What the hand does with them.
#[derive(Default)]
struct Hand {
    /// Which stars they are, so that others at this place do not go on with it.
    who: u64,
    /// The value as the program knows it, or will after the messages that are under way.
    now: f64,
    held: Option<Held>,
    click: Option<Click>,
    /// What a press would give where the pointer is.
    over: Option<f64>,
    /// The hand has just let go here. What it did is to be seen, not what another press would do.
    still: Option<f64>,
}

impl Hand {
    /// What the stars show now.
    fn shows(&self) -> f64 {
        let held = self.held.as_ref().and_then(|held| held.gives);
        held.or(self.over.filter(|_| self.held.is_none()))
            .unwrap_or(self.now)
    }

    fn goes_over(&mut self, over: Option<f64>) {
        if over != self.still {
            self.still = None;
        }
        self.over = over.filter(|_| self.still.is_none());
    }
}

impl<Message, R> Sky<'_, Message, R> {
    /// The value of the star under the hand, 0 left of the first one.
    fn at(&self, at: Point, bounds: Rectangle) -> f64 {
        if at.x < bounds.x {
            return 0.0;
        }
        let part = f64::from((at.x - bounds.x) / bounds.width.max(1.0));
        let steps = (part * self.steps.high / self.steps.step).ceil();
        self.steps.within(steps.max(1.0) * self.steps.step)
    }

    fn set(&self, hand: &mut Hand, value: f64, shell: &mut Shell<'_, Message>) {
        if let Some(on_change) = &self.on_change
            && value != hand.now
        {
            hand.now = value;
            shell.publish(on_change(value));
            shell.request_redraw();
        }
    }

    /// Where a key leads.
    fn leads(&self, now: f64, key: &Key, typed: &Key, modifiers: Modifiers) -> Option<f64> {
        if !(modifiers - Modifiers::SHIFT).is_empty() {
            return None;
        }
        let Steps { high, step, .. } = self.steps;
        // From an average such as 3.7 to the next one that can be given.
        let to = match key {
            Key::Named(Named::ArrowRight | Named::ArrowUp) => (now / step).floor() + 1.0,
            Key::Named(Named::ArrowLeft | Named::ArrowDown) => (now / step).ceil() - 1.0,
            Key::Named(Named::Home | Named::Delete | Named::Backspace) => 0.0,
            Key::Named(Named::End) => high / step,
            _ => {
                // Some keyboards have the digits above with Shift.
                let Key::Character(typed) = typed else {
                    return None;
                };
                let digit = f64::from(typed.parse::<u8>().ok().filter(|digit| *digit < 10)?);
                return (digit <= high).then_some(digit);
            }
        };
        Some(self.steps.within(to * step))
    }

    fn holds(&self, held: &mut Held, at: Point, bounds: Rectangle) {
        let near = at.y > bounds.y - AWAY && at.y < bounds.y + bounds.height + AWAY;
        let gives = near.then(|| self.at(at, bounds));
        held.moved |= gives != held.gives;
        held.gives = gives;
    }

    fn let_go(&self, hand: &mut Hand, shell: &mut Shell<'_, Message>) {
        let Some(held) = hand.held.take() else {
            return;
        };
        shell.request_redraw();
        hand.over = None;
        hand.still = held.gives;
        let Some(gives) = held.gives else {
            return;
        };
        let takes_back = held.takes_back && !held.moved;
        self.set(hand, if takes_back { 0.0 } else { gives }, shell);
    }
}

impl<Message, R> Widget<Message, Theme, R> for Sky<'_, Message, R>
where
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

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &R,
        limits: &iced_core::layout::Limits,
    ) -> iced_core::layout::Node {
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
        if let Some((id, info)) = &self.told {
            access::report(operation, id.as_ref(), layout.bounds(), info, false);
        }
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
            // They were disabled while somebody held them.
            (hand.held, hand.over, hand.still) = (None, None, None);
            return;
        }
        let bounds = layout.bounds();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                let Some(at) = cursor.position_over(bounds) else {
                    return;
                };
                if shell.is_event_captured() {
                    return;
                }
                shell.capture_event();
                // A second finger changes nothing.
                if hand.held.is_none() {
                    let finger = match event {
                        Event::Touch(event) => {
                            let (id, position) = of_finger(event);
                            Some((id, at - position))
                        }
                        _ => None,
                    };
                    let click = Click::new(at, Button::Left, hand.click);
                    hand.click = Some(click);
                    let gives = self.at(at, bounds);
                    hand.held = Some(Held {
                        finger,
                        gives: Some(gives),
                        moved: false,
                        takes_back: gives == hand.now && !click.is_double,
                    });
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) => {
                if hand.held.as_ref().is_some_and(|held| held.finger.is_none()) {
                    self.let_go(hand, shell);
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let before = hand.shows();
                match &mut hand.held {
                    Some(held) if held.finger.is_none() => {
                        if let Some(at) = cursor.land().position() {
                            self.holds(held, at, bounds);
                        }
                        shell.capture_event();
                    }
                    // Some systems move the pointer along with the first finger.
                    Some(_) => {}
                    None => {
                        let over = cursor.position_over(bounds);
                        hand.goes_over(over.map(|at| self.at(at, bounds)));
                    }
                }
                if hand.shows() != before {
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                if hand.over.take().is_some() {
                    shell.request_redraw();
                }
                hand.still = None;
            }
            // Another window may get the release, and then nobody would let go here.
            Event::Window(window::Event::Unfocused) => {
                if hand.held.take().is_some() {
                    hand.over = None;
                    shell.request_redraw();
                }
            }
            Event::Touch(event) => {
                let (id, position) = of_finger(event);
                let Some(held) = &mut hand.held else {
                    return;
                };
                let Some((_, moved)) = held.finger.filter(|(finger, _)| *finger == id) else {
                    return;
                };
                match event {
                    touch::Event::FingerLifted { .. } => self.let_go(hand, shell),
                    // The system took it, so nobody meant to give anything.
                    touch::Event::FingerLost { .. } => {
                        hand.held = None;
                        shell.request_redraw();
                    }
                    _ => {
                        self.holds(held, position + moved, bounds);
                        shell.capture_event();
                        shell.request_redraw();
                    }
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                modified_key,
                modifiers,
                ..
            }) => {
                if let Some(value) = self.leads(hand.now, key, modified_key, *modifiers)
                    && !shell.is_event_captured()
                    && has_focus(&mut self.content, child, layout, renderer)
                {
                    // While the hand has them, a key does nothing here and nothing elsewhere.
                    if hand.held.is_none() {
                        hand.over = None;
                        self.set(hand, value, shell);
                    }
                    shell.capture_event();
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &R,
    ) -> mouse::Interaction {
        if self.on_change.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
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
        let (bounds, colors) = (layout.bounds(), Colors::of(theme));
        let is_disabled = self.on_change.is_none() && self.told.is_none();
        let (full, empty) = if is_disabled {
            dots::draw(renderer, &colors, bounds, RADIUS);
            (colors.get(Role::TextMuted), colors.get(Role::TextMuted))
        } else {
            let grounds = [Role::Background, Role::Surface].map(|role| colors.get(role));
            let tint = self.tint.unwrap_or(colors.get(Role::Accent));
            (tint.readable(&grounds, EDGE), colors.field_border())
        };
        let cell = bounds.width / self.count as f32;
        let size = self.size.min(cell);
        // In quarters it is clear which half is the nearest.
        let shows = hand.shows();
        for nth in 0..self.count {
            let part = shows - nth as f64;
            let (icon, color) = match part {
                part if part >= 0.75 => (Icon::StarFull, full),
                part if part >= 0.25 => (Icon::StarHalf, full),
                _ => (Icon::Star, empty),
            };
            let Glyph { code, font } = icon.into();
            let sign = text::Text {
                content: code.to_string(),
                bounds: Size::new(cell, bounds.height),
                size: Pixels(size),
                line_height: LineHeight::Relative(1.0),
                font,
                align_x: Alignment::Center,
                align_y: alignment::Vertical::Center,
                shaping: Shaping::Basic,
                wrapping: Wrapping::None,
            };
            let middle = Point::new(
                bounds.x + (nth as f32 + 0.5) * cell,
                bounds.y + bounds.height / 2.0,
            );
            renderer.fill_text(sign, middle, Color::from(color), *viewport);
        }
        let (child, content) = (&tree.children[0], self.content.as_widget());
        content.draw(child, renderer, theme, style, layout, cursor, viewport);
    }
}

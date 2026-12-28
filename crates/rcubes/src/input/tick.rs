//! What is on or off: a checkbox and a switch.

use iced_core::text::{Alignment, Renderer};
use iced_core::{Color, Font, Length, border};
use iced_widget::container::Style;
use iced_widget::{Row, Space, container};

use super::button::plain;
use super::dots::dotted_if;
use super::strut;
use crate::Element;
use crate::access;
use crate::focus::{Label, Marked, Stop};
use crate::icon::{self, Icon};
use crate::theme::{Colors, Density, RADIUS, Rgb, Role, space};

/// The height of a box, a circle and a switch.
pub(super) const MARK: f32 = 16.0;

/// How a checkbox is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    /// Not on.
    Off,
    /// On.
    On,
    /// It stands for several, and only some of them are on.
    Mixed,
}

impl From<bool> for Check {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

/// Something that is on or off with its words, made by [`checkbox`] or [`switch`].
#[derive(Debug, Clone)]
pub struct Tick<Message> {
    pub(crate) words: Marked,
    check: Check,
    pub(crate) is_switch: bool,
    on_toggle: Option<Message>,
    density: Density,
}

/// A box before its words, for what counts once it is confirmed. The program says what `on_toggle`
/// does, also from [`Check::Mixed`]. Without a message it is disabled.
pub fn checkbox<Message>(
    words: impl Into<Marked>,
    check: impl Into<Check>,
    on_toggle: Option<Message>,
) -> Tick<Message> {
    Tick {
        words: words.into(),
        check: check.into(),
        is_switch: false,
        on_toggle,
        density: Density::default(),
    }
}

/// A switch before its words, for what counts at once. Without a message it is disabled.
pub fn switch<Message>(
    words: impl Into<Marked>,
    on: bool,
    on_toggle: Option<Message>,
) -> Tick<Message> {
    Tick {
        is_switch: true,
        ..self::checkbox(words, on, on_toggle)
    }
}

impl<Message> Tick<Message> {
    /// How high it is.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// The control as a stop, for what else there is to say, such as an id or a description.
    pub fn stop<'a, R>(self) -> Stop<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let disabled = self.on_toggle.is_none();
        let on = self.check == Check::On;
        let (name, letter) = (self.words.text.clone(), self.words.letter);
        let mark = if self.is_switch {
            track(on, disabled)
        } else {
            square(self.check, disabled)
        };
        let face = pressed(mark, self.words, self.density, self.on_toggle.clone());
        let stop = Stop::toggle(face, name, self.on_toggle).letter(letter);
        let stop = match self.check {
            Check::Mixed => stop.mixed(),
            _ => stop.checked(on),
        };
        if self.is_switch {
            stop.role(access::Role::Switch)
        } else {
            stop
        }
    }
}

impl<'a, Message, R> From<Tick<Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(tick: Tick<Message>) -> Self {
        tick.stop().into()
    }
}

/// A mark and its words, both to be clicked.
pub(super) fn pressed<'a, Message, R>(
    mark: Element<'a, Message, R>,
    words: Marked,
    density: Density,
    on_press: Option<Message>,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    let words = Row::new()
        .push(mark)
        .push(Label::new(words).wrap(Alignment::Default))
        .spacing(space::SMALL)
        .align_y(iced_core::Alignment::Center);
    let face = Row::new()
        .push(strut(density.control()))
        .push(words)
        .align_y(iced_core::Alignment::Center);
    // no-keyboard: a tick is one stop, and so is a whole group of radio buttons
    iced_widget::button(face)
        .padding(0)
        .style(plain)
        .on_press_maybe(on_press)
        .into()
}

/// The colours of a mark.
pub(super) struct Paint {
    pub fill: Option<Rgb>,
    /// What lies on it.
    pub ink: Rgb,
    /// A disabled one has dots there.
    pub edge: Option<Rgb>,
}

impl Paint {
    pub fn of(colors: &Colors, on: bool, disabled: bool) -> Self {
        let (fill, ink, edge) = if disabled {
            (None, colors.get(Role::TextMuted), None)
        } else if on {
            let accent = colors.get(Role::Accent);
            // The accent itself may be hard to see on the ground.
            (Some(accent), accent.on(), Some(colors.accent_text()))
        } else {
            let edge = colors.field_border();
            (Some(colors.get(Role::Surface)), edge, Some(edge))
        };
        Self { fill, ink, edge }
    }

    pub fn style(&self, radius: f32) -> Style {
        let edge = border::rounded(radius);
        Style {
            text_color: Some(self.ink.into()),
            background: self.fill.map(|fill| Color::from(fill).into()),
            border: self
                .edge
                .map_or(edge, |color| edge.color(Color::from(color)).width(1)),
            ..Style::default()
        }
    }
}

/// A part of a mark in the colour of its ink.
pub(super) fn spot<'a, Message, R>(
    (width, height): (f32, f32),
    on: bool,
    disabled: bool,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    container(Space::new().width(width).height(height))
        .style(move |theme| {
            let ink = Paint::of(&Colors::of(theme), on, disabled).ink;
            container::background(Color::from(ink)).border(border::rounded(height / 2.0))
        })
        .into()
}

fn square<'a, Message, R>(check: Check, disabled: bool) -> Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    let on = check != Check::Off;
    let sign: Option<Element<'a, Message, R>> = match check {
        Check::Off => None,
        Check::On => Some(icon::icon(Icon::Confirm, MARK - 4.0).into()),
        Check::Mixed => Some(spot((8.0, 2.0), on, disabled)),
    };
    let square = container(sign)
        .center(MARK)
        .style(move |theme| Paint::of(&Colors::of(theme), on, disabled).style(RADIUS));
    dotted_if(disabled, RADIUS, square)
}

/// The knob is on the right while it is on.
fn track<'a, Message, R>(on: bool, disabled: bool) -> Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    let track = container(spot((10.0, 10.0), on, disabled))
        .padding([0, 3])
        .style(move |theme| Paint::of(&Colors::of(theme), on, disabled).style(MARK / 2.0));
    let width = Length::Fixed(MARK * 2.0);
    let track = if on {
        track.align_right(width)
    } else {
        track.align_left(width)
    };
    dotted_if(disabled, MARK / 2.0, track.center_y(MARK))
}

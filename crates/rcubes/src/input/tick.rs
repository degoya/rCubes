//! What is on or off: a checkbox and a switch.

use iced_core::text::{Alignment, LineHeight, Renderer, Shaping, Wrapping};
use iced_core::{Color, Font, Length, Theme, border};
use iced_widget::checkbox::{Icon as Sign, Status as Boxed};
use iced_widget::container::Style;
use iced_widget::toggler::Status as Switched;
use iced_widget::{Row, Space, container};

use super::button::plain;
use super::dots::dotted_if;
use super::strut;
use super::whole::{Ink, Whole};
use crate::Element;
use crate::access;
use crate::focus::{Label, Marked, Stop};
use crate::icon::{self, Icon};
use crate::look;
use crate::theme::{Colors, Density, RADIUS, Rgb, Role, space};

/// The height of a box, a circle and a switch.
pub(crate) const MARK: f32 = 16.0;

/// In a box with a look of its own that is only partly on.
const DASH: char = '\u{2013}';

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
    look: Option<look::Tick>,
    name: Option<String>,
    width: Length,
    /// Its words stand elsewhere.
    alone: bool,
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
        look: None,
        name: None,
        width: Length::Shrink,
        alone: false,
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

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Tick) -> Self {
        self.look = Some(look);
        self
    }

    /// Its name for whoever cannot see it, instead of its words: for a box without words, such as
    /// one in a row of a list. Nobody sees the name here, and a letter for Alt comes from the words
    /// alone.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// How wide it is, else as its words. A click counts on all of it.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Shows only the mark. Its words are still said to whoever cannot see it, and what stands beside it has to
    /// show the same, such as the title of a [`card`](crate::layout::card) with the switch in its head.
    #[must_use]
    pub fn bare(mut self) -> Self {
        self.alone = true;
        self
    }

    /// Only the mark, because its words stand in the row that it belongs to. Gives them, and what a click on
    /// them does.
    pub(crate) fn alone(&mut self) -> (Marked, Option<Message>)
    where
        Message: Clone,
    {
        self.alone = true;
        (self.words.clone(), self.on_toggle.clone())
    }

    /// The control as a stop, for what else there is to say, such as an id or a description.
    pub fn stop<'a, R>(self) -> Stop<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let disabled = self.on_toggle.is_none();
        let on = self.check == Check::On;
        let letter = self.words.letter;
        let name = self.name.unwrap_or_else(|| self.words.text.clone());
        let focus = self.look.as_ref().map(|look| look.focus);
        let words = if self.alone {
            Marked::from("")
        } else {
            self.words
        };
        let face = if let Some(look) = self.look {
            painted(
                look,
                words,
                (self.check, self.is_switch),
                self.width,
                &self.on_toggle,
            )
        } else {
            let mark = if self.is_switch {
                track(on, disabled)
            } else {
                square(self.check, disabled)
            };
            pressed(
                mark,
                (!self.alone).then(|| Label::new(words)),
                (self.density, self.width),
                self.on_toggle.clone(),
            )
        };
        let stop = Stop::toggle(face, name, self.on_toggle)
            .letter(letter)
            .look(focus.unwrap_or_default());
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

/// iced's own control with the look of a program. The words act like the box: when the button goes
/// down.
fn painted<'a, Message, R>(
    look: look::Tick,
    words: Marked,
    (check, is_switch): (Check, bool),
    width: Length,
    on_toggle: &Option<Message>,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    let look::Tick {
        checkbox,
        switch,
        size,
        gap,
        text,
        font,
        letters,
        breaks,
        partly,
        tells_all,
        ..
    } = look;
    let on = check != Check::Off;
    let toggle = |message: Message| move |_| message.clone();
    let enabled = on_toggle.is_some();
    // no-keyboard: the stop goes round both
    let (mark, ink): (Element<'a, Message, R>, Ink) = if is_switch {
        let own = switch.clone();
        // no-keyboard: the same
        let mark = iced_widget::toggler(on)
            .size(size)
            .style(move |theme, status| switch.style(theme, status))
            .on_toggle_maybe(on_toggle.clone().map(toggle));
        let ink = move |theme: &Theme, over| {
            let status = match (enabled, over) {
                (false, _) => Switched::Disabled { is_toggled: on },
                (true, true) => Switched::Hovered { is_toggled: on },
                (true, false) => Switched::Active { is_toggled: on },
            };
            own.style(theme, status).text_color
        };
        (mark.into(), Box::new(ink))
    } else {
        let own = checkbox.clone();
        // no-keyboard: the same
        let mark = iced_widget::checkbox(on)
            .size(size)
            .style(move |theme, status| checkbox.style(theme, status))
            .on_toggle_maybe(on_toggle.clone().map(toggle));
        // iced knows only on and off. Another sign in the box makes the third.
        let mark = if check == Check::Mixed {
            mark.icon(Sign {
                font: partly.map_or(font.unwrap_or_default(), |glyph| glyph.font),
                code_point: partly.map_or(DASH, |glyph| glyph.code),
                size: None,
                line_height: LineHeight::default(),
                shaping: Shaping::Advanced,
            })
        } else {
            mark
        };
        let ink = move |theme: &Theme, over| {
            let status = match (enabled, over) {
                (false, _) => Boxed::Disabled { is_checked: on },
                (true, true) => Boxed::Hovered { is_checked: on },
                (true, false) => Boxed::Active { is_checked: on },
            };
            own.style(theme, status).text_color
        };
        (mark.into(), Box::new(ink))
    };
    if words.text.is_empty() && width == Length::Shrink {
        return mark;
    }
    let told = (tells_all && !words.text.is_empty()).then(|| words.text.clone());
    let label = (!words.text.is_empty()).then(|| {
        let label = Label::new(words).font(font).underlined(letters);
        let label = match text {
            Some(size) => label.size(size),
            None => label,
        };
        let label = label.wrap(Alignment::Default).breaks(breaks);
        if breaks == Wrapping::None {
            Element::from(container(label).clip(true))
        } else {
            label.into()
        }
    });
    let content = Row::new()
        .width(width)
        .push(mark)
        .push(label)
        .spacing(gap)
        .align_y(iced_core::Alignment::Center);
    Whole { content, ink, told }.into()
}

/// A mark and its words, both to be clicked.
pub(super) fn pressed<'a, Message, R>(
    mark: Element<'a, Message, R>,
    words: Option<Label>,
    (density, width): (Density, Length),
    on_press: Option<Message>,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    let words = Row::new()
        .push(mark)
        .push(words.map(|words| words.wrap(Alignment::Default)))
        .spacing(space::SMALL)
        .align_y(iced_core::Alignment::Center);
    let face = Row::new()
        .push(strut(density.control()))
        .push(words)
        .align_y(iced_core::Alignment::Center);
    // no-keyboard: a tick is one stop, and so is a whole group of radio buttons
    iced_widget::button(face)
        .padding(0)
        .width(width)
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

/// The box of a checkbox alone, for what is a control itself. One with a look acts by itself when the
/// button goes down.
#[cfg(feature = "ribbon")]
pub(crate) fn tick_box<'a, Message, R>(
    look: Option<look::Tick>,
    on: bool,
    on_toggle: &Option<Message>,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    match look {
        Some(look) => painted(
            look,
            Marked::from(""),
            (on.into(), false),
            Length::Shrink,
            on_toggle,
        ),
        None => square(on.into(), on_toggle.is_none()),
    }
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

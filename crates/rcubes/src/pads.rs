//! A grid of large keys that act at once when they go down, for sounds, lights or scenes.

#[cfg(test)]
mod tests;

use iced_core::text::{self, Wrapping};
use iced_core::{Alignment, Color, Font, Length, border};
use iced_widget::{Column, Row, Space, Text, container};

use crate::Element;
use crate::float::Tooltip;
use crate::focus::{Stop, key};
use crate::input::{Hold, dotted_if, in_tools};
use crate::look::{self, PadStatus};
use crate::text::Size;
use crate::theme::{Colors, EDGE, RADIUS, Rgb, Role, space};

/// A pad is never less high.
const LEAST: f32 = 36.0;
/// The same for one with its number alone.
const LOW: f32 = 28.0;
/// Above and below the words.
const PAD: f32 = 4.0;

/// One key of a grid, made by [`pad`] or [`empty`].
#[derive(Debug, Clone)]
pub struct Pad {
    number: String,
    name: Option<String>,
    words: String,
    color: Option<Rgb>,
    /// Whether it is on, for one that can be.
    on: Option<bool>,
    tip: Option<String>,
    enabled: bool,
}

/// A key with something behind it. The number stands small above the name.
pub fn pad(number: impl Into<String>, name: impl Into<String>) -> Pad {
    Pad {
        name: Some(name.into()),
        ..empty(number, "")
    }
}

/// A key with nothing behind it yet. It is pressed like any other, to put something there. The words
/// say to a screen reader that it is empty.
pub fn empty(number: impl Into<String>, words: impl Into<String>) -> Pad {
    Pad {
        number: number.into(),
        name: None,
        words: words.into(),
        color: None,
        on: None,
        tip: None,
        enabled: true,
    }
}

impl Pad {
    /// Its colour, else the accent. It is moved towards black or white until it can be seen.
    #[must_use]
    pub fn color(mut self, color: Rgb) -> Self {
        self.color = Some(color);
        self
    }

    /// Whether what is behind it goes on. All of the pad has its colour then. Also with `false` a screen
    /// reader says so, so give it only to a pad that can be on.
    #[must_use]
    pub fn on(mut self, on: bool) -> Self {
        self.on = Some(on);
        self
    }

    /// Words in a hint at the pointer, such as the whole name of what is behind it.
    #[must_use]
    pub fn tip(mut self, words: impl Into<String>) -> Self {
        self.tip = Some(words.into());
        self
    }

    /// Whether it can be pressed.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// A grid of keys, made by [`pads`].
pub struct Pads<'a, Message> {
    label: String,
    columns: usize,
    pads: Vec<Pad>,
    height: f32,
    look: Option<look::Pads>,
    long: bool,
    shift: bool,
    on_hold: Option<Box<dyn Fn(usize, bool) -> Message + 'a>>,
    on_other: Option<Box<dyn Fn(usize) -> Message + 'a>>,
}

/// So many keys beside each other, all equally large, which fill the width there is. Nobody sees the
/// label. The keys are disabled until [`Pads::on_hold`] gives them a message.
///
/// The grid is one stop for Tab. The arrows go from key to key, Space and Enter hold one.
pub fn pads<'a, Message>(
    label: impl Into<String>,
    columns: usize,
    pads: impl IntoIterator<Item = Pad>,
) -> Pads<'a, Message> {
    Pads {
        label: label.into(),
        columns: columns.max(1),
        pads: pads.into_iter().collect(),
        height: 56.0,
        look: None,
        long: false,
        shift: true,
        on_hold: None,
        on_other: None,
    }
}

impl<'a, Message> Pads<'a, Message> {
    /// How high a key is, else 56, and never below 36, or 28 when only its
    /// [number](look::Pads::number) shows.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Draws them as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Pads) -> Self {
        self.look = Some(look);
        self
    }

    /// What is sent with the place of a key in the list, `true` at once when it goes down and
    /// `false` when it comes up, as with [`hold`](crate::input::hold). Several fingers hold several.
    #[must_use]
    pub fn on_hold(mut self, on_hold: impl Fn(usize, bool) -> Message + 'a) -> Self {
        self.on_hold = Some(Box::new(on_hold));
        self
    }

    /// What else can be done with a key, such as to clear it or to open a menu: with the right
    /// button, with Shift and a click, and with the keys Delete and Menu. It does not go down then.
    #[must_use]
    pub fn on_other(mut self, on_other: impl Fn(usize) -> Message + 'a) -> Self {
        self.on_other = Some(Box::new(on_other));
        self
    }

    /// Shift and a click hold a key like a click alone, and do not send the message of
    /// [`Pads::on_other`]. The other ways to it stay.
    #[must_use]
    pub fn shift_holds(mut self) -> Self {
        self.shift = false;
        self
    }

    /// To hold a key for more than half a second sends the message of [`Pads::on_other`], too, for
    /// screens to touch. The key is down meanwhile, so only where a long hold means nothing else.
    #[must_use]
    pub fn long_hold(mut self) -> Self {
        self.long = true;
        self
    }
}

impl<'a, Message, R> From<Pads<'a, Message>> for Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(pads: Pads<'a, Message>) -> Self {
        let Pads {
            label,
            columns,
            pads,
            height,
            look,
            long,
            shift,
            on_hold,
            on_other,
        } = pads;
        let font = look.as_ref().and_then(|look| look.font);
        let spacing = look.as_ref().map_or(space::SMALL, |look| look.spacing);
        let large = look.as_ref().and_then(|look| look.number);
        let height = height.max(if large.is_some() { LOW } else { LEAST });
        let (on_hold, on_other) = (
            on_hold.map(std::rc::Rc::new),
            on_other.map(std::rc::Rc::new),
        );
        let missing = pads.len().next_multiple_of(columns) - pads.len();
        let keys = pads.into_iter().enumerate().map(|(nth, pad)| {
            let enabled = pad.enabled && on_hold.is_some();
            let (hold, other) = (on_hold.clone(), on_other.clone());
            let Pad {
                number,
                name,
                words,
                color,
                on,
                tip,
                ..
            } = pad;
            let said = match &name {
                Some(name) => format!("{number} {name}"),
                None => number.clone(),
            };
            let filled = name.is_some();
            let face = match large {
                Some(size) => alone(number, size, font, height),
                None => face(number, name, font, height),
            };
            let mut stop = Stop::button(face, &said, enabled.then_some(()));
            if let Some(look) = &look {
                stop = stop.look(look.focus);
            }
            if let Some(on) = on {
                stop = stop.checked(on);
            }
            if !words.is_empty() {
                stop = stop.value(words);
            }
            let own = look.as_ref().map(|look| look.paint.clone());
            let usual = own.is_none();
            let key = Element::new(Hold {
                content: stop.into(),
                who: key((nth, &said)),
                enabled,
                on_hold: Box::new(move |down| match &hold {
                    Some(hold) => hold(nth, down),
                    None => unreachable!("it is disabled"),
                }),
                on_other: other.map(|other| {
                    let other: Box<dyn Fn() -> Message + 'a> = Box::new(move || other(nth));
                    other
                }),
                long,
                shift,
                frame: Some(Box::new(move |theme, held, over| {
                    let status = PadStatus {
                        color,
                        filled,
                        on: on == Some(true),
                        held,
                        hovered: over,
                        disabled: !enabled,
                    };
                    match &own {
                        Some(own) => own.style(theme, status),
                        None => usually(&Colors::of(theme), status),
                    }
                })),
            });
            let key = dotted_if(!enabled && usual, RADIUS, key);
            // Also without words, or a hint that comes or goes would let go of a pad that is held.
            Tooltip::new(key, tip.unwrap_or_default()).into()
        });
        // The last line has as many places as the others.
        let rest = (0..missing).map(|_| Space::new().width(Length::Fill).into());
        let mut keys = keys.chain(rest);
        let mut lines = Column::new().spacing(spacing);
        loop {
            let line: Vec<_> = keys.by_ref().take(columns).collect();
            if line.is_empty() {
                break;
            }
            lines = lines.push(Row::with_children(line).spacing(spacing));
        }
        in_tools(lines, label)
    }
}

fn face<'a, R>(
    number: String,
    name: Option<String>,
    font: Option<Font>,
    height: f32,
) -> Element<'a, (), R>
where
    R: text::Renderer<Font = Font> + 'a,
{
    let number = Text::new(number)
        .size(Size::Note.of(iced_core::Pixels(16.0)))
        .font_maybe(font)
        .wrapping(Wrapping::None);
    let name = name.map(|name| Text::new(name).font_maybe(font).wrapping(Wrapping::None));
    container(Column::new().push(number).push(name))
        .padding([PAD, space::SMALL])
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .height(height)
        .clip(true)
        .into()
}

/// The number alone, in the middle.
fn alone<'a, R>(number: String, size: f32, font: Option<Font>, height: f32) -> Element<'a, (), R>
where
    R: text::Renderer<Font = Font> + 'a,
{
    let number = Text::new(number)
        .size(size)
        .font_maybe(font)
        .wrapping(Wrapping::None);
    container(number)
        .center_x(Length::Fill)
        .center_y(height)
        .clip(true)
        .into()
}

/// How `rcubes` paints a pad.
fn usually(colors: &Colors, status: PadStatus) -> container::Style {
    let PadStatus {
        color,
        filled,
        on,
        held,
        hovered,
        disabled,
    } = status;
    let ground = colors.get(Role::Background);
    let own = color.unwrap_or(colors.get(Role::Accent));
    let own = own.readable(&[ground, colors.get(Role::Surface)], EDGE);
    let text = colors.get(Role::Text);
    let (back, ink) = if disabled {
        return container::Style::default().color(Color::from(colors.get(Role::TextMuted)));
    } else if on {
        (own, own.on())
    } else if held {
        (colors.get(Role::Selection), text)
    } else if filled {
        (colors.get(Role::Surface), text)
    } else {
        (ground, text)
    };
    let edge = match (held, hovered) {
        (true, _) => text,
        (false, true) => colors.accent_text(),
        _ if filled => own,
        _ => colors.field_border(),
    };
    let wide = if held || filled { 2.0 } else { 1.0 };
    let edge = border::rounded(RADIUS).width(wide).color(Color::from(edge));
    container::background(Color::from(back))
        .color(Color::from(ink))
        .border(edge)
}

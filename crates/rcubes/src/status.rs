//! How things stand: one state with its sign, and the line at the bottom of a window.
//!
//! ```
//! # use rcubes::{Element, input, notice::Kind, status::{state, status_bar}};
//! # #[derive(Clone)] enum Message { Tasks }
//! # fn view<'a>() -> Element<'a, Message> {
//! let tasks = input::button("2 tasks", Some(Message::Tasks)).kind(input::Kind::Quiet);
//! status_bar("Status", state(Kind::Success, "All is saved")).part(tasks).into()
//! # }
//! ```

use iced_core::layout::Limits;
use iced_core::text::Renderer;
use iced_core::{Alignment, Font, Length, Point, Size, Theme, border};
use iced_widget::{Row, Space, container};

use crate::Element;
use crate::access::Role;
use crate::float::Tooltip;
use crate::icon;
use crate::input::in_tools;
use crate::layout::{Lay, Placed};
use crate::look;
use crate::notice::{Kind, said};
use crate::text::shortened;
use crate::theme::space;

/// Words with less room than this get a line of their own.
const LEAST: f32 = 120.0;

/// Words about how something stands, with a sign before them. Made by [`state`], or from words alone.
#[derive(Debug, Clone)]
pub struct Sign {
    words: String,
    kind: Option<Kind>,
    dot: bool,
    look: Option<look::Sign>,
}

/// Words with the icon of their kind before them. The words have to say all of it: "Not connected", never
/// "Connection". They stay on one line, and the pointer finds them whole when they are shortened.
pub fn state(kind: Kind, words: impl Into<String>) -> Sign {
    Sign {
        kind: Some(kind),
        ..Sign::from(words.into())
    }
}

impl From<String> for Sign {
    fn from(words: String) -> Self {
        Self {
            words,
            kind: None,
            dot: false,
            look: None,
        }
    }
}

impl From<&str> for Sign {
    fn from(words: &str) -> Self {
        words.to_owned().into()
    }
}

impl Sign {
    /// Room for the sign and for the ellipsis of its words.
    fn least(&self) -> f32 {
        let look = self.look.clone().unwrap_or_default();
        let sign = if self.dot { look.dot } else { look.icon.0 };
        let sign = self.kind.map_or(0.0, |_| sign + look.gap);
        sign + look.text.map_or(16.0, |size| size.0)
    }

    /// A dot instead of the icon. All dots have one shape, so only the words tell them apart for many
    /// people.
    #[must_use]
    pub fn dot(mut self) -> Self {
        self.dot = true;
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Sign) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<Sign> for Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(sign: Sign) -> Self {
        let Sign {
            words,
            kind,
            dot,
            look,
        } = sign;
        let look = look.unwrap_or_default();
        let paint = look.paint.clone();
        let before = kind.map(|kind| -> Element<'a, Message, R> {
            let color = move |theme: &Theme| paint.style(theme, Some(kind)).sign;
            if !dot {
                let sign = icon::icon(kind.icon(), look.icon);
                return sign
                    .style(move |theme: &Theme| iced_widget::text::Style {
                        color: Some(color(theme)),
                    })
                    .into();
            }
            let dot = container(Space::new()).width(look.dot).height(look.dot);
            let round = border::rounded(look.dot / 2.0);
            dot.style(move |theme| container::background(color(theme)).border(round))
                .into()
        });
        let paint = look.paint.clone();
        let line = shortened(words.clone()).shaping(look.shaping);
        let line = line.style(move |theme| iced_widget::text::Style {
            color: paint.style(theme, kind).words,
        });
        let line = match look.text {
            Some(size) => line.points(size),
            None => line.size(crate::text::Size::Note),
        };
        let line = match look.font {
            Some(font) => line.font(font),
            None => line,
        };
        let face = Row::new().push(before).push(line).spacing(look.gap);
        let face = Tooltip::whole(face.align_y(Alignment::Center)).above();
        said(face.look(look.tip), Role::Status, words, None, None)
    }
}

/// Where a part stands in the bar, in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum At {
    Before,
    Words,
    Beside,
    Middle,
    End,
}

/// The line at the bottom of a window, made by [`status_bar`].
pub struct StatusBar<'a, Message, Renderer = iced_widget::Renderer> {
    label: String,
    sign: Sign,
    parts: Vec<(At, Element<'a, Message, Renderer>)>,
    one_line: bool,
    look: Option<look::StatusBar>,
}

/// How things stand, in one line at the bottom of a window. The words take what the other parts leave and
/// are shortened there. Where that is next to nothing they get a line of their own and the parts go below
/// it, in as many lines as they need.
///
/// All parts that can be pressed are one stop for Tab together, and the arrows, Home and End lead from one
/// to the next.
///
/// Nobody sees the label. It names the bar for whoever cannot see it.
pub fn status_bar<'a, Message, Renderer>(
    label: impl Into<String>,
    sign: impl Into<Sign>,
) -> StatusBar<'a, Message, Renderer> {
    StatusBar {
        label: label.into(),
        sign: sign.into(),
        parts: Vec::new(),
        one_line: false,
        look: None,
    }
}

impl<'a, Message, Renderer> StatusBar<'a, Message, Renderer> {
    fn with(mut self, at: At, part: impl Into<Element<'a, Message, Renderer>>) -> Self {
        self.parts.push((at, part.into()));
        self
    }

    /// Stands at the right, behind the parts that are there already: a button, a small group of them, a
    /// number. Nothing of it is ever cut.
    #[must_use]
    pub fn part(self, part: impl Into<Element<'a, Message, Renderer>>) -> Self {
        self.with(At::End, part)
    }

    /// Stands at the left, before the words.
    #[must_use]
    pub fn before(self, part: impl Into<Element<'a, Message, Renderer>>) -> Self {
        self.with(At::Before, part)
    }

    /// Stands right behind the words, wherever they end.
    #[must_use]
    pub fn beside(self, part: impl Into<Element<'a, Message, Renderer>>) -> Self {
        self.with(At::Beside, part)
    }

    /// Stands in the middle, between equal room at both sides, and nothing of it is ever cut. The words
    /// end before it. With less room they are shortened first, then it moves to where there is some, and
    /// in the end it goes below the words with the other parts.
    #[must_use]
    pub fn middle(self, part: impl Into<Element<'a, Message, Renderer>>) -> Self {
        self.with(At::Middle, part)
    }

    /// Never gets a second line. The words are shortened however little is left for them, down to their
    /// sign and the ellipsis. Where even that has no room beside the other parts, the last of these are
    /// left out, whole.
    #[must_use]
    pub fn one_line(mut self) -> Self {
        self.one_line = true;
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::StatusBar) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<StatusBar<'a, Message, R>> for Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(bar: StatusBar<'a, Message, R>) -> Self {
        let StatusBar {
            label,
            mut sign,
            mut parts,
            one_line,
            look,
        } = bar;
        let look = look.unwrap_or_default();
        sign.look.get_or_insert(look.sign);
        let least = one_line.then(|| sign.least());
        parts.push((At::Words, sign.into()));
        parts.sort_by_key(|(at, _)| *at);
        let (at, parts): (Vec<_>, Vec<_>) = parts.into_iter().unzip();
        // Each kind of part keeps what it had when one of another kind comes or goes.
        let mut nth = [0_u64; 5];
        let keys = at.iter().map(|at| {
            let nth = &mut nth[*at as usize];
            *nth += 5;
            *nth + *at as u64
        });
        let keys = keys.collect();
        let spacing = look.spacing;
        let line = Element::new(Placed {
            parts,
            place: Box::new(move |lay, room| place(lay, room.width, &at, spacing, least)),
            keys,
            row: false,
            width: Length::Fill,
        });
        let ground = look.ground;
        let line = container(line).padding(look.padding).width(Length::Fill);
        // Whatever is lower than that stands in the middle of it.
        let least = look.height.map(|height| Space::new().height(height));
        let line = Row::new().push(line).push(least).align_y(Alignment::Center);
        let line = container(line).style(move |theme| ground.style(theme, ()));
        in_tools(line, label)
    }
}

/// All in one line, or the words above the others. With `least` it is always one line, and this is what
/// the words keep.
fn place(
    lay: Lay<'_>,
    width: f32,
    at: &[At],
    spacing: f32,
    least: Option<f32>,
) -> (Size, Vec<Point>) {
    let up_to = |width: f32| Limits::new(Size::ZERO, Size::new(width.max(0.0), f32::INFINITY));
    let words = at.iter().position(|at| *at == At::Words).unwrap_or(0);
    let from = |here: At| at.iter().position(|at| *at >= here).unwrap_or(at.len());
    let (centre, ends) = (from(At::Middle), from(At::End));
    let mut sizes: Vec<_> = (0..at.len()).map(|at| lay(at, up_to(width))).collect();
    let wide = |sizes: &[Size]| sizes.iter().map(|size| size.width + spacing).sum::<f32>();
    // So many are there, and the words.
    let mut there = at.len();
    if let Some(least) = least {
        let words_least = sizes[words].width.min(least);
        while there > 0 && wide(&sizes) - spacing - sizes[words].width + words_least > width {
            there -= 1;
            if there != words {
                let gone = lay(there, Limits::new(Size::ZERO, Size::ZERO));
                // Nor is there a distance to it.
                sizes[there] = Size::new(gone.width - spacing, gone.height);
            }
        }
    }
    // Up to here go the words and what is beside them.
    let mut side = width - wide(&sizes[centre..]);
    let others = wide(&sizes[..centre]) - sizes[words].width - spacing;
    if centre < ends.min(there) {
        // Both sides have the same room, unless one needs more.
        let half = (width - wide(&sizes[centre..ends]) - spacing) / 2.0;
        side = half.max(others + sizes[words].width.min(LEAST)).min(side);
    }
    let left = side - others;
    if sizes[words].width > left && (least.is_some() || left >= LEAST) {
        sizes[words] = lay(words, up_to(left));
    }
    let mut places = vec![Point::ORIGIN; at.len()];
    let mut line = |ones: &[usize], x: f32, y: f32, sizes: &[Size]| {
        let high = ones
            .iter()
            .map(|one| sizes[*one].height)
            .fold(0.0, f32::max);
        let mut x = x;
        for one in ones {
            places[*one] = Point::new(x, y + (high - sizes[*one].height) / 2.0);
            x += sizes[*one].width + spacing;
        }
        high
    };
    // Less than that is only rounding.
    if least.is_some() || sizes[words].width <= left + 0.01 {
        let end = width - (wide(&sizes[ends..]) - spacing).max(0.0);
        let all = sizes.iter().map(|size| size.height).fold(0.0, f32::max);
        let first: Vec<_> = (0..centre).collect();
        let mids: Vec<_> = (centre..ends).collect();
        let last: Vec<_> = (ends..at.len()).collect();
        let middle = |ones: &[usize]| {
            let high = ones
                .iter()
                .map(|one| sizes[*one].height)
                .fold(0.0, f32::max);
            (all - high) / 2.0
        };
        line(&first, 0.0, middle(&first), &sizes);
        line(&mids, side + spacing, middle(&mids), &sizes);
        line(&last, end, middle(&last), &sizes);
        return (Size::new(width, all), places);
    }
    let mut y = line(&[words], 0.0, 0.0, &sizes);
    let mut row: Vec<usize> = Vec::new();
    let mut used = 0.0;
    for one in (0..at.len()).filter(|one| *one != words) {
        if !row.is_empty() && used + sizes[one].width > width {
            y += space::TINY + line(&row, 0.0, y + space::TINY, &sizes);
            (row, used) = (Vec::new(), 0.0);
        }
        used += sizes[one].width + spacing;
        row.push(one);
    }
    if !row.is_empty() {
        y += space::TINY + line(&row, 0.0, y + space::TINY, &sizes);
    }
    (Size::new(width, y), places)
}

#[cfg(test)]
mod tests;

//! Something small below something large, and a label before its value.

use iced_core::layout::Limits;
use iced_core::{Color, Length, Point, Size, Theme};
use iced_widget::{container, space};

use super::placed::{Lay, Placed};
use crate::Element;
use crate::theme::{Colors, Role};

/// The most that the part below takes, in dots and of the whole height.
const MOST: (f32, f32) = (288.0, 1.0 / 3.0);
/// How thick the line between them is.
const LINE: f32 = 1.0;

/// Puts `below` under the `content`, with a line between them, such as facts under the picture that they
/// are about ([`Sections::facts`](crate::sections::Sections::facts)). It is as high as it wants, but never
/// more than a third of the room and never more than 288, and has to scroll by itself. Its room has whole
/// dots. The content gets the
/// rest, all of it without `below`, and keeps its state when that comes and goes.
pub fn beneath<'a, Message, R>(
    content: impl Into<Element<'a, Message, R>>,
    below: Option<Element<'a, Message, R>>,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    beneath_line(content, below, |theme| {
        Colors::of(theme).get(Role::Border).into()
    })
}

/// [`beneath`] with a line in a colour of the program.
pub fn beneath_line<'a, Message, R>(
    content: impl Into<Element<'a, Message, R>>,
    below: Option<Element<'a, Message, R>>,
    color: impl Fn(&Theme) -> Color + 'a,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    let mut parts = vec![content.into()];
    if let Some(below) = below {
        let line = container(space())
            .width(Length::Fill)
            .height(LINE)
            .style(move |theme: &Theme| container::background(color(theme)));
        parts.extend([line.into(), below]);
    }
    let keys = (0..).take(parts.len()).collect();
    let all = Element::new(Placed {
        place: Box::new({
            let has_more = parts.len() > 1;
            move |lay, room| place(lay, room, has_more)
        }),
        parts,
        keys,
        row: false,
        width: Length::Fill,
    });
    container(all).height(Length::Fill).into()
}

/// A label so wide and a value behind it, which has the rest. In a narrow room both have half of it,
/// unless the label `stays` as it is.
pub(crate) fn beside<'a, Message, R>(
    label: Element<'a, Message, R>,
    value: Element<'a, Message, R>,
    (width, gap): (f32, f32),
    stays: bool,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    Element::new(Placed {
        parts: vec![label, value],
        place: Box::new(move |lay, room| {
            let most = if stays {
                room.width
            } else {
                (room.width - gap) / 2.0
            };
            let first = width.min(most).max(0.0);
            let second = (room.width - first - gap).max(0.0);
            let mut up_to = |at, width| {
                let most = Size::new(width, room.height);
                lay(at, Limits::new(Size::ZERO, most)).height
            };
            let height = up_to(0, first).max(up_to(1, second));
            let places = [0.0, first + gap].map(|x| Point::new(x, 0.0));
            (Size::new(room.width, height), places.into())
        }),
        keys: vec![0, 1],
        row: false,
        width: Length::Fill,
    })
}

fn place(lay: Lay<'_>, room: Size, has_more: bool) -> (Size, Vec<Point>) {
    let up_to = |height: f32| Limits::new(Size::ZERO, Size::new(room.width, height.max(0.0)));
    let (dots, share) = MOST;
    let low = if has_more {
        let most = dots.min(room.height * share).floor();
        // Whole dots, so that the line is sharp and nothing in the content lies between two of them.
        lay(2, up_to(most)).height.ceil()
    } else {
        0.0
    };
    // Nothing to say, so there is nothing to separate either.
    let line = if low > 0.0 {
        lay(1, up_to(LINE)).height
    } else {
        0.0
    };
    let high = (room.height - low - line).max(0.0);
    lay(0, up_to(high));
    let places = [0.0, high, high + line].map(|y| Point::new(0.0, y));
    (room, places.into())
}

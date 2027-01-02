//! The picture of a calendar before it is drawn: rectangles with words, worked out by plain functions
//! from the size there is, and what lies where. It knows no colours but what they are for, because the
//! theme is known only when it is drawn.

use iced_core::alignment::Horizontal;
use iced_core::{Font, Point, Rectangle};

use crate::date::Day;
use crate::theme::Rgb;

/// The colour of an event.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) enum Shade {
    /// That of the design.
    #[default]
    Usual,
    /// Its own, or that of its calendar.
    Own(Rgb),
    /// That of quiet words, for the time of somebody else.
    Quiet,
}

impl From<Option<Rgb>> for Shade {
    fn from(color: Option<Rgb>) -> Self {
        color.map_or(Self::Usual, Self::Own)
    }
}

/// What a colour is for. The look says which it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Tint {
    /// What everything lies on, where something has to be hidden again.
    Ground,
    /// Hours without work, and days of another month.
    Off,
    /// Lines, and those of a part of an hour.
    Line,
    Faint,
    Text,
    Quiet,
    /// Today, and the edge of what is written or taken.
    Accent,
    /// The place for something new, and a chosen row.
    Taken,
    /// Over the column of today.
    Today,
    /// The line of now, and its way over the other days.
    Now,
    NowFaint,
    /// The block of an event, its edge and its words.
    Fill(Shade),
    Edge(Shade),
    Ink(Shade),
}

/// What stands at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Spot {
    /// The hours of a day: how far down says which minute.
    Hours(Day),
    /// The hours of a day from left to right, from one minute to another.
    Along {
        day: Day,
        from: i32,
        to: i32,
    },
    /// The column of the calendar with this number, under what stands in it.
    Of(usize),
    /// A day as a whole.
    Day(Day),
    /// The event with this place in what is shown.
    Event(usize),
    /// Its upper or lower border, or the left and the right one in a plan, which drags its start or its end.
    Start(usize),
    End(usize),
    /// A day's name: it leads to the day.
    Name(Day),
    /// "3 more": all of the day's.
    Rest(Day),
}

impl Spot {
    /// The event that it is of.
    pub fn event(self) -> Option<usize> {
        match self {
            Self::Event(at) | Self::Start(at) | Self::End(at) => Some(at),
            _ => None,
        }
    }
}

/// A place under the pointer, and how far down in the day's hours it is, 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Hit {
    pub spot: Spot,
    /// The day below the event, when it stands on one.
    pub day: Option<Day>,
    pub down: f32,
    /// The calendar whose column it is, where each has its own.
    pub calendar: Option<usize>,
}

impl Hit {
    /// The minute of the day, down to a whole `step`.
    pub fn minute(&self, step: i32) -> i32 {
        let minute = (self.down.clamp(0.0, 1.0) * 1440.0) as i32;
        (minute / step * step).min(1440 - step)
    }

    /// Whether the pointer says something new here: another place, another calendar or
    /// another minute.
    pub fn differs(&self, now: &Self) -> bool {
        let place = |hit: &Self| (hit.spot, hit.day, hit.calendar, hit.minute(1));
        place(self) != place(now)
    }
}

/// With which letters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Face {
    Usual,
    Strong,
    Sign(Font),
}

/// How large, as the look or the program says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    Small,
    Text,
    Title,
}

/// What happens to words that have no room.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Room {
    /// One line that ends in an ellipsis.
    Line,
    /// Several lines, broken between words, as many as the place has room for.
    Lines,
    /// One line whose end stays in sight, where somebody writes.
    End,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Words {
    pub text: String,
    pub step: Step,
    pub face: Face,
    pub tint: Tint,
    pub align: Horizontal,
    pub room: Room,
    /// Where they stand instead when their own place is too short and this one is wider.
    pub beside: Option<Rectangle>,
}

impl Words {
    pub fn small(text: impl Into<String>, tint: Tint) -> Self {
        Self {
            text: text.into(),
            step: Step::Small,
            face: Face::Usual,
            tint,
            align: Horizontal::Left,
            room: Room::Line,
            beside: None,
        }
    }

    pub fn step(self, step: Step) -> Self {
        Self { step, ..self }
    }

    pub fn face(self, face: Face) -> Self {
        Self { face, ..self }
    }

    pub fn align(self, align: Horizontal) -> Self {
        Self { align, ..self }
    }

    pub fn room(self, room: Room) -> Self {
        Self { room, ..self }
    }
}

/// One rectangle of the picture.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Shape {
    pub at: Rectangle,
    pub fill: Option<Tint>,
    pub border: Option<(Tint, f32)>,
    pub radius: f32,
    /// In the rectangle's middle from top to bottom, or from its top in several lines.
    pub words: Option<Words>,
}

impl Shape {
    pub fn fill(at: Rectangle, tint: Tint) -> Self {
        Self {
            at,
            fill: Some(tint),
            border: None,
            radius: 0.0,
            words: None,
        }
    }

    pub fn words(at: Rectangle, words: Words) -> Self {
        Self {
            at,
            fill: None,
            border: None,
            radius: 0.0,
            words: Some(words),
        }
    }

    pub fn round(self, radius: f32) -> Self {
        Self { radius, ..self }
    }

    pub fn edged(self, tint: Tint, width: f32) -> Self {
        Self {
            border: Some((tint, width)),
            ..self
        }
    }
}

/// Its shapes, the later over the earlier, and what is where.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Scene {
    pub shapes: Vec<Shape>,
    pub spots: Vec<(Rectangle, Spot)>,
    /// The hours go from left to right.
    pub along: bool,
}

pub(super) fn rect(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle {
        x,
        y,
        width: width.max(0.0),
        height: height.max(0.0),
    }
}

impl Scene {
    pub fn push(&mut self, shape: Shape) {
        self.shapes.push(shape);
    }

    pub fn spot(&mut self, at: Rectangle, spot: Spot) {
        self.spots.push((at, spot));
    }

    /// What is at `point`, the uppermost.
    pub fn hit(&self, point: Point) -> Option<Hit> {
        let here = self.spots.iter().rev();
        let here: Vec<&(Rectangle, Spot)> = here.filter(|(at, _)| at.contains(point)).collect();
        let calendar = here.iter().find_map(|(_, spot)| match spot {
            Spot::Of(calendar) => Some(*calendar),
            _ => None,
        });
        let mut under = here.into_iter();
        let first = under.find(|(_, spot)| !matches!(spot, Spot::Of(_)))?;
        // The day an event stands on, for a drag that began on it.
        let day_of = |(at, spot): &(Rectangle, Spot)| match spot {
            Spot::Hours(day) => Some((*day, (point.y - at.y) / at.height.max(1.0))),
            Spot::Along { day, from, to } => {
                let share = (point.x - at.x) / at.width.max(1.0);
                let minute = *from as f32 + share * (to - from) as f32;
                Some((*day, minute / 1440.0))
            }
            Spot::Day(day) | Spot::Name(day) | Spot::Rest(day) => Some((*day, 0.0)),
            _ => None,
        };
        let below = std::iter::once(first).chain(under).find_map(day_of);
        Some(Hit {
            spot: first.1,
            day: below.map(|(day, _)| day),
            down: below.map_or(0.0, |(_, down)| down),
            calendar,
        })
    }

    /// Whether `x` lies right of all days (`true`) or left of them; `None` between.
    pub fn beyond(&self, x: f32) -> Option<bool> {
        let days = self.spots.iter();
        let days = days
            .filter(|(_, spot)| matches!(spot, Spot::Hours(_) | Spot::Along { .. } | Spot::Day(_)));
        let ends = days.fold(None, |ends: Option<(f32, f32)>, (at, _)| {
            let (from, to) = ends.unwrap_or((at.x, at.x + at.width));
            Some((from.min(at.x), to.max(at.x + at.width)))
        });
        let (from, to) = ends?;
        if x < from {
            Some(false)
        } else {
            (x > to).then_some(true)
        }
    }

    /// Where the first spot is that `is` says.
    pub fn place(&self, is: impl Fn(Spot) -> bool) -> Option<Rectangle> {
        let mut found = self.spots.iter().filter(|(_, spot)| is(*spot));
        found.next().map(|(at, _)| *at)
    }

    /// Where `spot` is in the column of a calendar.
    pub fn place_in(&self, spot: Spot, calendar: Option<usize>) -> Option<Rectangle> {
        let of = calendar.and_then(|at| self.place(|one| one == Spot::Of(at)));
        let is = |(at, one): &&(Rectangle, Spot)| {
            *one == spot && of.is_none_or(|of| of.contains(at.center()))
        };
        self.spots.iter().find(is).map(|(at, _)| *at)
    }
}

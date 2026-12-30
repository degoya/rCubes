//! Where everything lies.

use iced_core::{Point, Rectangle, Size};

use super::ruler::{self, APART};
use super::{End, View};

/// Between two tracks.
pub(super) const GAP: f32 = 3.0;
/// Points around an end of a block that hold it, and those that lie outside of it.
const GRIP: (f32, f32) = (7.0, 4.0);
/// The same for a finger.
const FINGER: (f32, f32) = (18.0, 10.0);
/// The marks of the ruler and their names. A program may have a strip above them.
const RULER: f32 = 22.0;
/// A switch beside the name of a track, and the bar beside the tracks.
pub(super) const SWITCH: f32 = 18.0;
pub(super) const BAR: f32 = 8.0;

/// What the look of a program says about the sizes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Sizes {
    /// Room above the marks of the ruler, for what the program draws there.
    pub strip: f32,
    /// How high a track with a share of 1 is at least and at most.
    pub row: (f32, f32),
}

/// Where everything lies in a timeline of a size and with a view. What a program draws itself asks it
/// for the places.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// The whole timeline.
    pub size: Size,
    /// What is in sight, scrolled only as far as there is something to see.
    pub view: View,
    /// The width of the column with the names, at the left.
    pub names: f32,
    /// The height of the ruler.
    pub ruler: f32,
    /// The height of each track.
    rows: Vec<f32>,
    /// The height of the part of the program below the tracks.
    foot: f32,
}

impl Plan {
    /// `shares` say how high each track is beside the others, `foot` is that of the part below.
    pub(super) fn new(size: Size, view: View, shares: &[f32], foot: f32, sizes: Sizes) -> Self {
        let names = match size.width {
            ..700.0 => 30.0,
            ..1000.0 => 166.0,
            _ => 196.0,
        };
        let ruler = sizes.strip + RULER;
        let gaps = GAP * shares.len() as f32;
        let all = shares.iter().sum::<f32>() + foot;
        let unit = (size.height - ruler - gaps) / all.max(f32::EPSILON);
        let unit = unit.min(sizes.row.1).max(sizes.row.0);
        let mut plan = Self {
            size,
            view,
            names,
            ruler,
            rows: shares.iter().map(|share| share * unit).collect(),
            foot: (unit * foot).min(size.height / 3.0),
        };
        plan.view.top = view.top.max(0.0).min(plan.beyond());
        plan
    }

    /// Whether the names have room for more than a letter.
    pub fn is_wide(&self) -> bool {
        self.names > 60.0
    }

    /// The width of the part with the blocks.
    pub fn width(&self) -> f32 {
        (self.size.width - self.names).max(1.0)
    }

    /// Where a place of the axis is seen, in points from the left.
    pub fn x(&self, at: f64) -> f32 {
        self.names + ((at - self.view.from) / self.view.span) as f32 * self.width()
    }

    /// The place of the axis at so many points from the left.
    pub fn at(&self, x: f32) -> f64 {
        self.view.from + self.far(x - self.names)
    }

    /// How much of the axis so many points are.
    pub fn far(&self, points: f32) -> f64 {
        f64::from(points) / f64::from(self.width()) * self.view.span
    }

    /// Where the tracks are seen, between the ruler and the part of the program below.
    pub fn field(&self) -> Rectangle {
        let height = (self.size.height - self.foot - self.ruler).max(0.0);
        let size = Size::new(self.width(), height);
        Rectangle::new(Point::new(self.names, self.ruler), size)
    }

    /// The part below the tracks that the program draws.
    pub fn foot(&self) -> Rectangle {
        let place = Point::new(self.names, self.size.height - self.foot);
        Rectangle::new(place, Size::new(self.width(), self.foot))
    }

    /// The tracks from top to bottom. Some may lie outside of the field.
    pub fn rows(&self) -> impl Iterator<Item = Rectangle> {
        let mut y = self.ruler - self.view.top;
        self.rows.iter().map(move |height| {
            let size = Size::new(self.width(), *height);
            let row = Rectangle::new(Point::new(self.names, y), size);
            y += height + GAP;
            row
        })
    }

    /// Points of the tracks that have no room.
    pub(super) fn beyond(&self) -> f32 {
        let all: f32 = self.rows.iter().map(|height| height + GAP).sum();
        // What is lost in rounding is nothing to scroll.
        let more = all - self.field().height;
        if more < 1.0 { 0.0 } else { more }
    }

    /// The part of the bar beside the tracks that stands for what is seen.
    pub(super) fn bar(&self) -> Option<Rectangle> {
        let (field, beyond) = (self.field(), self.beyond());
        if beyond <= 0.0 {
            return None;
        }
        let share = field.height / (field.height + beyond);
        let height = (field.height * share).max(16.0).min(field.height);
        let y = field.y + (field.height - height) * self.view.top / beyond;
        let place = Point::new(self.size.width - BAR, y);
        Some(Rectangle::new(place, Size::new(BAR, height)))
    }

    /// How far the tracks have to be scrolled to see one of them, no further than needed.
    pub(super) fn showing(&self, row: usize) -> f32 {
        let Some(row) = self.rows().nth(row) else {
            return self.view.top;
        };
        let field = self.field();
        let below = (row.y + row.height - field.y - field.height).max(0.0);
        let above = (field.y - row.y).max(0.0);
        (self.view.top + below - above).clamp(0.0, self.beyond())
    }

    /// The track at this height, also beside the blocks. A gap belongs to the one above it.
    pub fn row_at(&self, y: f32) -> Option<usize> {
        let field = self.field();
        let is_in = y >= field.y && y < field.y + field.height;
        let mut rows = self.rows();
        is_in
            .then(|| rows.position(|row| y < row.y + row.height + GAP))
            .flatten()
    }

    /// The places of so many switches beside a name. With little room there are none.
    pub(super) fn switches(&self, row: Rectangle, count: usize) -> Vec<Rectangle> {
        let y = row.center_y() - SWITCH / 2.0;
        let count = if self.is_wide() { count } else { 0 };
        let place = |i: usize| Point::new(self.names - (SWITCH + 3.0) * i as f32 - 3.0, y);
        let places = (1..=count).rev().map(place);
        places
            .map(|place| Rectangle::new(place, Size::new(SWITCH, SWITCH)))
            .collect()
    }

    /// The place of a block in a row, from one place of the axis to another.
    pub(super) fn block(&self, row: Rectangle, from: f64, to: f64) -> Rectangle {
        let (from, to) = (self.x(from), self.x(to));
        Rectangle {
            x: from,
            width: (to - from).max(2.0),
            ..row
        }
    }

    /// The marks of the ruler: the distance of two names, and its parts.
    pub(super) fn steps(&self, usual: &[(f64, u32)], step: f64) -> (f64, u32) {
        ruler::steps(usual, self.far(APART), step)
    }
}

/// Whether a point is on a block or beside it, and which end it holds. A narrow block can still be
/// moved, and its ends reach a little outside.
pub(super) fn grip(place: Rectangle, x: f32, finger: bool) -> Option<(bool, Option<End>)> {
    let (most, outside) = if finger { FINGER } else { GRIP };
    let inside = most.min(place.width / 4.0);
    let (left, right) = (x - place.x, place.x + place.width - x);
    let end = if (-outside..inside).contains(&left) {
        Some(End::Start)
    } else if (-outside..inside).contains(&right) {
        Some(End::End)
    } else {
        None
    };
    let within = left >= 0.0 && right > 0.0;
    (within || end.is_some()).then_some((within, end))
}

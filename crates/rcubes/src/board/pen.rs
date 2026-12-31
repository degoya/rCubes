//! What somebody draws with the pointer.

use iced_core::{Point, Rectangle, Size};

use super::view;

/// The way that the pointer went over the board while it drew.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Drawn {
    /// Each point on the way, in the numbers of the board. A click has only one.
    pub points: Vec<Point>,
    /// Shift is held: a box is to be a square, and a line goes straight or at half a right angle.
    pub is_even: bool,
    /// Nobody dragged: Enter was pressed, and the points are those of a small box in the middle of
    /// what is in sight.
    pub by_key: bool,
}

impl Drawn {
    pub(super) fn new(at: Point, is_even: bool) -> Self {
        Self {
            points: vec![at],
            is_even,
            by_key: false,
        }
    }

    /// Where it began, and where it is now.
    pub fn ends(&self) -> [Point; 2] {
        let first = self.points.first().copied().unwrap_or(Point::ORIGIN);
        let last = self.points.last().copied().unwrap_or(first);
        if !self.is_even {
            return [first, last];
        }
        let way = last - first;
        let step = std::f32::consts::FRAC_PI_4;
        let angle = (way.y.atan2(way.x) / step).round() * step;
        let long = way.x * angle.cos() + way.y * angle.sin();
        // No hair beside the axis.
        let near = |by: f32| if by.abs() < 1e-3 { 0.0 } else { by };
        let last = Point::new(
            first.x + near(long * angle.cos()),
            first.y + near(long * angle.sin()),
        );
        [first, last]
    }

    /// The box between where it began and where it is now.
    pub fn place(&self) -> Rectangle {
        let ends = Self {
            is_even: false,
            ..self.clone()
        };
        let [first, last] = ends.ends();
        if !self.is_even {
            return view::spanned(&[first, last]);
        }
        let way = last - first;
        let long = way.x.abs().max(way.y.abs());
        let corner = Point::new(
            if way.x < 0.0 { first.x - long } else { first.x },
            if way.y < 0.0 { first.y - long } else { first.y },
        );
        Rectangle::new(corner, Size::new(long, long))
    }

    /// It was only a click.
    pub fn is_click(&self) -> bool {
        self.points.len() < 2
    }
}

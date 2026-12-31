//! What is in sight of a board.

use iced_core::{Point, Rectangle, Size, Vector};

use super::Item;

/// So much of all items stays in sight, in points.
const STAYS: f32 = 48.0;
/// The room around what is to be seen as a whole.
const ROOM: f32 = 36.0;

/// What is in sight. The program keeps it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum View {
    /// This point of the board is in the middle, and one of its points is so large.
    At {
        /// The point in the middle.
        middle: Point,
        /// How large: 1 is 100 percent.
        zoom: f32,
    },
    /// This area as a whole. The board answers with an [`Event::View`](super::Event::View) that says
    /// what came of it.
    Fit(Rectangle),
    /// This area from its upper edge on. The board answers here, too.
    Top {
        /// Where it begins, and how wide it is.
        area: Rectangle,
        /// How large, else as wide as there is room.
        zoom: Option<f32>,
    },
}

impl View {
    /// The beginning of the board at 100 percent.
    pub const START: Self = Self::At {
        middle: Point::ORIGIN,
        zoom: 1.0,
    };

    /// How large it is, when that is known already.
    pub fn zoom(self) -> Option<f32> {
        match self {
            Self::At { zoom, .. } => Some(zoom),
            Self::Fit(_) => None,
            Self::Top { zoom, .. } => zoom,
        }
    }

    /// As large as this, with the same middle. A [`View::Fit`] whose answer is still under way stays
    /// as it is.
    #[must_use]
    pub fn at_zoom(self, zoom: f32) -> Self {
        match self {
            Self::At { middle, .. } => Self::At { middle, zoom },
            Self::Fit(_) => self,
            Self::Top { area, .. } => Self::Top {
                area,
                zoom: Some(zoom),
            },
        }
    }

    /// `by` over 1 comes closer. The middle stays.
    #[must_use]
    pub fn zoomed(self, by: f32) -> Self {
        self.zoom().map_or(self, |zoom| self.at_zoom(zoom * by))
    }
}

/// The area that holds all these places, for [`View::Fit`].
pub fn around(places: impl IntoIterator<Item = Rectangle>) -> Option<Rectangle> {
    let places = places.into_iter().filter(|place| is_sane(*place));
    places.reduce(|one, two| one.union(&two))
}

/// Whether one can reckon with it.
pub(super) fn is_sane(place: Rectangle) -> bool {
    let Rectangle {
        x,
        y,
        width,
        height,
    } = place;
    let is_near = |number: f32| number.abs() <= 1e9;
    [x, y, width, height].into_iter().all(is_near) && width >= 0.0 && height >= 0.0
}

/// All items of a board and the area that belongs to it. One without any has only its beginning.
pub(super) fn whole<K>(items: &[Item<'_, K>], area: Option<Rectangle>) -> Rectangle {
    let items = items.iter().map(|item| item.place);
    around(items.chain(area)).unwrap_or_default()
}

/// The area that some points span.
pub(super) fn spanned(points: &[Point]) -> Rectangle {
    let Some(first) = points.first() else {
        return Rectangle::default();
    };
    let (mut low, mut high) = (*first, *first);
    for at in points {
        low = Point::new(low.x.min(at.x), low.y.min(at.y));
        high = Point::new(high.x.max(at.x), high.y.max(at.y));
    }
    Rectangle::new(low, Size::new(high.x - low.x, high.y - low.y))
}

/// How far a point is from a line.
pub(super) fn far(points: &[Point], at: Point) -> f32 {
    let from = |one: Point, other: Point| {
        let (way, to) = (other - one, at - one);
        let long = way.x * way.x + way.y * way.y;
        let share = if long > 0.0 {
            ((to.x * way.x + to.y * way.y) / long).clamp(0.0, 1.0)
        } else {
            0.0
        };
        at.distance(one + way * share)
    };
    let ways = points.windows(2).map(|pair| from(pair[0], pair[1]));
    let least = ways.fold(f32::INFINITY, f32::min);
    points
        .first()
        .map_or(least, |first| least.min(at.distance(*first)))
}

/// How the board and the points on the screen go together.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plan {
    /// How large the board is on the screen.
    pub size: Size,
    /// The point of the board in the middle.
    pub middle: Point,
    /// How large one of its points is.
    pub zoom: f32,
}

impl Plan {
    /// For `sheets` nothing is beyond the whole, and a small one is enlarged to fit.
    pub(crate) fn new(
        view: View,
        size: Size,
        (whole, sheets): (Rectangle, bool),
        (least, most): (f32, f32),
    ) -> Self {
        let room = |size: f32| (size - 2.0 * ROOM).max(1.0);
        let (middle, zoom) = match view {
            View::At { middle, zoom } => (middle, zoom),
            View::Fit(area) => {
                let wide = room(size.width) / area.width.max(1.0);
                let high = room(size.height) / area.height.max(1.0);
                // Something small is not blown up.
                let limit = if sheets { most } else { 1.0 };
                (area.center(), wide.min(high).min(limit))
            }
            View::Top { area, zoom } => {
                let wide = room(size.width) / area.width.max(1.0);
                let limit = if sheets { most } else { 1.0 };
                let zoom = zoom.unwrap_or(wide.min(limit)).clamp(least, most);
                let below = (size.height / 2.0 - ROOM) / zoom;
                (Point::new(area.center_x(), area.y + below), zoom)
            }
        };
        let zoom = if zoom.is_finite() { zoom } else { 1.0 };
        let zoom = zoom.clamp(least, most);
        // Nobody gets lost: a part of the items stays in sight.
        let kept = |middle: f32, from: f32, long: f32, size: f32| {
            if sheets {
                let half = (size / 2.0 - ROOM) / zoom;
                return if long <= 2.0 * half || !middle.is_finite() {
                    from + long / 2.0
                } else {
                    middle.clamp(from + half, from + long - half)
                };
            }
            let beyond = (size / 2.0 - STAYS).max(0.0) / zoom;
            let middle = if middle.is_finite() { middle } else { from };
            middle.clamp(from - beyond, from + long + beyond)
        };
        Self {
            size,
            middle: Point::new(
                kept(middle.x, whole.x, whole.width, size.width),
                kept(middle.y, whole.y, whole.height, size.height),
            ),
            zoom,
        }
    }

    /// Where an area begins that [`View::Top`] would show like this.
    pub(super) fn top(&self) -> f32 {
        self.middle.y - (self.size.height / 2.0 - ROOM) / self.zoom
    }

    pub(super) fn view(&self) -> View {
        View::At {
            middle: self.middle,
            zoom: self.zoom,
        }
    }

    /// Where a point of the board is seen, from the upper left of the board.
    pub fn point(&self, at: Point) -> Point {
        Point::new(
            (at.x - self.middle.x) * self.zoom + self.size.width / 2.0,
            (at.y - self.middle.y) * self.zoom + self.size.height / 2.0,
        )
    }

    /// The point of the board that is seen there.
    pub fn at(&self, point: Point) -> Point {
        Point::new(
            (point.x - self.size.width / 2.0) / self.zoom + self.middle.x,
            (point.y - self.size.height / 2.0) / self.zoom + self.middle.y,
        )
    }

    /// Where a part of the board is seen.
    pub fn place(&self, place: Rectangle) -> Rectangle {
        let size = Size::new(place.width * self.zoom, place.height * self.zoom);
        Rectangle::new(self.point(place.position()), size)
    }

    /// The part of the board that is in sight.
    pub fn seen(&self) -> Rectangle {
        let size = Size::new(self.size.width / self.zoom, self.size.height / self.zoom);
        Rectangle::new(self.at(Point::ORIGIN), size)
    }

    /// So many points on the screen further on.
    pub(super) fn shifted(&self, by: Vector) -> View {
        View::At {
            middle: self.middle + by * (1.0 / self.zoom),
            zoom: self.zoom,
        }
    }

    /// Closer or further away. What is seen at `point` stays there.
    pub(super) fn zoomed(&self, by: f32, point: Point, (least, most): (f32, f32)) -> View {
        let held = self.at(point);
        let zoom = (self.zoom * by).clamp(least, most);
        let there = Self { zoom, ..*self }.at(point);
        View::At {
            middle: self.middle + (held - there),
            zoom,
        }
    }

    /// Goes just as far as needed to see a place.
    pub(super) fn showing(&self, place: Rectangle) -> View {
        let place = self.place(place);
        let by = |from: f32, long: f32, size: f32| {
            let edge = ROOM.min(size / 4.0);
            let (before, behind) = (from - edge, from + long + edge - size);
            if before < 0.0 {
                before
            } else {
                // The beginning of a large one counts more than its end.
                behind.max(0.0).min(before)
            }
        };
        self.shifted(Vector::new(
            by(place.x, place.width, self.size.width),
            by(place.y, place.height, self.size.height),
        ))
    }
}

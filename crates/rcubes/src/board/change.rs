//! What a drag would do, and what pulls on the way.

use iced_core::{Point, Rectangle, Size, Vector, mouse};

/// One of the eight places where an item is taken to change its size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Grip {
    /// The upper left corner.
    UpperLeft,
    /// The upper edge.
    Top,
    /// The upper right corner.
    UpperRight,
    /// The right edge.
    Right,
    /// The lower right corner.
    LowerRight,
    /// The lower edge.
    Bottom,
    /// The lower left corner.
    LowerLeft,
    /// The left edge.
    Left,
    /// The first end of a line.
    From,
    /// The other end of a line.
    To,
}

impl Grip {
    pub(super) const ALL: [Self; 8] = [
        Self::LowerRight,
        Self::UpperLeft,
        Self::UpperRight,
        Self::LowerLeft,
        Self::Right,
        Self::Bottom,
        Self::Left,
        Self::Top,
    ];

    /// Which edges it moves: -1 is left or above, 1 is right or below.
    fn ways(self) -> (i8, i8) {
        match self {
            Self::UpperLeft => (-1, -1),
            Self::Top => (0, -1),
            Self::UpperRight => (1, -1),
            Self::Right => (1, 0),
            Self::LowerRight => (1, 1),
            Self::Bottom => (0, 1),
            Self::LowerLeft => (-1, 1),
            Self::Left => (-1, 0),
            // A line has its own way, see `Magnets::point`.
            Self::From | Self::To => (0, 0),
        }
    }

    /// Where it is on an item.
    pub(super) fn point(self, place: Rectangle) -> Point {
        let (x, y) = self.ways();
        let part = |way: i8| (f32::from(way) + 1.0) / 2.0;
        Point::new(
            place.x + place.width * part(x),
            place.y + place.height * part(y),
        )
    }

    pub(super) fn looks(self) -> mouse::Interaction {
        match self.ways() {
            (0, 0) => mouse::Interaction::Crosshair,
            (0, _) => mouse::Interaction::ResizingVertically,
            (_, 0) => mouse::Interaction::ResizingHorizontally,
            (x, y) if x == y => mouse::Interaction::ResizingDiagonallyDown,
            _ => mouse::Interaction::ResizingDiagonallyUp,
        }
    }
}

/// What is done with the items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Deed {
    /// They go somewhere else.
    Move,
    /// One of them gets another size, taken here.
    Size(Grip),
}

/// An item and where it is to be.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed<K> {
    /// Its key.
    pub item: K,
    /// Its new place.
    pub place: Rectangle,
    /// The new points of a line, else none. For a line they count, and the place is only the area
    /// around them.
    pub points: Vec<Point>,
}

/// What is to become of some items.
#[derive(Debug, Clone, PartialEq)]
pub struct Change<K> {
    /// What is done.
    pub deed: Deed,
    /// The item that is held.
    pub held: K,
    /// All that change, each with its new place.
    pub items: Vec<Placed<K>>,
}

/// A line that shows what pulls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Guide {
    /// From top to bottom, else from left to right.
    pub is_upright: bool,
    pub at: f32,
    pub from: f32,
    pub to: f32,
}

/// What pulls on something that is dragged.
pub(super) struct Magnets<'m> {
    /// The items that stay where they are and are in sight.
    pub others: &'m [Rectangle],
    pub grid: f32,
    /// From how far away a neighbour pulls.
    pub reach: f32,
    pub off: bool,
}

/// The three lines of an item along one axis.
fn lines(from: f32, long: f32) -> [f32; 3] {
    [from, from + long / 2.0, from + long]
}

fn along(place: Rectangle, is_upright: bool) -> [f32; 3] {
    if is_upright {
        lines(place.x, place.width)
    } else {
        lines(place.y, place.height)
    }
}

impl Magnets<'_> {
    /// How much further one of these lines goes to that of a neighbour.
    fn neighbour(&self, own: &[f32], is_upright: bool) -> Option<f32> {
        let mut best: Option<f32> = None;
        for other in self.others {
            for line in along(*other, is_upright) {
                for own in own {
                    let far = line - own;
                    if far.abs() <= self.reach && best.is_none_or(|best| far.abs() < best.abs()) {
                        best = Some(far);
                    }
                }
            }
        }
        best
    }

    fn near(&self, at: f32) -> f32 {
        if self.grid > 0.0 {
            (at / self.grid).round() * self.grid
        } else {
            at
        }
    }

    /// The lines that this place shares with its neighbours.
    pub fn guides(&self, place: Rectangle) -> Vec<Guide> {
        let mut guides: Vec<Guide> = Vec::new();
        if self.off {
            return guides;
        }
        for is_upright in [true, false] {
            // From where to where it goes in the other direction.
            let ends = |place: Rectangle| {
                let [from, _, to] = along(place, !is_upright);
                (from, to)
            };
            let own = along(place, is_upright);
            for other in self.others {
                for at in along(*other, is_upright) {
                    if !own.iter().any(|own| (own - at).abs() < 0.01) {
                        continue;
                    }
                    let ((from, to), (first, last)) = (ends(place), ends(*other));
                    let (from, to) = (from.min(first), to.max(last));
                    let known = guides.iter_mut().find(|guide| {
                        guide.is_upright == is_upright && (guide.at - at).abs() < 0.01
                    });
                    if let Some(guide) = known {
                        (guide.from, guide.to) = (guide.from.min(from), guide.to.max(to));
                    } else {
                        guides.push(Guide {
                            is_upright,
                            at,
                            from,
                            to,
                        });
                    }
                }
            }
        }
        guides
    }

    /// Where the end of a line really goes that somebody drags there.
    pub fn point(&self, to: Point) -> Point {
        let place = Rectangle::new(to, Size::ZERO);
        to + self.moves(Vector::ZERO, place, place)
    }

    /// How far items really go that somebody drags so far. `held` is the one at the pointer and `all`
    /// the area of all that go.
    pub fn moves(&self, by: Vector, held: Rectangle, all: Rectangle) -> Vector {
        if self.off {
            return by;
        }
        let one = |by: f32, all: [f32; 3], held: f32, is_upright: bool| {
            let there = all.map(|line| line + by);
            let far = self.neighbour(&there, is_upright);
            far.map_or_else(|| self.near(held + by) - held, |far| by + far)
        };
        Vector::new(
            one(by.x, along(all, true), held.x, true),
            one(by.y, along(all, false), held.y, false),
        )
    }

    /// The place of an item whose grip somebody drags so far.
    pub fn sized(&self, place: Rectangle, grip: Grip, by: Vector, least: Size) -> Rectangle {
        let one = |from: f32, long: f32, way: i8, by: f32, least: f32, is_upright: bool| {
            if way == 0 {
                return (from, long);
            }
            let edge = if way < 0 { from } else { from + long } + by;
            let edge = if self.off {
                edge
            } else {
                let far = self.neighbour(&[edge], is_upright);
                far.map_or_else(|| self.near(edge), |far| edge + far)
            };
            // One that is smaller already may stay so.
            let least = least.min(long);
            if way < 0 {
                let edge = edge.min(from + long - least);
                (edge, from + long - edge)
            } else {
                (from, (edge - from).max(least))
            }
        };
        let (wide, high) = grip.ways();
        let (x, width) = one(place.x, place.width, wide, by.x, least.width, true);
        let (y, height) = one(place.y, place.height, high, by.y, least.height, false);
        Rectangle {
            x,
            y,
            width,
            height,
        }
    }
}

/// The points of a line in its new place.
pub(super) fn stretched(points: &[Point], from: Rectangle, to: Rectangle) -> Vec<Point> {
    let one = |at: f32, (from, long): (f32, f32), (to, new): (f32, f32)| {
        // One that is straight up or level stays so.
        let share = if long > 0.0 { new / long } else { 1.0 };
        to + (at - from) * share
    };
    let point = |at: &Point| {
        Point::new(
            one(at.x, (from.x, from.width), (to.x, to.width)),
            one(at.y, (from.y, from.height), (to.y, to.height)),
        )
    };
    points.iter().map(point).collect()
}

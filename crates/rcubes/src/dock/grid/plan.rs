//! Where the areas of a grid lie, and where a page goes. All of it without a window.

use iced_core::{Point, Rectangle, Size};

use crate::dock::{Areas, Border, Edge, Part, To};
use crate::split::shared;

/// So close to the edge of the grid a page gets that whole edge.
const OUTER: f32 = 12.0;
/// This part of an area at each side divides it.
const SIDE: f32 = 0.25;

/// What the areas need.
#[derive(Debug, Clone, Copy)]
pub struct Measures {
    /// The least size of an area.
    pub least: Size,
    /// Between two of them.
    pub gap: f32,
}

/// A border and the two parts that it lies between.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub border: Border,
    pub stacked: bool,
    pub share: f32,
    /// How small each part may become.
    pub least: [f32; 2],
    /// Both parts together.
    pub bounds: Rectangle,
}

/// The areas in the order of reading, and the borders, each of which stands between the areas with its
/// number and the next one.
#[derive(Debug, Default)]
pub struct Plan {
    pub areas: Vec<Rectangle>,
    pub lines: Vec<Line>,
}

impl Measures {
    pub fn plan<Key>(self, part: Option<&Part<Key>>, bounds: Rectangle) -> Plan {
        let mut plan = Plan::default();
        if let Some(part) = part {
            self.place(part, bounds, &mut Vec::new(), &mut plan);
        }
        plan
    }

    /// The least size of all that is in this part.
    fn needs<Key>(self, part: &Part<Key>) -> Size {
        match part {
            Part::Area { .. } => self.least,
            Part::Split { stacked, parts, .. } => {
                let [one, two] = [&parts[0], &parts[1]].map(|part| self.needs(part));
                if *stacked {
                    let height = one.height + self.gap + two.height;
                    Size::new(one.width.max(two.width), height)
                } else {
                    let width = one.width + self.gap + two.width;
                    Size::new(width, one.height.max(two.height))
                }
            }
        }
    }

    fn place<Key>(
        self,
        part: &Part<Key>,
        bounds: Rectangle,
        path: &mut Vec<bool>,
        plan: &mut Plan,
    ) {
        let Part::Split {
            stacked,
            share,
            parts,
        } = part
        else {
            plan.areas.push(bounds);
            return;
        };
        let (stacked, share) = (*stacked, *share);
        let along = |size: Size| if stacked { size.height } else { size.width };
        let least = [&parts[0], &parts[1]].map(|part| along(self.needs(part)));
        let room = (along(bounds.size()) - self.gap).max(0.0);
        let first = shared(share, room, least);
        let places = if stacked {
            let below = first + self.gap;
            [
                Rectangle {
                    height: first,
                    ..bounds
                },
                Rectangle {
                    y: bounds.y + below,
                    height: (bounds.height - below).max(0.0),
                    ..bounds
                },
            ]
        } else {
            let behind = first + self.gap;
            [
                Rectangle {
                    width: first,
                    ..bounds
                },
                Rectangle {
                    x: bounds.x + behind,
                    width: (bounds.width - behind).max(0.0),
                    ..bounds
                },
            ]
        };
        let border = Border(path.clone());
        path.push(false);
        self.place(&parts[0], places[0], path, plan);
        plan.lines.push(Line {
            border,
            stacked,
            share,
            least,
            bounds,
        });
        path.pop();
        path.push(true);
        self.place(&parts[1], places[1], path, plan);
        path.pop();
    }

    /// Whether an area of this size can be divided at this edge.
    pub fn has_room(self, area: Size, edge: Edge) -> bool {
        match edge {
            Edge::Left | Edge::Right => area.width >= 2.0 * self.least.width + self.gap,
            Edge::Top | Edge::Bottom => area.height >= 2.0 * self.least.height + self.gap,
        }
    }

    /// Where the page gets when it goes there, `None` when that changes nothing.
    pub fn outcome<Key: Clone + PartialEq>(
        self,
        areas: &Areas<Key>,
        page: &Key,
        to: &To<Key>,
        bounds: Rectangle,
    ) -> Option<Rectangle> {
        let mut after = areas.clone();
        if !after.put(page.clone(), to) {
            return None;
        }
        let at = after
            .areas()
            .iter()
            .position(|(pages, _)| pages.contains(page))?;
        self.plan(after.part(), bounds).areas.get(at).copied()
    }

    /// The edge of an area that a point is close to, when the area can be divided there.
    pub fn side(self, area: Rectangle, at: Point) -> Option<Edge> {
        let share = |from: f32, length: f32| from / length.max(1.0);
        let edge = nearest([
            share(at.x - area.x, area.width),
            share(area.x + area.width - at.x, area.width),
            share(at.y - area.y, area.height),
            share(area.y + area.height - at.y, area.height),
        ]);
        let edge = edge.filter(|(_, far)| *far < SIDE).map(|(edge, _)| edge);
        edge.filter(|edge| self.has_room(area.size(), *edge))
    }
}

/// The edge of the whole grid that a point is at.
pub fn outer(bounds: Rectangle, at: Point) -> Option<Edge> {
    let edge = nearest([
        at.x - bounds.x,
        bounds.x + bounds.width - at.x,
        at.y - bounds.y,
        bounds.y + bounds.height - at.y,
    ]);
    let edge = edge.filter(|(_, far)| *far < OUTER && bounds.contains(at));
    edge.map(|(edge, _)| edge)
}

/// The least of the ways to the left, the right, the upper and the lower edge.
fn nearest(ways: [f32; 4]) -> Option<(Edge, f32)> {
    let edges = [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom];
    let all = edges.into_iter().zip(ways);
    all.min_by(|(_, one), (_, two)| one.total_cmp(two))
}

/// The number of the area that lies next to this one at an edge: the closest one, and of several the
/// one that shares most of that edge.
pub fn neighbour(areas: &[Rectangle], of: usize, edge: Edge) -> Option<usize> {
    let own = areas.get(of)?;
    let far = |other: &Rectangle| match edge {
        Edge::Left => own.x - (other.x + other.width),
        Edge::Right => other.x - (own.x + own.width),
        Edge::Top => own.y - (other.y + other.height),
        Edge::Bottom => other.y - (own.y + own.height),
    };
    let common = |other: &Rectangle| match edge {
        Edge::Left | Edge::Right => {
            (own.y + own.height).min(other.y + other.height) - own.y.max(other.y)
        }
        Edge::Top | Edge::Bottom => {
            (own.x + own.width).min(other.x + other.width) - own.x.max(other.x)
        }
    };
    let others = areas.iter().enumerate();
    let beside =
        others.filter(|(at, other)| *at != of && far(other) >= -0.5 && common(other) > 0.5);
    let next = beside.min_by(|(_, one), (_, two)| {
        // Half a dot, so that rounding does not decide.
        let way = (far(one) * 2.0)
            .round()
            .total_cmp(&(far(two) * 2.0).round());
        way.then(common(two).total_cmp(&common(one)))
    });
    next.map(|(at, _)| at)
}

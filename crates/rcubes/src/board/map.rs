//! The overview in the corner.

use std::hash::Hash;

use iced_core::{Font, Point, Rectangle, Size, text};
use iced_widget::graphics::geometry;

use super::Plan;
use super::hand::{Hand, Hold};
use super::widget::Surface;

/// It is no larger than this, and so far from the corner.
const MOST: Size = Size::new(168.0, 112.0);
const GAP: f32 = 12.0;
/// A smaller board has no room for it.
const ROOM: Size = Size::new(320.0, 220.0);

/// Where the overview is, and what it shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Map {
    pub place: Rectangle,
    pub area: Rectangle,
    /// What it was made for. The area is a little larger.
    pub of: Rectangle,
    pub zoom: f32,
}

impl Map {
    /// The point of the board that a point of the overview stands for.
    pub fn at(&self, point: Point) -> Point {
        Point::new(
            self.area.x + (point.x - self.place.x) / self.zoom,
            self.area.y + (point.y - self.place.y) / self.zoom,
        )
    }

    /// Where a part of the board is on it.
    pub fn place(&self, place: Rectangle) -> Rectangle {
        Rectangle {
            x: self.place.x + (place.x - self.area.x) * self.zoom,
            y: self.place.y + (place.y - self.area.y) * self.zoom,
            width: place.width * self.zoom,
            height: place.height * self.zoom,
        }
    }
}

impl<K, Message, R> Surface<'_, K, Message, R>
where
    K: Clone + Eq + Hash + 'static,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    /// The overview of this area on a board of this size.
    pub(super) fn map_of(&self, area: Rectangle, size: Size) -> Map {
        let of = area;
        let area = area.expand(area.width.max(area.height).max(1.0) * 0.04);
        let zoom = (MOST.width / area.width).min(MOST.height / area.height);
        let own = Size::new(area.width * zoom, area.height * zoom);
        let place = Rectangle::new(
            Point::new(size.width - GAP - own.width, size.height - GAP - own.height),
            own,
        );
        Map {
            place,
            area,
            of,
            zoom,
        }
    }

    /// It shows all items and what is in sight, when that is not all.
    pub(super) fn map(&self, plan: &Plan) -> Option<Map> {
        self.own.overview.as_ref()?;
        let has_room = plan.size.width >= ROOM.width && plan.size.height >= ROOM.height;
        let seen = plan.seen();
        // It would only cover a corner while there is nowhere to go.
        let shows_all = self.whole.is_within(&seen);
        let area = self.whole.union(&seen);
        (has_room && !shows_all).then(|| self.map_of(area, plan.size))
    }

    /// The same, but while it is held it does not change below the pointer.
    pub(super) fn map_seen(&self, hand: &Hand<K>, plan: &Plan) -> Option<Map> {
        match hand.drag.as_ref().map(|drag| &drag.hold) {
            Some(Hold::Map { area, .. }) => Some(self.map_of(*area, plan.size)),
            _ => self.map(plan),
        }
    }
}

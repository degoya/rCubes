//! What a block moves by itself, to the side or down, with a bar beside it.

use iced_core::mouse::{self, Button, ScrollDelta};
use iced_core::{Event, Point, Rectangle, Theme, touch};

use crate::MAC;
use crate::list::{Extent, Hit};
use crate::look::{self, BarStatus, draw_bar};

/// How far it is moved, and what the hand does with the bar.
#[derive(Debug, Default)]
pub(crate) struct Side {
    /// As it was asked for, which may be farther than it goes.
    pub offset: f64,
    grip: Option<f32>,
    over: bool,
}

/// The place that they move in.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Room {
    /// Where the wheel counts.
    pub area: Rectangle,
    /// Where the bar is, over the whole height that is kept for it.
    pub bar: Rectangle,
    /// How much is in sight.
    pub page: f64,
    /// How much there is.
    pub total: f64,
    /// It goes down, and not to the side.
    pub down: bool,
    /// How far a notch of the wheel goes.
    pub notch: f64,
}

impl Room {
    pub fn scrolls(&self) -> bool {
        self.total > self.page + 0.5
    }

    fn end(&self) -> f64 {
        (self.total - self.page).max(0.0)
    }

    fn track(&self, bar: &look::Bar) -> Rectangle {
        let (ends, beside) = (bar.ends, bar.left.max(0.0));
        if self.down {
            return Rectangle {
                x: self.bar.x + beside,
                y: self.bar.y + ends,
                width: bar.width,
                height: (self.bar.height - 2.0 * ends).max(0.0),
            };
        }
        Rectangle {
            x: self.bar.x + ends,
            y: self.bar.y + beside,
            width: (self.bar.width - 2.0 * ends).max(0.0),
            height: bar.width,
        }
    }

    /// Along the way that it goes: how long the track is, and where a point is on it.
    fn along(&self, track: Rectangle, at: Point) -> (f32, f32) {
        if self.down {
            (track.height, at.y - track.y)
        } else {
            (track.width, at.x - track.x)
        }
    }
}

impl Side {
    /// How far it is moved, in whole dots, so that what is drawn stays sharp.
    pub fn offset(&self, room: &Room) -> f64 {
        self.offset.clamp(0.0, room.end()).round()
    }

    /// It goes there, or as near as it can.
    #[cfg(any(feature = "code", feature = "rich"))]
    pub fn put(&mut self, to: f64) {
        if to.is_finite() {
            self.offset = to.max(0.0);
        }
    }

    /// Whether it is another place.
    pub fn go(&mut self, to: f64, room: &Room) -> bool {
        let before = self.offset(room);
        if to.is_finite() {
            self.offset = to.clamp(0.0, room.end());
        }
        self.offset(room) != before
    }

    /// So far on, or back. Small parts add up.
    pub fn by(&mut self, by: f64, room: &Room) -> bool {
        self.go(self.offset.min(room.end()) + by, room)
    }

    fn extent(&self, room: &Room, bar: &look::Bar) -> Extent {
        Extent {
            offset: self.offset(room),
            page: room.page,
            total: room.total,
            step: 1.0,
            least: bar.least,
        }
    }

    /// The wheel to the side and the bar. Whether the event was about them; then it asks for a picture.
    pub fn update(
        &mut self,
        event: &Event,
        cursor: mouse::Cursor,
        shift: bool,
        room: &Room,
        bar: &look::Bar,
    ) -> bool {
        if !room.scrolls() {
            self.grip = None;
            self.over = false;
            return false;
        }
        match event {
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if cursor.is_over(room.area) => {
                let (x, y, notch) = match *delta {
                    ScrollDelta::Lines { x, y } => (x, y, room.notch),
                    ScrollDelta::Pixels { x, y } => (x, y, 1.0),
                };
                // On a Mac the system itself has turned it already.
                let (x, y) = if shift && !MAC { (x + y, 0.0) } else { (x, y) };
                let (own, other) = if room.down { (y, x) } else { (x, y) };
                if own == 0.0 || own.abs() < other.abs() {
                    return false;
                }
                self.by(-f64::from(own) * notch, room);
                true
            }
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => cursor
                .position_over(room.bar)
                .is_some_and(|at| self.press(at, room, bar)),
            Event::Touch(touch::Event::FingerPressed { position, .. })
                if room.bar.contains(*position) =>
            {
                self.press(*position, room, bar)
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if self.grip.is_none() => {
                let over = cursor.is_over(room.bar);
                // Also what lies below it wants to know where the pointer is.
                self.over = over;
                false
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(at) = cursor.land().position() {
                    self.pull(at, room, bar);
                }
                true
            }
            Event::Touch(touch::Event::FingerMoved { position, .. }) if self.grip.is_some() => {
                self.pull(*position, room, bar);
                true
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                self.grip.take().is_some()
            }
            _ => false,
        }
    }

    fn press(&mut self, at: Point, room: &Room, bar: &look::Bar) -> bool {
        let extent = self.extent(room, bar);
        let (track, at) = room.along(room.track(bar), at);
        let to = match extent.hit(track, at) {
            Hit::Thumb(on) => {
                self.grip = Some(on);
                return true;
            }
            Hit::Above => extent.page_back(),
            Hit::Below => extent.page_on(),
        };
        self.go(to, room);
        true
    }

    fn pull(&mut self, at: Point, room: &Room, bar: &look::Bar) {
        if let Some(grip) = self.grip {
            let (track, at) = room.along(room.track(bar), at);
            let to = self.extent(room, bar).offset_at(track, at - grip);
            self.go(to, room);
        }
    }

    pub fn draw(
        &self,
        renderer: &mut impl iced_core::Renderer,
        theme: &Theme,
        room: &Room,
        look: &look::List,
    ) {
        if !room.scrolls() {
            return;
        }
        let status = match (self.grip, self.over) {
            (Some(_), _) => BarStatus::Dragged,
            (None, true) => BarStatus::Hovered,
            (None, false) => BarStatus::Resting,
        };
        let track = room.track(&look.bar);
        let (long, _) = room.along(track, Point::ORIGIN);
        let (at, long) = self.extent(room, &look.bar).thumb(long);
        let thumb = if room.down {
            Rectangle {
                y: track.y + at,
                height: long,
                ..track
            }
        } else {
            Rectangle {
                x: track.x + at,
                width: long,
                ..track
            }
        };
        draw_bar(renderer, &look.rail.style(theme, status), track, thumb);
    }
}

//! Columns at the left and at the right of the main part of a window, which come and go.
//!
//! The program says which columns the user wants: it gives a [`Column`] in or `None`. A [`Dock`] shows
//! those that have room. The main part comes first: when the window is too narrow, one column gives
//! way and then the other one, and with more room they are back. The wish of the user stays with the
//! program and is never changed.
//!
//! A column without room is not there at all: it is not laid out, hears of nothing and has no focus.
//! When it had the keyboard, that is back in the main part. [`Event::Shown`] tells which columns stand,
//! so that the program can stop what it does for one that does not.
//!
//! A dock may lie in the main part of another one, but not in a column.
//!
//! The main part keeps its focus, its scrolling and all else when a column comes or goes.
//!
//! ```
//! use iced_widget::text;
//! use rcubes::Element;
//! use rcubes::dock::{Column, Dock, Event};
//!
//! struct Files {
//!     places: bool,
//!     preview: bool,
//! }
//!
//! impl Files {
//!     fn view(&self) -> Element<'_, Event> {
//!         let places = self.places.then(|| Column::new("Places", text("Home"), 240.0));
//!         let preview = self.preview.then(|| Column::new("Preview", text("A picture"), 380.0));
//!         Dock::new(text("The files"), 488.0)
//!             .left(places)
//!             .right(preview)
//!             .on_event(|event| event)
//!             .into()
//!     }
//! }
//! ```

mod areas;
mod grid;
#[cfg(test)]
mod tests;
mod widget;

use std::ops::RangeInclusive;

pub use areas::{Areas, Border, Edge, GridEvent, Part, To};
pub use grid::Grid;

use crate::Element;
use crate::look;

/// Where a column stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// At the left of the main part.
    Left,
    /// At its right.
    Right,
}

/// What a [`Dock`] tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
    /// Other columns stand now, because the program or the width of the window changed. In the
    /// beginning there are none, so the first one that stands is told, too.
    Shown {
        /// Whether there is one at the left.
        left: bool,
        /// Whether there is one at the right.
        right: bool,
    },
    /// The keyboard went into this column, or with `None` out of all of them. While something that was
    /// opened from a column has the keyboard, such as a popover, it still counts as in there.
    Focus(Option<Side>),
}

/// The border of a column that somebody can move.
struct Movable<'a, Message> {
    label: String,
    range: RangeInclusive<f32>,
    on_width: Box<dyn Fn(f32) -> Message + 'a>,
}

/// One column with its content.
pub struct Column<'a, Message, Renderer = iced_widget::Renderer> {
    label: String,
    content: Element<'a, Message, Renderer>,
    width: f32,
    movable: Option<Movable<'a, Message>>,
    usual: Option<f32>,
    on_end: Option<Message>,
    active: bool,
}

impl<'a, Message, Renderer> Column<'a, Message, Renderer> {
    /// The label says what the column holds. Nobody sees it. It keeps this width, or gives way.
    pub fn new(
        label: impl Into<String>,
        content: impl Into<Element<'a, Message, Renderer>>,
        width: f32,
    ) -> Self {
        Self {
            label: label.into(),
            content: content.into(),
            width,
            movable: None,
            usual: None,
            on_end: None,
            active: false,
        }
    }

    /// Draws the column as the one with the keyboard. That is for a program that leads the keys of
    /// what is in there by itself: the dock knows only of a focus.
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Its border can be moved, as that of a [`Split`](crate::split::Split). The label says what the
    /// border is between. The width stays in this range, and `on_width` comes with each step.
    ///
    /// In a narrow window such a column first becomes as narrow as it may be, and only then gives
    /// way. The program is not told of that, and with more room it has its width again.
    #[must_use]
    pub fn movable(
        mut self,
        label: impl Into<String>,
        range: RangeInclusive<f32>,
        on_width: impl Fn(f32) -> Message + 'a,
    ) -> Self {
        self.movable = Some(Movable {
            label: label.into(),
            range,
            on_width: Box::new(on_width),
        });
        self
    }

    /// The width that a double click on the border and Delete bring back.
    #[must_use]
    pub fn usual(mut self, width: f32) -> Self {
        self.usual = Some(width);
        self
    }

    /// Comes once behind the last change of a move, to store the width, also when the column goes
    /// before the move is over.
    #[must_use]
    pub fn on_end(mut self, message: Message) -> Self {
        self.on_end = Some(message);
        self
    }

    fn wide(&self) -> Wide {
        let width = self.width.max(0.0);
        let Some(Movable { range, .. }) = &self.movable else {
            return Wide {
                least: width,
                width,
            };
        };
        let least = range.start().max(0.0);
        Wide {
            least,
            width: width.min(*range.end()).max(least),
        }
    }
}

/// The main part of a window with a column at each side. See the [module](self).
///
/// It takes all the room there is. Tab goes through the left column, the main part and the right
/// column. Escape leads out of a column when nothing in it needs the key, also when nothing in the
/// main part takes the focus.
///
/// Its messages are `'static`, as those of every program of iced: it keeps that of
/// [`Column::on_end`] after the column is gone.
pub struct Dock<'a, Message, Renderer = iced_widget::Renderer> {
    main: Element<'a, Message, Renderer>,
    least: f32,
    columns: [Option<Column<'a, Message, Renderer>>; 2],
    first: Side,
    on_event: Option<Box<dyn Fn(Event) -> Message + 'a>>,
    look: look::Dock,
}

impl<'a, Message, Renderer> Dock<'a, Message, Renderer> {
    /// The main part, and how narrow the columns may make it.
    pub fn new(main: impl Into<Element<'a, Message, Renderer>>, least: f32) -> Self {
        Self {
            main: main.into(),
            least: least.max(0.0),
            columns: [None, None],
            first: Side::Right,
            on_event: None,
            look: look::Dock::default(),
        }
    }

    /// The column at the left, or `None` while the user does not want it.
    #[must_use]
    pub fn left(mut self, column: impl Into<Option<Column<'a, Message, Renderer>>>) -> Self {
        self.columns[0] = column.into();
        self
    }

    /// The column at the right, or `None` while the user does not want it.
    #[must_use]
    pub fn right(mut self, column: impl Into<Option<Column<'a, Message, Renderer>>>) -> Self {
        self.columns[1] = column.into();
        self
    }

    /// Which column gives way first when there is no room for both, else the right one.
    #[must_use]
    pub fn gives_way(mut self, first: Side) -> Self {
        self.first = first;
        self
    }

    /// Tells which columns stand and where the keyboard went.
    #[must_use]
    pub fn on_event(mut self, on_event: impl Fn(Event) -> Message + 'a) -> Self {
        self.on_event = Some(Box::new(on_event));
        self
    }

    /// Draws the columns as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Dock) -> Self {
        self.look = look;
        self
    }
}

/// How wide a column is to be, and how narrow it may become.
#[derive(Debug, Clone, Copy)]
struct Wide {
    least: f32,
    width: f32,
}

/// How wide each column is in this room, `None` for one that does not stand.
fn fit(
    room: f32,
    (main, gap): (f32, f32),
    wanted: [Option<Wide>; 2],
    first: Side,
) -> [Option<f32>; 2] {
    let mut there = wanted;
    let needs = |there: &[Option<Wide>; 2]| {
        let columns = there.iter().flatten().map(|wide| wide.least + gap);
        main + columns.sum::<f32>()
    };
    let (first, last) = match first {
        Side::Left => (0, 1),
        Side::Right => (1, 0),
    };
    for side in [first, last] {
        if room <= 0.0 || needs(&there) > room {
            there[side] = None;
        }
    }
    // The one that would go first is also the first to become narrow.
    let mut spare = room - needs(&there);
    let mut widths = [None; 2];
    for side in [last, first] {
        widths[side] = there[side].map(|wide| {
            let more = (wide.width - wide.least).min(spare);
            spare -= more;
            wide.least + more
        });
    }
    widths
}

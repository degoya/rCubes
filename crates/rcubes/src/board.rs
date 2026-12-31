//! Things that lie freely on a large surface, such as notes, the parts of a plan or the rooms of a
//! house.
//!
//! One moves over it with the wheel, a finger or the keys, and comes closer. The program keeps the
//! items, what is chosen and the [`View`]; the board sends an [`Event`] for everything that somebody
//! wants. While items are dragged it shows what letting go would do, and only then it sends the
//! [`Change`]. What is allowed the program says with [`Board::rule`].
//!
//! It needs the feature `board`.

mod change;
mod hand;
mod keys;
mod map;
mod paint;
mod pen;
mod ruler;
mod sheets;
#[cfg(test)]
mod tests;
mod view;
mod widget;

use std::borrow::Cow;
use std::hash::Hash;
use std::ops::RangeInclusive;

use iced_core::widget::Id;
use iced_core::{Font, Length, Point, Rectangle, Size, Theme, text};
use iced_widget::canvas::Frame;
use iced_widget::graphics::geometry;

use crate::Element;
use crate::icon::Glyph;
use crate::look;
use crate::theme::Rgb;

pub use change::{Change, Deed, Grip, Placed};
pub use pen::Drawn;

pub(crate) use sheets::Sheets;
#[cfg(feature = "print")]
pub(crate) use sheets::Turn;
pub use view::{Plan, View, around};

/// The form of an item. It fills its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Shape {
    /// A box with small round corners.
    #[default]
    Box,
    /// A circle, or an ellipse when it is not as wide as high.
    Round,
    /// A square on its corner.
    Diamond,
    /// A line, for an item that goes [along](Item::along) some points.
    Line,
    /// The same with a head at its last point.
    Arrow,
}

/// What is within the edge of an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Fill {
    /// The colour of the look with a little of its own.
    #[default]
    Tint,
    /// Its own colour. The name on it is black or white.
    Full,
    /// Nothing. What lies below is seen, and can be pressed.
    Clear,
}

/// Something that lies on a [`Board`].
#[derive(Debug, Clone)]
pub struct Item<'a, K> {
    key: K,
    name: Cow<'a, str>,
    told: Option<String>,
    place: Rectangle,
    shape: Shape,
    /// Those of a line, else none.
    points: Vec<Point>,
    color: Option<Rgb>,
    fill: Fill,
    line: Option<f32>,
    icon: Option<Glyph>,
    shows_name: bool,
}

impl<'a, K> Item<'a, K> {
    /// An item with this name at this place. The numbers are points at 100 percent. The key is what
    /// the program knows it by.
    pub fn new(key: K, name: impl Into<Cow<'a, str>>, place: Rectangle) -> Self {
        Self {
            key,
            name: name.into(),
            told: None,
            place,
            shape: Shape::Box,
            points: Vec::new(),
            color: None,
            fill: Fill::Tint,
            line: None,
            icon: None,
            shows_name: true,
        }
    }

    /// A line from point to point. One with two of them is taken at its ends, a longer one as a whole.
    /// Its name is only for whoever cannot see it.
    pub fn along(key: K, name: impl Into<Cow<'a, str>>, points: impl Into<Vec<Point>>) -> Self {
        let points = points.into();
        let place = view::spanned(&points);
        Self {
            shape: Shape::Line,
            points,
            shows_name: false,
            ..Self::new(key, name, place)
        }
    }

    /// Something that is no number makes it one that is not shown.
    fn is_sane(&self) -> bool {
        // The least of a number and none is the number, so the area alone does not tell.
        let are_numbers = |at: &Point| at.x.is_finite() && at.y.is_finite();
        view::is_sane(self.place) && self.points.iter().all(are_numbers)
    }

    /// Its form, else a box.
    #[must_use]
    pub fn shape(mut self, shape: Shape) -> Self {
        self.shape = shape;
        self
    }

    /// A colour of its own. Its edge has it, and its ground a little of it.
    #[must_use]
    pub fn color(mut self, color: Rgb) -> Self {
        self.color = Some(color);
        self
    }

    /// What is within its edge, else a tint.
    #[must_use]
    pub fn fill(mut self, fill: Fill) -> Self {
        self.fill = fill;
        self
    }

    /// How wide its line or its edge is at 100 percent. Without it that is one point, however close it
    /// is.
    #[must_use]
    pub fn line(mut self, width: f32) -> Self {
        self.line = Some(width);
        self
    }

    /// Other words than its name for whoever cannot see it, such as what it is.
    #[must_use]
    pub fn told(mut self, words: impl Into<String>) -> Self {
        self.told = Some(words.into());
        self
    }

    /// Whether its name is written on it. A screen reader gets it anyway.
    #[must_use]
    pub fn shows_name(mut self, shows: bool) -> Self {
        self.shows_name = shows;
        self
    }

    /// A sign above the name.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Glyph>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Whether a point of the board lies on it. Lines are thin, so `near` them is enough.
    fn covers(&self, at: Point, near: f32) -> bool {
        let place = self.place;
        let near = near + self.line.unwrap_or(0.0) / 2.0;
        if !self.points.is_empty() {
            return place.expand(near).contains(at) && view::far(&self.points, at) <= near;
        }
        if self.fill == Fill::Clear {
            let inside = place.shrink(near);
            let has_inside = inside.width > 0.0 && inside.height > 0.0;
            return self.holds(place.expand(near), at) && !(has_inside && self.holds(inside, at));
        }
        self.holds(place, at)
    }

    fn holds(&self, place: Rectangle, at: Point) -> bool {
        if !place.contains(at) {
            return false;
        }
        let middle = place.center();
        let x = (at.x - middle.x).abs() / (place.width / 2.0);
        let y = (at.y - middle.y).abs() / (place.height / 2.0);
        match self.shape {
            Shape::Box | Shape::Line | Shape::Arrow => true,
            Shape::Round => x.hypot(y) <= 1.0,
            Shape::Diamond => x + y <= 1.0,
        }
    }
}

/// What somebody did on a board.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Event<K> {
    /// Something else is to be in sight. It is always a [`View::At`], also as the answer to a
    /// [`View::Fit`] or to a view that goes too far.
    View(View),
    /// Only these items are to be chosen.
    Choose(Vec<K>),
    /// The items are to be changed like this. It is what was seen, after the [rule](Board::rule) of
    /// the program.
    Change(Change<K>),
    /// A double click, or Enter: the item is to be opened, or on a free place there is to be a new
    /// one.
    Open {
        /// The item, or none for a free place.
        item: Option<K>,
        /// The place on the board.
        at: Point,
    },
    /// A right click, or the menu key. An item is chosen by then.
    Menu {
        /// The item, or none for a free place.
        item: Option<K>,
        /// The place on the board.
        at: Point,
        /// Where the menu belongs, in the window.
        place: Point,
    },
    /// The [pen](Board::pen) has drawn this.
    Draw(Drawn),
    /// Delete or Backspace: what is chosen is to go.
    Remove,
}

/// What a program can paint itself, for [`Board::paint`]. The places are in points of the board as
/// it is seen, from its upper left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Part<'p, K> {
    /// Below the items, such as lines from one to another.
    Ground,
    /// On an item, below its name.
    Item(&'p K, Rectangle),
    /// Over all items.
    Over,
}

type Send<'a, K, Message> = Box<dyn Fn(Event<K>) -> Message + 'a>;
type Under<'a, R> = Box<dyn Fn(&mut R, Rectangle, &Plan) + 'a>;
type Rule<'a, K> = Box<dyn Fn(Change<K>) -> Option<Change<K>> + 'a>;
type Paints<'a, K, R> = Box<dyn Fn(Part<'_, K>, &mut Frame<R>, &Theme, &Plan) + 'a>;
type Pen<'a, K> = Box<dyn Fn(&Drawn) -> Option<Item<'a, K>> + 'a>;
type Words<'a> = Box<dyn Fn(Rectangle) -> String + 'a>;

/// A large surface with items, made by [`board`].
pub struct Board<'a, K, Message, R = iced_widget::Renderer>
where
    R: geometry::Renderer,
{
    label: String,
    view: View,
    items: Vec<Item<'a, K>>,
    chosen: Vec<K>,
    grid: f32,
    shows_grid: bool,
    snapping: bool,
    zooms: (f32, f32),
    least: Size,
    overview: Option<String>,
    area: Option<Rectangle>,
    rulers: bool,
    tells_size: bool,
    pen: Option<Pen<'a, K>>,
    words: Words<'a>,
    under: Option<Under<'a, R>>,
    sheets: Option<Sheets<'a, Message>>,
    paint: Option<Paints<'a, K, R>>,
    rule: Option<Rule<'a, K>>,
    on_event: Option<Send<'a, K, Message>>,
    id: Option<Id>,
    width: Length,
    height: Length,
    look: look::Board,
}

/// A surface with these items, the last one on top. The label says what it is to whoever cannot see
/// it. It only shows them until [`Board::on_event`] gives it a message.
///
/// An item with a place that is no number is not shown.
pub fn board<'a, K, Message, R>(
    label: impl Into<String>,
    view: View,
    items: impl IntoIterator<Item = Item<'a, K>>,
) -> Board<'a, K, Message, R>
where
    R: geometry::Renderer,
{
    let items = items.into_iter();
    Board {
        label: label.into(),
        view,
        items: items.filter(Item::is_sane).collect(),
        chosen: Vec::new(),
        grid: 0.0,
        shows_grid: false,
        snapping: true,
        zooms: (0.1, 4.0),
        least: Size::new(16.0, 16.0),
        overview: None,
        area: None,
        rulers: false,
        tells_size: false,
        pen: None,
        words: Box::new(|place| {
            let [x, y, width, height] = [place.x, place.y, place.width, place.height]
                // No minus before a zero.
                .map(|number| number.round() + 0.0);
            format!("{x}, {y}, {width} × {height}")
        }),
        under: None,
        sheets: None,
        paint: None,
        rule: None,
        on_event: None,
        id: None,
        width: Length::Fill,
        height: Length::Fill,
        look: look::Board::usual(),
    }
}

impl<'a, K, Message, R> Board<'a, K, Message, R>
where
    R: geometry::Renderer,
{
    /// The items that are chosen.
    #[must_use]
    pub fn chosen(mut self, chosen: impl IntoIterator<Item = K>) -> Self {
        self.chosen = chosen.into_iter().collect();
        self
    }

    /// What is dragged comes to lines that are so far apart, unless a neighbour pulls. The arrows go
    /// so far, too. `is_seen` says whether the lines are painted.
    #[must_use]
    pub fn grid(mut self, apart: f32, is_seen: bool) -> Self {
        self.grid = if apart.is_finite() {
            apart.max(0.0)
        } else {
            0.0
        };
        self.shows_grid = is_seen;
        self
    }

    /// Whether the grid and the neighbours pull, for a switch of the program. While Alt is held
    /// nothing does.
    #[must_use]
    pub fn snapping(mut self, snapping: bool) -> Self {
        self.snapping = snapping;
        self
    }

    /// From how far to how close one can go, else from 0.1 to 4. 1 is 100 percent.
    #[must_use]
    pub fn zooms(mut self, zooms: RangeInclusive<f32>) -> Self {
        let least = zooms.start().max(0.001);
        self.zooms = (least, zooms.end().max(least));
        self
    }

    /// Nobody makes an item smaller than this, else 16 by 16.
    #[must_use]
    pub fn least(mut self, least: impl Into<Size>) -> Self {
        self.least = least.into();
        self
    }

    /// A small map in the lower right corner with all items and what is in sight. A press leads there.
    /// The label is for whoever cannot see it. A small board does not show it, nor one that shows all
    /// items anyway.
    #[must_use]
    pub fn overview(mut self, label: impl Into<String>) -> Self {
        self.overview = Some(label.into());
        self
    }

    /// A part that belongs to it also where no item lies, such as a sheet of paper.
    #[must_use]
    pub fn area(mut self, area: Rectangle) -> Self {
        self.area = view::is_sane(area).then_some(area);
        self
    }

    /// A ruler above and one on the left, in the numbers of the board, with a mark for the pointer.
    #[must_use]
    pub fn rulers(mut self, shows: bool) -> Self {
        self.rulers = shows;
        self
    }

    /// Whether the size of an item stands beside it while it changes or is drawn.
    #[must_use]
    pub fn tells_size(mut self, tells: bool) -> Self {
        self.tells_size = tells;
        self
    }

    /// The pointer draws something new instead of choosing. The closure says what comes of the way
    /// that the pointer went, and that is seen until it lets go. Then the board sends
    /// [`Event::Draw`], or nothing when the closure gave none. The key of that item does not matter.
    ///
    /// Enter draws in the middle of what is in sight, as if somebody had dragged a small box there.
    #[must_use]
    pub fn pen(mut self, pen: impl Fn(&Drawn) -> Option<Item<'a, K>> + 'a) -> Self {
        self.pen = Some(Box::new(pen));
        self
    }

    /// Words for the place of an item, for whoever cannot see it. Else they are its numbers.
    #[must_use]
    pub fn words(mut self, words: impl Fn(Rectangle) -> String + 'a) -> Self {
        self.words = Box::new(words);
        self
    }

    /// Its items are pages to look at.
    #[cfg(feature = "print")]
    pub(crate) fn sheets(mut self, sheets: Sheets<'a, Message>) -> Self {
        self.sheets = Some(sheets);
        self
    }

    /// Paints below all with the renderer itself, because a canvas has pictures only when the program
    /// switched them on for it. It gets where the board is in the window.
    #[cfg(feature = "annotate")]
    pub(crate) fn under(mut self, under: impl Fn(&mut R, Rectangle, &Plan) + 'a) -> Self {
        self.under = Some(Box::new(under));
        self
    }

    /// Paints what the program wants to show itself, see [`Part`]. It is painted with each picture.
    #[must_use]
    pub fn paint(mut self, paint: impl Fn(Part<'_, K>, &mut Frame<R>, &Theme, &Plan) + 'a) -> Self {
        self.paint = Some(Box::new(paint));
        self
    }

    /// What is allowed. It gets each change that somebody tries out and gives back what is to come of
    /// it: the same, another one, also with more items that give way, or nothing.
    #[must_use]
    pub fn rule(mut self, rule: impl Fn(Change<K>) -> Option<Change<K>> + 'a) -> Self {
        self.rule = Some(Box::new(rule));
        self
    }

    /// What is sent when somebody does something.
    #[must_use]
    pub fn on_event(mut self, on_event: impl Fn(Event<K>) -> Message + 'a) -> Self {
        self.on_event = Some(Box::new(on_event));
        self
    }

    /// The name for iced's `focus`, and for operations that look for the board.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How wide it is, else as wide as there is room.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// How high it is, else as high as there is room.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Board) -> Self {
        self.look = look;
        self
    }
}

impl<'a, K, Message, R> From<Board<'a, K, Message, R>> for Element<'a, Message, R>
where
    K: Clone + Eq + Hash + 'static,
    Message: 'a,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    fn from(board: Board<'a, K, Message, R>) -> Self {
        Element::new(widget::Surface::new(board))
    }
}

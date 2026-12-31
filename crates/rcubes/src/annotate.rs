//! A picture with notes on it: boxes, arrows, words, numbers, covered places, and a part that is cut
//! out.
//!
//! The program keeps the [`Notes`] and hands each [`Event`] to [`Notes::update`]. They are data in the
//! dots of the picture, so they stay at their places at each zoom, and the program can store them or
//! paint them into a file.
//!
//! **A [covered](Kind::Cover) place is covered only on the screen.** Whoever saves the picture has to
//! paint over it in the file, too, or everybody can still see what is below.
//!
//! It is a [`board`](mod@crate::board), so it moves, comes closer and answers to the keys like that. It
//! needs the feature `annotate`.
//!
//! ```
//! use rcubes::Element;
//! use rcubes::annotate::{Event, Notes, annotate};
//! use rcubes::image::Handle;
//!
//! struct App {
//!     photo: Handle,
//!     notes: Notes,
//! }
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Notes(Event),
//! }
//!
//! fn view(app: &App) -> Element<'_, Message> {
//!     annotate("Garden", app.photo.clone(), &app.notes, Message::Notes).into()
//! }
//!
//! fn update(app: &mut App, Message::Notes(event): Message) {
//!     app.notes.update(event);
//! }
//! ```

mod crop;
mod notes;
#[cfg(test)]
mod tests;

use iced_core::image::{self, Image};
use iced_core::widget::Id;
use iced_core::{Color, Font, Length, Pixels, Point, Rectangle, Size, Vector, text};
use iced_widget::graphics::geometry;

use crate::board::{self, Board, Fill, Item, Part, Shape, board};
use crate::image::{FilterMethod, Handle};
use crate::theme::Rgb;
use crate::{Element, look};

pub use notes::{Kind, Mark, Notes, Tool};

/// What a thing on the picture is known by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Mark(u32),
    Crop,
}

/// What somebody did with the picture, for [`Notes::update`].
#[derive(Debug, Clone, PartialEq)]
pub struct Event(board::Event<Key>);

impl Event {
    /// A note was opened, by a double click or with Enter. A program shows the field for its words
    /// then.
    pub fn opened(&self) -> Option<u32> {
        match self.0 {
            board::Event::Open {
                item: Some(Key::Mark(mark)),
                ..
            } => Some(mark),
            _ => None,
        }
    }

    /// Somebody asked for a menu: for which note, if any, and where in the window.
    pub fn asked(&self) -> Option<(Option<u32>, Point)> {
        let board::Event::Menu { item, place, .. } = self.0 else {
            return None;
        };
        let mark = match item {
            Some(Key::Mark(mark)) => Some(mark),
            _ => None,
        };
        Some((mark, place))
    }
}

type Names<'a> = Box<dyn Fn(Kind) -> String + 'a>;
type Send<'a, Message> = Box<dyn Fn(Event) -> Message + 'a>;

/// A picture with notes, made by [`annotate`].
pub struct Annotate<'a, Message> {
    label: String,
    picture: Handle,
    notes: &'a Notes,
    on_event: Send<'a, Message>,
    names: Names<'a>,
    crop: String,
    rulers: bool,
    text: Option<Pixels>,
    look: Option<look::Board>,
    id: Option<Id>,
    width: Length,
    height: Length,
}

/// A picture with these notes. The label says what it shows to whoever cannot see it.
///
/// The [`Notes`] know how large the picture is. It is painted as large as they say.
pub fn annotate<'a, Message>(
    label: impl Into<String>,
    picture: impl Into<Handle>,
    notes: &'a Notes,
    on_event: impl Fn(Event) -> Message + 'a,
) -> Annotate<'a, Message> {
    Annotate {
        label: label.into(),
        picture: picture.into(),
        notes,
        on_event: Box::new(on_event),
        names: Box::new(|kind| kind.name().to_owned()),
        crop: "Part to cut out".to_owned(),
        rulers: true,
        text: None,
        look: None,
        id: None,
        width: Length::Fill,
        height: Length::Fill,
    }
}

impl<'a, Message> Annotate<'a, Message> {
    /// What each kind of note is called, for whoever cannot see it. Without this the names are
    /// English.
    #[must_use]
    pub fn names(mut self, names: impl Fn(Kind) -> String + 'a) -> Self {
        self.names = Box::new(names);
        self
    }

    /// What the frame is called that cuts out a part.
    #[must_use]
    pub fn crop_name(mut self, name: impl Into<String>) -> Self {
        self.crop = name.into();
        self
    }

    /// Whether a ruler is above and on the left. It is when nothing else is said.
    #[must_use]
    pub fn rulers(mut self, shows: bool) -> Self {
        self.rulers = shows;
        self
    }

    /// How large words are, in dots of the picture. A large photo needs large ones.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Board) -> Self {
        self.look = Some(look);
        self
    }

    /// The name for iced's `focus`, and for operations that look for the picture.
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
}

/// A note as an item of the board.
fn item<'a>(key: Key, mark: &Mark, name: String) -> Item<'a, Key> {
    let words = mark.words.clone();
    let told = if words.is_empty() {
        name
    } else {
        format!("{name}: {words}")
    };
    let item = match mark.kind {
        Kind::Line | Kind::Arrow | Kind::Pen => Item::along(key, words, mark.points.clone()),
        _ => Item::new(key, words, mark.place()),
    };
    let item = match mark.kind {
        Kind::Box => item.fill(Fill::Clear).shows_name(false),
        Kind::Round => item.fill(Fill::Clear).shape(Shape::Round).shows_name(false),
        Kind::Line | Kind::Pen => item,
        Kind::Arrow => item.shape(Shape::Arrow),
        Kind::Text => item.fill(Fill::Full),
        Kind::Number => item.fill(Fill::Full).shape(Shape::Round),
        Kind::Cover => item.fill(Fill::Full).shows_name(false),
    };
    item.color(mark.color).line(mark.width).told(told)
}

impl<'a, Message, R> From<Annotate<'a, Message>> for Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font>
        + geometry::Renderer
        + image::Renderer<Handle = Handle>
        + 'static,
{
    fn from(own: Annotate<'a, Message>) -> Self {
        let Annotate {
            notes,
            names,
            picture,
            on_event,
            ..
        } = own;
        let whole = Rectangle::with_size(notes.size());
        // A large photo is to be seen as a whole in a small window, too.
        let least = (SMALL / whole.width.max(whole.height)).min(0.1);
        let marks = notes.marks().map(|(id, mark)| {
            let key = Key::Mark(id);
            item(key, mark, names(mark.kind))
        });
        let mut items: Vec<_> = marks.collect();
        let crop = notes.crop();
        let crops = notes.tool() == Tool::Crop;
        if let Some(place) = crop.filter(|_| crops) {
            let frame = Item::new(Key::Crop, "", place).fill(Fill::Clear);
            items.push(frame.told(own.crop));
        }
        let look = own.look.unwrap_or_else(|| look::Board::usual().radius(0.0));
        let look = match own.text {
            Some(size) => look.text(size),
            None => look,
        };
        let chosen = notes.chosen().map(Key::Mark);
        let chosen: Vec<_> = if crops {
            crop.map(|_| Key::Crop).into_iter().collect()
        } else {
            chosen.collect()
        };
        let mut board: Board<'a, Key, Message, R> = board(own.label, notes.view(), items)
            .chosen(chosen)
            .area(whole)
            .zooms(least..=4.0)
            .rulers(own.rulers)
            .tells_size(true)
            .width(own.width)
            .height(own.height)
            .look(look)
            .on_event(move |event| on_event(Event(event)))
            .rule(move |change| notes.allows(change))
            .under(move |renderer: &mut R, bounds, plan| {
                let place = plan.place(whole) + Vector::new(bounds.x, bounds.y);
                // Close by one sees the dots, and further away none is lost.
                let filter = if plan.zoom >= 2.0 {
                    FilterMethod::Nearest
                } else {
                    FilterMethod::Linear
                };
                let image = Image::new(picture.clone()).filter_method(filter);
                renderer.draw_image(image, place, bounds);
            })
            .paint(move |part, frame, _, plan| match part {
                Part::Over => {
                    let Some(crop) = crop else {
                        return;
                    };
                    // fixed-colour: what is cut off is dark in every look
                    let dark = Color::BLACK.scale_alpha(0.55);
                    for rest in rests(plan.place(whole), plan.place(crop)) {
                        frame.fill_rectangle(rest.position(), rest.size(), dark);
                    }
                }
                Part::Ground | Part::Item(..) => {}
            });
        if let Some(id) = own.id {
            board = board.id(id);
        }
        let draws = match notes.tool() {
            Tool::Choose => false,
            Tool::Crop => crop.is_none(),
            Tool::Draw(_) => true,
        };
        if draws {
            board = board.pen(move |drawn| {
                if crops {
                    let place = notes.cut(drawn)?;
                    return Some(Item::new(Key::Crop, "", place).fill(Fill::Clear));
                }
                let mark = notes.sketch(drawn)?;
                Some(item(Key::Crop, &mark, String::new()))
            });
        }
        board.into()
    }
}

/// What lies around the part that is cut out.
fn rests(whole: Rectangle, crop: Rectangle) -> [Rectangle; 4] {
    let high = |y: f32, height: f32| Rectangle {
        y,
        height: height.max(0.0),
        ..whole
    };
    let wide = |x: f32, width: f32| Rectangle {
        x,
        width: width.max(0.0),
        ..crop
    };
    [
        high(whole.y, crop.y - whole.y),
        high(
            crop.y + crop.height,
            whole.y + whole.height - crop.y - crop.height,
        ),
        wide(whole.x, crop.x - whole.x),
        wide(
            crop.x + crop.width,
            whole.x + whole.width - crop.x - crop.width,
        ),
    ]
}

/// So small on the screen a picture can become at least.
const SMALL: f32 = 100.0;
/// A colour that is seen on most pictures.
// fixed-colour: it is painted on a picture, not on the ground of the look
const RED: Rgb = Rgb([214, 40, 40]);
/// What covers a place.
// fixed-colour: nobody is to see through it, and black says that something is gone
const BLACK: Rgb = Rgb([0, 0, 0]);
/// How large a number is, and words that nobody gave a size.
const NUMBER: Size = Size::new(32.0, 32.0);
const WORDS: Size = Size::new(140.0, 36.0);

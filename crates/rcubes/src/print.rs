//! How a document looks on paper, and what is to be printed of it.
//!
//! The program keeps a [`Preview`], hands each [`Event`] to [`Preview::update`], and paints each page
//! itself, with the same code that writes the file for the printer. Only the pages in sight are
//! painted, so a thousand of them cost no more than one.
//!
//! A page is said once with [`Shown::draw`], as texts, lines, areas and pictures on a [`Page`]. With
//! the feature `pdf`, the module `pdf` writes the same pages to a file and opens it in the viewer of
//! the system, and people print from there. With [`Shown::paint`] the program paints on the canvas
//! itself, and writes its file itself.
//!
//! **Nothing here talks to a printer.** [`settings`] tells the program that somebody wants to print,
//! and the [`Setup`] says what.
//!
//! The pages lie on a [`board`](mod@crate::board). It needs the feature `print`.
//!
//! ```
//! use iced_widget::canvas::Text;
//! use rcubes::Element;
//! use rcubes::print::{Event, Paper, Preview, Setup, preview};
//!
//! struct App {
//!     seen: Preview,
//! }
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Seen(Event),
//! }
//!
//! fn new() -> App {
//!     App {
//!         seen: Preview::new(Setup::new(Paper::A4), 12),
//!     }
//! }
//!
//! fn view(app: &App) -> Element<'_, Message> {
//!     preview("Letter", &app.seen, Message::Seen)
//!         .paint(|sheet, frame| {
//!             frame.fill_text(Text {
//!                 content: format!("Page {}", sheet.page),
//!                 position: sheet.content.position(),
//!                 size: 12.0.into(),
//!                 ..Text::default()
//!             });
//!         })
//!         .into()
//! }
//!
//! fn update(app: &mut App, Message::Seen(event): Message) {
//!     app.seen.update(event);
//! }
//! ```

mod form;
mod lines;
mod page;
mod paper;
#[cfg(feature = "pdf")]
pub mod pdf;
mod preview;
#[cfg(test)]
mod tests;

use iced_core::widget::Id;
use iced_core::{Font, Length, Rectangle, Size, text};
use iced_widget::canvas::{Frame, LineDash, Path, Stroke};
use iced_widget::graphics::geometry;

use crate::board::{self, Board, Fill, Item, Part, Sheets, Turn, board};
use crate::theme::{Colors, Rgb};
use crate::{Element, look};

pub use form::{Changed, Form, Words, settings};
pub use lines::lines;
pub use page::{Line, Page, Style};
pub use paper::{Margins, Paper, Setup, mm};
pub use preview::{Pages, Preview, Zoom};

/// What somebody did with the pages, for [`Preview::update`].
#[derive(Debug, Clone, PartialEq)]
pub struct Event(Sent);

#[derive(Debug, Clone, PartialEq)]
enum Sent {
    Board(board::Event<usize>),
    Turn(Turn),
    Came(f32),
    Resized(f32),
    Go(usize),
}

impl Event {
    /// Goes to a page, for a button of the program that sends what the pages send.
    pub fn go(page: usize) -> Self {
        Self(Sent::Go(page))
    }
}

/// A page that is to be painted. Everything is in points of the paper, 72 to the inch, from its upper
/// left corner on, at each zoom.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sheet {
    /// Which one, from 1 on.
    pub page: usize,
    /// How many there are.
    pub count: usize,
    /// How large it is.
    pub size: Size,
    /// The part within the margins.
    pub content: Rectangle,
}

type Send<'a, Message> = Box<dyn Fn(Event) -> Message + 'a>;
type Paint<'a, R> = Box<dyn Fn(&Sheet, &mut Frame<R>) + 'a>;
type Draw<'a> = Box<dyn Fn(&Sheet, &mut Page) + 'a>;
type Names<'a> = Box<dyn Fn(usize, usize) -> String + 'a>;

/// The pages of a document, made by [`preview`].
pub struct Shown<'a, Message, R = iced_widget::Renderer>
where
    R: geometry::Renderer,
{
    label: String,
    preview: &'a Preview,
    on_event: Send<'a, Message>,
    paint: Option<Paint<'a, R>>,
    draw: Option<Draw<'a>>,
    names: Names<'a>,
    margins: bool,
    look: look::Board,
    id: Option<Id>,
    width: Length,
    height: Length,
}

/// The pages of a document as they come out of the printer. The label says what it is to whoever
/// cannot see it. They are empty until [`Shown::draw`] or [`Shown::paint`] says what is on them.
///
/// The paper is white in every look, because it is.
pub fn preview<'a, Message, R>(
    label: impl Into<String>,
    preview: &'a Preview,
    on_event: impl Fn(Event) -> Message + 'a,
) -> Shown<'a, Message, R>
where
    R: geometry::Renderer,
{
    Shown {
        label: label.into(),
        preview,
        on_event: Box::new(on_event),
        paint: None,
        draw: None,
        names: Box::new(|page, count| format!("Page {page} of {count}")),
        margins: false,
        look: look::Board::usual().radius(0.0),
        id: None,
        width: Length::Fill,
        height: Length::Fill,
    }
}

impl<'a, Message, R> Shown<'a, Message, R>
where
    R: geometry::Renderer,
{
    /// Says what is on a page, with the same function that `pdf::Document` takes. So the preview and
    /// the file show the same, and lines end at the same words. What goes beyond its edge is cut off.
    #[must_use]
    pub fn draw(mut self, draw: impl Fn(&Sheet, &mut Page) + 'a) -> Self {
        self.draw = Some(Box::new(draw));
        self
    }

    /// Paints a page on the canvas of iced, before [`Shown::draw`]. What goes beyond its edge is cut
    /// off. What is painted twice at the same place lies in this order, but all texts lie above all
    /// areas.
    ///
    /// The canvas may break a text elsewhere when it is enlarged. [`lines`] breaks it once for every
    /// zoom.
    #[must_use]
    pub fn paint(mut self, paint: impl Fn(&Sheet, &mut Frame<R>) + 'a) -> Self {
        self.paint = Some(Box::new(paint));
        self
    }

    /// What a page is called for whoever cannot see it, with its number and how many there are.
    /// Without this it is English.
    #[must_use]
    pub fn names(mut self, names: impl Fn(usize, usize) -> String + 'a) -> Self {
        self.names = Box::new(names);
        self
    }

    /// Whether a fine line shows where the margins are.
    #[must_use]
    pub fn shows_margins(mut self, shows: bool) -> Self {
        self.margins = shows;
        self
    }

    /// Draws what lies around the pages as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Board) -> Self {
        self.look = look;
        self
    }

    /// The name for iced's `focus`, and for operations that look for the pages.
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

impl<'a, Message, R> From<Shown<'a, Message, R>> for Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    fn from(own: Shown<'a, Message, R>) -> Self {
        let Shown {
            preview,
            on_event,
            names,
            paint,
            draw,
            margins,
            ..
        } = own;
        let on_event = std::rc::Rc::new(on_event);
        let count = preview.count();
        let setup = preview.setup();
        let (size, content) = (setup.page(), setup.content());
        // fixed-colour: paper is white in every look
        let white = Rgb([255, 255, 255]);
        let items = preview.seen().map(|page| {
            Item::new(page, "", preview.place(page))
                .fill(Fill::Full)
                .color(white)
                .told(names(page, count))
        });
        // With one page alone there is nothing to tell apart.
        let chosen = (preview.pages() != Pages::One && count > 0).then_some(preview.page());
        let (sends, turns) = (on_event.clone(), on_event.clone());
        let (comes, resizes) = (on_event.clone(), on_event);
        let mut board: Board<'a, usize, Message, R> = board(own.label, preview.view(), items)
            .chosen(chosen)
            .area(preview.whole())
            .zooms(preview::ZOOMS.0..=preview::ZOOMS.1)
            .width(own.width)
            .height(own.height)
            .look(own.look)
            .words(|_| String::new())
            .on_event(move |event| sends(Event(Sent::Board(event))))
            .sheets(Sheets {
                turn: Box::new(move |turn| {
                    let is_there =
                        matches!(turn, Turn::Whole | Turn::Wide) || preview.turned(turn).is_some();
                    is_there.then(|| turns(Event(Sent::Turn(turn))))
                }),
                came: Box::new(move |zoom| comes(Event(Sent::Came(zoom)))),
                resized: Box::new(move |top| resizes(Event(Sent::Resized(top)))),
                knows: preview.percent().is_some(),
                first: *preview.seen().start(),
                count,
            })
            .paint(move |part, frame, theme, plan| {
                let Part::Item(page, place) = part else {
                    return;
                };
                let edge = Colors::of(theme).field_border();
                let line = Stroke::default().with_color(edge.into());
                frame.stroke_rectangle(place.position(), place.size(), line);
                let sheet = Sheet {
                    page: *page,
                    count,
                    size,
                    content,
                };
                let zoom = plan.zoom * preview::SCALE;
                if margins {
                    // fixed-colour: it lies on white paper
                    let gray = Rgb([120, 120, 120]);
                    let at =
                        place.position() + (content.position() - iced_core::Point::ORIGIN) * zoom;
                    let within = Path::rectangle(at, content.size() * zoom);
                    let dashes = Stroke {
                        line_dash: LineDash {
                            segments: &[3.0, 3.0],
                            offset: 0,
                        },
                        ..Stroke::default().with_color(gray.into())
                    };
                    frame.stroke(&within, dashes);
                }
                if let Some(paint) = &paint {
                    frame.with_clip(place, |frame| {
                        frame.translate(place.position() - iced_core::Point::ORIGIN);
                        frame.scale(zoom);
                        paint(&sheet, frame);
                    });
                }
                if let Some(draw) = &draw {
                    let mut page = Page::new(sheet);
                    draw(&sheet, &mut page);
                    page.show(
                        frame,
                        place.position() - iced_core::Point::ORIGIN,
                        zoom,
                        place,
                    );
                }
            });
        if let Some(id) = own.id {
            board = board.id(id);
        }
        board.into()
    }
}

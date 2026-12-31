//! What is on a page, as a list. The preview shows it, and the PDF is written from it.
//!
//! What a widget draws is only paths and pictures of letters in the end. Here a text stays a text, so
//! it can be searched and copied in the file, and its lines are broken once for both.

use iced_core::alignment::{Horizontal, Vertical};
use iced_core::text::{Alignment, LineHeight, Paragraph as _, Shaping, Text, Wrapping};
use iced_core::{Color, Font, Pixels, Point, Rectangle, Size, Vector};
use iced_graphics::geometry::{self, Frame, Path, Stroke};
use iced_graphics::text::Paragraph;

use super::{Sheet, lines};
use crate::text::{Cut, shorten, there};

/// How a text on a page is set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    size: f32,
    high: f32,
    font: Font,
    color: Color,
    align: Horizontal,
}

impl Style {
    /// Black letters of so many points in the usual font, from the left. A line is 1.2 times as high.
    pub fn new(size: f32) -> Self {
        let size = lines::sane(size).0;
        Self {
            size,
            high: size * 1.2,
            font: Font::DEFAULT,
            // fixed-colour: it lies on white paper
            color: Color::BLACK,
            align: Horizontal::Left,
        }
    }

    /// Another font. One that the program brings along has to be loaded first. Where no font is slanted or
    /// narrow as this one, the letters are upright and of the usual width.
    #[must_use]
    pub const fn font(mut self, font: Font) -> Self {
        self.font = font;
        self
    }

    /// Another colour. The paper is white.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// How high a line is, in points.
    #[must_use]
    pub fn line_height(mut self, high: f32) -> Self {
        self.high = lines::sane(high).0;
        self
    }

    /// Whether a text goes to the right from its place, to both sides, or ends there.
    #[must_use]
    pub const fn align(mut self, align: Horizontal) -> Self {
        self.align = align;
        self
    }

    /// How high a line is, in points, to count how many have room.
    pub const fn height(&self) -> f32 {
        self.high
    }

    /// How wide a line is, in points.
    pub fn width(&self, line: &str) -> f32 {
        if line.is_empty() {
            return 0.0;
        }
        self.laid(line).min_width()
    }

    /// The lines of a text, each no wider than `width`. A program that needs them for the number of
    /// pages breaks a text once and hands parts of them to [`Page::lines`].
    pub fn lines(&self, text: &str, width: f32) -> Vec<String> {
        lines::broken(text, width, |word| self.width(word))
    }

    /// One line, shortened with an ellipsis at its end where it is wider than `width`.
    pub fn fitted(&self, line: &str, width: f32) -> String {
        shorten(line, Cut::End, |part| self.width(part) <= width).unwrap_or_else(|| line.to_owned())
    }

    /// A line as it is set, the same for the measure, the preview and the PDF.
    pub(super) fn laid(&self, line: &str) -> Paragraph {
        Paragraph::with_text(Text {
            content: line,
            bounds: Size::INFINITE,
            size: Pixels(self.size),
            line_height: LineHeight::Absolute(Pixels(self.high)),
            font: there(self.font),
            // With another one, iced loses a line that is written from the right in a room without end.
            align_x: Alignment::Default,
            align_y: Vertical::Top,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::default(),
        })
    }

    /// How far the left edge of so wide a line is before the place it was given.
    pub(super) fn before(&self, width: impl FnOnce() -> f32) -> f32 {
        match self.align {
            Horizontal::Left => 0.0,
            Horizontal::Center => width() / 2.0,
            Horizontal::Right => width(),
        }
    }

    #[cfg(feature = "pdf")]
    pub(super) const fn ink(&self) -> Color {
        self.color
    }
}

/// A line that is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    /// How thick it is, in points.
    pub width: f32,
    /// Its colour.
    pub color: Color,
}

impl Line {
    /// So many points thick.
    pub const fn new(width: f32, color: Color) -> Self {
        Self { width, color }
    }
}

/// What lies on a page. All numbers are sound: finite, and nothing without a size.
#[derive(Debug, Clone)]
pub(super) enum Mark {
    Words(String, Point, Style),
    Line(Point, Point, Line),
    Area(Rectangle, f32, Color),
    Outline(Rectangle, f32, Line),
    #[cfg(feature = "image")]
    Picture(Rectangle, iced_core::image::Handle),
    Clip(Rectangle, Vec<Mark>),
}

/// A page of a document. The program says what is on it, in points from the upper left corner of the
/// paper on, 72 to the inch. [`mm`](super::mm) makes points of millimetres.
///
/// Texts lie above pictures, and pictures above areas and lines. Within each kind, the later one lies
/// above. A canvas can do no more, and the PDF does the same.
#[derive(Debug, Clone)]
pub struct Page {
    pub(super) sheet: Sheet,
    pub(super) marks: Vec<Mark>,
}

impl Page {
    pub(super) const fn new(sheet: Sheet) -> Self {
        Self {
            sheet,
            marks: Vec::new(),
        }
    }

    /// Writes a text. Its lines end where the text says so and nowhere else. The place is its upper
    /// left corner, or the middle or the right end of its upper edge, as [`Style::align`] says.
    ///
    /// Returns how high it is.
    pub fn text(&mut self, text: &str, at: Point, style: Style) -> f32 {
        self.lines(text.lines(), at, style)
    }

    /// Writes a text and breaks its lines, so that none is wider than `width`. The place is the upper
    /// left corner of the room it has, however the lines are aligned in it.
    ///
    /// Returns how high it is. Nothing goes on to the next page: for a text that may be longer,
    /// [`Style::lines`] and [`Page::lines`] are there.
    pub fn paragraph(&mut self, text: &str, at: Point, width: f32, style: Style) -> f32 {
        let beside = match style.align {
            Horizontal::Left => 0.0,
            Horizontal::Center => width / 2.0,
            Horizontal::Right => width,
        };
        let lines = style.lines(text, width);
        self.lines(&lines, at + Vector::new(beside, 0.0), style)
    }

    /// Writes lines that are broken already, below each other. The place is as with [`Page::text`].
    ///
    /// Returns how high they are.
    pub fn lines<T: AsRef<str>>(
        &mut self,
        lines: impl IntoIterator<Item = T>,
        at: Point,
        style: Style,
    ) -> f32 {
        let (mut count, mut below) = (0.0, 0.0);
        for line in lines {
            let line = line.as_ref();
            let at = at + Vector::new(0.0, below);
            if !line.is_empty() && finite(&[at.x, at.y]) {
                self.marks.push(Mark::Words(line.to_owned(), at, style));
            }
            count += 1.0;
            below = style.high * count;
        }
        below
    }

    /// Draws a straight line.
    pub fn line(&mut self, from: Point, to: Point, line: Line) {
        if finite(&[from.x, from.y, to.x, to.y]) && drawn(line) && from != to {
            self.marks.push(Mark::Line(from, to, line));
        }
    }

    /// Fills an area. The corners are round by `radius`, 0 is square.
    pub fn area(&mut self, place: Rectangle, radius: f32, color: Color) {
        if solid(place) {
            let radius = round(place, radius);
            self.marks.push(Mark::Area(place, radius, color));
        }
    }

    /// Draws a line round an area. The middle of the line is on its edge.
    pub fn outline(&mut self, place: Rectangle, radius: f32, line: Line) {
        if solid(place) && drawn(line) {
            let radius = round(place, radius);
            self.marks.push(Mark::Outline(place, radius, line));
        }
    }

    /// Puts a picture into this place, as wide and as high as that. It needs the feature `image`, and
    /// the program chooses the kinds of files with the features of iced, as for every picture.
    #[cfg(feature = "image")]
    pub fn picture(&mut self, picture: impl Into<iced_core::image::Handle>, place: Rectangle) {
        if solid(place) {
            self.marks.push(Mark::Picture(place, picture.into()));
        }
    }

    /// Cuts off what goes beyond this place, of all that is painted within.
    ///
    /// The software renderer of iced cuts only pictures in the preview. For a text in a cell,
    /// [`Style::fitted`] is the better way, because it shows that something is missing.
    pub fn clip(&mut self, place: Rectangle, paint: impl FnOnce(&mut Self)) {
        let mut inner = Self::new(self.sheet);
        paint(&mut inner);
        if solid(place) && !inner.marks.is_empty() {
            self.marks.push(Mark::Clip(place, inner.marks));
        }
    }

    /// The page as the preview shows it, with its upper left corner at `origin` of the canvas.
    pub(super) fn show<R: geometry::Renderer>(
        &self,
        frame: &mut Frame<R>,
        origin: Vector,
        zoom: f32,
        clip: Rectangle,
    ) {
        show(&self.marks, frame, origin, zoom, clip);
    }
}

fn finite(numbers: &[f32]) -> bool {
    numbers.iter().all(|number| number.is_finite())
}

fn drawn(line: Line) -> bool {
    line.width.is_finite() && line.width > 0.0
}

fn solid(place: Rectangle) -> bool {
    finite(&[place.x, place.y, place.width, place.height])
        && place.width > 0.0
        && place.height > 0.0
}

/// No more than half of the shorter side.
fn round(place: Rectangle, radius: f32) -> f32 {
    let most = place.width.min(place.height) / 2.0;
    if radius.is_finite() {
        radius.clamp(0.0, most)
    } else {
        0.0
    }
}

fn show<R: geometry::Renderer>(
    marks: &[Mark],
    frame: &mut Frame<R>,
    origin: Vector,
    zoom: f32,
    clip: Rectangle,
) {
    let cuts = |mark: &Mark| matches!(mark, Mark::Clip(..));
    // A canvas on the graphics card puts parts that are cut below all others of the same frame. So
    // each run between them gets a frame of its own, too, and the order stays.
    for run in marks.chunk_by(|one, two| !cuts(one) && !cuts(two)) {
        if let [Mark::Clip(place, inner)] = run {
            if let Some(clip) = (*place * zoom + origin).intersection(&clip) {
                show(inner, frame, origin, zoom, clip);
            }
            continue;
        }
        frame.with_clip(clip, |frame| {
            frame.translate(origin);
            frame.scale(zoom);
            for mark in run {
                put(mark, frame, zoom);
            }
        });
    }
}

fn put<R: geometry::Renderer>(mark: &Mark, frame: &mut Frame<R>, zoom: f32) {
    let shape = |place: Rectangle, radius: f32| {
        if radius > 0.0 {
            Path::rounded_rectangle(place.position(), place.size(), radius.into())
        } else {
            Path::rectangle(place.position(), place.size())
        }
    };
    // A canvas does not enlarge how thick a line is.
    let stroke = |line: Line| {
        Stroke::default()
            .with_color(line.color)
            .with_width(line.width * zoom)
    };
    match mark {
        Mark::Words(words, at, style) => frame.fill_text(geometry::Text {
            content: words.clone(),
            position: *at - Vector::new(style.before(|| style.width(words)), 0.0),
            max_width: f32::INFINITY,
            color: style.color,
            size: Pixels(style.size),
            line_height: LineHeight::Absolute(Pixels(style.high)),
            font: there(style.font),
            align_x: Alignment::Default,
            align_y: Vertical::Top,
            shaping: Shaping::Advanced,
        }),
        Mark::Line(from, to, line) => frame.stroke(&Path::line(*from, *to), stroke(*line)),
        Mark::Area(place, radius, color) => frame.fill(&shape(*place, *radius), *color),
        Mark::Outline(place, radius, line) => frame.stroke(&shape(*place, *radius), stroke(*line)),
        #[cfg(feature = "image")]
        Mark::Picture(place, picture) => frame.draw_image(*place, picture),
        Mark::Clip(..) => {}
    }
}

#[cfg(test)]
pub(super) mod tests;

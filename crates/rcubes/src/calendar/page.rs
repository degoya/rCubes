//! What every picture of a calendar shares: its days, its events, and how a block says what an event
//! is without colour alone: a whole edge when busy, a broken one when tentative, a second one at the
//! right when away, two thin ones when it is worked elsewhere, none when free. What nobody has answered
//! yet has a broken border, what was called off is an outline without a ground.

use iced_core::Rectangle;
use iced_core::alignment::Horizontal;

use super::entry::{Entry, Held, Slot};
use super::scene::{Face, Room, Scene, Shade, Shape, Spot, Tint, Words, rect};
use super::{Group, Moment, Person, Words as Texts, Work, Zone};
use crate::date::{Day, WeekRule};

/// The edge at the left of an event.
pub(super) const BAR: f32 = 3.0;
/// The two thin edges of time worked elsewhere, and what is between them.
const THIN: f32 = 2.0;
/// The pieces of a broken edge and of a broken border, and what is between them.
const PIECE: (f32, f32) = (4.0, 3.0);
const DASH: (f32, f32) = (5.0, 4.0);

/// How large the parts are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Sizes {
    pub small: f32,
    pub text: f32,
    pub title: f32,
    /// How high a part of an hour is, see [`Page::grid`], and a row of the strip, the month and the
    /// list.
    pub slot: f32,
    pub row: f32,
}

impl Sizes {
    /// The measures are made for small words of 12, and grow with them.
    pub fn scale(self) -> f32 {
        self.small / 12.0
    }

    /// How high a line of small words is.
    pub fn line(self) -> f32 {
        self.small * 1.3
    }
}

/// What the pictures are made from.
pub(super) struct Page<'a, Key> {
    pub sizes: Sizes,
    pub texts: &'a dyn Texts,
    /// All days that show, in their order.
    pub days: &'a [Day],
    /// The calendars beside each other, by their numbers; one `None` for all of them over each other.
    pub parts: &'a [Option<usize>],
    /// Into how many minutes the lines divide the day.
    pub grid: i32,
    pub weeks: Option<(crate::date::Weekday, WeekRule)>,
    pub work: &'a dyn Fn(Day) -> Work,
    pub zones: &'a [Zone<'a>],
    /// The name over the hours of the days, where there are others.
    pub zone: &'a str,
    pub now: Moment,
    pub day: Day,
    pub entries: &'a [&'a Entry<Key>],
    /// Those of the program, without what is dragged.
    pub settled: &'a [Entry<Key>],
    pub people: &'a [Person],
    pub calendars: &'a [Group],
    /// The places of the chosen events in `entries`, the one with the keys first.
    pub chosen: &'a [usize],
    pub slot: Option<Slot>,
    /// The hours that a plan has shown on this day.
    pub hours: Option<(i32, i32)>,
    /// The title that is written into the slot.
    pub typing: Option<&'a str>,
    /// The event whose title is being written, by its place, and the words.
    pub naming: Option<(usize, &'a str)>,
}

impl<Key> Page<'_, Key> {
    pub fn scale(&self) -> f32 {
        self.sizes.scale()
    }

    /// Whether `entry` stands in the part `part`.
    pub fn in_part(&self, entry: &Entry<Key>, part: Option<usize>) -> bool {
        part.is_none_or(|part| entry.calendar == part)
    }

    /// How many dots a minute of the hours is high.
    pub fn minute(&self) -> f32 {
        self.sizes.slot / self.grid as f32
    }

    pub fn shade(&self, entry: &Entry<Key>) -> Shade {
        let own = self.calendars.get(entry.calendar);
        let color = entry.color.or_else(|| own.and_then(|group| group.color));
        color.into()
    }

    pub fn title(&self, entry: &Entry<Key>) -> String {
        if entry.title.is_empty() {
            self.texts.untitled()
        } else {
            entry.title.clone()
        }
    }

    /// The block of the event `index`, its icons, and `words` in what is left. `begins` is false for
    /// the part of an event that began before.
    pub fn block(
        &self,
        scene: &mut Scene,
        index: usize,
        at: Rectangle,
        begins: bool,
        words: String,
    ) {
        let entry = self.entries[index];
        let shade = self.shade(entry);
        ground(
            scene,
            at,
            entry,
            shade,
            (begins, self.chosen.contains(&index)),
        );
        if let Some(text) = self.named(index) {
            self.line_box(scene, at, text);
            scene.spot(at, Spot::Event(index));
            return;
        }
        let mut inner = inside(at);
        let ink = if entry.cancelled {
            Tint::Quiet
        } else {
            Tint::Ink(shade)
        };
        self.signs(scene, entry, &mut inner, ink);
        let words = Words::small(words, ink);
        // Two lines and more: from the top, and over the place.
        let words = if at.height >= 2.0 * self.sizes.line() + 4.0 {
            inner.y += 1.0;
            words.room(Room::Lines)
        } else {
            words
        };
        scene.push(Shape::words(inner, words));
        scene.spot(at, Spot::Event(index));
    }

    /// The icons of `entry` at the right of `inner`, which is narrower then.
    pub fn signs(&self, scene: &mut Scene, entry: &Entry<Key>, inner: &mut Rectangle, ink: Tint) {
        let scale = self.scale();
        for sign in &entry.signs {
            if inner.width > 60.0 * scale {
                inner.width -= 16.0 * scale;
                let high = inner.height.min(16.0 * scale);
                let place = rect(inner.x + inner.width + 3.0, inner.y, 13.0 * scale, high);
                let glyph = Words::small(sign.code.to_string(), ink)
                    .face(Face::Sign(sign.font))
                    .align(Horizontal::Center);
                scene.push(Shape::words(place, glyph));
            }
        }
    }

    /// The box of a new event whose title is written, drawn like an event.
    pub fn typing_box(&self, scene: &mut Scene, at: Rectangle) {
        if let Some(text) = self.typing {
            self.line_box(scene, at, text);
        }
    }

    /// The title being written into the event `index`.
    pub fn named(&self, index: usize) -> Option<&str> {
        self.naming.filter(|one| one.0 == index).map(|one| one.1)
    }

    /// `text` with the caret behind it in a box at `at`.
    pub fn line_box(&self, scene: &mut Scene, at: Rectangle, text: &str) {
        let shape = Shape::fill(at, Tint::Ground).round(4.0);
        scene.push(shape.edged(Tint::Accent, 2.0));
        edge(scene, at, Held::Busy, Tint::Accent);
        let mut inner = inside(at);
        inner.height = (self.sizes.line() + 4.0).min(at.height - 2.0);
        let words = Words::small(format!("{text}|"), Tint::Text).room(Room::End);
        scene.push(Shape::words(inner, words));
    }

    /// Whether `day` is in what is taken as whole days.
    pub fn is_taken(&self, day: Day) -> bool {
        self.slot
            .is_some_and(|slot| slot.minutes.is_none() && slot.has(day))
    }
}

/// Where the words of a block are.
fn inside(at: Rectangle) -> Rectangle {
    rect(
        at.x + BAR + 5.0,
        at.y + 1.0,
        at.width - BAR - 9.0,
        at.height - 2.0,
    )
}

/// The block at `at`: its ground, its border and its edges.
pub(super) fn ground<Key>(
    scene: &mut Scene,
    at: Rectangle,
    entry: &Entry<Key>,
    shade: Shade,
    (begins, chosen): (bool, bool),
) {
    let ink = Tint::Edge(shade);
    let asked = entry.asked && !entry.cancelled;
    // Free and tentative time is drawn lighter.
    let taken = !entry.cancelled && matches!(entry.held, Held::Busy | Held::Away | Held::Elsewhere);
    let fill = if taken {
        Tint::Fill(shade)
    } else {
        Tint::Ground
    };
    let mut shape = Shape::fill(at, fill).round(4.0);
    if entry.cancelled {
        // What is under it shows through: it takes no time any more.
        shape.fill = None;
    }
    let width = if chosen { 2.0 } else { 1.0 };
    if !asked && (chosen || !taken) {
        shape = shape.edged(ink, width);
    }
    if shape.fill.is_some() || shape.border.is_some() {
        scene.push(shape);
    }
    if asked {
        dashes(scene, at, ink, width);
    }
    if begins && !entry.cancelled {
        edge(scene, at, entry.held, ink);
    }
}

/// The edge that says how the time counts.
fn edge(scene: &mut Scene, at: Rectangle, held: Held, tint: Tint) {
    let mut line = |x: f32, width: f32| {
        scene.push(Shape::fill(rect(x, at.y, width, at.height), tint).round(width / 2.0));
    };
    match held {
        Held::Free => {}
        Held::Busy => line(at.x, BAR),
        Held::Away => {
            line(at.x, BAR);
            line(at.x + at.width - BAR, BAR);
        }
        Held::Elsewhere => {
            line(at.x, THIN);
            line(at.x + 2.0 * THIN, THIN);
        }
        Held::Tentative => pieces(at.height, PIECE, |from, long| {
            let piece = rect(at.x, at.y + from, BAR, long);
            scene.push(Shape::fill(piece, tint).round(1.5));
        }),
    }
}

/// `put` for every piece of a broken line that is `long`.
fn pieces(long: f32, (piece, gap): (f32, f32), mut put: impl FnMut(f32, f32)) {
    let mut from = 0.0;
    while from < long {
        put(from, (long - from).min(piece));
        from += piece + gap;
    }
}

/// A broken border.
fn dashes(scene: &mut Scene, at: Rectangle, tint: Tint, width: f32) {
    let bottom = at.y + at.height - width;
    let right = at.x + at.width - width;
    pieces(at.width, DASH, |from, long| {
        for y in [at.y, bottom] {
            scene.push(Shape::fill(rect(at.x + from, y, long, width), tint));
        }
    });
    pieces(at.height, DASH, |from, long| {
        for x in [at.x, right] {
            scene.push(Shape::fill(rect(x, at.y + from, width, long), tint));
        }
    });
}

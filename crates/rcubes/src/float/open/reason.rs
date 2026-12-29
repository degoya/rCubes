//! Why an entry is disabled, small below its words and broken into lines.

use iced_core::alignment::Vertical;
use iced_core::text::{self, Alignment, LineHeight, Paragraph, Text, Wrapping};
use iced_core::{Color, Font, Pixels, Point, Rectangle, Size};

use super::Open;
use super::draw::Columns;
use crate::float::Item;
use crate::float::paint::Set;
use crate::theme::space;

/// How large it is beside the words of the menu: 12 beside 14.
const SMALL: f32 = 6.0 / 7.0;
/// A reason makes the menu at most this wide, else it goes on in the next line.
const WIDE: f32 = 240.0;

fn set(words: Set<Font>) -> Set<Font> {
    (Pixels(words.0.0 * SMALL), words.1, words.2)
}

fn lines<Content>(
    content: Content,
    room: Size,
    (size, font, shaping): Set<Font>,
) -> Text<Content, Font> {
    Text {
        content,
        bounds: room,
        size,
        line_height: LineHeight::default(),
        font,
        align_x: Alignment::Default,
        align_y: Vertical::Top,
        shaping,
        wrapping: Wrapping::WordOrGlyph,
    }
}

impl<Message: Clone> Open<'_, Message> {
    /// The reasons of a level that are shown, with their rows.
    fn reasons(&self, at: usize) -> impl Iterator<Item = (usize, &str)> {
        let shown = self.shape.look.reasons;
        let rows = self.rows(at).iter().enumerate().filter(move |_| shown);
        rows.filter_map(|(row, item)| match item {
            Item::Entry(entry) => Some((row, entry.hindrance()?)),
            _ => None,
        })
    }

    /// So much room the reasons of a level want beside each other.
    pub(super) fn wish<R: text::Renderer<Font = Font>>(&self, at: usize, words: Set<Font>) -> f32 {
        let mut wish = 0.0_f32;
        for (_, reason) in self.reasons(at) {
            let laid =
                R::Paragraph::with_text(lines(reason, Size::new(WIDE, f32::INFINITY), set(words)));
            wish = wish.max(laid.min_width());
        }
        wish.ceil()
    }

    /// Breaks the reasons of a level into lines for a menu of this width.
    pub(super) fn break_reasons<R: text::Renderer<Font = Font>>(
        &mut self,
        at: usize,
        width: f32,
        columns: &Columns,
        words: Set<Font>,
    ) {
        let look = self.shape.look;
        let room = (width - 2.0 * (look.padding + look.sides) - columns.lead).max(1.0);
        let known = self.state.levels[at].reasons.as_ref();
        if known.is_some_and(|(before, _)| (before - room).abs() < 0.01) {
            return;
        }
        let high = |reason| {
            let laid =
                R::Paragraph::with_text(lines(reason, Size::new(room, f32::INFINITY), set(words)));
            laid.min_height().ceil()
        };
        let all = self.reasons(at);
        let all = all.map(|(row, reason)| (row, high(reason))).collect();
        self.state.levels[at].reasons = Some((room, all));
    }

    /// Where the reason of a row stands: right below its words, with the air of the row under it.
    pub(super) fn reason_place(
        &self,
        at: usize,
        row: usize,
        left: f32,
        place: Rectangle,
    ) -> Rectangle {
        let high = self.state.levels[at].reason(row);
        let y = place.y + place.height - high - space::TINY;
        let right = place.x + place.width - self.shape.look.sides;
        Rectangle::new(
            Point::new(left, y),
            Size::new((right - left).max(1.0), high),
        )
    }

    pub(super) fn write_reason<R: text::Renderer<Font = Font>>(
        renderer: &mut R,
        reason: &str,
        words: Set<Font>,
        ink: Color,
        place: Rectangle,
        clip: Rectangle,
    ) {
        let text = lines(reason.to_owned(), place.size(), set(words));
        renderer.fill_text(text, place.position(), ink, clip);
    }
}

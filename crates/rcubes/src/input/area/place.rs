//! In which line on the screen a place of the text is. iced tells it only while nothing is marked.

use iced_core::text::editor::Position;
use iced_core::text::{Alignment, LineHeight, Paragraph, Renderer, Shaping, Wrapping};
use iced_core::{Font, Pixels, Size, Text, alignment};
use iced_widget::text_editor::Content;

/// How the text is broken into lines.
pub(super) struct Broken {
    pub font: Font,
    pub size: Pixels,
    pub line: f32,
    pub width: f32,
}

impl Broken {
    /// How many lines a text without a break of its own takes.
    fn rows<R: Renderer<Font = Font>>(&self, text: &str) -> f32 {
        let text = R::Paragraph::with_text(Text {
            content: text,
            bounds: Size::new(self.width, f32::INFINITY),
            size: self.size,
            line_height: LineHeight::Absolute(self.line.into()),
            font: self.font,
            align_x: Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::WordOrGlyph,
        });
        (text.min_bounds().height / self.line).round().max(1.0)
    }

    /// How many of its own lines stand above a place.
    fn above<R: Renderer<Font = Font>>(&self, content: &Content<R>, place: Position) -> f32 {
        if place.column == 0 {
            return 0.0;
        }
        let Some(line) = content.line(place.line) else {
            return 0.0;
        };
        // A word stands where all of it has room.
        let rest = line.text.get(place.column..).unwrap_or_default();
        let word = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let text = line.text.get(..place.column + word);
        self.rows::<R>(text.unwrap_or(&line.text)) - 1.0
    }

    /// How far below the first line a place is, counted from another one of which that is known.
    /// What lies between them is measured, so it is quick from one key to the next.
    pub fn top<R: Renderer<Font = Font>>(
        &self,
        content: &Content<R>,
        place: Position,
        known: (Position, f32),
        total: f32,
    ) -> f32 {
        let last = content.line_count().saturating_sub(1);
        let is_end = place.line == last
            && content
                .line(last)
                .is_none_or(|line| line.text.len() <= place.column);
        if is_end {
            return total - self.line;
        }
        let (from, top) = known;
        let from = if place.line == 0 || from.line > last {
            (0, 0.0)
        } else {
            (from.line, top - self.above(content, from) * self.line)
        };
        let between = from.0.min(place.line)..from.0.max(place.line);
        let rows: f32 = between
            .filter_map(|at| content.line(at))
            .map(|line| self.rows::<R>(&line.text))
            .sum();
        let way = if place.line < from.0 { -rows } else { rows };
        from.1 + (way + self.above(content, place)) * self.line
    }
}

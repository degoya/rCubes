//! The lines of a block as the screen wraps them, for who reads the text without seeing it:
//! where each starts, and where each of its letters stands.

use std::ops::Range;

use iced_core::Rectangle;
use iced_widget::graphics::text::cosmic_text::LayoutRun;

use super::{Row, View, flow::Stand, place::bytes};

/// A line of the screen.
#[derive(Debug, Clone)]
pub struct Seen {
    /// The byte of the block it starts with.
    pub from: usize,
    /// Its place in the text's own coordinates, not scrolled.
    pub place: Rectangle,
    /// Where each sign stands from the text's left.
    signs: Vec<Stand>,
}

impl Seen {
    /// Where the letters and pictures `bytes` of the block stand in it. What is not drawn, such as the
    /// blank a line is broken at, has the place of the line.
    #[must_use]
    pub fn place_of(&self, bytes: &Range<usize>) -> Rectangle {
        let within = |(sign, _): &&Stand| sign.start < bytes.end && sign.end > bytes.start;
        let places = self.signs.iter().filter(within).map(|(_, place)| place);
        let across = places.fold(None, |all: Option<(f32, f32)>, place| {
            Some(all.map_or((place.start, place.end), |(left, right)| {
                (left.min(place.start), right.max(place.end))
            }))
        });
        across.map_or(self.place, |(left, right)| Rectangle {
            x: self.place.x + left,
            width: right - left,
            ..self.place
        })
    }
}

impl View {
    /// The lines of block `at` while it is laid out as `id`.
    #[must_use]
    pub fn lines(&self, at: usize, id: u64) -> Option<Vec<Seen>> {
        let row = self.rows.get(at).filter(|row| row.id == id)?;
        let line = |from, top, height, signs| Seen {
            from,
            place: Rectangle {
                x: row.left,
                y: row.top + row.head + top,
                width: row.width,
                height,
            },
            signs,
        };
        if let Some(flow) = &row.flow {
            let lines = flow.stands();
            return Some(
                lines
                    .map(|(from, top, high, signs)| line(from, top, high, signs))
                    .collect(),
            );
        }
        let mut found = Vec::new();
        row.walk(|run, start, from| {
            let Some(run) = run else {
                found.push(line(from, 0.0, row.text, Vec::new()));
                return;
            };
            let signs = run.glyphs.iter().map(|glyph| {
                let bytes = start + glyph.start..start + glyph.end;
                (bytes, glyph.x..glyph.x + glyph.w)
            });
            found.push(line(from, run.line_top, run.line_height, signs.collect()));
        });
        Some(found)
    }

    /// The room of block `at` while it is laid out as `id`: a cell's is that of all its rows.
    #[must_use]
    pub fn room_of(&self, at: usize, id: u64) -> Option<Rectangle> {
        let row = self.rows.get(at).filter(|row| row.id == id)?;
        Some(Rectangle {
            x: row.start - row.pad,
            y: row.top,
            width: row.width + 2.0 * row.pad,
            height: row.tall,
        })
    }
}

impl Row {
    /// Every line in its order: laid out, the byte its line of the text starts with, and its own
    /// first byte. One that was not laid out is there all the same.
    fn walk(&self, mut each: impl FnMut(Option<&LayoutRun<'_>>, usize, usize)) {
        // The lines of the text there were so far, and the first byte of the last one.
        let (mut count, mut last) = (0, 0);
        for run in self.paragraph.buffer().layout_runs() {
            let Some(start) = self.lines.get(run.line_i).copied() else {
                break;
            };
            if run.line_i >= count {
                for missing in &self.lines[count..run.line_i] {
                    each(None, *missing, *missing);
                }
                each(Some(&run), start, start);
                (count, last) = (run.line_i + 1, start);
            } else {
                let from = start + bytes(&run).0.min(run.text.len());
                if from > last {
                    each(Some(&run), start, from);
                    last = from;
                }
            }
        }
        for missing in &self.lines[count..] {
            each(None, *missing, *missing);
        }
    }
}

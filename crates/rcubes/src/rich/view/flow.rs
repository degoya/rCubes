//! The lines of a block with pictures in it. iced lays out letters alone, so such a
//! block is set here: every line is made of pieces - words, each a paragraph of one line, and
//! pictures - that stand on one baseline, as HTML has it. A picture goes to the next line when
//! there is no room for it beside what stands before it, and is drawn smaller where the page is
//! narrower than it; a word is broken only where a line of its own is too short for it.

mod places;

use std::ops::Range;

use iced_core::Point;
use iced_core::Rectangle;
use iced_core::text;
use iced_widget::graphics::text::Paragraph;
use iced_widget::graphics::text::cosmic_text::LayoutGlyph;

use super::{
    Look,
    place::{bytes, x_at},
    raised::{self, Raised},
    set,
};
use crate::rich::doc::{Align, Block, Color, picture::MARK};

/// The room over and under a picture.
const GAP: f32 = 2.0;

/// The least room beside a picture that words are tried in.
const LEAST: f32 = 8.0;

/// What a block is set on.
#[derive(Clone, Copy)]
pub(super) struct Sheet<'a> {
    pub block: &'a Block,
    pub width: f32,
    /// What the block is painted with.
    pub behind: Option<Color>,
    pub look: &'a Look,
}

impl Sheet<'_> {
    /// The bytes `range` of the block as a paragraph: in lines of `width`, or in one.
    fn lay(&self, range: Range<usize>, width: Option<f32>) -> Paragraph {
        let wrapping = match width {
            Some(_) => text::Wrapping::WordOrGlyph,
            None => text::Wrapping::None,
        };
        let way = (
            width.unwrap_or(f32::INFINITY),
            text::Alignment::Default,
            wrapping,
        );
        set(&self.block.slice(range), self.behind, self.look, way)
    }
}

/// A sign of a line: its bytes in the block, and where it starts and ends.
pub(super) type Stand = (Range<usize>, Range<f32>);

/// A piece of a line: words, or a picture. Its place is the text's own, not scrolled.
#[derive(Debug, Clone)]
struct Part {
    /// Its bytes in the block.
    from: usize,
    to: usize,
    x: f32,
    top: f32,
    width: f32,
    /// How far it reaches over the baseline and below it.
    above: f32,
    below: f32,
    /// None: it is a picture.
    words: Option<Paragraph>,
    /// Those of the words that stand above or below the line.
    raised: Vec<Raised>,
}

impl Part {
    fn height(&self) -> f32 {
        self.above + self.below
    }

    /// Where the picture is drawn.
    fn picture(&self) -> Option<Rectangle> {
        self.words.is_none().then(|| Rectangle {
            x: self.x,
            y: self.top + GAP,
            width: self.width,
            height: self.height() - 2.0 * GAP,
        })
    }
}

/// A line as it is seen.
#[derive(Debug, Clone)]
struct Line {
    from: usize,
    /// Its end; of a wrapped one the first byte of the next.
    to: usize,
    /// It goes on in the next line.
    wrapped: bool,
    top: f32,
    height: f32,
    parts: Range<usize>,
}

/// The lines of a block.
#[derive(Debug, Clone, Default)]
pub(super) struct Flow {
    parts: Vec<Part>,
    lines: Vec<Line>,
    height: f32,
}

/// The bytes the lines of `words`, one line of text, start with.
fn starts(words: &Paragraph) -> Vec<usize> {
    let mut found = vec![0];
    for run in words.buffer().layout_runs().skip(1) {
        let (from, _) = bytes(&run);
        if from < run.text.len() && found.last().is_some_and(|last| from > *last) {
            found.push(from);
        }
    }
    found
}

/// `next`, where a line that starts at `from` was broken, or before the word that was broken
/// there. Chinese and Japanese are broken between any two signs.
fn whole_words(text: &str, from: usize, next: usize) -> usize {
    let letter = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() && c < '\u{2e80}');
    let before = text[..next].chars().next_back();
    if !(letter(before) && letter(text[next..].chars().next())) {
        return next;
    }
    let blank = text[from..next].rfind(' ');
    blank.map_or(from, |at| from + at + 1)
}

/// Sets the lines one after the other.
struct Setter<'a> {
    sheet: Sheet<'a>,
    flow: Flow,
    /// Of the line being set: its first byte, its first piece, and how far it is filled.
    from: usize,
    first: usize,
    x: f32,
}

impl Setter<'_> {
    /// Ends the line at the byte `to`.
    fn end(&mut self, to: usize, wrapped: bool) {
        let top = self.flow.height;
        let room = (self.sheet.width - self.x).max(0.0);
        let shift = match self.sheet.block.shape.align {
            Align::Left | Align::Justify => 0.0,
            Align::Center => room / 2.0,
            Align::Right => room,
        };
        let parts = &mut self.flow.parts[self.first..];
        let above = parts.iter().map(|part| part.above).fold(0.0, f32::max);
        let below = parts.iter().map(|part| part.below).fold(0.0, f32::max);
        for part in parts {
            part.x += shift;
            part.top = top + above - part.above;
        }
        self.flow.lines.push(Line {
            from: self.from,
            to,
            wrapped,
            top,
            height: above + below,
            parts: self.first..self.flow.parts.len(),
        });
        self.flow.height = top + above + below;
        self.first = self.flow.parts.len();
        self.x = 0.0;
    }

    /// The line goes on in the next one from the byte `at` on.
    fn wrap(&mut self, at: usize) {
        self.end(at, true);
        self.from = at;
    }

    /// Puts the words `range` into the line; `last`: they end it, the blanks behind them are not
    /// drawn.
    fn put(&mut self, range: Range<usize>, last: bool) {
        let words = &self.sheet.block.text()[range.clone()];
        let drawn = if last {
            words.trim_end_matches(' ').len()
        } else {
            words.len()
        };
        let drawn = range.start..range.start + drawn;
        let words = self.sheet.lay(drawn.clone(), None);
        let on = (self.sheet.behind, self.sheet.look);
        let raised = raised::over(&self.sheet.block.slice(drawn), &words, &[0], on);
        let run = words.buffer().layout_runs().next();
        let (above, below, width) = run.map_or((0.0, 0.0, 0.0), |run| {
            (run.line_y, run.line_height - run.line_y, run.line_w)
        });
        self.flow.parts.push(Part {
            from: range.start,
            to: range.end,
            x: self.x,
            top: 0.0,
            width,
            above,
            below,
            words: Some(words),
            raised,
        });
        self.x += width;
    }

    /// Puts the words `range` into this line and as many more as they need.
    fn words(&mut self, range: Range<usize>) {
        let text = self.sheet.block.text();
        let mut from = range.start;
        while from < range.end {
            let room = self.sheet.width - self.x;
            let beside = self.x > 0.0;
            if beside && room < LEAST {
                // The blanks before a word that starts a line are the last one's.
                let blanks = text[from..range.end].bytes().take_while(|b| *b == b' ');
                let next = from + blanks.count();
                if next > from {
                    self.put(from..next, true);
                    from = next;
                }
                if from < range.end {
                    self.wrap(from);
                }
                continue;
            }
            let laid = self.sheet.lay(from..range.end, Some(room));
            let starts = starts(&laid);
            if !beside {
                for (nth, start) in starts.iter().enumerate() {
                    let next = starts.get(nth + 1).map(|next| from + next);
                    self.put(from + start..next.unwrap_or(range.end), next.is_some());
                    if let Some(next) = next {
                        self.wrap(next);
                    }
                }
                return;
            }
            let Some(next) = starts.get(1).map(|next| from + next) else {
                self.put(from..range.end, false);
                return;
            };
            // A line of its own has more room for a word than what is left of this one.
            let next = whole_words(text, from, next);
            if next > from {
                self.put(from..next, true);
            }
            self.wrap(next);
            from = next;
        }
    }

    /// Puts the picture at the byte `at` into the line, or into the next one.
    fn picture(&mut self, at: usize) {
        let Some(picture) = self.sheet.block.picture_at(at) else {
            return;
        };
        let (w, h) = (f32::from(picture.width), f32::from(picture.height));
        let scale = (self.sheet.width / w).min(1.0);
        let (width, height) = (w * scale, h * scale);
        if self.x > 0.0 && self.x + width > self.sheet.width {
            self.wrap(at);
        }
        self.flow.parts.push(Part {
            from: at,
            to: at + MARK.len_utf8(),
            x: self.x,
            top: 0.0,
            width,
            above: height + GAP,
            below: GAP,
            words: None,
            raised: Vec::new(),
        });
        self.x += width;
    }
}

impl Flow {
    pub(super) fn of(sheet: Sheet<'_>) -> Self {
        let mut setter = Setter {
            sheet,
            flow: Self::default(),
            from: 0,
            first: 0,
            x: 0.0,
        };
        let mut start = 0;
        for line in sheet.block.text().split('\n') {
            let end = start + line.len();
            let mut at = start;
            setter.from = start;
            for (place, _) in line.match_indices(MARK) {
                let place = start + place;
                setter.words(at..place);
                setter.picture(place);
                at = place + MARK.len_utf8();
            }
            setter.words(at..end);
            if setter.first == setter.flow.parts.len() {
                // An empty line is as high as its letters would be.
                setter.put(end..end, false);
            }
            setter.end(end, false);
            start = end + 1;
        }
        setter.flow
    }

    pub(super) fn height(&self) -> f32 {
        self.height
    }

    /// The line with the byte `offset`; `upstream`: where two meet the first of them.
    fn line(&self, offset: usize, upstream: bool) -> Option<&Line> {
        let at = self.lines.partition_point(|line| line.from <= offset);
        let line = self.lines.get(at.checked_sub(1)?)?;
        let above = at.checked_sub(2).and_then(|at| self.lines.get(at));
        let above = above.filter(|above| upstream && above.wrapped && line.from == offset);
        above.or(Some(line))
    }

    /// The caret at `offset`: as high as the words it is at, else as the picture beside it.
    fn caret(&self, offset: usize, upstream: bool) -> Option<Rectangle> {
        let line = self.line(offset, upstream)?;
        let parts = &self.parts[line.parts.clone()];
        let words = parts.iter().find_map(|part| {
            let words = part.words.as_ref()?;
            (part.from <= offset && offset <= part.to).then_some((part, words))
        });
        if let Some((part, words)) = words {
            let run = words.buffer().layout_runs().next();
            let x = run.map_or(0.0, |run| x_at(&run, offset - part.from));
            return Some(Rectangle {
                x: part.x + x,
                y: part.top,
                width: 1.0,
                height: part.height(),
            });
        }
        let before = parts.iter().find(|part| part.from == offset);
        let behind = || parts.iter().rfind(|part| part.to <= offset);
        let (part, x) = match before {
            Some(part) => (part, 0.0),
            None => behind().map(|part| (part, part.width))?,
        };
        Some(Rectangle {
            x: part.x + x,
            width: 1.0,
            ..part.picture()?
        })
    }

    /// The place nearest to `point`, and whether that is the end of a wrapped line.
    fn hit(&self, point: Point) -> Option<(usize, bool)> {
        let below = |line: &Line| line.top + line.height <= point.y;
        let at = self
            .lines
            .partition_point(below)
            .min(self.lines.len().saturating_sub(1));
        let line = self.lines.get(at)?;
        let parts = &self.parts[line.parts.clone()];
        let part = parts.iter().rfind(|part| part.x <= point.x);
        let part = part.or(parts.first())?;
        let offset = match &part.words {
            None if point.x < part.x + part.width / 2.0 => part.from,
            None => part.to,
            Some(words) => {
                let middle = part.height() / 2.0;
                let hit = words.buffer().hit(point.x - part.x, middle);
                part.from + hit.map_or(0, |hit| hit.index)
            }
        };
        Some((offset, line.wrapped && offset == line.to))
    }

    /// The first byte, the top and the height of every line, and where its letters and pictures
    /// stand.
    pub(super) fn stands(&self) -> impl Iterator<Item = (usize, f32, f32, Vec<Stand>)> {
        self.lines.iter().map(|line| {
            let parts = self.parts[line.parts.clone()].iter();
            let stands = parts.flat_map(stands).collect();
            (line.from, line.top, line.height, stands)
        })
    }
}

/// Where the letters of `part` stand, or the picture it is.
fn stands(part: &Part) -> Vec<Stand> {
    let Some(words) = &part.words else {
        return vec![(part.from..part.to, part.x..part.x + part.width)];
    };
    let runs = words.buffer().layout_runs();
    let glyphs = runs.flat_map(|run| run.glyphs.iter());
    let stand = |glyph: &LayoutGlyph| {
        let left = part.x + glyph.x;
        let bytes = part.from + glyph.start..part.from + glyph.end;
        (bytes, left..left + glyph.w)
    };
    glyphs.map(stand).collect()
}

#[cfg(test)]
#[path = "flow_tests.rs"]
mod tests;

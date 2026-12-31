//! Places on the screen: the caret's rectangle, the rectangles of a piece of text,
//! the place under a point, and the moves that follow the lines as they are wrapped.

use iced_core::Point;
use iced_core::Rectangle;
use iced_widget::graphics::text::cosmic_text::Affinity;
use iced_widget::graphics::text::cosmic_text::LayoutGlyph;
use iced_widget::graphics::text::cosmic_text::LayoutRun;

use super::{Row, View};
use crate::rich::{
    edit::{Editor, Pos},
    graphemes,
};

/// A move along the lines of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vertical {
    /// One line up.
    Up,
    /// One line down.
    Down,
    /// A window up.
    PageUp,
    /// A window down.
    PageDown,
    /// The start of the line on the screen.
    LineStart,
    /// The end of the line on the screen.
    LineEnd,
}

/// A place in the text's own coordinates, not scrolled.
pub type Screen = Point;

/// The first and the last byte a line of the screen holds.
pub(super) fn bytes(run: &LayoutRun<'_>) -> (usize, usize) {
    run.glyphs
        .iter()
        .fold((usize::MAX, 0), |(from, to), glyph| {
            (from.min(glyph.start), to.max(glyph.end))
        })
}

/// The whole cluster `glyph` belongs to, as one: a font without a sign for a joined emoji draws
/// its parts side by side, each for all of its bytes.
fn cluster(run: &LayoutRun<'_>, glyph: &LayoutGlyph) -> LayoutGlyph {
    let mut whole = glyph.clone();
    for part in run.glyphs {
        if part.start == glyph.start && part.end == glyph.end {
            let right = (whole.x + whole.w).max(part.x + part.w);
            whole.x = whole.x.min(part.x);
            whole.w = right - whole.x;
        }
    }
    whole
}

/// Where `at` stands in `glyph`: a ligature is shared out between its graphemes.
fn x_in(run: &LayoutRun<'_>, glyph: &LayoutGlyph, at: usize) -> f32 {
    let part = if at <= glyph.start {
        0.0
    } else if at >= glyph.end {
        1.0
    } else {
        let (mut step, mut before, mut all) = (glyph.start, 0.0_f32, 0.0_f32);
        let text = &run.text[..glyph.end];
        while step < glyph.end {
            before += if step < at { 1.0 } else { 0.0 };
            all += 1.0;
            step = graphemes::next(text, step);
        }
        before / all.max(1.0)
    };
    let part = if glyph.level.is_rtl() {
        1.0 - part
    } else {
        part
    };
    glyph.x + glyph.w * part
}

/// Where the caret stands at the byte `at` of the line of text `run` shows.
pub(super) fn x_at(run: &LayoutRun<'_>, at: usize) -> f32 {
    if run.glyphs.is_empty() {
        return 0.0;
    }
    let (_, to) = bytes(run);
    let holds = |glyph: &&LayoutGlyph| glyph.start <= at && at < glyph.end;
    let within = run.glyphs.iter().find(holds);
    let last = run.glyphs.iter().find(|glyph| glyph.end == to);
    within
        .or(last)
        .map_or(run.line_w, |glyph| x_in(run, &cluster(run, glyph), at))
}

/// The pieces `from..to` of a line of text takes in `run`: where each starts and how wide it is.
pub(super) fn pieces(run: &LayoutRun<'_>, from: usize, to: usize) -> Vec<(f32, f32)> {
    let mut found: Vec<(f32, f32)> = Vec::new();
    for glyph in run.glyphs {
        let (start, end) = (from.max(glyph.start), to.min(glyph.end));
        if start >= end {
            continue;
        }
        let (a, b) = (x_in(run, glyph, start), x_in(run, glyph, end));
        let (left, right) = (a.min(b), a.max(b));
        match found.last_mut() {
            Some((x, width)) if (*x + *width - left).abs() < 0.5 => *width = right - *x,
            _ => found.push((left, right - left)),
        }
    }
    found
}

/// A piece of a line on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub bounds: Rectangle,
    /// The line its letters stand on.
    pub baseline: f32,
}

impl Row {
    /// The line of the block's text that holds `offset`, and the byte within it.
    fn line(&self, offset: usize) -> (usize, usize) {
        let line = self.lines.partition_point(|start| *start <= offset) - 1;
        (line, offset - self.lines[line])
    }

    /// The caret's rectangle at `offset`.
    fn caret(&self, offset: usize, upstream: bool) -> Rectangle {
        if let Some(caret) = self.caret_in_flow(offset, upstream) {
            return caret;
        }
        let (line, at) = self.line(offset);
        let buffer = self.paragraph.buffer();
        let mut found: Option<(f32, f32, f32)> = None;
        for run in buffer.layout_runs() {
            if run.line_i > line {
                break;
            }
            if run.line_i < line {
                continue;
            }
            let (from, _) = bytes(&run);
            if found.is_some() && (from > at || (from == at && upstream)) {
                break;
            }
            found = Some((x_at(&run, at), run.line_top, run.line_height));
        }
        let (x, top, height) = found.unwrap_or((0.0, 0.0, self.text));
        Rectangle {
            x: self.left + x,
            y: self.top + self.head + top,
            width: 1.0,
            height,
        }
    }

    /// The pieces of the screen the letters `from..to` take, not the pictures; only those between `first` and
    /// `last` from the text's top.
    pub fn pieces(&self, from: usize, to: usize, first: f32, last: f32) -> Vec<Piece> {
        if let Some(flow) = &self.flow {
            return self.pieces_in_flow(flow, (from, to), (first, last));
        }
        let mut found = Vec::new();
        let origin = self.top + self.head;
        for run in self.paragraph.buffer().layout_runs() {
            let top = origin + run.line_top;
            if top + run.line_height < first {
                continue;
            }
            let start = self.lines.get(run.line_i).copied().unwrap_or_default();
            if top > last || start > to {
                break;
            }
            let (from, to) = (from.saturating_sub(start), to - start);
            found.extend(pieces(&run, from, to).into_iter().map(|(x, width)| Piece {
                bounds: Rectangle {
                    x: self.left + x,
                    y: top,
                    width,
                    height: run.line_height,
                },
                baseline: origin + run.line_y,
            }));
        }
        found
    }
}

impl View {
    /// The caret's rectangle.
    #[must_use]
    pub fn caret(&self, pos: Pos) -> Rectangle {
        self.rows
            .get(pos.block)
            .map_or_else(Rectangle::default, |row| {
                row.caret(pos.offset, self.upstream)
            })
    }

    /// The first line of `row`, where its list mark stands.
    #[must_use]
    pub fn first_line(&self, row: &Row) -> Rectangle {
        row.caret(0, false)
    }

    /// The place under `point`.
    #[must_use]
    fn at(&self, point: Screen) -> (Pos, bool) {
        self.within(self.block_at(point), point)
    }

    /// The place under `point`; the caret stays where it is.
    pub fn under(&self, point: Screen) -> Pos {
        self.at(point).0
    }

    /// The block under `point`.
    pub(super) fn block_at(&self, point: Screen) -> usize {
        let block = self
            .rows
            .partition_point(|row| row.top + row.height <= point.y)
            .min(self.rows.len().saturating_sub(1));
        // Of a table's row the last cell that starts before the point.
        let beside = self.rows.get(block..).unwrap_or_default().iter();
        let cells = beside.skip(1).take_while(|row| {
            row.pad > 0.0
                && row.top.total_cmp(&self.rows[block].top).is_eq()
                && row.start - row.pad <= point.x
        });
        let block = block + cells.count();
        // Where a merged cell lies over it, that one.
        let over = self.rows.get(block).map_or(0, |row| row.over);
        block - over
    }

    /// The place in `block` nearest to `point`.
    fn within(&self, block: usize, point: Screen) -> (Pos, bool) {
        let Some(row) = self.rows.get(block) else {
            return (Pos::default(), false);
        };
        if let Some((offset, upstream)) = row.hit_in_flow(point) {
            return (Pos::new(block, offset), upstream);
        }
        let y = (point.y - row.top - row.head).clamp(0.0, (row.text - 0.5).max(0.0));
        let Some(hit) = row.paragraph.buffer().hit(point.x - row.left, y) else {
            return (Pos::new(block, 0), false);
        };
        let start = row.lines.get(hit.line).copied().unwrap_or_default();
        (
            Pos::new(block, start + hit.index),
            hit.affinity == Affinity::Before,
        )
    }

    /// The place under `point`, and the caret goes to that line.
    pub fn point(&mut self, point: Screen) -> Pos {
        let (pos, upstream) = self.at(point);
        self.upstream = upstream;
        self.goal = None;
        pos
    }

    /// The caret was moved otherwise.
    pub fn forget(&mut self) {
        self.goal = None;
        self.upstream = false;
    }

    /// Where `step` goes from `from`.
    pub fn vertical(&mut self, from: Pos, step: Vertical) -> Pos {
        let caret = self.caret(from);
        let middle = caret.y + caret.height / 2.0;
        if matches!(step, Vertical::LineStart | Vertical::LineEnd) {
            let x = if step == Vertical::LineStart {
                -1.0
            } else {
                f32::MAX
            };
            self.goal = None;
            // The line's own text starts behind the block's indent.
            let row = self.rows.get(from.block);
            let left = row.map_or(0.0, |row| row.start);
            let x = if x < 0.0 { left - 1.0 } else { x };
            let (pos, _) = self.within(from.block, Point::new(x, middle));
            self.upstream = step == Vertical::LineEnd;
            return pos;
        }
        let x = *self.goal.get_or_insert(caret.x);
        let page = (self.window() - caret.height).max(caret.height);
        // A line with a picture in it is higher than the caret.
        let (top, bottom) = self
            .line_box(from.block, from.offset)
            .unwrap_or((caret.y, caret.y + caret.height));
        let y = match step {
            Vertical::Up => top - 1.0,
            Vertical::Down => bottom + 1.0,
            Vertical::PageUp => middle - page,
            _ => middle + page,
        };
        // Past a cell's edge, not into the room above or below its text.
        let y = match (self.rows.get(from.block), step) {
            (Some(row), Vertical::Up) if y < row.top + row.head => row.top - 1.0,
            (Some(row), Vertical::Down) if y >= row.top + row.head + row.text => {
                row.top + row.tall + 1.0
            }
            _ => y,
        };
        let outside = y < 0.0 || y >= self.height();
        if outside && matches!(step, Vertical::Up | Vertical::Down) {
            return from;
        }
        if matches!(step, Vertical::PageUp) {
            self.scroll_to(self.scroll - page);
        } else if matches!(step, Vertical::PageDown) {
            self.scroll_to(self.scroll + page);
        }
        let (mut pos, mut upstream) = self.at(Point::new(x, y));
        // Over a horizontal line, unless nothing is behind it.
        while let Some(rule) = self.rows.get(pos.block).filter(|row| row.rule) {
            let y = match step {
                Vertical::Up => rule.top - 1.0,
                Vertical::Down => rule.top + rule.tall + 1.0,
                _ => break,
            };
            if y < 0.0 || y >= self.height() {
                break;
            }
            (pos, upstream) = self.at(Point::new(x, y));
        }
        self.upstream = upstream;
        pos
    }

    /// Scrolls as far as it takes to see the caret.
    pub fn reveal(&mut self, editor: &Editor) {
        let caret = self.caret(editor.selection().caret);
        if caret.y < self.scroll {
            self.scroll_to(caret.y);
        } else if caret.y + caret.height > self.scroll + self.window() {
            self.scroll_to(caret.y + caret.height - self.window());
        }
    }
}

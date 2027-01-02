//! The document on the screen: one iced paragraph per block, laid out anew only
//! when its block changed - [`super::edit::Editor::ids`] tells -, the caret's place, the
//! selection's rectangles and what a point means (`place`). A block with pictures is set line by
//! line of its own (`flow`). Holds the scroll position too.

mod columns;
pub use columns::Grip;
mod flow;
mod frames;
mod letters;
mod lines;
mod link;
mod paragraph;
mod place;
pub(crate) mod raised;
pub(crate) mod shade;
mod table;

use std::ops::Range;

use iced_core::Color;
use iced_core::Font;
use iced_core::Pixels;
use iced_core::Size;
use iced_core::alignment;
use iced_core::text;
use iced_core::text::Paragraph as _;
use iced_widget::graphics::text::Paragraph;

use flow::{Flow, Sheet};
use letters::ink;
pub use letters::{colour, ink_on};
pub use lines::Line;
pub use link::LinkAt;
use paragraph::{lay_out, set};
pub use place::{Piece, Screen, Vertical};
use raised::Raised;
pub use raised::{SMALLER, is_raised, rise};

use super::{
    doc::{self, Align, Block, DEFAULT_SIZE, Format, Kind, List},
    edit::Editor,
};

/// How far a quote and a list level move the text in.
pub const QUOTE_INDENT: f32 = 16.0;
pub const LEVEL_INDENT: f32 = 24.0;
/// The room of a list's mark before its text.
pub const MARK_GAP: f32 = 8.0;
/// The room between a cell's lines and its text.
pub const CELL_PAD: f32 = 6.0;
/// A line's height over the size of its text.
const LINE_HEIGHT: f32 = 1.4;

/// What the layout depends on besides the document.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// The page as it is seen: its width is what the lines have, its height the window's.
    pub size: Size,
    /// The font of letters without one of their own.
    pub font: Font,
    /// The colour of links.
    pub link: Color,
    /// What the text stands on.
    pub surface: Color,
    /// How large it is drawn; the layout is the same at every zoom, only its width is another
    ///.
    pub zoom: f32,
}

impl Look {
    /// The same page seen `zoom` times as large: so much less of the text has room in it.
    #[must_use]
    pub fn zoomed(self, zoom: f32) -> Self {
        let size = Size::new(self.size.width / zoom, self.size.height / zoom);
        Self { size, zoom, ..self }
    }
}

/// A list item's mark, laid out.
#[derive(Debug, Clone)]
pub struct Mark {
    pub words: String,
    pub paragraph: Paragraph,
    size: f32,
}

impl Mark {
    fn new(words: String, size: f32, font: Font) -> Self {
        let paragraph = Paragraph::with_text(text::Text {
            content: &words,
            bounds: Size::INFINITE,
            size: Pixels(size),
            line_height: text::LineHeight::Relative(LINE_HEIGHT),
            font,
            align_x: text::Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::None,
        });
        Self {
            words,
            paragraph,
            size,
        }
    }
}

/// A block laid out.
#[derive(Debug, Clone)]
pub struct Row {
    pub(crate) id: u64,
    pub paragraph: Paragraph,
    pub top: f32,
    /// A cell's is its table row's.
    pub height: f32,
    /// Its own: a merged cell's is that of all its rows.
    pub tall: f32,
    /// How many blocks before it the cell stands that lies over it; 0: none does.
    over: usize,
    /// The height of its text.
    text: f32,
    /// How far a cell's text stands from its lines.
    pub pad: f32,
    /// How far below `top` its text starts: a cell's `pad`, a paragraph's room and frame.
    head: f32,
    /// How far its frame stands out at its sides, and which ends of the frame it has.
    side: f32,
    pub ends: frames::Ends,
    /// Where its text starts: its indent, and with the alignment.
    pub start: f32,
    pub left: f32,
    /// The width its text has.
    pub width: f32,
    /// The mark of a list item.
    pub mark: Option<Mark>,
    /// The first byte of every line of the block's text that a break ends.
    lines: Vec<usize>,
    /// Its lines when pictures stand in it; `paragraph` is empty then.
    flow: Option<Flow>,
    /// The letters above and below its lines; those of a `flow` are its own.
    raised: Vec<Raised>,
    /// A horizontal line: the caret goes on over it.
    rule: bool,
}

/// The document's layout.
#[derive(Debug, Clone, Default)]
pub struct View {
    rows: Vec<Row>,
    look: Option<Look>,
    fonts: text_version::Version,
    /// How far the text is scrolled down.
    pub scroll: f32,
    /// Where Up and Down aim, kept over short lines.
    goal: Option<f32>,
    /// The caret at a wrapped line's end stands there, not at the next line's start.
    upstream: bool,
    /// How many times it was laid out anew.
    pub wrapped: u64,
}

pub(crate) use text_version::Version;

/// The font system's version: a font loaded later lays everything out anew.
mod text_version {
    pub(crate) use iced_widget::graphics::text::Version;
    use iced_widget::graphics::text::font_system;

    pub fn now() -> Version {
        font_system()
            .read()
            .map(|fonts| fonts.version())
            .unwrap_or_default()
    }
}

fn indent(block: &Block) -> f32 {
    let quote = f32::from(block.shape.quote) * QUOTE_INDENT;
    match block.shape.kind {
        Kind::Paragraph | Kind::Rule => quote,
        Kind::Item { level, .. } => quote + f32::from(level + 1) * LEVEL_INDENT,
        Kind::Cell(_) => quote + CELL_PAD,
    }
}

/// Where the text of the block `at` starts in a page `page` wide, and the width it has.
fn span_of(blocks: &[Block], at: usize, page: f32) -> (f32, f32) {
    let left = indent(&blocks[at]);
    if blocks[at].cell().is_none() {
        let side = frames::side(&blocks[at]);
        return (left + side, (page - left - 2.0 * side).max(LEVEL_INDENT));
    }
    let edge = left - CELL_PAD;
    let (start, width) = table::span(blocks, at, page - edge - 1.0);
    (left + start, width - 2.0 * CELL_PAD)
}

impl Row {
    fn new(id: u64, blocks: &[Block], at: usize, look: &Look) -> Self {
        let block = &blocks[at];
        let (left, width) = span_of(blocks, at, look.size.width);
        let behind = block.fill();
        let flow = block.has_picture().then(|| {
            Flow::of(Sheet {
                block,
                width,
                behind,
                look,
            })
        });
        let align_x = match block.shape.align {
            Align::Left => text::Alignment::Default,
            Align::Center => text::Alignment::Center,
            Align::Right => text::Alignment::Right,
            Align::Justify => text::Alignment::Justified,
        };
        let paragraph = if flow.is_some() {
            Paragraph::default()
        } else {
            let wrapping = text::Wrapping::WordOrGlyph;
            set(block, behind, look, (width, align_x, wrapping))
        };
        let pad = if block.cell().is_some() {
            CELL_PAD
        } else {
            0.0
        };
        let breaks = block.text().match_indices('\n').map(|(at, _)| at + 1);
        let mut row = Self {
            id,
            paragraph,
            top: 0.0,
            height: 0.0,
            tall: 0.0,
            over: 0,
            text: 0.0,
            pad,
            head: pad,
            side: frames::side(block),
            ends: frames::Ends::default(),
            start: left,
            left,
            width,
            mark: None,
            lines: std::iter::once(0).chain(breaks).collect(),
            flow,
            raised: Vec::new(),
            rule: block.is_rule(),
        };
        row.place(block, width);
        row.raise(block, look);
        row
    }

    /// Where the text stands in `width`.
    fn place(&mut self, block: &Block, width: f32) {
        self.width = width;
        if let Some(flow) = &self.flow {
            (self.text, self.left) = (flow.height(), self.start);
            return;
        }
        let taken = self.paragraph.min_bounds();
        let room = (width - taken.width).max(0.0);
        let shift = match block.shape.align {
            Align::Left | Align::Justify => 0.0,
            Align::Center => room / 2.0,
            Align::Right => room,
        };
        self.text = taken.height;
        self.left = self.start + shift;
    }

    /// Breaks the lines for another width; the letters are laid out already.
    fn resize(&mut self, blocks: &[Block], at: usize, look: &Look) {
        let block = &blocks[at];
        let (start, width) = span_of(blocks, at, look.size.width);
        self.start = start;
        if self.flow.is_some() {
            *self = Self::new(self.id, blocks, at, look);
            return;
        }
        self.paragraph.resize(Size::new(width, f32::INFINITY));
        self.place(block, width);
        self.raise(block, look);
    }

    /// Lays the letters out that stand above and below the lines.
    fn raise(&mut self, block: &Block, look: &Look) {
        if self.flow.is_none() {
            let behind = block.cell().and_then(|cell| cell.fill);
            self.raised = raised::over(block, &self.paragraph, &self.lines, (behind, look));
        }
    }
}

impl View {
    /// What the lines were broken with.
    pub fn laid(&self) -> (Option<&Look>, Version) {
        (self.look.as_ref(), self.fonts)
    }

    /// Lays out what changed since the last time.
    pub fn sync(&mut self, editor: &Editor, look: Look) {
        let fonts = text_version::now();
        let last = self.look.replace(look);
        let colours = last.is_some_and(|last| {
            Look {
                size: look.size,
                zoom: look.zoom,
                ..last
            } == look
        });
        if !colours || fonts != self.fonts {
            self.rows.clear();
            self.fonts = fonts;
        }
        #[expect(clippy::float_cmp, reason = "the same width again")]
        let resized = last.is_some_and(|last| last.size.width != look.size.width);
        let ids = editor.ids();
        let blocks = editor.document().blocks();
        let head = self
            .rows
            .iter()
            .zip(ids)
            .take_while(|(row, id)| row.id == **id)
            .count();
        if head < ids.len() || head < self.rows.len() {
            let rest = ids.len().min(self.rows.len()) - head;
            let tail = self
                .rows
                .iter()
                .rev()
                .zip(ids.iter().rev())
                .take(rest)
                .take_while(|(row, id)| row.id == **id)
                .count();
            let fresh = head..ids.len() - tail;
            let made: Vec<Row> = fresh
                .clone()
                .map(|at| Row::new(ids[at], blocks, at, &look))
                .collect();
            self.rows.splice(head..self.rows.len() - tail, made);
        } else if !resized {
            self.scroll_to(self.scroll);
            return;
        }
        if resized {
            for (at, row) in self.rows.iter_mut().enumerate() {
                row.resize(blocks, at, &look);
            }
        }
        self.arrange(blocks);
        self.wrapped += 1;
        self.scroll_to(self.scroll);
    }

    /// Every row's place, and the marks of the lists.
    fn arrange(&mut self, blocks: &[Block]) {
        let font = self.look.map_or(Font::DEFAULT, |look| look.font);
        let mut top = 0.0;
        let mut counts: Vec<(List, u32)> = Vec::new();
        let mut quote = 0;
        let mut placed = 0;
        for at in 0..self.rows.len().min(blocks.len()) {
            let block = &blocks[at];
            if block.cell().is_none() {
                let row = &mut self.rows[at];
                let height = row.space(blocks, at);
                (row.top, row.height, row.tall, row.over) = (top, height, height, 0);
                top += height;
            } else if at >= placed {
                placed = at + table::arrange(&mut self.rows[at..], &blocks[at..], &mut top);
            }
            let row = &mut self.rows[at];
            if block.shape.quote != quote {
                counts.clear();
                quote = block.shape.quote;
            }
            let words = match block.shape.kind {
                Kind::Paragraph | Kind::Cell(_) | Kind::Rule => {
                    counts.clear();
                    None
                }
                Kind::Item { list, level } => {
                    let number = doc::text::count(&mut counts, list, level);
                    Some(match list {
                        List::Bullets => {
                            ["\u{2022}", "\u{25e6}", "\u{25aa}"][usize::from(level % 3)].into()
                        }
                        List::Numbers => format!("{number}."),
                    })
                }
            };
            let size = block.runs().next().and_then(|(_, format)| format.size);
            let size = f32::from(size.unwrap_or(DEFAULT_SIZE));
            // Laid out anew only when it changed, as the text.
            let kept = row.mark.take();
            row.mark = words.map(|words| {
                kept.filter(|mark| mark.words == words && mark.size.total_cmp(&size).is_eq())
                    .unwrap_or_else(|| Mark::new(words, size, font))
            });
        }
    }

    /// The colour of a run in `format` on `fill` as it is drawn, none for the page's.
    #[must_use]
    pub fn ink(&self, format: &Format, fill: Option<doc::Color>) -> Option<Color> {
        ink(format, fill, &self.look?)
    }

    #[must_use]
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// The height of the whole text.
    #[must_use]
    pub fn height(&self) -> f32 {
        self.rows.last().map_or(0.0, |row| row.top + row.height)
    }

    /// The height it is seen through.
    #[must_use]
    pub fn window(&self) -> f32 {
        self.look.map_or(0.0, |look| look.size.height)
    }

    /// Scrolls to `offset`, within the text.
    pub fn scroll_to(&mut self, offset: f32) {
        let end = (self.height() - self.window()).max(0.0);
        self.scroll = offset.clamp(0.0, end);
    }

    /// The rows in sight.
    #[must_use]
    pub fn seen(&self) -> Range<usize> {
        let end = self.scroll + self.window();
        let first = self
            .rows
            .partition_point(|row| row.top + row.height <= self.scroll);
        let last = self.rows.partition_point(|row| row.top < end);
        // A merged cell that begins above reaches into sight.
        let line = self.rows.get(first).map_or(0.0, |row| row.top);
        let beside = self.rows.iter().enumerate().skip(first);
        let beside = beside.take_while(|(_, row)| row.top.total_cmp(&line).is_eq());
        let first = beside.map(|(at, row)| at - row.over).min().unwrap_or(first);
        first..last.max(first)
    }
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;

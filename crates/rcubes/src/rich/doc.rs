//! The editor's document: blocks of text with formatted runs. No iced types and no
//! drawing here; positions are bytes of a block's text, always between two graphemes
//! (`super::graphemes` keeps them there).

pub mod columns;
pub mod face;
#[cfg(feature = "html")]
pub mod html_in;
#[cfg(feature = "html")]
pub mod html_out;
#[cfg(feature = "html")]
mod html_para;
#[cfg(feature = "html")]
mod html_room;
#[cfg(feature = "html")]
pub mod html_table;
pub mod links;
mod look;
pub mod mark;
pub mod markdown;
pub mod mentions;
pub mod para;
#[cfg(feature = "html")]
pub mod paste;
pub mod picture;
pub(crate) mod plain;
pub mod rule;
pub mod table;
pub mod tabs;
pub mod text;

use std::{ops::Range, sync::Arc};

pub use face::Face;
pub use links::links;
pub use look::{Color, Edges, Script};
pub use mark::Mark;
pub use mentions::Mentioned;
pub use para::{Para, Style};
pub use picture::Picture;

/// The most text a document takes, in bytes: some 75 000 words.
pub const MAX_TEXT: usize = 512 * 1024;

/// The most blocks of a document.
pub const MAX_BLOCKS: usize = 20_000;

/// The most formatted runs of a document read from HTML; the text after keeps none.
pub const MAX_RUNS: usize = 50_000;

/// The deepest list level (the first is 0) and the deepest quote. With the elements of a run
/// they stay under the depth that is read.
pub const MAX_LEVEL: u8 = 8;
/// The deepest quote.
pub const MAX_QUOTE: u8 = 12;

/// The longest block read from outside, in bytes, some 2 500 words: a longer one is split, at a
/// line break where it has one. A block is laid out whole at every key, so its length is what
/// typing costs.
pub const MAX_BLOCK: usize = 16 * 1024;

/// The size of text without one, in pixels.
pub const DEFAULT_SIZE: u16 = 14;

/// The font sizes a run may have, in pixels.
pub const SIZES: std::ops::RangeInclusive<u16> = 8..=72;

/// How a run of text looks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[expect(clippy::struct_excessive_bools, reason = "independent switches")]
pub struct Format {
    /// Bold letters.
    pub bold: bool,
    /// Slanted letters.
    pub italic: bool,
    /// A line under them.
    pub underline: bool,
    /// A line through them.
    pub strike: bool,
    /// Above or below the line, and smaller.
    pub script: Option<Script>,
    /// The colour of the letters; none for the page's own.
    pub color: Option<Color>,
    /// The colour behind the letters.
    pub highlight: Option<Color>,
    /// The font; none for the page's own.
    pub face: Option<Face>,
    /// In pixels, within [`SIZES`]; none is the page's.
    pub size: Option<u16>,
    /// The target, checked by `crate::rich::url::link`.
    pub link: Option<Arc<str>>,
    /// The picture a [`picture::MARK`] stands for; no other text has one.
    pub picture: Option<Arc<Picture>>,
}

/// `len` bytes of text in one format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// How many bytes it is long.
    pub len: usize,
    /// How its letters look.
    pub format: Format,
}

/// A list's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum List {
    /// A dot before each item.
    Bullets,
    /// A number before each item.
    Numbers,
}

/// What a block is. A picture is a character in any of them ([`picture`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Kind {
    /// Ordinary text.
    #[default]
    Paragraph,
    /// An item of a list.
    Item {
        /// The list's kind.
        list: List,
        /// 0 to [`MAX_LEVEL`].
        level: u8,
    },
    /// A table's cell (`table`).
    Cell(table::Cell),
    /// A horizontal line (`rule`): it has no text.
    Rule,
}

/// A block's alignment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Align {
    /// At the left edge.
    #[default]
    Left,
    /// In the middle.
    Center,
    /// At the right edge.
    Right,
    /// At both edges, the blanks between the words made wider.
    Justify,
}

/// What a block is besides its text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Shape {
    /// What it is.
    pub kind: Kind,
    /// How many quotes it stands in.
    pub quote: u8,
    /// Where its lines stand.
    pub align: Align,
    /// What it looks like as a whole.
    pub para: Para,
    /// What the program knows it by, see [`mark::offer`].
    pub mark: Option<Mark>,
}

/// A paragraph or list item. The runs cover the text exactly; none is empty and neighbours
/// differ, so equal looks are equal values.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Block {
    /// What it is and where it stands.
    pub shape: Shape,
    text: String,
    runs: Vec<Run>,
}

impl Block {
    /// An empty block.
    #[must_use]
    pub fn new(shape: Shape) -> Self {
        Self {
            shape,
            ..Self::default()
        }
    }

    /// `text` in one format. A line break in it is one within the block, and what a text of the document may not hold
    /// is cleaned. Put several in a row with [`append`](Self::append).
    #[must_use]
    pub fn of(shape: Shape, text: &str, format: &Format) -> Self {
        let mut block = Self::new(shape);
        block.push(&clean(text), format);
        block
    }

    /// Its letters.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// How many bytes its text is long.
    #[must_use]
    pub fn len(&self) -> usize {
        self.text.len()
    }

    /// Whether it has no text.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// The runs with the bytes they cover.
    pub fn runs(&self) -> impl Iterator<Item = (Range<usize>, &Format)> {
        self.runs.iter().scan(0, |at, run| {
            let start = *at;
            *at += run.len;
            Some((start..*at, &run.format))
        })
    }

    /// Adds clean text at the end.
    pub(super) fn push(&mut self, text: &str, format: &Format) {
        if text.is_empty() {
            return;
        }
        self.text.push_str(text);
        self.push_run(text.len(), format);
    }

    fn push_run(&mut self, len: usize, format: &Format) {
        match self.runs.last_mut() {
            _ if len == 0 => {}
            Some(last) if last.format == *format => last.len += len,
            _ => self.runs.push(Run {
                len,
                format: format.clone(),
            }),
        }
    }

    /// Adds the text of `other` at the end; the shape stays.
    pub fn append(&mut self, other: &Self) {
        self.text.push_str(&other.text);
        for run in &other.runs {
            self.push_run(run.len, &run.format);
        }
    }

    /// The part in `range`, in the same shape.
    #[must_use]
    pub fn slice(&self, range: Range<usize>) -> Self {
        let mut part = Self::new(self.shape);
        part.text.push_str(&self.text[range.clone()]);
        for (run, format) in self.runs() {
            let start = run.start.max(range.start);
            let end = run.end.min(range.end);
            part.push_run(end.saturating_sub(start), format);
        }
        part
    }

    /// The format of the character before `offset`, at the start of the first one.
    #[must_use]
    pub fn format_at(&self, offset: usize) -> Format {
        self.runs()
            .find(|(run, _)| run.end >= offset)
            .map(|(_, format)| format.clone())
            .unwrap_or_default()
    }

    /// Makes a link of each of `places`, which stand in their order, in one pass.
    pub(super) fn link(&mut self, places: &[(Range<usize>, Arc<str>)]) {
        let runs = std::mem::take(&mut self.runs);
        let mut places = places.iter().peekable();
        let mut at = 0;
        for run in runs {
            let end = at + run.len;
            while at < end {
                while places.next_if(|(place, _)| place.end <= at).is_some() {}
                let next = places.peek();
                let (to, link) = match next {
                    Some((place, target)) if place.start <= at => (place.end, Some(target)),
                    Some((place, _)) => (place.start, None),
                    None => (end, None),
                };
                let to = to.min(end);
                match link {
                    Some(target) => {
                        let mut format = run.format.clone();
                        format.link = Some(target.clone());
                        self.push_run(to - at, &format);
                    }
                    None => self.push_run(to - at, &run.format),
                }
                at = to;
            }
        }
    }

    /// Changes the format of what is in `range`; a picture stays the one it is.
    pub fn format(&mut self, range: &Range<usize>, change: &dyn Fn(&mut Format)) {
        let runs: Vec<(Range<usize>, Format)> = self
            .runs()
            .map(|(run, format)| (run, format.clone()))
            .collect();
        self.runs.clear();
        for (run, format) in runs {
            let start = range.start.clamp(run.start, run.end);
            let end = range.end.clamp(start, run.end);
            self.push_run(start - run.start, &format);
            if end > start {
                let mut changed = format.clone();
                change(&mut changed);
                changed.picture.clone_from(&format.picture);
                self.push_run(end - start, &changed);
            }
            self.push_run(run.end - end, &format);
        }
    }
}

/// A document: at least one block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub(super) blocks: Vec<Block>,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            blocks: vec![Block::default()],
        }
    }
}

impl Document {
    /// The blocks as a document; none is one empty paragraph.
    #[must_use]
    pub fn new(blocks: Vec<Block>) -> Self {
        if blocks.is_empty() {
            return Self::default();
        }
        debug_assert!(table::is_sound(&blocks));
        Self { blocks }
    }

    /// `text` as a document, and whether a limit left something out.
    #[must_use]
    pub fn from_text(text: &str) -> (Self, bool) {
        let read = |text: &str| text::from_text(text, Shape::default(), &Format::default());
        Self::within(text, &read)
    }

    /// `text` as a document of plain text, where a tab stays one, and whether a limit left something
    /// out.
    #[must_use]
    pub fn from_plain(text: &str) -> (Self, bool) {
        Self::within(text, &text::from_plain)
    }

    /// `text` as `read` reads it, within the limits.
    fn within(text: &str, read: &dyn Fn(&str) -> Vec<Block>) -> (Self, bool) {
        let mut end = text.len().min(MAX_TEXT);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let mut blocks = read(&text[..end]);
        let mut cut = end < text.len() || blocks.len() > MAX_BLOCKS;
        blocks.truncate(MAX_BLOCKS);
        // A tab is four blanks: the text may have grown.
        let mut size = 0;
        blocks.retain(|block| {
            size += block.len();
            cut |= size > MAX_TEXT;
            size <= MAX_TEXT
        });
        (Self::new(blocks), cut)
    }

    /// Its HTML, a body without a head: [`html_in::from_html`] reads it back.
    #[cfg(feature = "html")]
    #[must_use]
    pub fn to_html(&self) -> String {
        html_out::to_html(self)
    }

    /// Its plain text.
    #[must_use]
    pub fn to_text(&self) -> String {
        text::to_text(self)
    }

    /// Its words, headings, lists, quotes, tables and links as Markdown: [`markdown::from_markdown`]
    /// reads them back. The other formats are left out.
    #[must_use]
    pub fn to_markdown(&self) -> String {
        markdown::to_markdown(self)
    }

    /// Its blocks from the first to the last.
    #[must_use]
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// Whether there is nothing to read or to see in it.
    #[must_use]
    pub fn is_blank(&self) -> bool {
        self.blocks.iter().all(Block::says_nothing)
    }

    /// The bytes of its text.
    #[must_use]
    pub fn size(&self) -> usize {
        self.blocks.iter().map(Block::len).sum()
    }
}

/// `text` as a document's text may be: line breaks as `\n`, a tab as four blanks, no other
/// control character, no [`picture::MARK`] and none of the marks that reorder text unseen (U+202A-U+202E,
/// U+2066-U+2069), so a pasted address reads as it is.
#[must_use]
pub fn clean(text: &str) -> String {
    cleaned(text, "    ")
}

/// The same for plain text: a tab stays one.
#[must_use]
pub fn clean_plain(text: &str) -> String {
    cleaned(text, "\t")
}

fn cleaned(text: &str, tab: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                if chars.peek() != Some(&'\n') {
                    out.push('\n');
                }
            }
            '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}' => out.push('\n'),
            '\n' => out.push('\n'),
            '\t' => out.push_str(tab),
            '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}' | picture::MARK => {}
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// Whether a grapheme always starts at `c`: letters that join to nothing before them.
#[must_use]
pub fn starts(c: char) -> bool {
    matches!(c, '\n' | ' '..='~' | '\u{c0}'..='\u{2af}' | '\u{370}'..='\u{481}' | '\u{4e00}'..='\u{9fff}')
}

/// `block` in pieces of at most [`MAX_BLOCK`]: at a line break, which goes, else behind a
/// blank, else between two letters.
#[must_use]
pub fn split(block: Block) -> Vec<Block> {
    if block.len() <= MAX_BLOCK {
        return vec![block];
    }
    let mut parts = Vec::new();
    let mut start = 0;
    while block.len() - start > MAX_BLOCK {
        let mut most = start + MAX_BLOCK;
        while !block.text.is_char_boundary(most) {
            most -= 1;
        }
        let piece = &block.text[start..most];
        let (end, next) = if let Some(at) = piece.rfind('\n') {
            (start + at, start + at + 1)
        } else if let Some(at) = piece.rfind(' ') {
            (start + at + 1, start + at + 1)
        } else {
            let at = piece.char_indices().rev().find(|(_, c)| starts(*c));
            let end = at.map_or(most, |(at, _)| start + at);
            let end = if end == start { most } else { end };
            (end, end)
        };
        parts.push(block.slice(start..end));
        start = next;
    }
    parts.push(block.slice(start..block.len()));
    parts
}

#[cfg(test)]
#[path = "doc_tests.rs"]
mod tests;

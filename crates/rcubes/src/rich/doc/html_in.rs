//! HTML as a document: what a program keeps, what was pasted. All of it is
//! foreign: `rich::html` reads it first, so scripts, handlers, forms, frames, style
//! sheets and every address that loads something are gone before this file sees the tree. What
//! stays is text, its formats, lists, quotes, tables (`html_table`) and links to the web or a mail
//! address. An image is a picture when it is a part beside the text whose bytes are there
//! (`known`), else its alternative text. A table that is only a page's frame becomes a line per
//! row.
//!
//! One pass over the tree; the text, the blocks, the runs and the addresses are bounded.

use std::sync::Arc;

use crate::rich::html::{
    self, Element, ImageSource, Node, Tag,
    css::{self, Length},
    flow::TextSize,
};

use super::{
    Align, Block, Document, Face, Format, Kind, List, MAX_BLOCKS, MAX_LEVEL, MAX_QUOTE, MAX_RUNS,
    MAX_TEXT, Mark, Para, Picture, SIZES, Script, Shape, Style, clean,
    html_out::is_lost,
    html_room::{holds_list, office_list},
    picture::{MARK, fitted},
    split,
};

/// The most bytes of link targets a document takes in, counted once per linked run.
const MAX_LINKS: usize = 1024 * 1024;

/// A blank that is no layout of the source: in `pre`, or beside a cell. No text holds it, since
/// the reader drops control characters.
pub(super) const HARD: char = '\u{1}';

/// The size in pixels of the picture of a Content-ID; `None`: its bytes are not there.
pub type Known<'a> = &'a dyn Fn(&str) -> Option<(u32, u32)>;

/// `html` as a document without pictures, and whether a limit left something out.
#[must_use]
pub fn from_html(html: &str) -> (Document, bool) {
    with_pictures(html, &|_| None)
}

/// `html` as a document with the pictures that are `known`, and whether a limit left something
/// out.
#[must_use]
pub fn with_pictures(html: &str, known: Known<'_>) -> (Document, bool) {
    document(&html::read(html), known, (MAX_BLOCKS, true), false)
}

/// The same for what the program has written itself with [`Document::to_html`]: its mentions are mentions
/// again. In a text from outside they are words, because anybody could name anyone there.
#[must_use]
pub fn with_mentions(html: &str, known: Known<'_>) -> (Document, bool) {
    document(&html::read(html), known, (MAX_BLOCKS, true), true)
}

/// What another program put on the clipboard as a document: its own style sheet
/// counts, its tables have at most `cells` cells, and its pictures are those that are `known`.
#[must_use]
pub fn pasted(html: &str, cells: usize, known: Known<'_>) -> (Document, bool) {
    document(&html::read(html), known, (cells, false), false)
}

fn document(
    read: &html::Read,
    known: Known<'_>,
    (cells, spaced): (usize, bool),
    mentions: bool,
) -> (Document, bool) {
    let mut reader = Reader::new(known);
    reader.mentions = mentions;
    reader.cells = cells;
    reader.spaced = spaced;
    reader.nodes(&read.tree, &Format::default(), Around::default());
    reader.finish();
    reader.part_tables();
    (Document::new(reader.blocks), reader.cut || read.cut.any())
}

/// Whether the size `style` names is a share of the one around it.
fn in_shares(style: &css::Style) -> bool {
    let size = style.layout.as_ref().and_then(|layout| layout.size);
    matches!(size, Some(TextSize::Em(_)))
}

/// What an element stands in.
#[derive(Clone, Copy, Default)]
pub(super) struct Around {
    pub(super) quote: u8,
    /// The innermost list, and how many there are.
    list: Option<List>,
    lists: u8,
    /// Whether an item of it is open.
    pub(super) item: bool,
    pub(super) align: Align,
    pub(super) para: Para,
    pre: bool,
    /// The mark of the block, and that of an item in here: a marked item says nothing about the list
    /// inside it.
    pub(super) mark: Option<Mark>,
    marks: Option<Mark>,
}

impl Around {
    /// The same with the alignment `style` names.
    pub(super) fn aligned(self, style: &css::Style) -> Self {
        let align = match style.align {
            Some(css::Align::Left) => Align::Left,
            Some(css::Align::Center) => Align::Center,
            Some(css::Align::Right) => Align::Right,
            Some(css::Align::Justify) => Align::Justify,
            None => self.align,
        };
        Self { align, ..self }
    }

    /// What a cell's content stands in: none of the lists and quotes around its table.
    pub(super) fn inside(self) -> Self {
        Self {
            pre: self.pre,
            ..Self::default()
        }
    }
}

pub(super) struct Reader<'a> {
    known: Known<'a>,
    /// Mentions are read, too.
    mentions: bool,
    pub(super) blocks: Vec<Block>,
    /// The most cells of one table.
    pub(super) cells: usize,
    /// The block being read; blanks of the source as `' '`, kept ones as [`HARD`].
    runs: Vec<(String, Format)>,
    shape: Shape,
    /// What the last character of `runs` is.
    last: Option<char>,
    /// The items being read, outermost first: the block each one's text went into.
    pub(super) items: Vec<Option<usize>>,
    pub(super) text: usize,
    pub(super) count: usize,
    pub(super) links: usize,
    pub(super) cut: bool,
    /// A cell's content: its blocks are not split.
    pub(super) whole: bool,
    /// The room between two paragraphs becomes an empty line, as a browser shows it.
    pub(super) spaced: bool,
    /// How many blocks there were when such room came: the next one stands below it.
    pub(super) room: Option<usize>,
}

impl<'a> Reader<'a> {
    fn new(known: Known<'a>) -> Self {
        Self {
            known,
            mentions: false,
            blocks: Vec::new(),
            cells: MAX_BLOCKS,
            runs: Vec::new(),
            shape: Shape::default(),
            last: None,
            items: Vec::new(),
            text: 0,
            count: 0,
            links: 0,
            cut: false,
            whole: false,
            spaced: false,
            room: None,
        }
    }

    /// A reader for a cell's content, within what is left for the whole document.
    pub(super) fn inner(&self) -> Self {
        Self {
            mentions: self.mentions,
            text: self.text,
            count: self.count,
            links: self.links,
            whole: true,
            ..Self::new(self.known)
        }
    }

    pub(super) fn nodes(&mut self, nodes: &[Node], format: &Format, around: Around) {
        for node in nodes {
            if self.text >= MAX_TEXT || self.blocks.len() >= MAX_BLOCKS {
                self.cut = true;
                return;
            }
            match node {
                Node::Text(text) => self.push(text, format, around),
                // A word processor's list mark: the item's own takes its place.
                Node::Element(element) if element.attrs.style.list_mark => {}
                Node::Element(element) if !element.attrs.style.hidden => {
                    self.element(element, format, around);
                }
                Node::Element(_) => {}
            }
        }
    }

    pub(super) fn element(&mut self, element: &Element, format: &Format, mut around: Around) {
        let tag = element.tag;
        let style = &element.attrs.style;
        let mut format = format.clone();
        self.style(tag, style, &mut format);
        let mark = element.attrs.mark;
        if tag == Tag::Li {
            around.mark = mark.or(around.marks);
        } else if mark.is_some() {
            (around.mark, around.marks) = (mark, mark);
        }
        around.pre |= style.pre || tag == Tag::Pre;
        if tag == Tag::Center {
            around.align = Align::Center;
        }
        // A table's is where it stands, not how its cells read.
        if tag != Tag::Table {
            around = around.aligned(style).paragraph(element);
        }
        if tag == Tag::Table && self.table(element, &format, around) {
            return;
        }
        match tag {
            Tag::Hr => return self.rule(around),
            Tag::Br => return self.char('\n', &format, around),
            Tag::Img => {
                if let Some(picture) = self.picture(element) {
                    format.picture = Some(Arc::new(picture));
                    return self.char(MARK, &format, around);
                }
                let alt = element.attrs.image.as_ref().map(|image| image.alt.as_str());
                // The reader's word for an image that brought none.
                if let Some(alt) = alt.filter(|alt| !alt.trim().is_empty() && *alt != "image") {
                    self.push(&format!("[{}]", alt.trim()), &format, around);
                }
                return;
            }
            Tag::A => {
                let own = element.attrs.mention.as_ref().filter(|_| self.mentions);
                if let Some(link) = own.or(element.attrs.link.as_ref()) {
                    format.link = Some(Arc::from(link.as_str()));
                }
            }
            Tag::Td | Tag::Th if self.last.is_some() => {
                // The next cell of a row goes on in its line.
                self.char(HARD, &Format::default(), around);
                self.char(HARD, &Format::default(), around);
            }
            Tag::Blockquote => around.quote = (around.quote + 1).min(MAX_QUOTE),
            Tag::Ul | Tag::Ol => {
                around.list = Some(if tag == Tag::Ul {
                    List::Bullets
                } else {
                    List::Numbers
                });
                around.lists = (around.lists + 1).min(MAX_LEVEL + 1);
                around.item = false;
            }
            Tag::Li => around.item = true,
            _ => {}
        }
        let block = tag.is_block() && !matches!(tag, Tag::Td | Tag::Th);
        let office = style.list_level.filter(|_| block && tag != Tag::Li);
        if let Some(level) = office {
            around.list = Some(office_list(&element.children));
            around.lists = level.min(MAX_LEVEL + 1);
            around.item = true;
        }
        let item = tag == Tag::Li || office.is_some();
        if !block {
            return self.nodes(&element.children, &format, around);
        }
        self.finish();
        let (above, below) = self.room_of(element);
        if above {
            self.room = Some(self.blocks.len());
        }
        if item {
            self.items.push(None);
        }
        self.nodes(&element.children, &format, around);
        self.finish();
        if below {
            self.room = Some(self.blocks.len());
        }
        if item && self.items.pop() == Some(None) && !holds_list(element) {
            self.shape = shape(around);
            self.emit(Block::new(self.shape));
        }
    }

    /// The picture `element` shows, when its bytes are there.
    fn picture(&self, element: &Element) -> Option<Picture> {
        let image = element.attrs.image.as_ref()?;
        let ImageSource::Cid(id) = &image.source else {
            return None;
        };
        let natural = (self.known)(id)?;
        let side = |side| match side {
            Some(Length::Px(px)) if px > 0 => Some(px),
            _ => None,
        };
        let style = &element.attrs.style;
        let size = fitted(natural, side(style.width), side(style.height));
        Some(Picture::new(id.as_str().into(), &image.alt, size))
    }

    /// The formats `tag` and its style add.
    pub(super) fn style(&self, tag: Tag, style: &css::Style, format: &mut Format) {
        format.bold |= style.bold || matches!(tag, Tag::B | Tag::Th | Tag::Heading(_));
        format.bold &= !style.unbold;
        format.italic |= style.italic || tag == Tag::I;
        format.underline |= style.underline || tag == Tag::U;
        format.strike |= style.strike || tag == Tag::S;
        let script = match tag {
            Tag::Sup => Some(Script::Super),
            Tag::Sub => Some(Script::Sub),
            _ => style.script.filter(|_| !tag.is_block()),
        };
        format.script = script.or(format.script);
        format.color = style.color.or(format.color);
        if let Some(name) = &style.font_family {
            format.face = Face::named(name);
        }
        // A block's background is the sheet it lies on, not a mark over its words.
        if !tag.is_block() {
            format.highlight = style.background.or(format.highlight);
        }
        let heading = match tag {
            Tag::Heading(1) => Some(27),
            Tag::Heading(2) => Some(21),
            Tag::Heading(3) => Some(16),
            _ => None,
        };
        let own = match style.font_size {
            // A size of its own only says once more that it is raised: it is drawn smaller.
            Some(Length::Px(px))
                if script.is_some()
                    && (in_shares(style) || px < format.size.unwrap_or(super::DEFAULT_SIZE)) =>
            {
                None
            }
            Some(Length::Px(px)) => Some(px.clamp(*SIZES.start(), *SIZES.end())),
            _ => heading,
        };
        format.size = own
            .map_or(format.size, Some)
            .filter(|size| *size != super::DEFAULT_SIZE);
    }

    fn push(&mut self, text: &str, format: &Format, around: Around) {
        for c in text.chars() {
            if self.text >= MAX_TEXT {
                self.cut = true;
                return;
            }
            match c {
                MARK => {}
                '\n' if around.pre => self.char('\n', format, around),
                ' ' if around.pre => self.char(HARD, format, around),
                '\t' if around.pre => (0..4).for_each(|_| self.char(HARD, format, around)),
                ' ' | '\n' | '\t' => {
                    // One blank between two words; none at a line's start.
                    if !matches!(self.last, None | Some('\n' | ' ')) {
                        self.char(' ', format, around);
                    }
                }
                c => self.char(c, format, around),
            }
        }
    }

    fn char(&mut self, c: char, format: &Format, around: Around) {
        if self.last.is_none() {
            self.shape = shape(around);
        }
        if c == '\n' && self.last == Some(' ') {
            self.drop_blank();
        }
        self.last = Some(c);
        self.text += c.len_utf8();
        match self.runs.last_mut() {
            Some((text, last)) if last == format => text.push(c),
            _ => {
                let mut format = format.clone();
                if let Some(link) = &format.link {
                    self.links = self.links.saturating_add(link.len());
                    if self.links > MAX_LINKS {
                        self.cut = true;
                        format.link = None;
                        // The words lose their link only, and go on in the run before them: else
                        // each letter would be a run, and soon there were too many for any format.
                        if let Some((text, last)) = self.runs.last_mut()
                            && *last == format
                        {
                            text.push(c);
                            return;
                        }
                    }
                }
                self.count += 1;
                if self.count > MAX_RUNS {
                    self.cut = true;
                    format = Format::default();
                }
                match self.runs.last_mut() {
                    Some((text, last)) if *last == format => text.push(c),
                    _ => self.runs.push((c.into(), format)),
                }
            }
        }
    }

    /// Takes the blank at the end away: nothing follows it in its line.
    fn drop_blank(&mut self) {
        if let Some((text, _)) = self.runs.last_mut() {
            text.pop();
            if text.is_empty() {
                self.runs.pop();
            }
        }
    }

    /// The block being read is done.
    pub(super) fn finish(&mut self) {
        match self.last.take() {
            None => return,
            // The break a line shows with when nothing follows it.
            Some(' ' | '\n') => self.drop_blank(),
            Some(_) => {}
        }
        let runs = std::mem::take(&mut self.runs);
        let whole: String = runs.iter().map(|(text, _)| text.as_str()).collect();
        let whole = whole.replace(HARD, " ");
        let mut block = Block::new(self.shape);
        let mut at = 0;
        for (text, format) in &runs {
            let kept: String = text
                .chars()
                .map(|c| {
                    let here = at;
                    at += c.len_utf8();
                    // A hard blank where an ordinary one could not be written is one of ours.
                    let ours = c == HARD || (c == '\u{a0}' && is_lost(&whole, here));
                    if ours { ' ' } else { c }
                })
                .collect();
            if format.picture.is_some() {
                block.push(&kept, format);
            } else {
                block.push(&clean(&kept), format);
            }
        }
        let item = matches!(self.shape.kind, Kind::Item { .. });
        // The look of two paragraphs in one item does not make two items of it.
        let alike = |last: &Block| {
            let mut shape = self.shape;
            shape.para = last.shape.para;
            shape == last.shape
        };
        if item && let Some(open) = self.items.last_mut() {
            let next = self.blocks.len();
            if let Some(first) = *open
                && first + 1 == next
                && let Some(last) = self.blocks.last_mut()
                && alike(last)
                && last.len() + block.len() < super::MAX_BLOCK
            {
                // Another paragraph of the same item: a line of it.
                last.push("\n", &Format::default());
                last.append(&block);
                return;
            }
            *open = Some(next);
        }
        self.emit(block);
    }

    pub(super) fn emit(&mut self, block: Block) {
        let blank = block.text().trim().is_empty();
        self.part(block.shape, blank);
        let parts: Vec<Block> = if self.whole {
            vec![block]
        } else {
            split(block)
        };
        for part in parts {
            if self.blocks.len() >= MAX_BLOCKS {
                self.cut = true;
                return;
            }
            self.blocks.push(part);
        }
    }
}

fn shape(around: Around) -> Shape {
    let kind = match around.list {
        Some(list) if around.item => Kind::Item {
            list,
            level: around.lists - 1,
        },
        _ => Kind::Paragraph,
    };
    Shape {
        kind,
        quote: around.quote,
        align: around.align,
        para: Para {
            style: if kind == Kind::Paragraph {
                around.para.style
            } else {
                Style::Normal
            },
            ..around.para
        },
        mark: around.mark,
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "../html_tests.rs"]
mod tests;

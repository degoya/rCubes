//! A document as plain text and from it: for the clipboard and wherever only text goes.

use std::fmt::Write as _;

use super::{
    Block, Document, Format, Kind, List, MAX_BLOCKS, Picture, Shape, clean, clean_plain,
    para::is_apart, split,
};

/// The text: `- ` and `1. ` before a list's items, two blanks per level, `> ` per quote.
#[must_use]
pub fn to_text(doc: &Document) -> String {
    written(doc, &|block| block.text().to_owned())
}

/// As [`to_text`], and behind a link's words its address, which many programs make a link of
/// again; nothing where the words are it.
#[must_use]
pub fn to_linked_text(doc: &Document) -> String {
    written(doc, &with_addresses)
}

/// The lines of `doc` as plain text to write on, each with the block it comes from: the cells of a row
/// are parted by a tab, and a picture without words is not in them.
#[must_use]
pub fn to_plain_lines(doc: &Document) -> Vec<(usize, String)> {
    let picture = |picture: &Picture| {
        if picture.alt.is_empty() {
            String::new()
        } else {
            picture.words()
        }
    };
    let writing = Writing {
        said: &with_addresses,
        between: "\t",
        picture: &picture,
    };
    lines(doc, &writing)
}

/// How the parts of a document are written.
struct Writing<'a> {
    /// The words of a block, its pictures in words already.
    said: &'a dyn Fn(&Block) -> String,
    /// What parts the cells of a row.
    between: &'a str,
    /// The words of a picture.
    picture: &'a dyn Fn(&Picture) -> String,
}

/// The text of `block` with the address of each link behind its words, unless they are it.
fn with_addresses(block: &Block) -> String {
    let mut out = String::with_capacity(block.len());
    let mut at = 0;
    let links = super::links(block).into_iter();
    // Nobody can do anything with the key of a mention.
    for link in links.filter(|link| super::mentions::key_of(&link.target).is_none()) {
        let words = &block.text[link.place.clone()];
        let address = link.target.trim_start_matches("mailto:");
        out.push_str(&block.text[at..link.place.end]);
        at = link.place.end;
        let shown = |words: &str| words.eq_ignore_ascii_case(address);
        // Words with a sign that the target has written out are the same address.
        let is_same = crate::rich::url::link(words).is_some_and(|words| *words == *link.target);
        if !is_same && !shown(words.trim()) && !shown(&format!("https://{}", words.trim())) {
            let _ = write!(out, " <{address}>");
        }
    }
    out.push_str(&block.text[at..]);
    out
}

fn written(doc: &Document, said: &dyn Fn(&Block) -> String) -> String {
    let writing = Writing {
        said,
        between: " | ",
        picture: &Picture::words,
    };
    let mut out = String::with_capacity(doc.size() + doc.blocks.len() * 4);
    for (at, (_, line)) in lines(doc, &writing).into_iter().enumerate() {
        if at > 0 {
            out.push('\n');
        }
        out.push_str(&line);
    }
    out
}

/// The lines of `doc`, each with the block it comes from.
fn lines(doc: &Document, writing: &Writing<'_>) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = Vec::with_capacity(doc.blocks.len());
    let mut counts: Vec<(List, u32)> = Vec::new();
    let mut quote = 0;
    let said = |block: &Block| {
        if block.has_picture() {
            (writing.said)(&block.in_words(writing.picture))
        } else {
            (writing.said)(block)
        }
    };
    let in_one = |block: &Block| said(block).replace('\n', " ");
    for (at, block) in doc.blocks.iter().enumerate() {
        // A row is a line, its cells parted.
        if block.cell().is_some_and(|cell| cell.column > 0)
            && let Some((_, row)) = out.last_mut()
        {
            row.push_str(writing.between);
            row.push_str(&in_one(block));
            continue;
        }
        if block.shape.quote != quote {
            counts.clear();
            quote = block.shape.quote;
        }
        let quoted = "> ".repeat(usize::from(quote));
        // The room between two paragraphs is an empty line, unless one stands there.
        if let Some(above) = at.checked_sub(1).map(|above| &doc.blocks[above])
            && is_apart(&above.shape, &block.shape)
            && !above.is_empty()
            && !block.is_empty()
        {
            out.push((at - 1, quoted.trim_end().to_owned()));
        }
        let mut first = quoted.clone();
        let mut next = quoted;
        if let Kind::Item { list, level } = block.shape.kind {
            let number = count(&mut counts, list, level);
            let mark = match list {
                List::Bullets => "- ".to_owned(),
                List::Numbers => format!("{number}. "),
            };
            let indent = "  ".repeat(usize::from(level));
            next.push_str(&indent);
            next.push_str(&" ".repeat(mark.len()));
            first.push_str(&indent);
            first.push_str(&mark);
        } else {
            counts.clear();
        }
        if block.is_rule() {
            out.push((at, first + super::rule::DASHES));
            continue;
        }
        if block.cell().is_some() {
            out.push((at, first + &in_one(block)));
            continue;
        }
        let text = said(block);
        for (line, text) in text.split('\n').enumerate() {
            let before = if line == 0 { &first } else { &next };
            // An empty line keeps no blanks at its end.
            let before = if text.is_empty() {
                before.trim_end()
            } else {
                before
            };
            out.push((at, format!("{before}{text}")));
        }
    }
    out
}

/// The number of the next item of `list` at `level`; `counts` holds the open lists' last ones.
pub fn count(counts: &mut Vec<(List, u32)>, list: List, level: u8) -> u32 {
    let level = usize::from(level);
    counts.truncate(level + 1);
    if counts.get(level).is_some_and(|(open, _)| *open != list) {
        counts.truncate(level);
    }
    counts.resize(level + 1, (list, 0));
    counts[level].1 += 1;
    counts[level].1
}

/// `text` as blocks, one a line, each in `shape` and `format`; at most one more than
/// [`MAX_BLOCKS`], which no document takes.
#[must_use]
pub fn from_text(text: &str, shape: Shape, format: &Format) -> Vec<Block> {
    blocks_of(&clean(text), shape, format)
}

/// `text` as the blocks of a plain text, one a line: a tab stays one.
#[must_use]
pub fn from_plain(text: &str) -> Vec<Block> {
    blocks_of(&clean_plain(text), Shape::default(), &Format::default())
}

fn blocks_of(clean: &str, shape: Shape, format: &Format) -> Vec<Block> {
    clean
        .split('\n')
        .flat_map(|line| {
            let mut block = Block::new(shape);
            block.push(line, format);
            split(block)
        })
        .take(MAX_BLOCKS + 1)
        .collect()
}

/// `blocks` as one piece of text: a line each, a list's marks as letters.
#[must_use]
pub fn flat(blocks: &[Block]) -> Block {
    let mut out = Block::new(Shape::default());
    let mut counts = Vec::new();
    for (at, block) in blocks.iter().enumerate() {
        let follows = block.cell().is_some_and(|cell| cell.column > 0);
        if at > 0 {
            out.push(if follows { "  " } else { "\n" }, &Format::default());
        }
        if let Kind::Item { list, level } = block.shape.kind {
            let number = count(&mut counts, list, level);
            let mark = match list {
                List::Bullets => "\u{2022} ".to_owned(),
                List::Numbers => format!("{number}. "),
            };
            out.push(&mark, &Format::default());
        } else {
            counts.clear();
        }
        out.append(block);
    }
    out
}

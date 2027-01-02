//! A document as plain text to write on, and back. Quotes are lines with `> `, lists `- ` and `1. `,
//! the cells of a table's row parted by a tab, a link is its words with its address behind them, so
//! none hides. Nothing here changes a document: the switch is one operation of the editor
//! (`edit::way`). The work is linear in the length of the text.

use std::sync::Arc;

use super::{Block, Document, Format, Kind, List, Shape, split, text::to_plain_lines};
use crate::rich::edit::Pos;

/// A document as plain text.
#[derive(Debug, Clone)]
pub struct Plain {
    /// Its lines, each a block without a format. The marks of the program stay.
    pub blocks: Vec<Block>,
    /// The pictures it showed, each once, by what the text calls them.
    pub pictures: Vec<Arc<str>>,
    /// The first line of each block of the document.
    starts: Vec<usize>,
    /// How many bytes stand before the words of each block in its lines: the signs of a quote and of a
    /// list, or the cells before it.
    heads: Vec<usize>,
}

/// `doc` as plain text.
#[must_use]
pub fn plain(doc: &Document) -> Plain {
    let from = doc.blocks();
    let mut blocks: Vec<Block> = Vec::with_capacity(from.len());
    let mut starts = Vec::with_capacity(from.len());
    for (at, line) in to_plain_lines(doc) {
        // The other cells of a row stand in the line of its first.
        while starts.len() < at {
            starts.push(blocks.len().saturating_sub(1));
        }
        if starts.len() == at {
            starts.push(blocks.len());
        }
        let mut block = Block::new(Shape {
            mark: from[at].shape.mark,
            ..Shape::default()
        });
        block.push(&line, &Format::default());
        blocks.extend(split(block));
    }
    starts.resize(from.len(), blocks.len().saturating_sub(1));
    let mut pictures: Vec<Arc<str>> = Vec::new();
    for (_, picture) in from.iter().flat_map(Block::pictures) {
        if !pictures.contains(&picture.id) {
            pictures.push(Arc::clone(&picture.id));
        }
    }
    let heads = (0..from.len()).map(|at| head(from, at, blocks[starts[at]].text()));
    let heads = heads.collect();
    Plain {
        blocks,
        pictures,
        starts,
        heads,
    }
}

/// How many bytes stand in `line` before the words of the block `at`.
fn head(blocks: &[Block], at: usize, line: &str) -> usize {
    let shape = blocks[at].shape;
    let quoted = 2 * usize::from(shape.quote);
    let head = match shape.kind {
        Kind::Paragraph => quoted,
        Kind::Item { list, level } => {
            let before = quoted + 2 * usize::from(level);
            let sign = line.get(before..).unwrap_or_default();
            before
                + match list {
                    List::Bullets => 2,
                    List::Numbers => sign.find(". ").map_or(0, |dot| dot + 2),
                }
        }
        // Every cell before it in the row ends with a tab.
        Kind::Cell(cell) => match usize::from(cell.column) {
            0 => quoted,
            column => {
                let mut tabs = line.match_indices('\t');
                tabs.nth(column - 1).map_or(line.len(), |(tab, _)| tab + 1)
            }
        },
        _ => 0,
    };
    head.min(line.len())
}

impl Plain {
    /// Where the place `pos` of the document is in it, as near as its lines say.
    #[must_use]
    pub fn place(&self, pos: Pos) -> Pos {
        let mut at = self.starts.get(pos.block).copied().unwrap_or_default();
        let end = self.starts.get(pos.block + 1).copied();
        let end = end.unwrap_or(self.blocks.len());
        let head = self.heads.get(pos.block).copied().unwrap_or_default();
        let mut offset = pos.offset + head;
        while at + 1 < end && offset > self.blocks[at].len() {
            offset = offset - self.blocks[at].len() - 1 + head;
            at += 1;
        }
        Pos::new(at, offset)
    }
}

/// The lines of the plain text `doc` as blocks that take formats: the words stay, a tab is four
/// blanks, as everywhere in text with formats.
#[must_use]
pub fn formatted(doc: &Document) -> Vec<Block> {
    let lines = doc.blocks().iter().map(|line| {
        let mut block = Block::new(line.shape);
        block.push(&line.text().replace('\t', "    "), &Format::default());
        block
    });
    lines.collect()
}

#[cfg(all(test, feature = "html"))]
#[path = "../plain_tests.rs"]
mod tests;

//! What another program copied, as a piece of the text: its HTML is
//! read as any foreign HTML (`html_in`), then what only belongs to the
//! page it was on goes - the sheet's white behind every word, its near-black text, a link's own
//! blue - so the text reads in the light and in the dark look alike.

use super::{Align, Block, Color, Document, Format, Kind, Para, html_in, para::is_paper};

/// What stays of the formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    /// Every one of the allowed set.
    Formats,
    /// What carries a meaning: bold, italic and the lines, lists, links, tables.
    Meaning,
}

/// `html` of the clipboard as a document, and whether a limit left something out.
#[must_use]
pub fn from_clipboard(html: &str, keep: Keep) -> (Document, bool) {
    with_pictures(html, keep, &|_| None)
}

/// The same with the pictures that are `known`, by the Content-ID the HTML names.
#[must_use]
pub fn with_pictures(html: &str, keep: Keep, known: html_in::Known<'_>) -> (Document, bool) {
    let (doc, cut) = html_in::pasted(html, super::table::MAX_CELLS, known);
    let blocks = doc.blocks.iter().map(|block| cleaned(block, keep));
    (Document::new(blocks.collect()), cut)
}

/// Whether a colour is a page's ordinary text: black, or a dark grey.
fn is_ink(color: Color) -> bool {
    let (low, high) = (
        color.r.min(color.g).min(color.b),
        color.r.max(color.g).max(color.b),
    );
    high <= 0x40 && high - low <= 0x10
}

fn cleaned(block: &Block, keep: Keep) -> Block {
    let mut shape = block.shape;
    if keep == Keep::Meaning {
        shape.align = Align::Left;
        // A heading stays one; what is around a paragraph does not.
        shape.para = Para {
            style: shape.para.style,
            ..Para::default()
        };
    }
    if let Kind::Cell(cell) = &mut shape.kind {
        let keeps = |color: &Color| keep == Keep::Formats && !is_paper(*color);
        cell.fill = cell.fill.filter(keeps);
    }
    let mut out = Block::new(shape);
    let painted = out.fill().is_some();
    // A word processor's empty line holds a hard blank.
    if matches!(block.text(), " " | "\u{a0}") {
        return out;
    }
    for (run, format) in block.runs() {
        let mut format = format.clone();
        match keep {
            Keep::Formats => {
                format.highlight = format.highlight.filter(|color| !is_paper(*color));
                if format.highlight.is_none() && !painted {
                    format.color = format.color.filter(|color| !is_ink(*color));
                }
                if format.link.is_some() {
                    format.color = None;
                    format.underline = false;
                }
            }
            Keep::Meaning => {
                format = Format {
                    bold: format.bold,
                    italic: format.italic,
                    underline: format.underline && format.link.is_none(),
                    strike: format.strike,
                    script: format.script,
                    link: format.link,
                    picture: format.picture,
                    ..Format::default()
                };
            }
        }
        out.push(&block.text()[run], &format);
    }
    if keep == Keep::Meaning {
        out.restyle(shape.para.style, &Format::default());
    }
    out
}

#[cfg(all(test, feature = "html"))]
#[path = "../paste_tests.rs"]
mod tests;

//! One word put right: a suggestion taken, or what autocorrect does. Always an
//! operation of its own, so one undo brings back what was typed.

use super::super::{
    doc::{clean, clean_plain, mentions::key_of},
    url,
};
use super::{super::doc::MAX_TEXT, Block, Editor, Format, Group, Pos, Selection, graphemes};

/// A word of the document and where it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spot {
    /// Where the word starts.
    pub from: Pos,
    /// The word.
    pub word: String,
}

impl Spot {
    /// Behind its last letter.
    #[must_use]
    pub fn to(&self) -> Pos {
        Pos::new(self.from.block, self.from.offset + self.word.len())
    }
}

impl Editor {
    /// How many operations can be taken back (`back`) or done again.
    #[must_use]
    pub fn steps(&self, back: bool) -> usize {
        self.history.steps(back)
    }

    /// Whether `spot` still says what it did.
    #[must_use]
    pub fn has(&self, spot: &Spot) -> bool {
        let block = self.doc.blocks.get(spot.from.block);
        let said = block.and_then(|block| block.text().get(spot.from.offset..spot.to().offset));
        said == Some(spot.word.as_str())
    }

    /// `with` in the place of the word `spot`, in its format; the caret keeps its place in the
    /// text. `false`: the word is not there any more, it is that of a mention, or there is no room.
    pub fn correct(&mut self, spot: &Spot, with: &str) -> bool {
        self.exchange(spot, with, None)
    }

    /// As [`correct`](Self::correct), with a format for what comes, such as a link, all in one operation.
    /// `None` keeps that of the word. In plain text it has none.
    pub fn exchange(&mut self, spot: &Spot, with: &str, format: Option<&Format>) -> bool {
        let with = &*if self.is_plain() {
            clean_plain(with)
        } else {
            clean(with)
        };
        let gone = spot.word.len();
        if !self.has(spot) || self.size - gone + with.len() > MAX_TEXT {
            return false;
        }
        let (from, to) = (spot.from, spot.to());
        if self.has_mention(from.block, from.offset..to.offset) {
            return false;
        }
        let block = self.block(from.block);
        let mut new = Block::new(block.shape);
        new.append(&block.slice(0..from.offset));
        let own = || block.format_at(from.offset + 1);
        let format = format
            .filter(|_| !self.is_plain())
            .cloned()
            .map(|format| Format {
                // No other link than one a person may set.
                link: format.link.filter(|link| {
                    key_of(link).is_some() || url::link(link).as_deref() == Some(&**link)
                }),
                picture: None,
                ..format
            });
        new.push(with, &format.unwrap_or_else(own));
        new.append(&block.slice(to.offset..block.len()));
        let text = new.text().to_owned();
        let moved = |pos: Pos| {
            if pos.block != from.block || pos.offset <= from.offset {
                return pos;
            }
            let offset = if pos.offset >= to.offset {
                pos.offset - gone + with.len()
            } else {
                from.offset + with.len()
            };
            Pos::new(pos.block, graphemes::snap(&text, offset))
        };
        let after = Selection {
            anchor: moved(self.selection.anchor),
            caret: moved(self.selection.caret),
            columns: self.selection.columns,
        };
        self.replace(from.block..from.block + 1, vec![new], Group::Single, after);
        // Enter keeps the format of the line before it for the next one.
        if after.caret.block == from.block {
            self.pending = None;
        }
        true
    }
}

#[cfg(test)]
#[path = "../correct_tests.rs"]
mod tests;

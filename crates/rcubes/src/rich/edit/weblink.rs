//! Addresses become links of their own accord: the word just finished, and what
//! was pasted. What an address is, `addresses` says, by the same check as every
//! link; here it is only made one, in an operation of its own, so Ctrl+Z takes back the link
//! and leaves the text. What was taken back stays text.

use std::{collections::HashSet, ops::Range, sync::Arc};

use super::{Editor, Group, Pos};
use crate::rich::doc::{Block, links};

/// Where an action may leave an address that is none yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkSpan {
    /// The word that ends there.
    Word(Pos),
    /// From there to the caret.
    Pasted(Pos),
}

impl Editor {
    /// The number of the document's state now; the same again once a change is undone.
    #[must_use]
    pub fn state(&self) -> u64 {
        self.history.state()
    }

    /// Whether the next undo takes back nothing but links nobody asked for.
    #[must_use]
    pub fn undoes_links(&self) -> bool {
        matches!(self.history.last(), Some((_, _, Group::Links)))
    }

    /// The addresses that are no links in the blocks the last undo gave back.
    #[must_use]
    pub fn unlinked(&self) -> Vec<String> {
        let mut found = Vec::new();
        for block in self
            .history
            .undone()
            .and_then(|range| self.doc.blocks.get(range))
            .unwrap_or_default()
        {
            let text = block.text();
            let addresses = crate::rich::addresses::addresses(text).into_iter();
            let mut is_link = in_links(block);
            let plain = addresses.filter(|one| !is_link(&one.place));
            found.extend(plain.map(|one| text[one.place].to_owned()));
        }
        found
    }

    /// Makes links of the addresses in `span`, but not of those in `declined`, those within a
    /// link. `false`: there is none.
    pub fn link_addresses(&mut self, span: LinkSpan, declined: &[String]) -> bool {
        let declined: HashSet<&str> = declined.iter().map(String::as_str).collect();
        self.link_unless(span, |address| declined.contains(address))
    }

    /// The same, for who keeps what was declined in a way that is quick to ask.
    pub(crate) fn link_unless(&mut self, span: LinkSpan, declined: impl Fn(&str) -> bool) -> bool {
        let caret = self.selection.caret;
        let (from, to) = match span {
            LinkSpan::Word(end) => {
                let Some(text) = self
                    .doc
                    .blocks
                    .get(end.block)
                    .and_then(|block| block.text().get(..end.offset))
                else {
                    return false;
                };
                let start = text.rfind(char::is_whitespace).map_or(0, |at| at + 1);
                // `rfind` gives the blank's first byte: a hard one has two.
                let start = (start..=end.offset).find(|at| text.is_char_boundary(*at));
                let start = start.unwrap_or(end.offset);
                let block = &self.doc.blocks[end.block];
                if !text[start..].contains(['.', '@', ':']) || is_quoted(block) {
                    return false;
                }
                (Pos::new(end.block, start), end)
            }
            LinkSpan::Pasted(from) => (from, caret),
        };
        let mut blocks: Vec<Block> = match self.doc.blocks.get(from.block..=to.block) {
            Some(blocks) => blocks.to_vec(),
            None => return false,
        };
        let last = blocks.len() - 1;
        let mut any = false;
        for (at, block) in blocks.iter_mut().enumerate() {
            let start = if at == 0 { from.offset } else { 0 };
            let end = if at == last { to.offset } else { block.len() };
            let text = block.text();
            let mut is_link = in_links(block);
            let mut new: Vec<(Range<usize>, Arc<str>)> = Vec::new();
            for one in crate::rich::addresses::addresses(text) {
                let outside = one.place.end <= start || one.place.start >= end;
                let refused = declined(&text[one.place.clone()]);
                if outside || refused || is_link(&one.place) {
                    continue;
                }
                new.push((one.place, one.target.into()));
            }
            any |= !new.is_empty();
            block.link(&new);
        }
        if any {
            let range = from.block..to.block + 1;
            self.replace(range, blocks, Group::Links, self.selection);
        }
        any
    }
}

/// Whether the words of `block` are somebody else's.
fn is_quoted(block: &Block) -> bool {
    block.shape.quote > 0 || block.text().starts_with('>')
}

/// Whether a part of a place in `block` is a link already, for places in their order.
fn in_links(block: &Block) -> impl FnMut(&Range<usize>) -> bool + use<> {
    let mut links = links(block).into_iter().peekable();
    move |place| {
        while links
            .next_if(|link| link.place.end <= place.start)
            .is_some()
        {}
        links
            .peek()
            .is_some_and(|link| link.place.start < place.end)
    }
}

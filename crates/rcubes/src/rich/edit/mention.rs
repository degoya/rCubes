//! A mention is one piece: the caret goes over it, nobody writes in it, and it goes as a whole.

use std::{ops::Range, sync::Arc};

use super::super::doc::mentions;
use crate::float::wants_blank;

use super::{Block, Editor, Format, Group, Move, Pos, Shape};

impl Editor {
    /// Puts a mention in the place of `typed`, which stands right before the caret: `words`, which mean
    /// `key`, and a blank behind them where a letter or nothing follows. When something else stands there by
    /// now nothing happens. `false`: no room, or nothing to mention.
    pub fn mention(&mut self, typed: &str, words: &str, key: &str) -> bool {
        let words = crate::rich::doc::clean(words).replace('\n', " ");
        if words.trim().is_empty() || key.is_empty() {
            return false;
        }
        let (before, caret) = (self.selection, self.selection.caret);
        let text = self.block(caret.block).text();
        let (head, tail) = text.split_at(caret.offset);
        if !before.is_empty() || !head.ends_with(typed) {
            return true;
        }
        let blank = wants_blank(tail.chars().next());
        let plain = self.typing_format();
        let mut piece = Block::new(Shape::default());
        let named = Format {
            link: (!self.is_plain()).then(|| mentions::target(key)),
            ..plain.clone()
        };
        piece.push(&words, &named);
        if blank {
            piece.push(" ", &plain);
        }
        self.selection.anchor = Pos::new(caret.block, caret.offset - typed.len());
        let room = self.put(&[piece], Group::Single);
        if room {
            // Undo brings the caret back, not a selection nobody made.
            self.history.set_before(before);
        } else {
            self.selection = before;
        }
        room
    }

    /// The mention that is chosen or that the caret is beside: its range and the target that
    /// [`key_of`](mentions::key_of) reads.
    #[must_use]
    pub fn mention_here(&self) -> Option<(Pos, Pos, Arc<str>)> {
        let (start, end) = self.selection.ends();
        if start.block != end.block || self.selection.columns.is_some() {
            return None;
        }
        let (place, target) = mentions::beside(self.block(start.block), end.offset)?;
        let is_all = start == end || place == (start.offset..end.offset);
        let at = |offset| Pos::new(start.block, offset);
        is_all.then(|| (at(place.start), at(place.end), target))
    }

    /// `pos`, or the nearer end of the mention that it would cut.
    pub(super) fn beside_mention(&self, pos: Pos) -> Pos {
        let Some(place) = mentions::cut(self.block(pos.block), pos.offset) else {
            return pos;
        };
        let back = pos.offset - place.start <= place.end - pos.offset;
        Pos::new(pos.block, if back { place.start } else { place.end })
    }

    /// Where a step of the caret ends that may have come into a mention.
    pub(super) fn over_mention(&self, to: Pos, step: Move) -> Pos {
        self.past_mention(to, step.is_back())
    }

    /// `to`, or the end of the mention that it would cut, on the side that it was going to.
    pub(crate) fn past_mention(&self, to: Pos, back: bool) -> Pos {
        let Some(place) = mentions::cut(self.block(to.block), to.offset) else {
            return to;
        };
        Pos::new(to.block, if back { place.start } else { place.end })
    }

    /// The mention around a place that is pointed at.
    pub(super) fn mention_at(&self, pos: Pos) -> Option<(Pos, Pos)> {
        let block = pos.block.min(self.doc.blocks.len() - 1);
        let (place, _) = mentions::beside(self.block(block), pos.offset)?;
        Some((Pos::new(block, place.start), Pos::new(block, place.end)))
    }

    /// Whether something of a mention stands there.
    pub(super) fn has_mention(&self, block: usize, range: Range<usize>) -> bool {
        mentions::touches(self.block(block), &range)
    }
}

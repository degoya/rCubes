//! The caret's moves that need no screen: by grapheme, by word, to the ends of the
//! block and of the document. Up, Down, Home and End of a wrapped line are `view`'s.

use super::{Editor, Pos, Selection, graphemes};

/// A move of the caret, also what Backspace and Delete go over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    /// One letter to the left.
    Left,
    /// One letter to the right.
    Right,
    /// One word to the left.
    WordLeft,
    /// One word to the right.
    WordRight,
    /// To the start of the text.
    Start,
    /// To the end of the text.
    End,
}

impl Move {
    /// Whether it goes toward the start.
    #[must_use]
    pub fn is_back(self) -> bool {
        matches!(self, Self::Left | Self::WordLeft | Self::Start)
    }
}

impl Editor {
    /// Where `step` goes from `from`.
    pub(super) fn target(&self, from: Pos, step: Move) -> Pos {
        self.over_mention(self.next_place(from, step), step)
    }

    /// The same, whatever stands there.
    fn next_place(&self, from: Pos, step: Move) -> Pos {
        let Pos { block, offset } = from;
        let text = self.block(block).text();
        let last = self.doc.blocks.len() - 1;
        let own = |at: &usize| !self.block(*at).is_covered() && !self.block(*at).is_rule();
        match step {
            Move::Left | Move::WordLeft if offset == 0 => match (0..block).rev().find(own) {
                Some(before) => Pos::new(before, self.block(before).len()),
                // Only horizontal lines are left there: the next one is chosen.
                None => Pos::new(block.saturating_sub(1), 0).min(from),
            },
            Move::Right | Move::WordRight if offset == text.len() => {
                let next = (block + 1..=last).find(own);
                let rule = || (block + 1..=last).find(|at| self.block(*at).is_rule());
                next.or_else(rule).map_or(from, |next| Pos::new(next, 0))
            }
            Move::Left => Pos::new(block, graphemes::previous(text, offset)),
            Move::Right => Pos::new(block, graphemes::next(text, offset)),
            Move::WordLeft => Pos::new(block, graphemes::previous_word(text, offset)),
            Move::WordRight => Pos::new(block, graphemes::next_word(text, offset)),
            Move::Start => Pos::default(),
            Move::End => Pos::new(last, self.block(last).len()),
        }
    }

    /// Moves the caret; `extend` chooses what it goes over. Left and Right out of a selection
    /// go to its end on that side.
    pub fn go(&mut self, step: Move, extend: bool) {
        if extend && self.go_columns(step) {
            return;
        }
        let Selection { anchor, caret, .. } = self.selection;
        let (start, end) = self.selection.ends();
        let chosen = !self.selection.is_empty();
        let to = match step {
            Move::Left if !extend && chosen => start,
            Move::Right if !extend && chosen => end,
            _ => self.target(caret, step),
        };
        self.select(if extend { anchor } else { to }, to);
    }

    /// Chooses the word around `pos`, or the mention.
    pub fn select_word(&mut self, pos: Pos) {
        if let Some((from, to)) = self.mention_at(pos) {
            return self.select(from, to);
        }
        let pos = self.clamp(pos);
        let word = graphemes::word_at(self.block(pos.block).text(), pos.offset);
        self.select(
            Pos::new(pos.block, word.start),
            Pos::new(pos.block, word.end),
        );
    }

    /// Chooses the whole block of `pos`.
    pub fn select_block(&mut self, pos: Pos) {
        let block = self.clamp(pos).block;
        self.select(Pos::new(block, 0), Pos::new(block, self.block(block).len()));
    }

    /// Chooses everything.
    pub fn select_all(&mut self) {
        let last = self.doc.blocks.len() - 1;
        self.select(Pos::default(), Pos::new(last, self.block(last).len()));
    }
}

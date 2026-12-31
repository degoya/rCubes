//! The text around the caret in one look: as far as the letters' formats and the
//! paragraphs' shapes stay the same. The editor has one selection, so text of that look further
//! on is not chosen with it. A link and a picture are no look: they stand in it.

use super::{Block, Editor, Format, Kind, Pos};

/// Whether letters of the two look the same.
fn alike(one: &Format, other: &Format) -> bool {
    let look = |format: &Format| {
        let mut look = format.clone();
        (look.link, look.picture) = (None, None);
        look
    };
    look(one) == look(other)
}

/// The first byte of the letters at the end of `block` that look like `like`.
fn back_from(block: &Block, end: usize, like: &Format) -> usize {
    let runs: Vec<_> = block.runs().filter(|(run, _)| run.start < end).collect();
    let same = runs.iter().rev().take_while(|(_, f)| alike(f, like));
    same.last().map_or(end, |(run, _)| run.start)
}

/// The end of the letters from `start` on in `block` that look like `like`.
fn on_from(block: &Block, start: usize, like: &Format) -> usize {
    let runs = block.runs().filter(|(run, _)| run.end > start);
    let same = runs.take_while(|(_, f)| alike(f, like));
    same.last().map_or(start, |(run, _)| run.end)
}

impl Editor {
    /// Chooses the text around the caret, or around where the chosen text starts, that looks as
    /// it does there. Empty lines between belong to it; a table's cell ends it.
    pub fn select_similar(&mut self) {
        let (from, to) = self.selection.ends();
        let block = self.block(from.block);
        // Behind the first chosen letter, else behind the one before the caret, as what is typed.
        let at = if from == to {
            from.offset
        } else {
            (from.offset + 1).min(block.len())
        };
        let like = block.format_at(at);
        let Some((run, _)) = block.runs().find(|(run, _)| run.end >= at) else {
            return;
        };
        let shape = block.shape;
        let blocks = self.doc.blocks();
        let goes_on = |at: usize| blocks[at].shape == shape && !matches!(shape.kind, Kind::Cell(_));
        let mut start = Pos::new(from.block, back_from(block, run.end, &like));
        let mut at = from.block;
        while at > 0 && (blocks[at].is_empty() || start == Pos::new(at, 0)) && goes_on(at - 1) {
            at -= 1;
            let end = blocks[at].len();
            let reached = back_from(&blocks[at], end, &like);
            if end > 0 && reached == end {
                break;
            }
            if end > 0 {
                start = Pos::new(at, reached);
            }
        }
        let mut end = Pos::new(from.block, on_from(block, run.start, &like));
        let mut at = from.block;
        while at + 1 < blocks.len()
            && (blocks[at].is_empty() || end == Pos::new(at, blocks[at].len()))
            && goes_on(at + 1)
        {
            at += 1;
            let reached = on_from(&blocks[at], 0, &like);
            if !blocks[at].is_empty() && reached == 0 {
                break;
            }
            if reached > 0 {
                end = Pos::new(at, reached);
            }
        }
        self.select(start, end);
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "../similar_tests.rs"]
mod tests;

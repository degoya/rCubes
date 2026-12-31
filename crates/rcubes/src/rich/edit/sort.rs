//! Sorting the chosen paragraphs, or the rows of a table, by what the program makes of their
//! words: a number, a date, the words in the order of its language. One step to undo; every
//! paragraph is moved whole, with its formats, its pictures and its links.

use std::{cmp::Ordering, ops::Range};

use super::{Editor, Group, Pos, Selection};
use crate::rich::doc::{Block, Kind};

/// What came of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Sorted {
    /// They stand in their order.
    Done,
    /// There is one paragraph or row, or none.
    Alone,
    /// None of them has anything to be sorted by.
    Nothing,
    /// A cell of the table goes over several rows or columns.
    Merged,
}

/// What is moved together, with what it is sorted by.
type Part<K, T = Vec<Block>> = (Option<K>, T);

/// `parts` in their order, equal ones in the order they had. Says whether there was one at all.
fn order<K: Ord, T>(parts: &mut [Part<K, T>], down: bool) -> bool {
    parts.sort_by(|(one, _), (two, _)| match (one, two) {
        (Some(one), Some(two)) if down => two.cmp(one),
        (Some(one), Some(two)) => one.cmp(two),
        // What has none is last either way.
        (None, None) => Ordering::Equal,
        (one, two) => one.is_none().cmp(&two.is_none()),
    });
    parts.first().is_some_and(|(key, _)| key.is_some())
}

/// `blocks` in the parts that move: a paragraph, or an item with those deeper after it.
fn parts<K>(blocks: &[Block], key: &impl Fn(&str) -> Option<K>) -> Vec<Part<K>> {
    let level = |block: &Block| match block.shape.kind {
        Kind::Item { level, .. } => Some(level),
        _ => None,
    };
    let least = blocks.iter().filter_map(level).min().unwrap_or(0);
    let mut parts: Vec<Part<K>> = Vec::new();
    for block in blocks {
        let deeper = level(block).is_some_and(|level| level > least);
        match parts
            .last_mut()
            .filter(|(_, part)| level(&part[0]).is_some())
        {
            Some((_, part)) if deeper => part.push(block.clone()),
            _ => parts.push((key(block.text().trim()), vec![block.clone()])),
        }
    }
    parts
}

impl Editor {
    /// The blocks a sorting takes, a horizontal line between them left where it is.
    fn sortable(&self) -> Range<usize> {
        let blocks = &self.doc.blocks;
        let own = |at: usize| blocks[at].cell().is_none();
        let (start, end) = self.selection.ends();
        if start.block != end.block {
            // Chosen up to the start of a line, that one is not meant.
            let last = end.block + usize::from(end.offset > 0);
            let first = (start.block..last).find(|at| own(*at)).unwrap_or(last);
            let to = (first..last).find(|at| !own(*at)).unwrap_or(last);
            return first..to;
        }
        let at = start.block;
        let here = &blocks[at];
        let item = |block: &Block| matches!(block.shape.kind, Kind::Item { .. });
        let alike = |other: usize| {
            let block = &blocks[other];
            own(other)
                && item(block) == item(here)
                && block.shape.quote == here.shape.quote
                && (item(block) || !block.text().trim().is_empty())
        };
        if !alike(at) {
            return at..at;
        }
        let from = (0..at).rev().take_while(|at| alike(*at)).last();
        let to = (at..blocks.len()).find(|at| !alike(*at));
        from.unwrap_or(at)..to.unwrap_or(blocks.len())
    }

    /// Puts the chosen paragraphs in the order of what `key` makes of their words, equal ones in the
    /// order they had, and those without a key at the end. An item goes with those deeper in it.
    /// Without a selection it is the list, or the lines up to the next empty one. What a horizontal
    /// line parts stays apart, and a table stays where it is.
    pub fn sort<K: Ord>(&mut self, down: bool, key: impl Fn(&str) -> Option<K>) -> Sorted {
        let range = self.sortable();
        let mut new: Vec<Block> = Vec::with_capacity(range.len());
        let (mut several, mut found) = (false, false);
        for side in self.doc.blocks[range.clone()].split_inclusive(Block::is_rule) {
            let (side, rule) = match side.split_last() {
                Some((rule, before)) if rule.is_rule() => (before, Some(rule)),
                _ => (side, None),
            };
            let mut parts = parts(side, &key);
            several |= parts.len() > 1;
            found |= order(&mut parts, down) && parts.len() > 1;
            new.extend(parts.into_iter().flat_map(|(_, part)| part));
            new.extend(rule.cloned());
        }
        if !several {
            return Sorted::Alone;
        }
        if !found {
            return Sorted::Nothing;
        }
        if new[..] != self.doc.blocks[range.clone()] {
            let end = Pos::new(range.end - 1, new.last().map_or(0, Block::len));
            let after = Selection::of(Pos::new(range.start, 0), end);
            self.replace(range, new, Group::Single, after);
            self.pending = None;
        }
        Sorted::Done
    }

    /// The same with the rows of the table here, by the column the caret is in. With `head` the
    /// first row stays. The caret goes with its cell.
    pub fn sort_rows<K: Ord>(
        &mut self,
        down: bool,
        head: bool,
        key: impl Fn(&str) -> Option<K>,
    ) -> Sorted {
        let Some(table) = self.table_here() else {
            return Sorted::Alone;
        };
        let caret = self.selection.caret;
        let (row, column) = table.place(caret.block);
        let first = usize::from(head);
        if table.rows < first + 2 {
            return Sorted::Alone;
        }
        let blocks = &self.doc.blocks[table.blocks()];
        if blocks.iter().any(|block| {
            let cell = block.cell();
            cell.is_some_and(|cell| cell.is_covered() || cell.is_merged())
        }) {
            return Sorted::Merged;
        }
        let rows = blocks.chunks(table.columns).enumerate().skip(first);
        let mut rows: Vec<Part<K, usize>> = rows
            .map(|(at, cells)| (key(cells[column].text().trim()), at))
            .collect();
        if !order(&mut rows, down) {
            return Sorted::Nothing;
        }
        let to = rows.iter().position(|(_, at)| *at == row);
        let to = to.map_or(row, |to| to + first);
        let cells = |at: usize| {
            blocks[at * table.columns..][..table.columns]
                .iter()
                .cloned()
        };
        let new: Vec<Block> = rows.iter().flat_map(|(_, at)| cells(*at)).collect();
        let range = table.first + first * table.columns..table.blocks().end;
        if new[..] != self.doc.blocks[range.clone()] {
            let block = table.first + to * table.columns + column;
            let after = Selection::at(Pos::new(block, caret.offset));
            self.replace(range, new, Group::Single, after);
            self.pending = None;
        }
        Sorted::Done
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "../sort_tests.rs"]
mod tests;

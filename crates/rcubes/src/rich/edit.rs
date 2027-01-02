//! The document being edited: the caret and the selection, and every change as one
//! operation of the history (`history`) with undo and redo. Moves that need no screen are in
//! `caret`, typing and pasting in `typing`, deleting in `delete`, the way a change is made and
//! undone in `change`, whole columns of a table in `columns`, the formats and lists in `shape`, capitals and small letters in
//! `case`, the text of one look in `similar`. No iced types.

mod caret;
mod case;
mod change;
mod columns;
mod correct;
mod delete;
mod find;
mod font;
mod held;
mod history;
mod mention;
mod para;
mod picture;
mod place;
mod rule;
mod shape;
mod similar;
mod sort;
mod table;
mod typing;
mod way;
mod weblink;

use super::{
    doc::{Block, Document, Format, Kind, Para, Shape},
    graphemes,
};
pub use caret::Move;
pub use case::Case;
pub use correct::Spot;
pub use font::Letters;
use history::{Group, History};
pub use para::Set;
pub use place::{Columns, Pos, Selection};
pub use shape::{Change, POINTS, Switch};
pub use sort::Sorted;
pub use table::TableChange;
pub use way::Way;
pub use weblink::LinkSpan;

/// A document with its caret, its selection and its history.
#[derive(Debug, Clone)]
pub struct Editor {
    doc: Document,
    /// One number per block, new with every change of it: what the layout keeps by.
    ids: Vec<u64>,
    next_id: u64,
    selection: Selection,
    /// The format chosen for the next typed text (Ctrl+B with nothing chosen).
    pending: Option<Format>,
    history: History,
    /// The bytes of the text.
    size: usize,
    /// How text looks that somebody writes on an empty line.
    base: Format,
    /// What Shift+F3 goes round on.
    round: Option<case::Round>,
    /// With formats or as plain text, and what the program keeps with it.
    way: Way,
    /// The places that something comes to later.
    held: held::Held,
    /// Which marks the blocks of a change keep.
    keeps: Option<KeepsMarks>,
    /// What stands before the own words in a quoted text.
    prefix: Option<String>,
}

/// Says which marks the blocks of a change keep: those before, and those that take their place.
pub type KeepsMarks = fn(&[Block], &mut [Block]);

impl Default for Editor {
    fn default() -> Self {
        Self::new(Document::default())
    }
}

impl Editor {
    /// `doc` with the caret at its start and an empty history.
    #[must_use]
    pub fn new(doc: Document) -> Self {
        let count = doc.blocks.len();
        Self {
            ids: (0..count as u64).collect(),
            next_id: count as u64,
            size: doc.size(),
            doc,
            selection: Selection::default(),
            pending: None,
            history: History::default(),
            base: Format::default(),
            round: None,
            way: Way::default(),
            held: held::Held::default(),
            keeps: None,
            prefix: None,
        }
    }

    /// How text looks that somebody writes on an empty line.
    pub fn set_base(&mut self, base: Format) {
        self.base = base;
    }

    /// Asks `keeps` at every change which [marks](super::doc::Mark) stay: it gets the blocks that go and
    /// those that come in their place, and sets `shape.mark` of these. Without it a block keeps its
    /// mark, and a line that somebody writes behind it has the same. Undo brings each mark back as it
    /// was, and what is pasted has none before this is asked.
    pub fn keep_marks(&mut self, keeps: Option<KeepsMarks>) {
        self.keeps = keeps;
    }

    /// Puts `prefix` before what somebody begins to write in a quoted text, in bold and slanted letters,
    /// such as their name: once in a block, and not where the block above has it and this one is new.
    pub fn set_prefix(&mut self, prefix: Option<String>) {
        let prefix = prefix.map(|prefix| super::doc::clean(&prefix).replace('\n', " "));
        self.prefix = prefix.filter(|prefix| !prefix.is_empty());
    }

    /// The prefix for what is written at the caret, where there is none yet.
    fn own_prefix(&self) -> Option<&str> {
        let prefix = self.prefix.as_deref()?;
        let at = self.begin().block;
        let block = self.block(at);
        let quoted = block.shape.quote > 0 || self.is_plain() && block.text().starts_with('>');
        let goes_on = self.is_own(at) || block.is_empty() && self.goes_on_below(at, prefix);
        (quoted && !goes_on && !block.text().contains(prefix)).then_some(prefix)
    }

    /// Whether the line above `at` is the writer's own.
    fn goes_on_below(&self, at: usize, prefix: &str) -> bool {
        let above = at.checked_sub(1);
        above.is_some_and(|above| self.is_own(above) || self.block(above).text().contains(prefix))
    }

    /// Before a line is written in: an empty one below the writer's own words is theirs, also with more
    /// than one letter in it.
    fn note_own(&mut self) {
        let at = self.begin().block;
        if let Some(prefix) = &self.prefix
            && self.block(at).is_empty()
            && self.goes_on_below(at, prefix)
        {
            self.is_own_now(at);
        }
    }

    /// The number that the next changed block gets.
    pub(crate) fn next_number(&self) -> u64 {
        self.next_id
    }

    /// Puts another text in the place of this one. What is the same in both keeps its layout, and what is
    /// chosen stays so when the text before its end is the same.
    pub(crate) fn renew(&mut self, doc: Document) {
        let Selection { anchor, caret, .. } = self.selection;
        let last = anchor.max(caret);
        let mut new = Self::new(doc);
        let (before, after) = (self.doc.blocks(), new.doc.blocks());
        let same = after.len() > last.block
            && before[..last.block]
                .iter()
                .zip(after)
                .all(|(one, two)| one.text() == two.text())
            && after[last.block].text().get(..last.offset)
                == before[last.block].text().get(..last.offset);
        new.next_id = self.next_id;
        for (at, block) in after.iter().enumerate() {
            new.ids[at] = if before.get(at) == Some(block) {
                self.ids[at]
            } else {
                new.next_id += 1;
                new.next_id - 1
            };
        }
        new.base = self.base.clone();
        new.way = self.way.clone();
        (new.keeps, new.prefix) = (self.keeps, self.prefix.clone());
        *self = new;
        if same {
            self.select(anchor, caret);
        }
    }

    /// What is written so far.
    #[must_use]
    pub fn document(&self) -> &Document {
        &self.doc
    }

    /// The number of each block; another one after every change of the block.
    #[must_use]
    pub fn ids(&self) -> &[u64] {
        &self.ids
    }

    /// What is chosen, and where the caret is.
    #[must_use]
    pub fn selection(&self) -> Selection {
        self.selection
    }

    /// Whether the document differs from the one it was opened with, or last marked as kept;
    /// undoing back to it counts as no change.
    #[must_use]
    pub fn is_changed(&self) -> bool {
        self.history.is_changed()
    }

    /// The document as it is now counts as kept (a saved draft).
    pub fn mark_kept(&mut self) {
        self.history.mark_kept();
    }

    fn block(&self, at: usize) -> &Block {
        &self.doc.blocks[at]
    }

    /// `pos` inside the document and between two graphemes.
    #[must_use]
    pub fn clamp(&self, pos: Pos) -> Pos {
        let block = pos.block.min(self.doc.blocks.len() - 1);
        // Under a merged cell there is no place of its own.
        let block = self.doc.over(block);
        let offset = graphemes::snap(self.block(block).text(), pos.offset);
        self.beside_mention(Pos::new(block, offset))
    }

    /// Chooses from `anchor` to `caret`; typing after it is an operation of its own.
    pub fn select(&mut self, anchor: Pos, caret: Pos) {
        self.selection = Selection::of(self.clamp(anchor), self.clamp(caret));
        self.pending = None;
        self.history.close();
    }

    /// The selection of `blocks` from `start` to `end`, as blocks of their own.
    fn between(&self, start: Pos, end: Pos) -> Vec<Block> {
        (start.block..=end.block)
            .map(|at| {
                let block = self.block(at);
                let from = if at == start.block { start.offset } else { 0 };
                let to = if at == end.block {
                    end.offset
                } else {
                    block.len()
                };
                block.slice(from..to)
            })
            .collect()
    }

    /// The chosen part; none when nothing is chosen.
    #[must_use]
    pub fn chosen(&self) -> Option<Document> {
        if let Some(columns) = self.chosen_columns() {
            return Some(columns);
        }
        let (start, end) = self.selection.ends();
        (start != end || self.on_rule()).then(|| {
            let mut blocks = self.between(start, end);
            // What the program knows a block by stays with the block.
            blocks.iter_mut().for_each(|block| block.shape.mark = None);
            // Words out of an item are words, not a list.
            if let [only] = &mut blocks[..]
                && !only.is_rule()
            {
                // A paragraph copied whole is copied as it looks.
                let whole = start.offset == 0 && end.offset == self.block(end.block).len();
                let para = whole && only.shape.kind == Kind::Paragraph;
                only.shape = Shape {
                    para: if para {
                        only.shape.para
                    } else {
                        Para::default()
                    },
                    ..Shape::default()
                };
            }
            Document::new(self.whole_rows(blocks))
        })
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "edit_property_tests.rs"]
mod property_tests;
#[cfg(all(test, feature = "html"))]
#[path = "edit_tests.rs"]
mod tests;

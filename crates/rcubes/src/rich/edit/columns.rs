//! Whole columns of a table chosen: one or several beside each other, by the
//! command, with Shift and the arrows, with the pointer. The selection of text runs through the
//! table row by row; chosen columns are the cells of [`Editor::chosen_cells`] instead, and what is
//! done to the selection is done to those alone.
//!
//! A merged cell belongs to the columns when it lies in them whole. One that reaches beyond - a
//! title over the table - stays as it is, unless nothing else is there: then the columns widen to
//! all of its own, so there is always a cell chosen.

use super::{Block, Columns, Document, Editor, Group, Move, Pos, Selection, graphemes};
use crate::rich::doc::{
    MAX_BLOCKS, MAX_TEXT,
    table::{Grid, MAX_COLUMNS, Table},
    text::flat,
};

impl Editor {
    /// The table whole columns are chosen in, and the first and the last of them.
    #[must_use]
    pub fn columns_here(&self) -> Option<(Table, usize, usize)> {
        let (first, last) = self.selection.columns?.ends();
        let table = self.doc.table_at(self.selection.caret.block)?;
        (last < table.columns).then_some((table, first, last))
    }

    /// The cells of the chosen columns, in reading order; `None`: no columns are chosen.
    #[must_use]
    pub fn chosen_cells(&self) -> Option<Vec<usize>> {
        let (table, first, last) = self.columns_here()?;
        Some(table.cells_in(&self.doc.blocks, first..last + 1).collect())
    }

    /// Where the selection starts: what is typed over it goes there.
    #[must_use]
    pub fn begin(&self) -> Pos {
        let first = self.chosen_cells().and_then(|cells| cells.first().copied());
        first.map_or(self.selection.ends().0, |cell| Pos::new(cell, 0))
    }

    /// Whether all from `from` to `to` is chosen; with nothing chosen, whether the caret is there.
    #[must_use]
    pub fn holds(&self, from: Pos, to: Pos) -> bool {
        if let Some(cells) = self.chosen_cells() {
            return from.block == to.block && cells.binary_search(&from.block).is_ok();
        }
        let (start, end) = self.selection.ends();
        start <= from && to <= end
    }

    /// Chooses the column of the cell `block`.
    pub fn choose_column(&mut self, block: usize) {
        if let Some(table) = self.doc.table_at(block) {
            let (row, column) = table.place(block);
            self.choose(table, (column, column), row);
        }
    }

    /// Draws the chosen columns on to `column`, or as far as the table goes.
    pub fn reach_column(&mut self, column: usize) {
        if let (Some((table, ..)), Some(columns)) = (self.columns_here(), self.selection.columns) {
            let row = table.place(self.selection.caret.block).0;
            let to = column.min(table.columns - 1);
            self.choose(table, (columns.anchor, to), row);
        }
    }

    /// The columns the selection touches in `table`, all of them that a merged cell takes.
    pub(super) fn select_columns(&mut self, table: Table) {
        if self.selection.columns.is_some() {
            return;
        }
        let (start, end) = self.selection.ends();
        let place = |at: usize| {
            let across = self.block(at).cell().map_or(1, |cell| cell.across.max(1));
            let (_, column) = table.place(at);
            (column, column + usize::from(across) - 1)
        };
        let (one, other) = (place(start.block), place(end.block));
        let row = table.place(self.selection.caret.block).0;
        self.choose(table, (one.0.min(other.0), one.1.max(other.1)), row);
    }

    /// Chooses the columns of `table` from `anchor` to `caret`, the ends of the selection in `row`
    /// or in the next one with a chosen cell: the screen stays where it is.
    fn choose(&mut self, table: Table, (anchor, caret): (usize, usize), row: usize) {
        let (mut first, mut last) = (anchor.min(caret), anchor.max(caret));
        let cells: Vec<usize> = loop {
            let cells = table.cells_in(&self.doc.blocks, first..last + 1);
            let cells: Vec<usize> = cells.collect();
            if !cells.is_empty() {
                break cells;
            }
            // Every cell here reaches beyond: as wide as the one in this row.
            let over = self.doc.over(table.first + row * table.columns + first);
            let across = self.block(over).cell().map_or(1, |cell| cell.across.max(1));
            let left = table.place(over).1;
            let right = (left + usize::from(across) - 1).min(table.columns - 1);
            let wider = (first.min(left), last.max(right));
            if wider == (first, last) {
                return;
            }
            (first, last) = wider;
        };
        let place = |at: &usize| table.place(*at).0;
        let home = cells.iter().map(place).find(|own| *own >= row);
        let home = home.unwrap_or_else(|| place(&cells[0]));
        let mut own = cells.iter().filter(|at| place(at) == home);
        let start = own.next().copied().unwrap_or(cells[0]);
        let end = own.next_back().copied().unwrap_or(start);
        self.selection = Selection {
            anchor: Pos::new(start, 0),
            caret: Pos::new(end, self.block(end).len()),
            columns: Some(if anchor <= caret {
                Columns {
                    anchor: first,
                    caret: last,
                }
            } else {
                Columns {
                    anchor: last,
                    caret: first,
                }
            }),
        };
        self.pending = None;
        self.history.close();
    }

    /// Shift with Left or Right while columns are chosen: one more, or one less. `false`: none
    /// are chosen, or the move goes out of the table.
    pub(super) fn go_columns(&mut self, step: Move) -> bool {
        let Some(columns) = self.selection.columns else {
            return false;
        };
        let to = match step {
            Move::Left | Move::WordLeft => columns.caret.saturating_sub(1),
            Move::Right | Move::WordRight => columns.caret + 1,
            Move::Start | Move::End => return false,
        };
        self.reach_column(to);
        true
    }

    /// The chosen columns as a table of their own.
    pub(super) fn chosen_columns(&self) -> Option<Document> {
        let (table, first, last) = self.columns_here()?;
        let mut grid = Grid::of(&self.doc.blocks[table.blocks()]);
        grid.keep_columns(&(first..last + 1));
        let mut blocks = grid.done();
        blocks.push(Block::default());
        Some(Document::new(blocks))
    }

    /// `put` over chosen columns: what stands in their cells goes, the cells stay, and the pieces
    /// come as lines of one text into the first.
    pub(super) fn put_in_columns(&mut self, pieces: &[Block], group: Group) -> bool {
        let cells = self.chosen_cells().unwrap_or_default();
        let (Some(first), Some(last)) = (cells.first().copied(), cells.last().copied()) else {
            return false;
        };
        let new = flat(pieces);
        if self.size + new.len() > MAX_TEXT {
            return false;
        }
        let mut blocks = self.doc.blocks[first..=last].to_vec();
        for at in &cells {
            blocks[at - first] = Block::new(self.block(*at).shape);
        }
        blocks[0].append(&new);
        let offset = graphemes::snap(blocks[0].text(), blocks[0].len());
        let after = Pos::new(first, offset);
        if self.doc.blocks[first..=last] == blocks[..] {
            self.select(after, after);
        } else {
            let after = Selection::at(after);
            self.replace(first..last + 1, blocks, group.opened(), after);
        }
        self.pending = None;
        true
    }

    /// Columns of another table, pasted: with the caret in a table they are new columns left of its
    /// own; elsewhere, and over chosen columns, it is [`Self::paste`]. Answers whether there was
    /// room.
    pub fn paste_columns(&mut self, piece: &Document) -> bool {
        match self.put_table(piece) {
            Some(done) => done,
            None => self.paste(piece),
        }
    }

    /// The cells of `piece`, a table alone, as cells of the table here. Over chosen columns they
    /// take the place of those cells, row by row: what else was chosen is empty then, and columns
    /// there are too few of come behind the chosen ones. With none chosen all of them are new,
    /// left of the caret's. Rows there are too few of come at the end. `None`: `piece` is more
    /// than a table, or there is none here.
    pub(super) fn put_table(&mut self, piece: &Document) -> Option<bool> {
        let cells = piece.only_table()?;
        let table = self.table_here()?;
        let piece = Grid::of(cells);
        let (left, new) = match self.columns_here() {
            Some((_, first, last)) => {
                let new = piece.columns.saturating_sub(last + 1 - first);
                (first, last + 1..last + 1 + new)
            }
            None => {
                let left = table.place(self.selection.ends().0.block).1;
                (left, left..left + piece.columns)
            }
        };
        let columns = table.columns + new.len();
        let rows = table.rows.max(piece.rows());
        let blocks = self.doc.blocks.len() - table.blocks().len() + columns * rows;
        let text: usize = cells.iter().map(Block::len).sum();
        if columns > usize::from(MAX_COLUMNS) || blocks > MAX_BLOCKS || self.size + text > MAX_TEXT
        {
            return Some(false);
        }
        let mut grid = Grid::of(&self.doc.blocks[table.blocks()]);
        if let Some((_, first, last)) = self.columns_here() {
            grid.clear_columns(&(first..last + 1));
        }
        for row in table.rows..rows {
            grid.insert_row(row);
        }
        for column in new.clone() {
            grid.insert_column(column);
            // A named width goes along where this table names its own.
            let width = piece.widths.get(column - left).copied().unwrap_or_default();
            if width > 0 && grid.widths[column] > 0 {
                grid.widths[column] = width;
            }
        }
        grid.put_columns(piece, left);
        self.retable(table, grid, (0, left));
        self.pending = None;
        Some(true)
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "../columns_tests.rs"]
mod tests;

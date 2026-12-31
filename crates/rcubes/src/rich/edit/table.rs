//! Tables in the editor: put in, rows and
//! columns added and taken away, chosen, with and without a border - each one step of the
//! history -, and what typing, pasting and deleting do where a selection touches a cell.

use crate::rich::doc::Edges;

use super::{Editor, Group, Pos, Selection, graphemes};
use crate::rich::doc::{
    Block, Kind, MAX_BLOCKS, MAX_TEXT, Shape,
    table::{Grid, MAX_COLUMNS, Table, WIDTHS, empty, vacant},
    text::flat,
};

/// A change of the table the caret is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableChange {
    /// A row above the caret's.
    RowAbove,
    /// A row below the caret's.
    RowBelow,
    /// A column left of the caret's.
    ColumnBefore,
    /// A column right of the caret's.
    ColumnAfter,
    /// Takes the chosen rows away.
    DeleteRow,
    /// Takes the chosen columns away.
    DeleteColumn,
    /// Takes the table away.
    Delete,
    /// Draws its lines, or takes them away.
    Borders,
    /// Chooses the row, or the rows the selection touches.
    SelectRow,
    /// The same with the columns.
    SelectColumn,
    /// Chooses the whole table.
    Select,
}

impl Editor {
    /// The table the caret and the selection's start are in.
    #[must_use]
    pub fn table_here(&self) -> Option<Table> {
        let (start, end) = self.selection.ends();
        let table = self.doc.table_at(start.block)?;
        table.blocks().contains(&end.block).then_some(table)
    }

    /// Whether the caret is in a table's cell.
    #[must_use]
    pub fn in_cell(&self) -> bool {
        self.block(self.selection.caret.block).cell().is_some()
    }

    /// Puts an empty table in the place of the selection, the caret in its first cell. `false`:
    /// no room, or the caret is in a table.
    pub fn insert_table(&mut self, rows: usize, columns: usize) -> bool {
        let columns = columns.clamp(1, usize::from(MAX_COLUMNS));
        let (start, end) = self.selection.ends();
        if self.touches_cell(start, end) {
            return false;
        }
        let quote = self.block(start.block).shape.quote;
        let mut piece: Vec<Block> = (0..rows.max(1) * columns)
            .map(|at| empty(columns, at % columns, true, quote))
            .collect();
        piece.push(Block::new(Shape {
            quote,
            ..Shape::default()
        }));
        let count = piece.len();
        if !self.put(&piece, Group::Single) {
            return false;
        }
        let after = self.selection.caret.block;
        self.selection = Selection::at(Pos::new(after + 1 - count, 0));
        true
    }

    /// The last cell of `table` up to the block `to` that no other lies over.
    fn last_cell(&self, table: Table, to: usize) -> usize {
        let cells = (table.first..=to).rev();
        let mut own = cells.filter(|at| !self.block(*at).is_covered());
        own.next().unwrap_or(table.first)
    }

    /// `change` to the table here; `false`: there is none, or no room.
    pub fn change_table(&mut self, change: TableChange) -> bool {
        let Some(table) = self.table_here() else {
            return false;
        };
        if change == TableChange::SelectColumn {
            self.select_columns(table);
            return true;
        }
        let (start, end) = self.selection.ends();
        let ((top, left), (bottom, right)) = (table.place(start.block), table.place(end.block));
        let Table { columns, rows, .. } = table;
        let (left, right) = if top == bottom {
            (left, right)
        } else {
            (0, columns - 1)
        };
        // A merged cell is all the rows and columns it takes.
        let last = self.block(end.block).cell();
        let reach = |size: usize| size.saturating_sub(1);
        let bottom = bottom + last.map_or(0, |cell| reach(usize::from(cell.down)));
        let right = right + last.map_or(0, |cell| reach(usize::from(cell.across)));
        let (bottom, right) = (bottom.min(rows - 1), right.min(columns - 1));
        // Chosen columns are chosen in every row.
        let (top, bottom, left, right) = match self.selection.columns {
            Some(columns) => (0, rows - 1, columns.ends().0, columns.ends().1),
            None => (top, bottom, left, right),
        };
        let room = self.doc.blocks.len();
        let cells = || Grid::of(&self.doc.blocks[table.blocks()]);
        match change {
            TableChange::SelectRow | TableChange::Select => {
                let (top, bottom) = match change {
                    TableChange::SelectRow => (top, bottom),
                    _ => (0, rows - 1),
                };
                let last = self.last_cell(table, table.first + (bottom + 1) * columns - 1);
                let first = Pos::new(table.first + top * columns, 0);
                self.select(first, Pos::new(last, self.block(last).len()));
            }
            TableChange::SelectColumn => {}
            TableChange::RowAbove | TableChange::RowBelow => {
                if room + columns > MAX_BLOCKS {
                    return false;
                }
                let (row, column) = match change {
                    TableChange::RowBelow => (bottom + 1, right),
                    _ => (top, left),
                };
                let mut grid = cells();
                grid.insert_row(row);
                self.retable(table, grid, (row, column));
            }
            TableChange::DeleteRow if bottom - top + 1 == rows => {
                return self.change_table(TableChange::Delete);
            }
            TableChange::DeleteRow => {
                let mut grid = cells();
                grid.remove_rows(top..bottom + 1);
                let row = top.min(grid.rows() - 1);
                self.retable(table, grid, (row, left));
            }
            TableChange::Delete => {
                let after = Selection::at(Pos::new(table.first, 0));
                self.replace(table.blocks(), Vec::new(), Group::Single, after);
            }
            TableChange::ColumnBefore | TableChange::ColumnAfter => {
                if columns >= usize::from(MAX_COLUMNS) || room + rows > MAX_BLOCKS {
                    return false;
                }
                let column = match change {
                    TableChange::ColumnAfter => right + 1,
                    _ => left,
                };
                let mut grid = cells();
                grid.insert_column(column);
                self.retable(table, grid, (top, column));
            }
            TableChange::DeleteColumn if right - left + 1 == columns => {
                return self.change_table(TableChange::Delete);
            }
            TableChange::DeleteColumn => {
                let mut grid = cells();
                grid.remove_columns(&(left..right + 1));
                let column = left.min(grid.columns - 1);
                self.retable(table, grid, (top, column));
            }
            TableChange::Borders => {
                // Without a border one column would be text.
                let on = !table.border || columns == 1;
                let mut blocks = self.doc.blocks[table.blocks()].to_vec();
                for block in &mut blocks {
                    if let Kind::Cell(cell) = &mut block.shape.kind
                        && !cell.is_covered()
                    {
                        cell.edges = Edges::NONE.with(Edges::ALL, on);
                    }
                }
                if blocks != self.doc.blocks[table.blocks()] {
                    self.replace(table.blocks(), blocks, Group::Single, self.selection);
                }
            }
        }
        true
    }

    /// Gives the columns of the table that begins with the block `table` these widths, in pixels,
    /// one for each. `false`: there is no such table.
    pub fn set_widths(&mut self, table: usize, widths: &[u16]) -> bool {
        let found = self.doc.table_at(table);
        let Some(table) = found.filter(|one| one.first == table && one.columns == widths.len())
        else {
            return false;
        };
        let mut blocks = self.doc.blocks[table.blocks()].to_vec();
        for block in &mut blocks {
            if let Kind::Cell(cell) = &mut block.shape.kind {
                let width = widths[usize::from(cell.column)];
                cell.width = width.clamp(*WIDTHS.start(), *WIDTHS.end());
            }
        }
        if blocks != self.doc.blocks[table.blocks()] {
            self.replace(table.blocks(), blocks, Group::Single, self.selection);
        }
        true
    }

    /// `grid` in the place of `table`, the caret in its cell `to`: only the blocks that differ
    /// are replaced, so a long table is not laid out anew for a row.
    pub(super) fn retable(&mut self, table: Table, grid: Grid, to: (usize, usize)) {
        let place = to.0 * grid.columns + to.1;
        let mut new = grid.done();
        let old = &self.doc.blocks[table.blocks()];
        let most = old.len().min(new.len());
        let same = |(a, b): &(&Block, &Block)| a == b;
        let head = old.iter().zip(&new).take_while(same).count();
        let tail = old.iter().rev().zip(new.iter().rev());
        let tail = tail.take(most - head).take_while(same).count();
        let after = Pos::new(table.first + place, 0);
        if head == old.len() && head == new.len() {
            return self.select(after, after);
        }
        let range = table.first + head..table.blocks().end - tail;
        new.truncate(new.len() - tail);
        new.drain(..head);
        self.replace(range, new, Group::Single, Selection::at(after));
        self.selection = Selection::at(self.clamp(after));
    }

    /// Tab and Shift+Tab in a cell: the next one, the one before; behind the last a new row.
    /// `None`: the caret is in no cell. `Some(false)`: no room.
    pub fn next_cell(&mut self, back: bool) -> Option<bool> {
        let caret = self.selection.caret.block;
        let table = self.doc.table_at(caret)?;
        let own = |at: &usize| !self.block(*at).is_covered();
        let end = table.blocks().end;
        let to = if back {
            match (table.first..caret).rev().find(own) {
                Some(to) => to,
                None => return Some(true),
            }
        } else {
            (caret + 1..end).find(own).unwrap_or(end)
        };
        if to == end {
            self.select(Pos::new(caret, 0), Pos::new(caret, 0));
            let added = self.change_table(TableChange::RowBelow);
            if added {
                self.selection = Selection::at(Pos::new(to, 0));
            }
            return Some(added);
        }
        self.select(Pos::new(to, 0), Pos::new(to, self.block(to).len()));
        Some(true)
    }

    /// Whether a cell holds one of the ends.
    pub(super) fn touches_cell(&self, start: Pos, end: Pos) -> bool {
        self.block(start.block).cell().is_some() || self.block(end.block).cell().is_some()
    }

    /// `put` where an end of the selection is in a cell: the cells stay, what was chosen in them
    /// goes, and the pieces come as lines of one text to its start.
    pub(super) fn put_in_cells(&mut self, pieces: &[Block], group: Group) -> bool {
        let (start, end) = self.selection.ends();
        let new = flat(pieces);
        if self.size + new.len() > MAX_TEXT {
            return false;
        }
        let mut first = self.block(start.block).slice(0..start.offset).or_line();
        first.append(&new);
        let offset = first.len();
        let last = self.block(end.block);
        let tail = last.slice(end.offset..last.len()).or_line();
        let mut blocks = vec![first];
        if start.block == end.block {
            blocks[0].append(&tail);
        } else {
            for at in start.block + 1..end.block {
                let shape = self.block(at).shape;
                let cell = self.block(at).cell().is_some();
                // One line stays between two tables.
                let between = blocks.last().is_some_and(|last| last.cell().is_some());
                if cell {
                    blocks.push(Block::new(shape));
                } else if between {
                    blocks.push(Block::default());
                }
            }
            let spare = blocks.len() > 1 && blocks.last().is_some_and(|last| last.cell().is_none());
            if spare && tail.cell().is_none() {
                blocks.pop();
            }
            blocks.push(tail);
        }
        let offset = graphemes::snap(blocks[0].text(), offset);
        let group = if start == end { group } else { group.opened() };
        let after = Selection::at(Pos::new(start.block, offset));
        self.replace(start.block..end.block + 1, blocks, group, after);
        self.pending = None;
        true
    }

    /// Backspace or Delete from `from` to `to` over a cell's edge: nothing is joined. The caret
    /// goes there, and an empty line it leaves goes, unless it parts two tables or ends the
    /// document.
    pub(super) fn over_the_edge(&mut self, from: Pos, to: Pos) {
        let at = from.block;
        let empty = self.block(at).cell().is_none() && self.block(at).is_empty();
        let cell = |at: usize| self.doc.blocks.get(at).map(|block| block.cell().is_some());
        let before = at.checked_sub(1).and_then(cell);
        let needed = match cell(at + 1) {
            None => before == Some(true),
            Some(next) => next && before == Some(true),
        };
        if !empty || needed || self.doc.blocks.len() == 1 {
            self.select(to, to);
            return;
        }
        let block = if to.block > at {
            to.block - 1
        } else {
            to.block
        };
        let after = Selection::at(Pos::new(block, to.offset));
        self.replace(at..at + 1, Vec::new(), Group::Single, after);
        self.pending = None;
    }

    /// The selection's blocks with every table in them in whole rows: the cells that were not
    /// chosen are empty, and of a merged cell there is what was chosen of its rows.
    pub(super) fn whole_rows(&self, mut blocks: Vec<Block>) -> Vec<Block> {
        let (start, end) = self.selection.ends();
        if start.block == end.block {
            // Words out of a cell are words.
            return blocks;
        }
        let row = |at: usize| {
            self.block(at).cell().map(|cell| {
                let first = at - usize::from(cell.column);
                first..first + usize::from(cell.columns)
            })
        };
        let empty = |at: std::ops::Range<usize>| at.map(|at| vacant(self.block(at)));
        if let Some(row) = row(start.block) {
            let before: Vec<Block> = empty(row.start..start.block).collect();
            blocks.splice(0..0, before);
        }
        if let Some(row) = row(end.block) {
            blocks.extend(empty(end.block + 1..row.end));
            blocks.push(Block::default());
        }
        let mut at = 0;
        while at < blocks.len() {
            let cells = blocks[at..].iter();
            let cells = cells.take_while(|block| block.cell().is_some()).count();
            if cells > 0 {
                let table = Grid::of(&blocks[at..at + cells]).done();
                blocks.splice(at..at + cells, table);
            }
            at += cells + 1;
        }
        blocks
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "../table_tests.rs"]
mod tests;

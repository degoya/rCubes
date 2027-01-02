//! Whole columns of a table taken out of it and put into one: what is copied of
//! chosen columns, and where it goes. A merged cell that reaches beyond the columns is none of
//! theirs: it is neither taken nor written over.

use std::{collections::BTreeSet, ops::Range};

use super::{
    Block, Document, Kind,
    table::{Grid, Table},
};

impl Table {
    /// The cells of `columns` in reading order: those that lie in them whole.
    pub fn cells_in<'a>(
        &self,
        blocks: &'a [Block],
        columns: Range<usize>,
    ) -> impl Iterator<Item = usize> + 'a {
        let table = *self;
        let cells = blocks.get(self.blocks()).unwrap_or_default().iter();
        cells.enumerate().filter_map(move |(at, block)| {
            let cell = block.cell().filter(|cell| !cell.is_covered())?;
            let column = at % table.columns;
            let within =
                column >= columns.start && column + usize::from(cell.across) <= columns.end;
            within.then_some(table.first + at)
        })
    }
}

impl Document {
    /// The cells of a document that is one table and nothing else but the empty line behind it.
    #[must_use]
    pub fn only_table(&self) -> Option<&[Block]> {
        let (last, cells) = self.blocks.split_last()?;
        let bare = last.is_empty() && last.cell().is_none() && !last.is_rule();
        let table = !cells.is_empty() && cells.iter().all(|block| block.cell().is_some());
        (bare && table).then_some(cells)
    }
}

impl Grid {
    /// The cells that reach beyond `columns`.
    fn beyond(&self, columns: &Range<usize>) -> BTreeSet<usize> {
        let places = self.places.iter().enumerate();
        places
            .filter(|(place, _)| !columns.contains(&(place % self.columns)))
            .map(|(_, cell)| *cell)
            .collect()
    }

    /// Only `columns` stay; where a cell reaches beyond them an empty one stands.
    pub fn keep_columns(&mut self, columns: &Range<usize>) {
        let beyond = self.beyond(columns);
        for place in 0..self.places.len() {
            if columns.contains(&(place % self.columns)) && beyond.contains(&self.places[place]) {
                self.places[place] = self.fresh(place);
            }
        }
        self.remove_columns(&(columns.end..self.columns));
        self.remove_columns(&(0..columns.start));
    }

    /// What stands in the cells of `columns` goes; the cells stay.
    pub fn clear_columns(&mut self, columns: &Range<usize>) {
        let beyond = self.beyond(columns);
        let places = self.places.iter().enumerate();
        let within: BTreeSet<usize> = places
            .filter(|(place, _)| columns.contains(&(place % self.columns)))
            .map(|(_, cell)| *cell)
            .filter(|cell| !beyond.contains(cell))
            .collect();
        for cell in within {
            self.cells[cell] = Block::new(self.cells[cell].shape);
        }
    }

    /// The cells of `piece` in the place of those from the column `left` on; there is room for
    /// all of them. Each keeps its words, their alignment and its fill, and takes the lines of the
    /// cell it takes the place of. A cell that reaches in from beside gives way only to one with
    /// words, so none are lost: it is parted there.
    pub fn put_columns(&mut self, piece: Self, left: usize) {
        let columns = left..left + piece.columns;
        let beyond = self.beyond(&columns);
        let first = self.cells.len();
        self.cells.extend(piece.cells);
        let mut placed = BTreeSet::new();
        for (at, cell) in piece.places.iter().enumerate() {
            let (row, column) = (at / piece.columns, at % piece.columns);
            let place = row * self.columns + left + column;
            let (old, new) = (self.places[place], first + cell);
            if beyond.contains(&old) {
                if self.cells[new].is_empty() {
                    continue;
                }
                self.part(place, columns.end);
            }
            if placed.insert(new) {
                let lines = self.cells[old].cell().map(|look| look.edges);
                let shape = &mut self.cells[new].shape;
                if let (Kind::Cell(look), Some(lines)) = (&mut shape.kind, lines) {
                    look.edges = lines;
                }
                shape.mark = None;
            }
            self.places[place] = new;
        }
    }

    /// The cell at `place` ends there: what of it stands from the column `right` on in this row
    /// is an empty cell of its own with the same lines. Where nothing of it is left before, that
    /// is the cell with its words.
    fn part(&mut self, place: usize, right: usize) {
        let cell = self.places[place];
        if !self.places[..place].contains(&cell) {
            return;
        }
        let row = place / self.columns * self.columns;
        let rest = row + right..row + self.columns;
        if self.places[rest.clone()].contains(&cell) {
            let fresh = self.fresh(place);
            for place in rest {
                if self.places[place] == cell {
                    self.places[place] = fresh;
                }
            }
        }
    }
}

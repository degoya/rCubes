//! Tables of the document: a cell is a block ([`super::Kind::Cell`]), a
//! table the cells that follow each other, row by row, every row whole. A line of a cell ends
//! with `\n`. So one block is still one piece of text to type in, to format, to lay out and to
//! take back.
//!
//! Merged cells keep the rows whole: the first cell of the rectangle says how far
//! it goes, the others are there, covered, and hold nothing. Whoever changes rows or columns
//! takes the table apart into a [`Grid`] and puts it together again, so the rectangles are right
//! by construction.
//!
//! What holds for every document ([`is_sound`]): no table ends it, and between two tables
//! stands another block, so the caret always has a line to go on in; the cells of a table have
//! one quote, those of a column one width; a table of one column has lines, for without one it
//! is text.

use crate::rich::doc::Edges;

use super::{Block, Color, Document, Kind, Shape};

/// The most cells of a pasted table: a thousand rows of ten. What is behind is left out, and
/// said so.
pub const MAX_CELLS: usize = 10_000;

/// The most columns of a table: a sheet's A to Z.
pub const MAX_COLUMNS: u8 = 26;

/// The widths a column may have, in pixels.
pub const WIDTHS: std::ops::RangeInclusive<u16> = 8..=2_000;

/// A cell's place, its table's width, and its look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    /// How many columns its table has.
    pub columns: u8,
    /// The column it stands in, from 0.
    pub column: u8,
    /// Where a line is drawn around it.
    pub edges: Edges,
    /// What it is painted with.
    pub fill: Option<Color>,
    /// Its column's width in pixels; 0 in all of them: they share the page evenly.
    pub width: u16,
    /// How many columns it goes over; none, and no rows: another cell lies over it.
    pub across: u8,
    /// How many rows it goes over.
    pub down: u16,
}

impl Cell {
    /// Whether another cell lies over it.
    #[must_use]
    pub fn is_covered(&self) -> bool {
        self.down == 0
    }

    /// Whether it lies over others.
    #[must_use]
    pub fn is_merged(&self) -> bool {
        self.across > 1 || self.down > 1
    }
}

impl Block {
    /// The cell it is, when it is one.
    #[must_use]
    pub fn cell(&self) -> Option<Cell> {
        match self.shape.kind {
            Kind::Cell(cell) => Some(cell),
            _ => None,
        }
    }

    /// Whether it is a cell under another one: no place for a caret.
    #[must_use]
    pub fn is_covered(&self) -> bool {
        self.cell().is_some_and(|cell| cell.is_covered())
    }
}

/// A table of a document: its first block, its columns and rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Table {
    /// Its first block.
    pub first: usize,
    /// How many columns it has.
    pub columns: usize,
    /// How many rows it has.
    pub rows: usize,
    /// Whether any of its cells has a line.
    pub border: bool,
    /// Whether any of its cells lies over others.
    pub merged: bool,
    /// How deep it is quoted.
    pub quote: u8,
}

impl Table {
    /// The blocks it takes.
    #[must_use]
    pub fn blocks(&self) -> std::ops::Range<usize> {
        self.first..self.first + self.columns * self.rows
    }

    /// The row and the column of the block `at` in it.
    #[must_use]
    pub fn place(&self, at: usize) -> (usize, usize) {
        let at = at - self.first;
        (at / self.columns, at % self.columns)
    }
}

impl Document {
    /// The table the block `at` is a cell of.
    #[must_use]
    pub fn table_at(&self, at: usize) -> Option<Table> {
        let cell = self.blocks.get(at)?.cell()?;
        let before = self.blocks[..at].iter().rev();
        let first = at - before.take_while(|block| block.cell().is_some()).count();
        let after = self.blocks[at..].iter();
        let end = at + after.take_while(|block| block.cell().is_some()).count();
        let columns = usize::from(cell.columns.max(1));
        let cells = || self.blocks[first..end].iter().filter_map(Block::cell);
        Some(Table {
            first,
            columns,
            rows: (end - first) / columns,
            border: cells().any(|cell| cell.edges.any()),
            merged: cells().any(|cell| cell.is_merged()),
            quote: self.blocks[at].shape.quote,
        })
    }

    /// The block that lies over the covered cell `at`; any other is its own.
    #[must_use]
    pub fn over(&self, at: usize) -> usize {
        let Some(cell) = self.blocks.get(at).and_then(Block::cell) else {
            return at;
        };
        if !cell.is_covered() {
            return at;
        }
        let (columns, column) = (usize::from(cell.columns), usize::from(cell.column));
        let mut start = at - column;
        let mut down = 0;
        loop {
            for left in (0..=column).rev() {
                let Some(one) = self.blocks[start + left].cell() else {
                    return at;
                };
                if usize::from(one.across) > column - left && usize::from(one.down) > down {
                    return start + left;
                }
            }
            let Some(above) = start.checked_sub(columns) else {
                return at;
            };
            (start, down) = (above, down + 1);
        }
    }
}

/// An empty cell, with a line all around or without any.
#[must_use]
pub fn empty(columns: usize, column: usize, border: bool, quote: u8) -> Block {
    Block::new(Shape {
        kind: Kind::Cell(Cell {
            columns: u8::try_from(columns).unwrap_or(MAX_COLUMNS),
            column: u8::try_from(column).unwrap_or_default(),
            edges: Edges::NONE.with(Edges::ALL, border),
            fill: None,
            width: 0,
            across: 1,
            down: 1,
        }),
        quote,
        ..Shape::default()
    })
}

/// A table taken apart: which cell lies at each place, and the cells. The places of one cell
/// carry its number; whatever they are, [`Grid::done`] makes rectangles of them.
#[derive(Debug, Clone, Default)]
pub struct Grid {
    /// How many columns it has.
    pub columns: usize,
    /// One for each column, as [`Cell::width`].
    pub widths: Vec<u16>,
    /// The number of the cell at each place, row by row.
    pub places: Vec<usize>,
    /// Its cells, row by row.
    pub cells: Vec<Block>,
}

impl Grid {
    /// The table whose cells are `cells`, all of them or some whole rows.
    #[must_use]
    pub fn of(cells: &[Block]) -> Self {
        let first = cells.first().and_then(Block::cell);
        let columns = first.map_or(1, |cell| usize::from(cell.columns.max(1)));
        let mut places: Vec<usize> = (0..cells.len()).collect();
        for (at, cell) in cells.iter().enumerate() {
            let Some(cell) = cell.cell().filter(|cell| cell.is_merged()) else {
                continue;
            };
            let across = usize::from(cell.across).min(columns - at % columns);
            for row in 0..usize::from(cell.down).min((cells.len() - at).div_ceil(columns)) {
                for place in at + row * columns..at + row * columns + across {
                    if let Some(place) = places.get_mut(place) {
                        *place = at;
                    }
                }
            }
        }
        let width = |cell: &Block| cell.cell().map_or(0, |cell| cell.width);
        Self {
            columns,
            widths: cells.iter().take(columns).map(width).collect(),
            places,
            cells: cells.to_vec(),
        }
    }

    /// How many rows it has.
    #[must_use]
    pub fn rows(&self) -> usize {
        self.places.len() / self.columns.max(1)
    }

    /// An empty cell that goes on from the one at the place `beside`: its lines, not its fill.
    pub(super) fn fresh(&mut self, beside: usize) -> usize {
        let like = self.places.get(beside).and_then(|at| self.cells.get(*at));
        let shape = like.map(|cell| cell.shape).unwrap_or_default();
        let mut cell = empty(1, 0, false, shape.quote);
        if let (Kind::Cell(new), Kind::Cell(old)) = (&mut cell.shape.kind, shape.kind) {
            new.edges = old.edges;
        }
        self.cells.push(cell);
        self.cells.len() - 1
    }

    /// An empty row before the row `at`; a cell that lies over the seam grows.
    pub fn insert_row(&mut self, at: usize) {
        let columns = self.columns;
        let beside = at.saturating_sub(1) * columns;
        let row: Vec<usize> = (0..columns)
            .map(|column| {
                let above = at.checked_sub(1).map(|row| row * columns + column);
                let above = above.and_then(|place| self.places.get(place)).copied();
                match above {
                    Some(cell) if self.places.get(at * columns + column) == Some(&cell) => cell,
                    _ => self.fresh(beside + column),
                }
            })
            .collect();
        self.places.splice(at * columns..at * columns, row);
    }

    /// An empty column before the column `at`, as wide as its neighbour.
    pub fn insert_column(&mut self, at: usize) {
        let beside = at.saturating_sub(1);
        let mut places = Vec::with_capacity(self.places.len() + self.rows());
        for row in 0..self.rows() {
            let start = row * self.columns;
            let left = at.checked_sub(1).map(|column| self.places[start + column]);
            let right = (at < self.columns).then(|| self.places[start + at]);
            let new = match left {
                Some(cell) if Some(cell) == right => cell,
                _ => self.fresh(start + beside),
            };
            places.extend_from_slice(&self.places[start..start + at]);
            places.push(new);
            places.extend_from_slice(&self.places[start + at..start + self.columns]);
        }
        self.places = places;
        let width = self.widths.get(beside).copied().unwrap_or_default();
        self.widths.insert(at.min(self.widths.len()), width);
        self.columns += 1;
    }

    /// Takes the rows `gone` away.
    pub fn remove_rows(&mut self, gone: std::ops::Range<usize>) {
        self.places
            .drain(gone.start * self.columns..gone.end * self.columns);
    }

    /// Takes the columns `gone` away.
    pub fn remove_columns(&mut self, gone: &std::ops::Range<usize>) {
        let columns = self.columns;
        let mut place = 0;
        self.places.retain(|_| {
            place += 1;
            !gone.contains(&((place - 1) % columns))
        });
        self.widths.drain(gone.clone());
        self.columns -= gone.len();
    }

    /// The table's blocks. Places of one number that make no rectangle are parted: the first
    /// keeps the cell, the others are empty.
    #[must_use]
    pub fn done(mut self) -> Vec<Block> {
        let columns = self.columns.max(1);
        let quote = self.cells.first().map_or(0, |cell| cell.shape.quote);
        let wide = self.widths.len() == columns && self.widths.iter().all(|width| *width > 0);
        let rows = self.rows();
        let mut out: Vec<Option<Block>> = vec![None; self.places.len()];
        for at in 0..self.places.len() {
            if out[at].is_some() {
                continue;
            }
            let (row, column) = (at / columns, at % columns);
            let number = self.places[at];
            let free = |place: usize| out[place].is_none() && self.places[place] == number;
            let across = (column..columns).take_while(|column| free(row * columns + column));
            let across = across.count();
            let line = |row: usize| (0..across).all(|by| free(row * columns + column + by));
            let down = (row..rows).take_while(|row| line(*row)).count();
            let mut first = self.cells.get_mut(number).map(std::mem::take);
            for place in (row..row + down)
                .flat_map(|row| (0..across).map(move |by| row * columns + column + by))
            {
                let old = first.take().unwrap_or_default();
                let look = old.cell();
                let mut cell = empty(columns, place % columns, false, quote);
                if let Kind::Cell(new) = &mut cell.shape.kind {
                    if wide {
                        new.width = self.widths[place % columns];
                    }
                    if place == at {
                        new.across = u8::try_from(across).unwrap_or(MAX_COLUMNS);
                        new.down = u16::try_from(down).unwrap_or(u16::MAX);
                        new.edges = look.map(|look| look.edges).unwrap_or_default();
                        new.fill = look.and_then(|look| look.fill);
                        // Without a line one column would be text.
                        if columns == 1 && !new.edges.any() {
                            new.edges = Edges::ALL;
                        }
                    } else {
                        (new.across, new.down) = (0, 0);
                    }
                }
                cell.shape.mark = if place == at {
                    old.shape.mark
                } else {
                    out[at].as_ref().and_then(|first| first.shape.mark)
                };
                if place == at {
                    cell.shape.align = old.shape.align;
                    cell.append(&old);
                }
                out[place] = Some(cell);
            }
        }
        out.into_iter().flatten().collect()
    }
}

/// The mark every cell of `cells` has.
#[cfg(feature = "html")]
pub(super) fn one_mark(cells: &[Block]) -> Option<super::Mark> {
    let mark = cells.first()?.shape.mark;
    let mut seen = cells.iter().filter(|cell| !cell.is_covered());
    mark.filter(|_| seen.all(|cell| cell.shape.mark == mark))
}

/// `cell` with nothing in it, over no other one: what stands for a cell that was not chosen.
#[must_use]
pub fn vacant(cell: &Block) -> Block {
    let mut shape = cell.shape;
    if let Kind::Cell(cell) = &mut shape.kind {
        (cell.fill, cell.across, cell.down) = (None, 1, 1);
    }
    shape.align = super::Align::default();
    Block::new(shape)
}

/// Whether `cells` are one table.
fn is_table(cells: &[Block]) -> bool {
    let quote = cells[0].shape.quote;
    let Some(first) = cells[0].cell() else {
        return false;
    };
    let columns = usize::from(first.columns);
    if !(1..=MAX_COLUMNS).contains(&first.columns) || !cells.len().is_multiple_of(columns) {
        return false;
    }
    let width = |at: usize| cells[at].cell().map_or(0, |cell| cell.width);
    let mut covered = 0;
    let mut over = 0;
    for (at, block) in cells.iter().enumerate() {
        let Some(cell) = block.cell() else {
            return false;
        };
        let column = at % columns;
        let placed = usize::from(cell.columns) == columns
            && usize::from(cell.column) == column
            && block.shape.quote == quote
            && cell.width == width(column)
            && (cell.width == 0) == (first.width == 0);
        if !placed {
            return false;
        }
        if cell.is_covered() {
            covered += 1;
            if cell.across > 0 || !block.is_empty() || cell.edges.any() || cell.fill.is_some() {
                return false;
            }
            continue;
        }
        let (across, down) = (usize::from(cell.across), usize::from(cell.down));
        if across == 0 || column + across > columns || at + (down - 1) * columns >= cells.len() {
            return false;
        }
        if columns == 1 && !cell.edges.any() {
            return false;
        }
        over += across * down - 1;
        for place in (0..down).flat_map(|row| (0..across).map(move |by| at + row * columns + by)) {
            if place != at && !cells[place].is_covered() {
                return false;
            }
        }
    }
    // As many covered as lie under others: no two lie over one.
    covered == over
}

/// Whether the tables of `blocks` hold together, as above.
#[must_use]
pub fn is_sound(blocks: &[Block]) -> bool {
    if blocks.last().is_some_and(|last| last.cell().is_some()) {
        return false;
    }
    let mut rest = blocks;
    while let Some(start) = rest.iter().position(|block| block.cell().is_some()) {
        rest = &rest[start..];
        let end = rest.iter().position(|block| block.cell().is_none());
        let end = end.unwrap_or(rest.len());
        if !is_table(&rest[..end]) {
            return false;
        }
        rest = &rest[end..];
    }
    true
}

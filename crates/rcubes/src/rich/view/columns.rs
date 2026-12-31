//! A table's columns under the pointer: the strip along its upper edge, where a
//! press chooses the column, as word processors have it.

use iced_core::Rectangle;

use super::{Row, Screen, View};
use crate::rich::{doc::Block, edit::Editor};

/// How far the strip reaches over the edge and below it, clear of the cells' text.
const ABOVE: f32 = 3.0;
const BELOW: f32 = 4.0;

/// How far beside the line between two columns it can be taken, clear of the cells' text.
const GRIP: f32 = 4.0;

/// The narrowest a column is drawn to.
const LEAST: f32 = 24.0;

/// The right line of a table's column, taken to be moved.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grip {
    /// The first block of the table.
    pub table: usize,
    column: usize,
}

/// Where a cell's column starts; one under a merged cell stands at its own.
fn left(row: &Row) -> f32 {
    row.start - row.pad
}

impl View {
    /// The cell of a table's first row over whose column `at` is, with `at` on the table's upper
    /// edge.
    #[must_use]
    pub fn edge_at(&self, blocks: &[Block], at: Screen) -> Option<usize> {
        let below = at.y + ABOVE;
        let first = self
            .rows
            .partition_point(|row| row.top + row.height <= below);
        let row = self.rows.get(first)?;
        let columns = usize::from(blocks.get(first)?.cell()?.columns);
        let begins = first == 0 || blocks[first - 1].cell().is_none();
        let on_edge = row.top <= below && at.y <= row.top + BELOW;
        let end = self.upper_edge(first + columns - 1, blocks)?;
        let beside = at.x >= left(row) && at.x < end.x + end.width;
        (begins && on_edge && beside).then(|| first + self.column_under(first, columns, at.x))
    }

    /// The column at `x` of the table that begins with the block `first`; beside it the nearest.
    fn column_under(&self, first: usize, columns: usize, x: f32) -> usize {
        let cells = self.rows.iter().skip(first + 1).take(columns - 1);
        cells.take_while(|row| left(row) <= x).count()
    }

    /// The upper edge of the first row's cell `at`, as wide as its column.
    #[must_use]
    pub fn upper_edge(&self, at: usize, blocks: &[Block]) -> Option<Rectangle> {
        let row = self.rows.get(at)?;
        let cell = blocks.get(at)?.cell()?;
        let end = if cell.column + 1 < cell.columns {
            left(self.rows.get(at + 1)?)
        } else {
            row.start + row.width + row.pad
        };
        Some(Rectangle {
            x: left(row),
            y: row.top,
            width: end - left(row),
            height: 0.0,
        })
    }

    /// The line between two columns at `at`, or the one at the table's right.
    #[must_use]
    pub fn grip_at(&self, editor: &Editor, at: Screen) -> Option<Grip> {
        let block = self.block_at(at);
        let row = self.rows.get(block)?;
        let table = editor.document().table_at(block)?;
        let cell = editor.document().blocks().get(block)?.cell()?;
        if at.y < row.top || at.y >= row.top + row.tall {
            return None;
        }
        let column = usize::from(cell.column);
        let next = column + usize::from(cell.across.max(1));
        let end = row.start + row.width + row.pad;
        let line = if (at.x - end).abs() <= GRIP {
            next
        } else if (at.x - left(row)).abs() <= GRIP {
            column
        } else {
            return None;
        };
        Some(Grip {
            table: table.first,
            column: line.checked_sub(1)?,
        })
    }

    /// The right line of the column that the caret is in, and where it stands.
    #[must_use]
    pub fn grip_here(&self, editor: &Editor) -> Option<(Grip, f32)> {
        let table = editor.table_here()?;
        let at = editor.selection().caret.block;
        let cell = editor.document().blocks().get(at)?.cell()?;
        let column = usize::from(cell.column) + usize::from(cell.across.max(1)) - 1;
        let table = table.first;
        let edge = self.upper_edge(table + column, editor.document().blocks())?;
        Some((Grip { table, column }, edge.x + edge.width))
    }

    /// The widths of the columns when the line `grip` is moved to `x`, and where it stands then.
    /// The next column gives the room or takes it; the last line ends at `page`.
    #[must_use]
    pub fn drawn(&self, editor: &Editor, grip: Grip, x: f32, page: f32) -> Option<(Vec<u16>, f32)> {
        let blocks = editor.document().blocks();
        let table = editor.document().table_at(grip.table)?;
        if table.first != grip.table || grip.column >= table.columns {
            return None;
        }
        let edges = (0..table.columns).map(|column| self.upper_edge(table.first + column, blocks));
        let mut edges: Vec<Rectangle> = edges.collect::<Option<_>>()?;
        let next = edges.get(grip.column + 1).map(|next| next.x + next.width);
        let most = next.map_or(page - 1.0, |end| end - LEAST);
        let least = edges[grip.column].x + LEAST;
        let x = x.min(most).max(least);
        edges[grip.column].width = x - edges[grip.column].x;
        if let Some((end, next)) = next.zip(edges.get_mut(grip.column + 1)) {
            next.width = (end - x).max(LEAST);
        }
        let wide = |edge: &Rectangle| edge.width.round() as u16;
        Some((edges.iter().map(wide).collect(), x))
    }

    /// Whether Shift and a press at `at` draw the chosen columns on: it is in their table.
    #[must_use]
    pub fn draws_columns(&self, editor: &Editor, at: Screen) -> bool {
        let table = editor.columns_here().map(|(table, ..)| table.blocks());
        table.is_some_and(|table| table.contains(&self.block_at(at)))
    }

    /// Chooses the column whose upper edge is at `at`; `extend`: those from the chosen ones to
    /// the column under `at`.
    pub fn choose_column(&self, editor: &mut Editor, at: Screen, extend: bool) {
        if extend && let Some((table, ..)) = editor.columns_here() {
            editor.reach_column(self.column_under(table.first, table.columns, at.x));
        } else if let Some(cell) = self.edge_at(editor.document().blocks(), at) {
            editor.choose_column(cell);
        }
    }
}

#[cfg(test)]
#[path = "../columns_view_tests.rs"]
mod tests;

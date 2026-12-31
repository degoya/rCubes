//! The cells of a table on the screen: the columns in the widths the table names,
//! narrower together when the page is, or sharing it evenly; the rows as high as their highest
//! cell, a merged cell over all of its own.

use super::{CELL_PAD, LINE_HEIGHT, Row};
use crate::rich::doc::{Block, DEFAULT_SIZE, table::Cell};

/// The least width of a cell's text.
const LEAST_CELL: f32 = 12.0;

/// Where the cell `at` starts in its table, and how wide it is, with `room` for all columns.
pub(super) fn span(blocks: &[Block], at: usize, room: f32) -> (f32, f32) {
    let Some(cell) = blocks[at].cell() else {
        return (0.0, room);
    };
    let (columns, column) = (usize::from(cell.columns.max(1)), usize::from(cell.column));
    let row = blocks[at - column..].iter().take(columns);
    let named: Vec<f32> = row
        .filter_map(Block::cell)
        .map(|cell| f32::from(cell.width))
        .collect();
    let total: f32 = named.iter().sum();
    let wide = |column: usize| {
        let wide = if total > 0.0 {
            named.get(column).copied().unwrap_or_default() * (room / total).min(1.0)
        } else {
            room / f32::from(cell.columns.max(1))
        };
        wide.max(LEAST_CELL + 2.0 * CELL_PAD)
    };
    let across = usize::from(cell.across.max(1));
    (
        (0..column).map(wide).sum(),
        (column..(column + across).min(columns)).map(wide).sum(),
    )
}

/// Places the cells of the table `blocks` begins with below `top`, which goes to its end;
/// answers how many they are.
pub(super) fn arrange(rows: &mut [Row], blocks: &[Block], top: &mut f32) -> usize {
    let cells: Vec<Cell> = blocks
        .iter()
        .map_while(Block::cell)
        .take(rows.len())
        .collect();
    let columns = cells
        .first()
        .map_or(1, |cell| usize::from(cell.columns.max(1)));
    let high = |row: &Row| row.text + 2.0 * row.pad;
    let mut heights: Vec<f32> = rows[..cells.len()]
        .chunks(columns)
        .zip(cells.chunks(columns))
        .map(|(rows, cells)| {
            let own = rows.iter().zip(cells).filter(|(_, cell)| cell.down == 1);
            let height = own.map(|(row, _)| high(row)).fold(0.0, f32::max);
            if height > 0.0 {
                height
            } else {
                f32::from(DEFAULT_SIZE) * LINE_HEIGHT + 2.0 * CELL_PAD
            }
        })
        .collect();
    // What a merged cell needs beyond its rows, the last of them gives.
    for (at, cell) in cells.iter().enumerate().filter(|(_, cell)| cell.down > 1) {
        let own = at / columns..(at / columns + usize::from(cell.down)).min(heights.len());
        let missing = high(&rows[at]) - heights[own.clone()].iter().sum::<f32>();
        heights[own.end - 1] += missing.max(0.0);
    }
    for (at, row) in rows[..cells.len()].iter_mut().enumerate() {
        let line = at / columns;
        if at > 0 && at.is_multiple_of(columns) {
            *top += heights[line - 1];
        }
        let end = (line + usize::from(cells[at].down.max(1))).min(heights.len());
        (row.top, row.height) = (*top, heights[line]);
        row.tall = heights[line..end].iter().sum();
        row.over = 0;
    }
    *top += heights.last().copied().unwrap_or_default();
    for (at, cell) in cells
        .iter()
        .enumerate()
        .filter(|(_, cell)| cell.is_merged())
    {
        for line in 0..usize::from(cell.down) {
            for by in 0..usize::from(cell.across) {
                let under = line * columns + by;
                if let Some(row) = rows[..cells.len()].get_mut(at + under) {
                    row.over = under;
                }
            }
        }
    }
    cells.len()
}

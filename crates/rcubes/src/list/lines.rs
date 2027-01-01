//! Tiles in groups: each group begins a line of its own.

use std::ops::Range;

use super::plan::{Group, Plan};
use crate::look;

/// Which tiles stand in which line. The plan of the list has the lines, in the same groups.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Lines<'a> {
    /// The tiles of each group.
    pub tiles: &'a [Group],
    /// Its lines.
    pub lines: &'a [Group],
    pub columns: usize,
}

/// The group that holds this one, the last one for what is behind all.
fn holds(groups: &[Group], at: usize) -> usize {
    let group = groups.partition_point(|group| group.start + group.len <= at);
    group.min(groups.len().saturating_sub(1))
}

impl Lines<'_> {
    /// The lines of these groups, so many tiles in each.
    pub fn of(tiles: &[Group], columns: usize) -> Vec<Group> {
        let mut start = 0;
        let lines = tiles.iter().map(|group| {
            let len = group.len.div_ceil(columns.max(1));
            let lines = Group { start, len };
            start += len;
            lines
        });
        lines.collect()
    }

    /// How many lines there are.
    pub fn count(&self) -> usize {
        self.lines.last().map_or(0, |last| last.start + last.len)
    }

    /// The line and the column of a tile.
    pub fn place(&self, tile: usize) -> (usize, usize) {
        let at = holds(self.tiles, tile);
        let (Some(tiles), Some(lines)) = (self.tiles.get(at), self.lines.get(at)) else {
            return (0, 0);
        };
        let inside = tile.saturating_sub(tiles.start);
        (lines.start + inside / self.columns, inside % self.columns)
    }

    /// The tiles of a line.
    pub fn tiles_of(&self, line: usize) -> Range<usize> {
        let at = holds(self.lines, line);
        let (Some(tiles), Some(lines)) = (self.tiles.get(at), self.lines.get(at)) else {
            return 0..0;
        };
        let end = tiles.start + tiles.len;
        let first = tiles.start + line.saturating_sub(lines.start) * self.columns;
        first.min(end)..(first + self.columns).min(end)
    }

    /// The tile of this line in this column, or its last one. Behind the last line it is the last tile.
    pub fn beside(&self, line: usize, column: usize) -> usize {
        let line = line.min(self.count().saturating_sub(1));
        let tiles = self.tiles_of(line);
        (tiles.start + column).min(tiles.end.saturating_sub(1))
    }

    /// The line a page on or back in a list of this height with headings, each line so high.
    pub fn page(&self, line: usize, on: bool, look: &look::List, row: f32, height: f32) -> usize {
        let plan = Plan {
            groups: self.lines,
            heading: f64::from(look.heading),
            rows: row.into(),
            around: look.around,
            foot: 0.0,
        };
        let page = f64::from((height - 2.0 * look.padding.0).max(0.0));
        if on {
            plan.page_on(line, page)
        } else {
            plan.page_back(line, page)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_group_begins_a_line() {
        let group = |start, len| Group { start, len };
        // The second one is folded.
        let tiles = [group(0, 5), group(5, 0), group(5, 3), group(8, 1)];
        let lines = Lines::of(&tiles, 4);
        assert_eq!(lines, [group(0, 2), group(2, 0), group(2, 1), group(3, 1)]);
        let all = Lines {
            tiles: &tiles,
            lines: &lines,
            columns: 4,
        };
        assert_eq!(all.count(), 4);
        let places = [0, 4, 5, 7, 8].map(|tile| all.place(tile));
        assert_eq!(places, [(0, 0), (1, 0), (2, 0), (2, 2), (3, 0)]);
        let rows = [0, 1, 2, 3].map(|line| all.tiles_of(line));
        assert_eq!(rows, [0..4, 4..5, 5..8, 8..9]);
        // A shorter line has no such column.
        assert_eq!(
            [all.beside(1, 3), all.beside(2, 1), all.beside(9, 2)],
            [4, 6, 8]
        );
        let none = Lines {
            tiles: &[],
            lines: &[],
            columns: 4,
        };
        assert_eq!((none.count(), none.place(3)), (0, (0, 0)));
    }
}

//! Where rows go that are moved.

use std::collections::BTreeSet;

use super::plan::Plan;

/// Where moved rows belong among the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place<Key> {
    /// Before this row.
    Before(Key),
    /// Right behind this one, which is the last that the list shows, or the last of its group. A
    /// filter may hide others that follow.
    After(Key),
    /// The list shows no rows.
    Alone,
}

impl<Key: Ord> Place<Key> {
    /// The number that something new gets in `rows` when it goes to this place. `key` gives the key
    /// of a row.
    pub fn index<T>(&self, rows: &[T], key: impl Fn(&T) -> Key) -> usize {
        let find = |wanted: &Key| rows.iter().position(|row| key(row) == *wanted);
        match self {
            Self::Before(other) => find(other),
            Self::After(other) => find(other).map(|at| at + 1),
            Self::Alone => None,
        }
        .unwrap_or(rows.len())
    }

    /// Takes the rows with these keys out of `rows` and puts them back in at this place. They keep
    /// their order.
    pub fn bring<T>(&self, rows: &mut Vec<T>, moved: &[Key], key: impl Fn(&T) -> Key) {
        let moved: BTreeSet<&Key> = moved.iter().collect();
        let to = self.index(rows, &key);
        // The other row may be one of them.
        let before = rows[..to].iter().filter(|row| !moved.contains(&key(row)));
        let to = before.count();
        let (hand, mut rest): (Vec<T>, Vec<T>) =
            rows.drain(..).partition(|row| moved.contains(&key(row)));
        let behind = rest.split_off(to);
        rows.extend(rest.into_iter().chain(hand).chain(behind));
    }
}

/// A gap between two rows: before the row of this number, and in this group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Gap {
    pub group: usize,
    pub row: usize,
}

impl Plan<'_> {
    /// The gap nearest to a place, `None` on a folded group and above the first part. A row counts without the `line` below it.
    pub fn gap_at(&self, y: f64, line: f64) -> Option<Gap> {
        if let Some(row) = self.row_at(y) {
            let middle = self.top_of(row)? + (self.rows.at(row) - line) / 2.0;
            let group = self.group_of(row)?;
            let row = row + usize::from(middle < y);
            return Some(Gap { group, row });
        }
        if let Some(group) = self.heading_at(y) {
            let rows = self.groups[group];
            return (rows.len > 0).then_some(Gap {
                group,
                row: rows.start,
            });
        }
        if y < self.around.0 {
            return None;
        }
        self.end()
    }

    /// The gap behind the last row.
    pub fn end(&self) -> Option<Gap> {
        let group = self.groups.iter().rposition(|group| group.len > 0)?;
        let rows = self.groups[group];
        Some(Gap {
            group,
            row: rows.start + rows.len,
        })
    }

    /// The gap before the first row.
    pub fn start(&self) -> Option<Gap> {
        let group = self.groups.iter().position(|group| group.len > 0)?;
        Some(Gap {
            group,
            row: self.groups[group].start,
        })
    }

    /// The gap above a row and the one before it, or below a row and the one behind it. At the edge
    /// of a group it leads into the next one that is not folded.
    pub fn beside(&self, row: usize, down: bool) -> Option<Gap> {
        let group = self.group_of(row)?;
        let rows = self.groups[group];
        if down && row + 1 < rows.start + rows.len {
            Some(Gap {
                group,
                row: row + 2,
            })
        } else if down {
            let mut next = (group + 1..self.groups.len()).filter(|at| self.groups[*at].len > 0);
            let group = next.next()?;
            Some(Gap {
                group,
                row: self.groups[group].start,
            })
        } else if row > rows.start {
            Some(Gap {
                group,
                row: row - 1,
            })
        } else {
            let group = (0..group).rfind(|at| self.groups[*at].len > 0)?;
            let rows = self.groups[group];
            Some(Gap {
                group,
                row: rows.start + rows.len,
            })
        }
    }

    /// Whether so many rows, from the first to the last of them, stand together and right at the gap,
    /// so that nothing changes. A gap between two groups counts only for its own.
    pub fn rests(&self, gap: Gap, (first, last): (usize, usize), count: usize) -> bool {
        let own = |row| self.group_of(row) == Some(gap.group);
        last + 1 - first == count
            && own(first)
            && own(last)
            && (first..=last + 1).contains(&gap.row)
    }
}

#[cfg(test)]
mod tests {
    use super::super::plan::{Group, Heights};
    use super::*;

    fn brought(place: Place<u32>, moved: &[u32]) -> Vec<u32> {
        let mut rows = vec![1, 2, 3, 4, 5];
        place.bring(&mut rows, moved, |row| *row);
        rows
    }

    #[test]
    fn rows_go_to_their_place_and_keep_their_order() {
        assert_eq!(brought(Place::Before(4), &[1]), [2, 3, 1, 4, 5]);
        assert_eq!(brought(Place::Before(1), &[3]), [3, 1, 2, 4, 5]);
        assert_eq!(brought(Place::After(5), &[2]), [1, 3, 4, 5, 2]);
        assert_eq!(brought(Place::Before(3), &[5, 1]), [2, 1, 5, 3, 4]);
        // The other row is in the hand itself, or gone, or there is none.
        assert_eq!(brought(Place::Before(3), &[1, 3, 5]), [2, 1, 3, 5, 4]);
        assert_eq!(brought(Place::After(3), &[3, 5]), [1, 2, 3, 5, 4]);
        assert_eq!(brought(Place::Before(9), &[1]), [2, 3, 4, 5, 1]);
        assert_eq!(brought(Place::Alone, &[]), [1, 2, 3, 4, 5]);
        assert_eq!(Place::After(2).index(&[1, 2, 3], |row| *row), 2);
    }

    /// Two rows, a folded group and three rows, of 20 with headings of 30.
    fn plan(groups: &[Group]) -> Plan<'_> {
        Plan {
            groups,
            heading: 30.0,
            rows: Heights::from(20.0),
            around: (0.0, 0.0),
            foot: 0.0,
        }
    }

    const GROUPS: [Group; 3] = [
        Group { start: 0, len: 2 },
        Group { start: 2, len: 0 },
        Group { start: 2, len: 3 },
    ];

    #[test]
    fn a_gap_belongs_to_a_group() {
        let plan = plan(&GROUPS);
        let at = |y| plan.gap_at(y, 0.0).map(|gap| (gap.group, gap.row));
        assert_eq!(at(5.0), Some((0, 0)), "a heading leads to its first row");
        assert_eq!(at(39.0), Some((0, 0)));
        assert_eq!(at(41.0), Some((0, 1)));
        assert_eq!(at(65.0), Some((0, 2)), "behind the last of the first group");
        assert_eq!(at(80.0), None, "folded");
        assert_eq!(at(110.0), Some((2, 2)), "before the first of the last");
        assert_eq!(at(900.0), Some((2, 5)));
    }

    #[test]
    fn what_goes_to_another_group_does_not_rest() {
        let plan = plan(&GROUPS);
        let rests = |group, row, moved: &[usize]| {
            let ends = (moved[0], moved[moved.len() - 1]);
            plan.rests(Gap { group, row }, ends, moved.len())
        };
        assert!(rests(0, 1, &[1]) && rests(0, 2, &[1]) && rests(2, 3, &[2, 3]));
        assert!(!rests(2, 2, &[1]), "the same number in another group");
        assert!(!rests(2, 3, &[2, 4]), "they do not stand together");
        assert!(!rests(0, 0, &[1]));
        let over = Some(Gap { group: 2, row: 2 });
        assert_eq!(plan.beside(1, true), over, "over the folded one");
        assert_eq!(plan.beside(0, true), Some(Gap { group: 0, row: 2 }));
        assert_eq!(plan.beside(2, false), Some(Gap { group: 0, row: 2 }));
        assert_eq!(plan.beside(0, false), None);
        assert_eq!(plan.beside(3, false), Some(Gap { group: 2, row: 2 }));
    }
}

//! Where the rows of a long list are. Only what is in sight and [`OVERSCAN`] rows beyond is built, a
//! space above and below stands for the rest. Nothing here walks the rows or the groups: a place
//! follows from its number, and a lookup halves them until it has the one.
//!
//! Places are `f64`. In `f32` the rows of a very long list would tremble.

use std::ops::Range;
use std::sync::Arc;

/// The rows that are built above and below those in sight, so that scrolling meets no gap.
pub(crate) const OVERSCAN: usize = 5;

/// Rows that stand together, below a heading if there is one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Group {
    /// The first of its rows, counted through the whole list.
    pub start: usize,
    /// How many it shows: none when it is folded.
    pub len: usize,
}

/// How high the rows are: all alike, or some of them higher by the same.
#[derive(Debug, Clone, PartialEq)]
pub struct Heights<'a> {
    row: f64,
    more: f64,
    tall: Tall<'a>,
}

/// How many rows up to each are higher.
#[derive(Debug, Clone, PartialEq)]
enum Tall<'a> {
    Lent(&'a [u32]),
    Shared(Arc<[u32]>),
}

impl Tall<'_> {
    fn all(&self) -> &[u32] {
        match self {
            Self::Lent(tall) => tall,
            Self::Shared(tall) => tall,
        }
    }
}

impl From<f32> for Heights<'_> {
    fn from(row: f32) -> Self {
        Self {
            row: f64::from(row.max(1.0)),
            more: 0.0,
            tall: Tall::Lent(&[]),
        }
    }
}

impl<'a> Heights<'a> {
    /// Rows `row` high, some of them higher by `more`. `tall` says for each row how many up to it,
    /// itself among them, are higher, so that nothing has to be added up. [`count_tall`] makes it.
    pub fn some_higher(row: f32, more: f32, tall: &'a [u32]) -> Self {
        Self {
            more: f64::from(more.max(0.0)),
            tall: Tall::Lent(tall),
            ..Self::from(row)
        }
    }

    /// The same for a program that shares `tall` instead of lending it for as long as the view lives.
    pub fn some_higher_shared(row: f32, more: f32, tall: Arc<[u32]>) -> Self {
        Self {
            more: f64::from(more.max(0.0)),
            tall: Tall::Shared(tall),
            ..Self::from(row)
        }
    }

    /// The same with one row more of the usual height, which gets this number.
    pub(super) fn with_row(&self, at: usize) -> Self {
        let mut tall = self.tall.all().to_vec();
        if at < tall.len() {
            tall.insert(at, at.checked_sub(1).map_or(0, |above| tall[above]));
        }
        Self {
            tall: Tall::Shared(tall.into()),
            ..*self
        }
    }

    /// The height of the first `rows` rows together.
    fn above(&self, rows: usize) -> f64 {
        let all = self.tall.all();
        let last = rows.min(all.len()).checked_sub(1);
        let tall = last.map_or(0, |at| all[at]);
        rows as f64 * self.row + f64::from(tall) * self.more
    }

    /// The height of a row that is not higher than the others.
    pub(crate) fn usual(&self) -> f64 {
        self.row
    }

    /// The height of row `at`.
    pub(crate) fn at(&self, at: usize) -> f64 {
        let all = self.tall.all();
        let before = at.checked_sub(1).and_then(|at| all.get(at));
        let has = all.get(at) > before.or(Some(&0));
        self.row + if has { self.more } else { 0.0 }
    }
}

/// For each row how many up to it are higher than the usual, for [`Heights::some_higher`]. Empty when
/// none is. Keep it until the rows change: it looks at each of them.
pub fn count_tall(rows: impl IntoIterator<Item = bool>) -> Vec<u32> {
    let mut count = 0;
    let rows = rows.into_iter().map(|is_tall| {
        count += u32::from(is_tall);
        count
    });
    let tall: Vec<u32> = rows.collect();
    if count == 0 { Vec::new() } else { tall }
}

/// One built part of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Item {
    /// The heading of the group of this number.
    Heading(usize),
    Row(usize),
}

/// What to build for a place: the space above, the parts, the space below.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Visible {
    pub above: f64,
    pub items: Vec<Item>,
    pub below: f64,
}

/// A whole list: its groups in their order, or one without a heading.
#[derive(Debug, Clone)]
pub(crate) struct Plan<'a> {
    pub groups: &'a [Group],
    /// 0 without headings.
    pub heading: f64,
    pub rows: Heights<'a>,
    /// The room above the first part and below the last one.
    pub around: (f64, f64),
    /// The height of what stands below all that.
    pub foot: f64,
}

/// The first number below `count` for which `is` holds, and then for every later one, else `count`.
pub(super) fn first_where(count: usize, is: impl Fn(usize) -> bool) -> usize {
    let mut range = 0..count;
    while !range.is_empty() {
        let middle = range.start + range.len() / 2;
        if is(middle) {
            range.end = middle;
        } else {
            range.start = middle + 1;
        }
    }
    range.start
}

impl Plan<'_> {
    /// The height of `count` headings, with the room above them all.
    fn headings(&self, count: usize) -> f64 {
        self.around.0 + count as f64 * self.heading
    }

    /// The top of a group, which is that of its heading.
    pub fn group_top(&self, at: usize) -> f64 {
        let before = self.groups.get(at).map_or(0, |group| group.start);
        self.headings(at) + self.rows.above(before)
    }

    fn group_end(&self, at: usize) -> f64 {
        let group = self.groups[at];
        self.headings(at + 1) + self.rows.above(group.start + group.len)
    }

    /// How many rows there are.
    pub fn len(&self) -> usize {
        self.groups.last().map_or(0, |last| last.start + last.len)
    }

    /// The room below the last part. Only after a row there is a gap to take away.
    fn below(&self) -> f64 {
        match self.groups.last() {
            Some(last) if last.len > 0 => self.around.1,
            _ => self.around.1.max(0.0),
        }
    }

    /// The height of the whole list.
    pub fn total(&self) -> f64 {
        self.headings(self.groups.len()) + self.rows.above(self.len()) + self.below() + self.foot
    }

    /// The group that holds a row.
    pub fn group_of(&self, row: usize) -> Option<usize> {
        let at = self
            .groups
            .partition_point(|group| group.start + group.len <= row);
        (at < self.groups.len()).then_some(at)
    }

    /// The top of a row.
    pub fn top_of(&self, row: usize) -> Option<f64> {
        let at = self.group_of(row)?;
        Some(self.headings(at + 1) + self.rows.above(row))
    }

    /// The row at a place, `None` on a heading and beside the rows.
    pub fn row_at(&self, y: f64) -> Option<usize> {
        let at = first_where(self.groups.len(), |at| self.group_end(at) > y);
        let group = self.groups.get(at)?;
        let base = self.headings(at + 1);
        if y < base + self.rows.above(group.start) {
            return None;
        }
        let within = first_where(group.len, |row| {
            base + self.rows.above(group.start + row + 1) > y
        });
        Some(group.start + within)
    }

    /// The group whose heading is at a place.
    pub fn heading_at(&self, y: f64) -> Option<usize> {
        let after = first_where(self.groups.len(), |at| self.group_top(at) > y);
        let at = after.checked_sub(1)?;
        (y < self.group_top(at) + self.heading).then_some(at)
    }

    /// The rows of `at` that reach into `sight`.
    fn within(&self, at: usize, sight: &Range<f64>) -> Range<usize> {
        let (group, base) = (self.groups[at], self.headings(at + 1));
        let place = |row: usize| base + self.rows.above(group.start + row);
        let first = first_where(group.len, |row| place(row + 1) > sight.start);
        let last = first_where(group.len, |row| place(row) >= sight.end);
        group.start + first..group.start + last.max(first)
    }

    /// What is in sight from `offset` on, `height` high, and a few rows more on each side.
    pub fn visible(&self, offset: f64, height: f64) -> Visible {
        self.visible_with(offset, height, OVERSCAN)
    }

    /// The same with so many rows more.
    pub fn visible_with(&self, offset: f64, height: f64, more: usize) -> Visible {
        let margin = self.rows.above(more);
        let offset = offset.max(0.0);
        let sight = offset - margin..offset + height + margin;
        let mut items = Vec::new();
        let (mut above, mut end) = (None, 0.0);
        let first = first_where(self.groups.len(), |at| self.group_end(at) > sight.start);
        for at in first..self.groups.len() {
            let top = self.group_top(at);
            if top >= sight.end {
                break;
            }
            if self.heading > 0.0 && top + self.heading > sight.start {
                above.get_or_insert(top);
                items.push(Item::Heading(at));
                end = top + self.heading;
            }
            let rows = self.within(at, &sight);
            if !rows.is_empty() {
                let base = self.headings(at + 1);
                above.get_or_insert(base + self.rows.above(rows.start));
                end = base + self.rows.above(rows.end);
                items.extend(rows.map(Item::Row));
            }
        }
        let total = self.total();
        Visible {
            above: above.unwrap_or(total),
            below: above.map_or(0.0, |_| (total - end).max(0.0)),
            items,
        }
    }

    /// The row a page further down: the last one that is in sight with this one at the top.
    pub fn page_on(&self, row: usize, page: f64) -> usize {
        let until = self.top_of(row).unwrap_or(0.0) + page;
        let fits = |row| self.top_of(row).unwrap_or(0.0) + self.rows.at(row) <= until;
        first_where(self.len(), |row| !fits(row))
            .saturating_sub(1)
            .max(row + 1)
    }

    /// The row a page further up: the first one that is in sight with this one at the end.
    pub fn page_back(&self, row: usize, page: f64) -> usize {
        let from = self.top_of(row).unwrap_or(0.0) + self.rows.at(row) - page;
        let first = first_where(self.len(), |row| self.top_of(row).unwrap_or(0.0) >= from);
        first.min(row.saturating_sub(1))
    }

    /// Where to scroll so that a row is all in sight, `None` when it is. The heading comes along with
    /// the first row of its group.
    pub fn offset_to_show(&self, row: usize, offset: f64, height: f64) -> Option<f64> {
        let top = self.top_of(row)?;
        let mut end = top + self.rows.at(row);
        if row + 1 == self.len() {
            end += self.below();
        }
        if top < offset || end - top > height {
            let first = self
                .group_of(row)
                .is_some_and(|at| self.groups[at].start == row);
            let to = match first {
                // All the way to the top, if the row is in sight there.
                true if row == 0 => (top + self.rows.at(row) - height).clamp(0.0, top),
                true => top - self.heading,
                false => top,
            };
            return (to != offset).then_some(to);
        }
        (end > offset + height).then_some(end - height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROW: f32 = 52.0;
    const HIGH: f64 = 52.0;
    const HEADING: f64 = 28.0;

    fn group(start: usize, len: usize) -> Group {
        Group { start, len }
    }

    /// Groups of 3, 2 and 10 000 rows.
    fn groups() -> [Group; 3] {
        [group(0, 3), group(3, 2), group(5, 10_000)]
    }

    fn plan(groups: &[Group]) -> Plan<'_> {
        Plan {
            groups,
            heading: HEADING,
            rows: ROW.into(),
            around: (0.0, 0.0),
            foot: 0.0,
        }
    }

    fn plain(groups: &[Group]) -> Plan<'_> {
        Plan {
            heading: 0.0,
            ..plan(groups)
        }
    }

    #[test]
    fn rows_stand_under_their_headings() {
        let groups = groups();
        let plan = plan(&groups);
        assert_eq!(plan.total(), 3.0 * HEADING + 10_005.0 * HIGH);
        assert_eq!(plan.top_of(0), Some(HEADING));
        assert_eq!(plan.top_of(3), Some(2.0 * HEADING + 3.0 * HIGH));
        assert_eq!(plan.top_of(5), Some(3.0 * HEADING + 5.0 * HIGH));
        assert_eq!(plan.top_of(10_005), None);
        let ten = [group(0, 10)];
        assert_eq!(plain(&ten).total(), 10.0 * HIGH);
        assert_eq!(plain(&ten).top_of(2), Some(2.0 * HIGH));
    }

    #[test]
    fn the_top_builds_the_headings_and_the_first_rows() {
        let groups = groups();
        let shown = plan(&groups).visible(0.0, 300.0);
        assert_eq!(shown.above, 0.0);
        assert_eq!(shown.items[0], Item::Heading(0));
        assert_eq!(shown.items[1], Item::Row(0));
        assert_eq!(shown.items[4], Item::Heading(1));
        assert!(shown.items.contains(&Item::Row(5)));
        let height = |item: &Item| match item {
            Item::Heading(_) => HEADING,
            Item::Row(_) => HIGH,
        };
        let built: f64 = shown.items.iter().map(height).sum();
        assert_eq!(shown.above + built + shown.below, plan(&groups).total());
    }

    #[test]
    fn deep_in_the_list_only_the_rows_in_sight_are_built() {
        let groups = groups();
        let plan = plan(&groups);
        let shown = plan.visible(3.0 * HEADING + 5_000.0 * HIGH, 520.0);
        assert!(shown.items.len() <= 10 + 2 + 2 * OVERSCAN);
        assert_eq!(shown.items[0], Item::Row(5_000 - OVERSCAN));
        assert_eq!(plan.top_of(5_000 - OVERSCAN), Some(shown.above));
    }

    #[test]
    fn past_the_end_and_without_rows_nothing_is_built() {
        let groups = groups();
        let shown = plan(&groups).visible(f64::MAX, 520.0);
        assert!(shown.items.is_empty());
        assert_eq!(shown.below, 0.0);
        let empty = plan(&[]).visible(0.0, 520.0);
        assert!(empty.items.is_empty());
        assert_eq!((empty.above, empty.below), (0.0, 0.0));
    }

    #[test]
    fn a_row_is_brought_into_sight() {
        let groups = groups();
        let plan = plan(&groups);
        assert_eq!(plan.offset_to_show(1, 0.0, 400.0), None);
        let top = plan.top_of(40).expect("a row");
        let below = plan.offset_to_show(40, 0.0, 400.0);
        assert_eq!(below, Some(top + HIGH - 400.0));
        assert_eq!(plan.offset_to_show(6, 5_000.0, 400.0), plan.top_of(6));
        let with_heading = plan.top_of(5).map(|top| top - HEADING);
        assert_eq!(plan.offset_to_show(5, 5_000.0, 400.0), with_heading);
        assert_eq!(plan.offset_to_show(99_999, 0.0, 400.0), None);
        // A window lower than a row shows its top and then rests.
        let top = plan.offset_to_show(40, 0.0, 20.0).expect("a place");
        assert_eq!(plan.offset_to_show(40, top, 20.0), None);
    }

    #[test]
    fn folded_groups_and_thousands_of_groups_keep_their_places() {
        let folded = [group(0, 2), group(2, 0), group(2, 0), group(2, 3)];
        let shown = plan(&folded).visible(0.0, 600.0);
        assert_eq!(plan(&folded).total(), 4.0 * HEADING + 5.0 * HIGH);
        assert_eq!(plan(&folded).top_of(2), Some(4.0 * HEADING + 2.0 * HIGH));
        let headings = shown.items.iter();
        let headings = headings.filter(|item| matches!(item, Item::Heading(_)));
        assert_eq!(headings.count(), 4);
        assert_eq!((shown.above, shown.below), (0.0, 0.0));

        let many: Vec<_> = (0..50_000).map(|at| group(at, 1)).collect();
        let shown = plan(&many).visible(25_000.0 * (HEADING + HIGH), 400.0);
        assert!(shown.items.len() < 30, "{} built", shown.items.len());
        assert!(shown.items.contains(&Item::Heading(25_000)));
        assert!(shown.items.contains(&Item::Row(25_000)));
    }

    #[test]
    fn a_place_finds_its_row_back() {
        let groups = groups();
        let tall = count_tall((0..10_005).map(|row| row % 3 == 0));
        let plan = Plan {
            rows: Heights::some_higher(ROW, 18.0, &tall),
            ..plan(&groups)
        };
        for row in [0, 1, 2, 3, 4, 5, 6, 777, 10_004] {
            let top = plan.top_of(row).expect("a row");
            assert_eq!(plan.row_at(top), Some(row));
            assert_eq!(plan.row_at(top + plan.rows.at(row) - 0.01), Some(row));
        }
        assert_eq!(plan.row_at(3.0), None, "a heading");
        let second = plan.group_top(1);
        assert_eq!(plan.heading_at(second), Some(1));
        assert_eq!(plan.heading_at(second - 0.1), None, "a row");
        assert_eq!(plan.row_at(plan.total()), None);
        assert_eq!((plan.rows.at(0), plan.rows.at(1)), (70.0, HIGH));
        assert!(count_tall([false, false]).is_empty());
    }

    #[test]
    fn the_last_of_ten_million_rows_is_where_it_belongs() {
        let all = [group(0, 10_000_000)];
        let plan = Plan {
            rows: 23.7.into(),
            ..plain(&all)
        };
        let [one, two] = [9_999_998, 9_999_999].map(|row| plan.top_of(row).expect("a row"));
        assert!((two - one - f64::from(23.7_f32)).abs() < 0.001);
    }

    #[test]
    fn a_heading_keeps_its_height_where_the_gap_of_a_last_row_is_taken_away() {
        let folded = [group(0, 2), group(2, 0)];
        let without = |groups| Plan {
            around: (0.0, -8.0),
            foot: 0.0,
            ..plan(groups)
        };
        assert_eq!(without(&folded).total(), plan(&folded).total());
        assert_eq!(without(&folded[..1]).total(), HEADING + 2.0 * HIGH - 8.0);
    }
}

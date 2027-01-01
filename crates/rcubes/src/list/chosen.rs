//! What is chosen in a list.

use std::collections::BTreeSet;
use std::rc::Rc;

/// The rows of a list in their order, as far as a choice needs them: how many there are, and the key of
/// each. A key is what a row keeps when others come or go, such as an id, never its number.
pub struct Keys<'a, Key> {
    pub(super) len: usize,
    pub(super) key: Rc<dyn Fn(usize) -> Key + 'a>,
    /// A row that does not exist yet, and so has no key.
    pub(super) draft: Option<usize>,
    /// How the program finds a key. Without it all rows are looked through.
    pub(super) search: Option<Search<'a, Key>>,
}

/// The row of a key, as the program knows it.
pub(super) type Search<'a, Key> = Rc<dyn Fn(&Key) -> Option<usize> + 'a>;

impl<Key> Clone for Keys<'_, Key> {
    fn clone(&self) -> Self {
        Self {
            len: self.len,
            key: Rc::clone(&self.key),
            draft: self.draft,
            search: self.search.clone(),
        }
    }
}

impl<'a, Key> Keys<'a, Key> {
    /// `len` rows, and the key of each.
    pub fn new(len: usize, key: impl Fn(usize) -> Key + 'a) -> Self {
        Self {
            len,
            key: Rc::new(key),
            draft: None,
            search: None,
        }
    }

    /// Finds the row of a key as the program does, such as with a map, instead of looking through all rows.
    /// For lists with very many: a list looks for the key of its first row and of its cursor whenever others
    /// come or go above.
    ///
    /// A row that has another key by now counts as not found.
    #[must_use]
    pub fn found_by(mut self, find: impl Fn(&Key) -> Option<usize> + 'a) -> Self {
        self.search = Some(Rc::new(find));
        self
    }

    /// How many rows there are.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether there is none.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The key of a row.
    pub fn get(&self, row: usize) -> Option<Key> {
        (row < self.len && self.draft != Some(row)).then(|| (self.key)(row))
    }

    fn iter(&self) -> impl Iterator<Item = Key> {
        (0..self.len).filter_map(|row| self.get(row))
    }
}

impl<Key: PartialEq> Keys<'_, Key> {
    /// The row of a key. It looks at one after the other, so ask only when something happens and not
    /// for every picture. With [`found_by`](Self::found_by) it asks the program instead.
    pub fn find(&self, key: &Key) -> Option<usize> {
        if let Some(search) = &self.search {
            return search(key).filter(|row| self.get(*row).as_ref() == Some(key));
        }
        (0..self.len).find(|row| self.get(*row).as_ref() == Some(key))
    }
}

impl<'a, Key: Clone> From<&'a [Key]> for Keys<'a, Key> {
    fn from(keys: &'a [Key]) -> Self {
        Self::new(keys.len(), |row| keys[row].clone())
    }
}

impl<Key: Ord + Clone> Keys<'_, Key> {
    /// Those of these keys that have a row, in the order of the rows, if the program can find them.
    pub(super) fn found<'k>(&self, keys: impl Iterator<Item = &'k Key>) -> Option<Vec<(usize, Key)>>
    where
        Key: 'k,
    {
        self.search.as_ref()?;
        let rows = keys.filter_map(|key| Some((self.find(key)?, key.clone())));
        let mut rows: Vec<_> = rows.collect();
        rows.sort_unstable_by_key(|(row, _)| *row);
        Some(rows)
    }
}

/// What an arrow does with the marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Arrows {
    /// The row that it goes to is the only one chosen, as in Windows.
    #[default]
    Choose,
    /// The marks stay, as in programs with two panels.
    Keep,
}

/// What is chosen, kept by the program: a cursor, which is the row that the keyboard is on, and the
/// marks when there are several. Without a mark the row of the cursor is the one chosen.
///
/// It knows the rows by their keys, so it stays on them when others come, go or change places.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chosen<Key> {
    marked: BTreeSet<Key>,
    cursor: Option<Key>,
    /// Where a range begins.
    anchor: Option<Key>,
}

impl<Key> Default for Chosen<Key> {
    fn default() -> Self {
        Self {
            marked: BTreeSet::new(),
            cursor: None,
            anchor: None,
        }
    }
}

impl<Key: Ord + Clone> Chosen<Key> {
    /// Only this one.
    pub fn one(key: Key) -> Self {
        Self {
            cursor: Some(key.clone()),
            anchor: Some(key),
            ..Self::default()
        }
    }

    /// The row that the keyboard is on.
    pub fn cursor(&self) -> Option<&Key> {
        self.cursor.as_ref()
    }

    /// The marks, in the order of the keys. Empty while only the row of the cursor is chosen.
    pub fn marked(&self) -> &BTreeSet<Key> {
        &self.marked
    }

    /// Whether this one is chosen.
    pub fn contains(&self, key: &Key) -> bool {
        if self.marked.is_empty() {
            self.cursor.as_ref() == Some(key)
        } else {
            self.marked.contains(key)
        }
    }

    /// How many are chosen, also those that no row shows at the moment.
    pub fn len(&self) -> usize {
        if self.marked.is_empty() {
            usize::from(self.cursor.is_some())
        } else {
            self.marked.len()
        }
    }

    /// Whether nothing is chosen.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The chosen ones among these rows, in the order of the rows. When it is shorter than
    /// [`len`](Self::len), a filter hides the others.
    pub fn among(&self, keys: &Keys<'_, Key>) -> Vec<Key> {
        let cursor = self.cursor.iter().filter(|_| self.marked.is_empty());
        match keys.found(self.marked.iter().chain(cursor)) {
            Some(rows) => rows.into_iter().map(|(_, key)| key).collect(),
            None => keys.iter().filter(|key| self.contains(key)).collect(),
        }
    }

    /// A click on a row. With `shift` the rows from the anchor to it are marked, and those already
    /// marked stay with `ctrl`. With `ctrl` alone it is marked or no longer marked. Else it alone is
    /// chosen.
    pub fn click(&mut self, key: Key, (ctrl, shift): (bool, bool), keys: &Keys<'_, Key>) {
        if shift {
            self.extend_to(key, ctrl, keys);
        } else if ctrl {
            self.toggle(key);
        } else {
            *self = Self::one(key);
        }
    }

    /// The row is marked or no longer marked, and the cursor goes there. The one that was chosen
    /// without a mark gets one first, so this adds to it. The last mark goes, too: then the row of the
    /// cursor is chosen.
    pub fn toggle(&mut self, key: Key) {
        if self.marked.is_empty() {
            let cursor = self.cursor.take().filter(|cursor| *cursor != key);
            self.marked.extend(cursor);
            self.marked.insert(key.clone());
        } else if !self.marked.remove(&key) {
            self.marked.insert(key.clone());
        }
        self.anchor = Some(key.clone());
        self.cursor = Some(key);
    }

    /// The rows from the anchor to this one are marked, and with `add` those that were marked stay.
    pub fn extend_to(&mut self, key: Key, add: bool, keys: &Keys<'_, Key>) {
        let anchor = self.anchor.clone().or_else(|| self.cursor.clone());
        let anchor = anchor.unwrap_or_else(|| key.clone());
        if !add {
            self.marked.clear();
        }
        match (keys.find(&anchor), keys.find(&key)) {
            (Some(from), Some(to)) => {
                let range = from.min(to)..=from.max(to);
                self.marked.extend(range.filter_map(|row| keys.get(row)));
                self.anchor = Some(anchor);
            }
            // The anchor is gone.
            _ => {
                self.marked.insert(key.clone());
                self.anchor = Some(key.clone());
            }
        }
        self.cursor = Some(key);
    }

    /// The cursor goes to a row, as with an arrow.
    pub fn go_to(&mut self, key: Key, arrows: Arrows) {
        match arrows {
            Arrows::Choose => *self = Self::one(key),
            Arrows::Keep => {
                self.anchor = Some(key.clone());
                self.cursor = Some(key);
            }
        }
    }

    /// Only the cursor goes there, as with Ctrl and an arrow: what is chosen stays, also a single row.
    pub fn look_at(&mut self, key: Key) {
        if self.marked.is_empty() {
            self.marked.extend(self.cursor.take());
        }
        self.cursor = Some(key);
    }

    /// Every row is marked, besides those that a filter hides and that are marked already.
    pub fn all(&mut self, keys: &Keys<'_, Key>) {
        self.marked.extend(keys.iter());
    }

    /// No marks. The cursor stays.
    pub fn unmark(&mut self) {
        self.marked.clear();
        self.anchor = None;
    }

    /// Forgets the rows that are gone for good. A row that only a filter hides is not gone.
    pub fn keep(&mut self, is_there: impl Fn(&Key) -> bool) {
        self.marked.retain(&is_there);
        self.anchor = self.anchor.take().filter(&is_there);
        self.cursor = self.cursor.take().filter(&is_there);
    }

    /// Forgets the rows of these keys, before they go. The cursor goes to the next row that stays, or
    /// to the one before when there is none, so that the keyboard goes on from there.
    pub fn without(&mut self, gone: &BTreeSet<Key>, keys: &Keys<'_, Key>) {
        let stays = |row: &usize| keys.get(*row).is_some_and(|key| !gone.contains(&key));
        let next = self.cursor.as_ref().and_then(|key| keys.find(key));
        let next = next.and_then(|at| {
            let after = (at..keys.len()).find(stays);
            after.or_else(|| (0..at).rev().find(stays))
        });
        self.keep(|key| !gone.contains(key));
        if self.cursor.is_none() {
            self.cursor = next.and_then(|row| keys.get(row));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIVE: [u32; 5] = [1, 2, 3, 4, 5];

    fn keys() -> Keys<'static, u32> {
        Keys::from(&FIVE[..])
    }

    fn among(chosen: &Chosen<u32>) -> Vec<u32> {
        chosen.among(&keys())
    }

    const PLAIN: (bool, bool) = (false, false);
    const CTRL: (bool, bool) = (true, false);
    const SHIFT: (bool, bool) = (false, true);

    #[test]
    fn a_click_chooses_one_ctrl_adds_and_removes_shift_takes_the_range() {
        let mut chosen = Chosen::one(1);
        assert_eq!(among(&chosen), [1], "without a mark the cursor");
        chosen.click(3, PLAIN, &keys());
        assert_eq!((among(&chosen), chosen.cursor()), (vec![3], Some(&3)));
        assert!(chosen.marked().is_empty());

        chosen.click(5, CTRL, &keys());
        assert_eq!(among(&chosen), [3, 5], "Ctrl adds to the one chosen");
        chosen.click(3, CTRL, &keys());
        assert_eq!(among(&chosen), [5], "and takes away");
        chosen.click(2, SHIFT, &keys());
        assert_eq!(among(&chosen), [2, 3], "from the last click, upwards too");
        chosen.click(5, SHIFT, &keys());
        assert_eq!(among(&chosen), [3, 4, 5], "the anchor stays");
        chosen.click(4, PLAIN, &keys());
        assert_eq!(among(&chosen), [4], "a plain click starts over");
    }

    #[test]
    fn ctrl_and_shift_add_a_range_to_what_is_marked() {
        let mut chosen = Chosen::one(1);
        chosen.click(3, CTRL, &keys());
        chosen.click(5, (true, true), &keys());
        assert_eq!(among(&chosen), [1, 3, 4, 5]);
    }

    #[test]
    fn arrows_extend_mark_and_choose_all() {
        let mut chosen = Chosen::one(2);
        chosen.extend_to(3, false, &keys());
        chosen.extend_to(4, false, &keys());
        assert_eq!(among(&chosen), [2, 3, 4]);
        chosen.extend_to(3, false, &keys());
        assert_eq!(among(&chosen), [2, 3], "back towards the anchor");
        chosen.go_to(5, Arrows::Keep);
        assert_eq!((among(&chosen), chosen.cursor()), (vec![2, 3], Some(&5)));
        chosen.go_to(4, Arrows::Choose);
        assert_eq!(among(&chosen), [4]);
        chosen.all(&keys());
        assert_eq!(among(&chosen), FIVE);
    }

    #[test]
    fn ctrl_and_an_arrow_leave_the_choice_where_it_is() {
        let mut chosen = Chosen::one(1);
        chosen.look_at(2);
        chosen.look_at(3);
        assert_eq!((among(&chosen), chosen.cursor()), (vec![1], Some(&3)));
        chosen.toggle(3);
        assert_eq!(among(&chosen), [1, 3]);
    }

    #[test]
    fn marks_follow_the_rows_that_are_still_there() {
        let mut chosen = Chosen::one(5);
        chosen.all(&keys());
        chosen.keep(|key| key % 2 == 1);
        assert_eq!(among(&chosen), [1, 3, 5]);
        chosen.keep(|key| *key < 5);
        assert_eq!((among(&chosen), chosen.cursor()), (vec![1, 3], None));
        // Rows change their places, and what is chosen stays.
        let turned = [5, 4, 3, 2, 1];
        assert_eq!(chosen.among(&Keys::from(&turned[..])), [3, 1]);
    }

    #[test]
    fn what_a_filter_hides_stays_chosen_and_is_counted_apart() {
        let mut chosen = Chosen::one(1);
        chosen.click(4, CTRL, &keys());
        let shown = [1, 2, 3];
        assert_eq!(chosen.among(&Keys::from(&shown[..])), [1]);
        assert_eq!(chosen.len(), 2);
    }

    #[test]
    fn when_the_row_of_the_cursor_goes_the_next_one_has_it() {
        let mut chosen = Chosen::one(3);
        chosen.without(&BTreeSet::from([3, 4]), &keys());
        assert_eq!(chosen.cursor(), Some(&5));
        chosen.without(&BTreeSet::from([5]), &keys());
        assert_eq!(chosen.cursor(), Some(&4), "none below: the one above");
        chosen.without(&BTreeSet::from(FIVE), &keys());
        assert!(chosen.is_empty());
    }

    #[test]
    fn a_range_from_a_row_that_is_gone_is_the_clicked_row() {
        let mut chosen = Chosen::one(9);
        chosen.click(2, SHIFT, &keys());
        assert_eq!(among(&chosen), [2]);
        chosen.click(3, SHIFT, &keys());
        assert_eq!(among(&chosen), [2, 3]);
    }

    #[test]
    fn a_program_that_finds_the_keys_gets_the_same_choice() {
        let find = |key: &u32| (1..=5).contains(key).then(|| *key as usize - 1);
        let own = keys().found_by(find);
        let mut chosen = Chosen::one(3);
        assert_eq!(chosen.among(&own), [3], "the cursor alone");
        chosen.extend_to(5, false, &own);
        chosen.toggle(1);
        chosen.toggle(9);
        assert_eq!(chosen.among(&own), [1, 3, 4, 5], "in the order of the rows");
        assert_eq!((own.find(&4), own.find(&9)), (Some(3), None));
        let wrong = keys().found_by(|_| Some(2));
        assert_eq!(
            (wrong.find(&3), wrong.find(&4)),
            (Some(2), None),
            "an old answer"
        );
        let far = keys().found_by(|_| Some(99));
        assert_eq!(far.find(&1), None);
    }
}

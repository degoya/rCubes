//! What a choice in a tree knows.

use std::collections::{BTreeMap, BTreeSet};

use crate::list::Chosen;
use crate::search::{Query, folded};
use crate::tree::{Level, open_rows};

/// A row of the tree: a folder, a category.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Branch<Key> {
    key: Key,
    name: String,
    keywords: String,
    depth: usize,
    later: bool,
    only_opens: bool,
}

impl<Key> Branch<Key> {
    /// Its key, which no other one has, its name, and in how many others it stands. Each comes behind the
    /// one that it stands in.
    pub fn new(key: Key, name: impl Into<String>, depth: usize) -> Self {
        Self {
            key,
            name: name.into(),
            keywords: String::new(),
            depth,
            later: false,
            only_opens: false,
        }
    }

    /// Words that find it and do not show.
    #[must_use]
    pub fn keywords(mut self, words: impl Into<String>) -> Self {
        self.keywords = words.into();
        self
    }

    /// Something is in it that is not loaded yet. When somebody opens it, [`Outcome::Wants`] asks for it.
    #[must_use]
    pub fn later(mut self) -> Self {
        self.later = true;
        self
    }

    /// It cannot be chosen and only leads to what is in it.
    #[must_use]
    pub fn only_opens(mut self) -> Self {
        self.only_opens = true;
        self
    }
}

/// What somebody did with the field. The program gives it to [`Branches::update`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event<Key> {
    /// The field is to be opened.
    Open,
    /// It is to be closed.
    Close,
    /// The text of the search is this now.
    Typed(String),
    /// So many rows down, or up when it is below 0. It ends at the first and the last one.
    Step(isize),
    /// The first row.
    First,
    /// The last one.
    Last,
    /// Right: opens the row, and then goes into it.
    In,
    /// Left: closes the row, and then goes out of it.
    Out,
    /// Enter.
    Take,
    /// A click on a row.
    Pick(Key),
    /// A click on the arrow of a row, and whether it is to be open.
    Turn(Key, bool),
}

/// What came of an [`Event`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Outcome<Key> {
    /// This one was chosen, and the field is closed.
    Took(Key),
    /// Of [several](Branches::several), this one is chosen now, or no longer.
    Ticked(Key, bool),
    /// Somebody opened this one, and what is in it is [not loaded](Branch::later). The program answers with
    /// [`Branches::fill`] or [`Branches::fail`]. It is not asked again before.
    Wants(Key),
}

#[derive(Debug, Clone)]
struct Row<Key> {
    branch: Branch<Key>,
    /// The number of the one that it stands in.
    parent: Option<usize>,
    /// The number behind the last one that is in it.
    end: usize,
    /// What it is found by.
    text: String,
}

/// The tree, what is chosen and open in it, and what was typed.
///
/// Each word that was typed has to stand in the name or the keywords of a branch or of one that it stands
/// in, and one of them in its own: `house kit` finds the kitchen of the house.
#[derive(Debug, Clone)]
pub struct Branches<Key> {
    rows: Vec<Row<Key>>,
    places: BTreeMap<Key, usize>,
    picked: BTreeSet<Key>,
    several: bool,
    turned: BTreeSet<Key>,
    waiting: BTreeSet<Key>,
    is_open: bool,
    typed: String,
    /// The numbers of the rows that show, and whether each was found, not only leads to one.
    shown: Vec<(usize, bool)>,
    pub(super) cursor: Chosen<Key>,
}

impl<Key: Ord + Clone> Branches<Key> {
    /// With these, in the order of the tree.
    pub fn new(branches: impl IntoIterator<Item = Branch<Key>>) -> Self {
        let mut all = Self {
            rows: Vec::new(),
            places: BTreeMap::new(),
            picked: BTreeSet::new(),
            several: false,
            turned: BTreeSet::new(),
            waiting: BTreeSet::new(),
            is_open: false,
            typed: String::new(),
            shown: Vec::new(),
            cursor: Chosen::default(),
        };
        all.set(branches);
        all
    }

    /// These are chosen.
    #[must_use]
    pub fn chosen(mut self, keys: impl IntoIterator<Item = Key>) -> Self {
        self.choose(keys);
        self
    }

    /// Any number of them can be chosen. The field stays open then, and each row is switched on or off for
    /// itself, not what is in it.
    #[must_use]
    pub fn several(mut self) -> Self {
        self.several = true;
        self
    }

    /// The same as [`chosen`](Self::chosen) later on.
    pub fn choose(&mut self, keys: impl IntoIterator<Item = Key>) {
        self.picked = keys.into_iter().collect();
    }

    /// The program has other ones now. What is chosen and open stays, as far as it is still there.
    pub fn set(&mut self, branches: impl IntoIterator<Item = Branch<Key>>) {
        self.place(branches.into_iter().collect());
    }

    /// This is in a branch now, in the place of what was in it. The depth of those directly in it is 0.
    pub fn fill(&mut self, key: &Key, branches: impl IntoIterator<Item = Branch<Key>>) {
        self.waiting.remove(key);
        let Some(&at) = self.places.get(key) else {
            return;
        };
        let (deeper, end) = (self.rows[at].branch.depth + 1, self.rows[at].end);
        let mut all: Vec<_> = self.rows.iter().map(|row| row.branch.clone()).collect();
        all[at].later = false;
        let new = branches.into_iter().map(|branch| Branch {
            depth: branch.depth + deeper,
            ..branch
        });
        all.splice(at + 1..end, new);
        self.place(all);
    }

    /// What is in this branch could not be loaded. It is closed again, and who opens it asks once more.
    pub fn fail(&mut self, key: &Key) {
        if self.waiting.remove(key) {
            self.turned.remove(key);
            self.show();
        }
    }

    /// Whether the field is open.
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    /// What was typed.
    pub fn typed(&self) -> &str {
        &self.typed
    }

    /// The keys of what is chosen, also of what is not loaded.
    pub fn picked(&self) -> impl ExactSizeIterator<Item = &Key> {
        self.picked.iter()
    }

    /// The branch that the keyboard is on.
    pub fn on(&self) -> Option<&Key> {
        self.cursor.cursor()
    }

    /// The names from the outermost branch to this one. Nothing when it is not there.
    pub fn way(&self, key: &Key) -> Vec<&str> {
        let mut names = Vec::new();
        let mut next = self.places.get(key).copied();
        while let Some(at) = next {
            names.push(&*self.rows[at].branch.name);
            next = self.rows[at].parent;
        }
        names.reverse();
        names
    }

    fn place(&mut self, branches: Vec<Branch<Key>>) {
        self.rows.clear();
        self.places.clear();
        // Those that the next one may stand in.
        let mut above: Vec<usize> = Vec::new();
        for mut branch in branches {
            if self.places.contains_key(&branch.key) {
                continue;
            }
            branch.depth = branch.depth.min(above.len());
            for closed in above.drain(branch.depth..) {
                self.rows[closed].end = self.rows.len();
            }
            let at = self.rows.len();
            self.places.insert(branch.key.clone(), at);
            let text = folded(&format!("{} {}", branch.name, branch.keywords));
            self.rows.push(Row {
                parent: above.last().copied(),
                end: at + 1,
                text,
                branch,
            });
            above.push(at);
        }
        for open in above {
            self.rows[open].end = self.rows.len();
        }
        let places = &self.places;
        self.turned.retain(|key| places.contains_key(key));
        let rows = &self.rows;
        self.waiting
            .retain(|key| places.get(key).is_some_and(|at| rows[*at].branch.later));
        self.show();
        if self.at().is_none() {
            self.cursor = Chosen::default();
            if self.has_typed() {
                self.seek_first();
            }
        }
    }

    fn seek_first(&mut self) {
        if let Some(first) = self.shown.iter().position(|(_, found)| *found) {
            self.go(first);
        }
    }

    pub(super) fn has_rows(&self) -> bool {
        !self.rows.is_empty()
    }

    pub(super) fn count(&self) -> usize {
        self.rows.len()
    }

    pub(super) fn shows(&self) -> usize {
        self.shown.len()
    }

    /// The key of a row that shows, its name, and whether it was found.
    pub(super) fn row(&self, at: usize) -> (&Key, &str, bool) {
        let (row, found) = self.shown[at];
        let branch = &self.rows[row].branch;
        (&branch.key, &branch.name, found)
    }

    pub(super) fn is_waiting(&self, key: &Key) -> bool {
        self.waiting.contains(key) && self.turned.contains(key)
    }

    pub(super) fn is_picked(&self, key: &Key) -> bool {
        self.picked.contains(key)
    }

    /// While something is typed all that was found shows, so nothing opens or closes.
    pub(super) fn level(&self, at: usize) -> Level {
        let row = self.shown[at].0;
        Level {
            depth: self.rows[row].branch.depth,
            open: self.turns(row).filter(|_| !self.has_typed()),
        }
    }

    /// The names of what is chosen, in the order of the tree.
    pub(super) fn names(&self) -> Vec<&str> {
        let places = self.picked.iter().filter_map(|key| self.places.get(key));
        let places: BTreeSet<_> = places.collect();
        let names = places.into_iter().map(|at| &*self.rows[*at].branch.name);
        names.collect()
    }

    /// The only one that is chosen, if it is there.
    pub(super) fn only(&self) -> Option<&Key> {
        let mut picked = self.picked.iter();
        let only = picked.next().filter(|_| self.picked.len() == 1);
        only.filter(|key| self.places.contains_key(key))
    }

    fn has_typed(&self) -> bool {
        !self.typed.trim().is_empty()
    }

    /// Whether a row is open, `None` when nothing is in it.
    fn turns(&self, row: usize) -> Option<bool> {
        let Row { branch, end, .. } = &self.rows[row];
        (branch.later || *end > row + 1).then(|| self.turned.contains(&branch.key))
    }

    /// Finds the rows that show.
    fn show(&mut self) {
        let words: Vec<_> = self
            .typed
            .split_whitespace()
            .filter_map(Query::new)
            .collect();
        if words.is_empty() {
            let is_open = |row: usize| self.turned.contains(&self.rows[row].branch.key);
            let depth = |row: usize| self.rows[row].branch.depth;
            let open = open_rows(self.rows.len(), depth, is_open);
            self.shown = open.into_iter().map(|row| (row, true)).collect();
            return;
        }
        // Which words stand in each row and in those that it is in.
        let mut had: Vec<Vec<bool>> = Vec::with_capacity(self.rows.len());
        let mut kinds = vec![None; self.rows.len()];
        for (at, row) in self.rows.iter().enumerate() {
            let mut has: Vec<_> = words.iter().map(|word| word.finds_in(&row.text)).collect();
            let own = has.contains(&true);
            if let Some(parent) = row.parent {
                for (has, above) in has.iter_mut().zip(&had[parent]) {
                    *has |= above;
                }
            }
            if own && !has.contains(&false) {
                kinds[at] = Some(true);
                let mut next = row.parent;
                while let Some(above) = next.filter(|above| kinds[*above].is_none()) {
                    kinds[above] = Some(false);
                    next = self.rows[above].parent;
                }
            }
            had.push(has);
        }
        let kinds = kinds.into_iter().enumerate();
        self.shown = kinds.filter_map(|(at, kind)| Some((at, kind?))).collect();
    }

    /// Where the keyboard is among the rows that show.
    fn at(&self) -> Option<usize> {
        let row = self.places.get(self.cursor.cursor()?)?;
        self.shown.binary_search_by_key(row, |(row, _)| *row).ok()
    }

    fn go(&mut self, to: usize) {
        let last = self.shown.len().saturating_sub(1);
        if let Some((row, _)) = self.shown.get(to.min(last)) {
            self.cursor = Chosen::one(self.rows[*row].branch.key.clone());
        }
    }

    fn turn(&mut self, key: &Key, open: bool) -> Option<Outcome<Key>> {
        let &row = self.places.get(key)?;
        self.turns(row)?;
        if !open {
            self.turned.remove(key);
            let inside = row + 1..self.rows[row].end;
            let cursor = self.cursor.cursor().and_then(|key| self.places.get(key));
            if cursor.is_some_and(|at| inside.contains(at)) {
                self.cursor = Chosen::one(key.clone());
            }
            self.show();
            return None;
        }
        self.turned.insert(key.clone());
        self.show();
        let asks = self.rows[row].branch.later && self.waiting.insert(key.clone());
        asks.then(|| Outcome::Wants(key.clone()))
    }

    /// Opens all that this one stands in.
    fn reveal(&mut self, key: &Key) {
        let mut next = self.places.get(key).and_then(|at| self.rows[*at].parent);
        while let Some(at) = next {
            self.turned.insert(self.rows[at].branch.key.clone());
            next = self.rows[at].parent;
        }
    }

    fn take(&mut self, key: Key) -> Option<Outcome<Key>> {
        let &row = self.places.get(&key)?;
        self.cursor = Chosen::one(key.clone());
        if self.rows[row].branch.only_opens {
            let open = self.has_typed() || self.turns(row) == Some(false);
            if self.has_typed() {
                self.typed.clear();
                self.reveal(&key);
                self.show();
            }
            return self.turn(&key, open);
        }
        if self.several {
            let on = !self.picked.remove(&key);
            if on {
                self.picked.insert(key.clone());
            }
            return Some(Outcome::Ticked(key, on));
        }
        self.picked = BTreeSet::from([key.clone()]);
        self.is_open = false;
        Some(Outcome::Took(key))
    }

    /// Does what somebody did.
    pub fn update(&mut self, event: Event<Key>) -> Option<Outcome<Key>> {
        match event {
            Event::Open => {
                self.is_open = true;
                self.typed.clear();
                for key in self.picked.clone() {
                    self.reveal(&key);
                }
                let places = self.picked.iter().filter_map(|key| self.places.get(key));
                let first = places.min().map(|at| self.rows[*at].branch.key.clone());
                self.cursor = first.map_or_else(Chosen::default, Chosen::one);
                self.show();
            }
            Event::Close => self.is_open = false,
            Event::Typed(text) => {
                let on = self.on().cloned();
                self.typed = text;
                if self.has_typed() {
                    self.show();
                    self.cursor = Chosen::default();
                    self.seek_first();
                } else {
                    // Whoever found it sees where it stands.
                    if let Some(on) = on {
                        self.reveal(&on);
                    }
                    self.show();
                }
            }
            Event::Step(by) => match self.at() {
                Some(at) => self.go(at.saturating_add_signed(by)),
                None => self.go(if by < 0 { usize::MAX } else { 0 }),
            },
            Event::First => self.go(0),
            Event::Last => self.go(usize::MAX),
            Event::In => {
                let at = self.at()?;
                let row = self.shown[at].0;
                match self.turns(row)? {
                    false => return self.turn(&self.rows[row].branch.key.clone(), true),
                    true if self.rows[row].end > row + 1 => self.go(at + 1),
                    true => {}
                }
            }
            Event::Out => {
                let row = self.shown[self.at()?].0;
                if self.turns(row) == Some(true) {
                    return self.turn(&self.rows[row].branch.key.clone(), false);
                }
                let above = self.rows[row].parent?;
                self.cursor = Chosen::one(self.rows[above].branch.key.clone());
            }
            Event::Take => {
                self.at()?;
                return self.take(self.on()?.clone());
            }
            Event::Pick(key) => return self.take(key),
            Event::Turn(key, open) => {
                // The arrows go on from there.
                if self.places.contains_key(&key) {
                    self.cursor = Chosen::one(key.clone());
                }
                return self.turn(&key, open);
            }
        }
        None
    }
}

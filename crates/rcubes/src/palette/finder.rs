//! What a palette knows while it is open.

use crate::search::{Query, folded};

/// How many entries stand below each other, when nobody says otherwise.
const PAGE: usize = 12;

/// Something to find.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry<Action> {
    pub(super) label: String,
    pub(super) group: String,
    pub(super) keys: String,
    pub(super) note: String,
    keywords: String,
    pub(super) action: Option<Action>,
}

impl<Action> Entry<Action> {
    /// Its name and what it does. Without an action it is disabled.
    pub fn new(label: impl Into<String>, action: Option<Action>) -> Self {
        Self {
            label: label.into(),
            group: String::new(),
            keys: String::new(),
            note: String::new(),
            keywords: String::new(),
            action,
        }
    }

    /// Where it belongs, such as the menu that also has it. It is found by this, too.
    #[must_use]
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = group.into();
        self
    }

    /// The keys that do the same, in words. It is found by them, too.
    #[must_use]
    pub fn keys(mut self, keys: impl Into<String>) -> Self {
        self.keys = keys.into();
        self
    }

    /// A word on how it is now, such as "current". Nobody looks for it.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    /// Words that find it and do not show: what others call the same thing.
    #[must_use]
    pub fn keywords(mut self, words: impl Into<String>) -> Self {
        self.keywords = words.into();
        self
    }

    /// Its name.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// What it does.
    pub fn action(&self) -> Option<&Action> {
        self.action.as_ref()
    }

    fn text(&self) -> String {
        let Self {
            label,
            group,
            keys,
            keywords,
            ..
        } = self;
        folded(&format!("{label} {group} {keys} {keywords}"))
    }
}

/// What somebody did in a palette. The program gives it to [`Finder::update`]; one that has the keys
/// itself makes them on its own.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
    /// The text of the field is this now.
    Typed(String),
    /// So many entries on, or back when it is below 0. It ends at the first and the last one.
    Step(isize),
    /// So many pages on, or back when it is below 0.
    Page(isize),
    /// The wheel or a finger moved the page by so many entries. The chosen one stays the same.
    Turn(isize),
    /// Enter.
    Take,
    /// A click on an entry, by its number among those that were found.
    Pick(usize),
    /// So many entries have room in the window.
    Room(usize),
    /// Escape, or a click beside the palette.
    Close,
}

/// What came of an [`Event`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome<Action> {
    /// The palette stays open.
    Stay,
    /// It closes, and nothing was chosen.
    Close,
    /// It closes, and this is to be done.
    Run(Action),
}

/// The entries of an open palette, what was typed and what is chosen. The program makes a new one
/// each time it opens the palette.
///
/// An entry is found when each word that was typed stands in its name, its group, its keys or its
/// keywords. The found ones keep their order.
#[derive(Debug, Clone)]
pub struct Finder<Action> {
    typed: String,
    pub(super) query: Option<Query>,
    entries: Vec<Entry<Action>>,
    /// What each of the entries is found by.
    texts: Vec<String>,
    /// The place of each in the list that the program gave.
    places: Vec<usize>,
    /// Behind this one the program did the finding.
    own: usize,
    /// The entries that were found, by their number.
    pub(super) shown: Vec<usize>,
    /// The first of them that is in sight.
    pub(super) first: usize,
    page: usize,
    room: usize,
    recent: usize,
    pub(super) chosen: Option<usize>,
    start: Option<usize>,
    asks: bool,
    pub(super) unchosen: bool,
}

impl<Action> Finder<Action> {
    /// With these entries, in this order. The first one is chosen.
    pub fn new(entries: Vec<Entry<Action>>) -> Self {
        let mut finder = Self {
            typed: String::new(),
            query: None,
            texts: entries.iter().map(Entry::text).collect(),
            places: (0..entries.len()).collect(),
            own: entries.len(),
            entries,
            shown: Vec::new(),
            first: 0,
            page: PAGE,
            room: usize::MAX,
            recent: 0,
            chosen: None,
            start: None,
            asks: false,
            unchosen: false,
        };
        finder.find();
        finder
    }

    /// Those with these actions stand first, in this order: what was used last. What the program does
    /// not have any more is passed over.
    #[must_use]
    pub fn recent(mut self, last: &[Action]) -> Self
    where
        Action: PartialEq,
    {
        for action in last {
            let mut later = self.entries.iter().skip(self.recent);
            if let Some(at) = later.position(|entry| entry.action.as_ref() == Some(action)) {
                let moved = self.recent..=self.recent + at;
                self.entries[moved.clone()].rotate_right(1);
                self.texts[moved.clone()].rotate_right(1);
                self.places[moved].rotate_right(1);
                self.recent += 1;
            }
        }
        self.find();
        self
    }

    /// Asks which one is meant, where a wrong one does harm: nothing is chosen but `start`, by its
    /// number, until somebody types or takes an arrow. Enter without a choice does nothing and
    /// [says so](super::Palette::choose_first).
    #[must_use]
    pub fn asking(mut self, start: Option<usize>) -> Self {
        (self.asks, self.start) = (true, start);
        self.find();
        self
    }

    /// How many entries stand below each other, else 12. In a low window there are less.
    #[must_use]
    pub fn page(mut self, entries: usize) -> Self {
        self.page = entries.max(1);
        self.reveal();
        self
    }

    /// Puts entries behind those that were found, in the place of the ones before: what the program
    /// finds itself after each [`Event::Typed`], such as settings.
    pub fn behind(&mut self, entries: Vec<Entry<Action>>) {
        self.entries.truncate(self.own);
        self.shown.retain(|at| *at < self.own);
        self.shown.extend(self.own..self.own + entries.len());
        self.entries.extend(entries);
        self.first = self.first.min(self.farthest());
        let last = self.shown.len().saturating_sub(1);
        self.chosen = self.chosen.map(|at| at.min(last));
        self.reveal();
    }

    /// What was typed.
    pub fn typed(&self) -> &str {
        &self.typed
    }

    /// Whether somebody typed or chose already. Until then the program may put another one in its
    /// place, when it learns more.
    pub fn is_touched(&self) -> bool {
        let first = if self.asks { self.start } else { Some(0) };
        !self.typed.is_empty() || self.chosen != first
    }

    /// The entries that were found, in their order.
    pub fn found(&self) -> impl ExactSizeIterator<Item = &Entry<Action>> {
        self.shown.iter().map(|at| &self.entries[*at])
    }

    /// Where each of the found ones stands in the list that this was made of. Those that came
    /// [behind](Self::behind) count on from its end.
    pub fn found_places(&self) -> impl ExactSizeIterator<Item = usize> + '_ {
        let place = |at: &usize| self.places.get(*at).copied().unwrap_or(*at);
        self.shown.iter().map(place)
    }

    /// Which of the found ones is the chosen one.
    pub fn chosen_at(&self) -> Option<usize> {
        self.chosen.filter(|at| *at < self.shown.len())
    }

    /// The chosen one.
    pub fn chosen(&self) -> Option<&Entry<Action>> {
        self.entry(self.chosen?)
    }

    pub(super) fn entry(&self, at: usize) -> Option<&Entry<Action>> {
        self.entries.get(*self.shown.get(at)?)
    }

    /// How many of the found ones are those that were used last. Whoever types looks for one of
    /// all.
    pub(super) fn parted(&self) -> usize {
        if self.query.is_none() { self.recent } else { 0 }
    }

    /// How many entries stand below each other when there is room.
    pub(super) fn wanted(&self) -> usize {
        self.page
    }

    /// How many entries stand below each other now.
    pub(super) fn size(&self) -> usize {
        self.page.min(self.room)
    }

    /// The first of the last page.
    fn farthest(&self) -> usize {
        self.shown.len().saturating_sub(self.size())
    }

    fn find(&mut self) {
        self.entries.truncate(self.own);
        self.query = Query::new(&self.typed);
        self.shown = match &self.query {
            None => (0..self.own).collect(),
            Some(query) => {
                let texts = self.texts.iter().enumerate();
                let found = texts.filter(|(_, text)| query.finds_in(text));
                found.map(|(at, _)| at).collect()
            }
        };
        self.unchosen = false;
        // What was typed is a choice.
        self.chosen = if self.asks && self.query.is_none() {
            self.start
        } else {
            Some(0)
        };
        self.first = 0;
        self.reveal();
    }

    /// Brings the chosen one into sight.
    fn reveal(&mut self) {
        if let Some(at) = self.chosen {
            self.first = self.first.min(at).max((at + 1).saturating_sub(self.size()));
        }
    }

    fn step(&mut self, by: isize) {
        let last = self.shown.len().saturating_sub(1);
        self.unchosen = false;
        self.chosen = Some(match self.chosen {
            Some(at) => at.saturating_add_signed(by).min(last),
            None if by > 0 => 0,
            None => last,
        });
        self.reveal();
    }
}

impl<Action: Clone> Finder<Action> {
    fn run(&self, at: usize) -> Outcome<Action> {
        let action = self.entry(at).and_then(|entry| entry.action.clone());
        action.map_or(Outcome::Stay, Outcome::Run)
    }

    /// Does what somebody did.
    pub fn update(&mut self, event: Event) -> Outcome<Action> {
        match event {
            Event::Typed(text) => {
                self.typed = text;
                self.find();
            }
            Event::Step(by) => self.step(by),
            Event::Page(by) => {
                let size = isize::try_from(self.size()).unwrap_or(isize::MAX);
                self.step(by.saturating_mul(size));
            }
            Event::Turn(by) => {
                self.first = self.first.saturating_add_signed(by).min(self.farthest());
            }
            Event::Take => {
                self.unchosen = self.chosen.is_none();
                return self.chosen.map_or(Outcome::Stay, |at| self.run(at));
            }
            Event::Pick(at) => return self.run(at),
            Event::Room(entries) => {
                self.room = entries.max(1);
                self.first = self.first.min(self.farthest());
                self.reveal();
            }
            Event::Close => return Outcome::Close,
        }
        Outcome::Stay
    }
}

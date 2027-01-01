//! What a choice of signs knows.

use crate::list::{Chosen, Group, Lines};
use crate::search::{Query, folded};

/// A sign to choose: an emoji, a symbol, or several letters that stand for one thing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sign {
    sign: String,
    name: String,
    keywords: String,
    variants: Vec<String>,
}

impl Sign {
    /// The sign, and its name in the language of the program.
    pub fn new(sign: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            sign: sign.into(),
            name: name.into(),
            keywords: String::new(),
            variants: Vec::new(),
        }
    }

    /// Words that find it and do not show: what others call it, or its name in another language.
    #[must_use]
    pub fn keywords(mut self, words: impl Into<String>) -> Self {
        self.keywords = words.into();
        self
    }

    /// The same sign in other ways, such as the tones of the skin, in the same order for all signs that
    /// have them. [`Picker::variant`] says which one shows. All of them have the name of the sign: for a
    /// screen reader, in the hint and in the line below the signs.
    #[must_use]
    pub fn variants<S: Into<String>>(mut self, variants: impl IntoIterator<Item = S>) -> Self {
        self.variants = variants.into_iter().map(Into::into).collect();
        self
    }

    fn text(&self) -> String {
        let Self { name, keywords, .. } = self;
        folded(&format!("{name} {keywords}"))
    }

    /// In this way, or as it is where it has none.
    fn way(&self, variant: usize) -> &str {
        let way = variant.checked_sub(1).and_then(|at| self.variants.get(at));
        way.unwrap_or(&self.sign)
    }

    fn is(&self, sign: &str) -> bool {
        self.sign == sign || self.variants.iter().any(|one| one == sign)
    }
}

/// What somebody did with the signs. The program gives it to [`Picker::update`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
    /// The text of the field is this now.
    Typed(String),
    /// So many signs on, or back when it is below 0. It ends at the first and the last one.
    Step(isize),
    /// So many lines down, or up when it is below 0, with so many signs in a line. A group begins a line of
    /// its own.
    Line {
        /// How many lines.
        by: isize,
        /// How many signs stand beside each other.
        columns: usize,
    },
    /// The first sign.
    First,
    /// The last one.
    Last,
    /// Enter.
    Take,
    /// A click on a sign, by its number among those that show.
    Pick(usize),
}

/// One that shows: whether it is not one of those used last, and its number among all signs or among those
/// used last. That of one used last is another one when these change, see [`Picker::set_recent`].
pub(super) type Key = (bool, usize);

/// The signs, what was typed and where the keyboard is. The program makes it when it opens the choice.
///
/// A sign is found when each word that was typed stands in its name or its keywords. The found ones keep
/// their order and their groups. Whoever types looks for one of all, so those that were used last do not
/// show then.
///
/// The groups of a picker stay as they are. For other ones make a new one. Nothing is typed in that: give it
/// [`Event::Typed`] with the text of the old one to keep it.
#[derive(Debug, Clone, Default)]
pub struct Picker {
    signs: Vec<Sign>,
    /// What each of them is found by.
    texts: Vec<String>,
    /// The groups in their order, by the signs in them.
    named: Vec<(String, Group)>,
    /// The heading above those that were used last, and each with the way it was used.
    recent: (String, Vec<(usize, String)>),
    variant: usize,
    typed: String,
    pub(super) shown: Vec<Key>,
    /// The groups that show: which signs of the shown ones, and which group of all it is. Without a number
    /// it is that of those used last.
    pub(super) groups: Vec<Group>,
    heads: Vec<Option<usize>>,
    pub(super) chosen: Chosen<Key>,
}

impl Picker {
    /// With these groups, each with its name and its signs.
    pub fn new(groups: impl IntoIterator<Item = (String, Vec<Sign>)>) -> Self {
        let (mut signs, mut named) = (Vec::new(), Vec::new());
        for (name, mut group) in groups {
            let (start, len) = (signs.len(), group.len());
            named.push((name, Group { start, len }));
            signs.append(&mut group);
        }
        let mut picker = Self {
            texts: signs.iter().map(Sign::text).collect(),
            signs,
            named,
            ..Self::default()
        };
        picker.find();
        picker
    }

    /// These stand first, below this heading and in this order: what was used last, as
    /// [`update`](Self::update) gave it. The program keeps and saves them. One that is in no group is passed
    /// over.
    #[must_use]
    pub fn recent<S: AsRef<str>>(
        mut self,
        heading: impl Into<String>,
        signs: impl IntoIterator<Item = S>,
    ) -> Self {
        self.set_recent(heading, signs);
        self
    }

    /// The same while it shows, for one that stays in the page. The keyboard stays on its sign.
    ///
    /// Call it when the person is done, such as with the next search, and not after each sign: the signs
    /// move, and the second of two quick clicks would take another one.
    pub fn set_recent<S: AsRef<str>>(
        &mut self,
        heading: impl Into<String>,
        signs: impl IntoIterator<Item = S>,
    ) {
        let on = self.on().map(str::to_owned);
        let mut last: Vec<(usize, String)> = Vec::new();
        for sign in signs {
            let sign = sign.as_ref();
            let known = self.signs.iter().position(|one| one.is(sign));
            if let Some(at) = known.filter(|_| last.iter().all(|(_, one)| one != sign)) {
                last.push((at, sign.to_owned()));
            }
        }
        self.recent = (heading.into(), last);
        let cursor = self.chosen.cursor().copied();
        self.show();
        if let (Some((false, _)), Some(on)) = (cursor, on) {
            // One of those used last has another place among them now, or none any more.
            let now = self.recent.1.iter().position(|(_, sign)| *sign == on);
            self.chosen = now.map_or_else(Chosen::default, |at| Chosen::one((false, at)));
        }
    }

    /// Which of the [`variants`](Sign::variants) shows, counted from 1, and 0 for the sign itself. A sign
    /// without so many shows itself. Those used last keep the way they were used in.
    #[must_use]
    pub fn variant(mut self, variant: usize) -> Self {
        self.set_variant(variant);
        self
    }

    /// The same while it shows, for a control of the program beside the signs.
    pub fn set_variant(&mut self, variant: usize) {
        self.variant = variant;
    }

    /// What was typed.
    pub fn typed(&self) -> &str {
        &self.typed
    }

    /// The signs that show, in their order, first those used last.
    pub fn found(&self) -> impl ExactSizeIterator<Item = &str> {
        self.shown.iter().map(|key| self.sign(*key))
    }

    /// The sign that the keyboard is on.
    pub fn on(&self) -> Option<&str> {
        self.chosen.cursor().map(|key| self.sign(*key))
    }

    /// The name of that sign.
    pub fn name(&self) -> Option<&str> {
        self.chosen.cursor().map(|key| self.name_of(*key))
    }

    pub(super) fn sign(&self, (all, at): Key) -> &str {
        if all {
            self.signs[at].way(self.variant)
        } else {
            &self.recent.1[at].1
        }
    }

    pub(super) fn name_of(&self, (all, at): Key) -> &str {
        let at = if all { at } else { self.recent.1[at].0 };
        &self.signs[at].name
    }

    /// The heading of a group that shows.
    pub(super) fn heading(&self, group: usize) -> &str {
        match self.heads.get(group) {
            Some(Some(at)) => &self.named[*at].0,
            _ => &self.recent.0,
        }
    }

    /// Finds what shows. Without anything typed all signs do.
    fn show(&mut self) {
        let query = Query::new(&self.typed);
        self.shown.clear();
        self.groups.clear();
        self.heads.clear();
        let recent = if query.is_none() {
            self.recent.1.len()
        } else {
            0
        };
        self.shown.extend((0..recent).map(|at| (false, at)));
        if recent > 0 {
            let (start, len) = (0, recent);
            self.groups.push(Group { start, len });
            self.heads.push(None);
        }
        for (number, (_, group)) in self.named.iter().enumerate() {
            let start = self.shown.len();
            let signs = group.start..group.start + group.len;
            let found = signs.filter(|at| {
                let query = query.as_ref();
                query.is_none_or(|query| query.finds_in(&self.texts[*at]))
            });
            self.shown.extend(found.map(|at| (true, at)));
            let len = self.shown.len() - start;
            if len > 0 {
                self.groups.push(Group { start, len });
                self.heads.push(Some(number));
            }
        }
    }

    /// The same after typing: the first one that was found has the keyboard. Without anything typed none
    /// has it, so that nobody takes one with the Enter that opened the choice.
    fn find(&mut self) {
        self.show();
        let first = self.shown.first().filter(|_| !self.typed.trim().is_empty());
        self.chosen = first.map_or_else(Chosen::default, |key| Chosen::one(*key));
    }

    /// Where the keyboard is among those that show.
    pub(super) fn at(&self) -> Option<usize> {
        let cursor = self.chosen.cursor()?;
        self.shown.binary_search(cursor).ok()
    }

    fn go(&mut self, to: usize) {
        let last = self.shown.len().saturating_sub(1);
        if let Some(key) = self.shown.get(to.min(last)) {
            self.chosen = Chosen::one(*key);
        }
    }

    /// The first sign, or the last one when it goes back, while none has the keyboard.
    fn begin(&mut self, by: isize) {
        self.go(if by < 0 { usize::MAX } else { 0 });
    }

    fn taken(&self, at: usize) -> Option<String> {
        self.shown.get(at).map(|key| self.sign(*key).to_owned())
    }

    /// Does what somebody did. It gives the sign that was chosen.
    pub fn update(&mut self, event: Event) -> Option<String> {
        match event {
            Event::Typed(text) => {
                self.typed = text;
                self.find();
            }
            Event::Step(by) => match self.at() {
                Some(at) => self.go(at.saturating_add_signed(by)),
                None => self.begin(by),
            },
            Event::Line { by, columns } => match self.at() {
                Some(at) => {
                    let columns = columns.max(1);
                    let lines = Lines::of(&self.groups, columns);
                    let lines = Lines {
                        tiles: &self.groups,
                        lines: &lines,
                        columns,
                    };
                    let (line, column) = lines.place(at);
                    let to = line.saturating_add_signed(by).min(lines.count() - 1);
                    if to != line {
                        self.go(lines.beside(to, column));
                    }
                }
                None => self.begin(by),
            },
            Event::First => self.go(0),
            Event::Last => self.go(usize::MAX),
            Event::Take => return self.at().and_then(|at| self.taken(at)),
            Event::Pick(at) => return self.taken(at),
        }
        None
    }
}

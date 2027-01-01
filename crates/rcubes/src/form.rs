//! A form that says what is wrong at the right moment.
//!
//! The program keeps its data and one [`Form`] beside it, and writes its rules as one function: for
//! each field its key and what is wrong with it now. A rule sees all of the data, so it may be about
//! several fields. Everything else follows:
//!
//! - What is wrong is said when somebody leaves the field or sends the form, not with the first
//!   letter, and it goes as soon as the value is right.
//! - [`Form::submit`] names the first field with a fault, and [`Form::jump`] leads there, also when it
//!   is scrolled out of sight.
//! - [`Form::is_changed`] tells whether something would be lost, for a
//!   [`question`](crate::layout::question) before that.
//! - What only a slow check can tell, such as whether a name is taken, goes through [`Form::ask`] and
//!   [`Form::answer`].
//!
//! ```
//! # use rcubes::form::{Form, Submit};
//! #[derive(Clone, PartialEq, Default)]
//! struct Account {
//!     name: String,
//!     password: String,
//!     again: String,
//! }
//!
//! #[derive(Clone, PartialEq, Eq, Hash, Debug)]
//! enum Key {
//!     Name,
//!     Again,
//! }
//!
//! fn rules(account: &Account) -> [(Key, Option<&'static str>); 2] {
//!     let differs = account.password != account.again;
//!     [
//!         (Key::Name, account.name.is_empty().then_some("Enter a name.")),
//!         (Key::Again, differs.then_some("This is another password.")),
//!     ]
//! }
//!
//! let mut account = Account::default();
//! let mut form = Form::new(account.clone());
//! assert_eq!(form.error(&Key::Name), None, "nobody was there yet");
//! assert_eq!(form.submit(rules(&account)), Submit::Wrong(Key::Name));
//! assert_eq!(form.error(&Key::Name), Some("Enter a name."));
//!
//! account.name = "Ada".to_owned();
//! form.changed(&Key::Name, rules(&account));
//! assert_eq!(form.error(&Key::Name), None);
//! assert_eq!(form.submit(rules(&account)), Submit::Ready);
//! ```

mod part;
#[cfg(test)]
mod tests;

pub use part::Part;
pub(crate) use part::tells_error;

use std::hash::Hash;

use iced_core::widget::Id;
use iced_core::window;
use iced_runtime::Task;

use crate::{Element, focus};

/// What a form knows beside its data: which fields somebody has left, what is wrong, and what the
/// data were when they were saved. The program keeps it.
///
/// The rules are given with each step, as pairs of a key and what is wrong there or `None`. Their
/// order is that of the fields in the view. Of several with the same key the first that finds
/// something counts.
#[derive(Debug, Clone)]
pub struct Form<Key, Data> {
    /// So two forms with the same keys can stand in one window.
    id: Id,
    saved: Data,
    /// All keys, in the order of the form.
    order: Vec<Key>,
    /// What the rules found last.
    found: Vec<(Key, String)>,
    /// Where somebody was.
    left: Vec<Key>,
    /// Where it is said.
    shown: Vec<Key>,
    /// What the program found out in another way. It holds until the value changes.
    told: Vec<(Key, String)>,
    asked: Vec<Asked<Key>>,
    /// Of the last question.
    number: u64,
    /// Somebody sent it while a check was running.
    waits: bool,
}

/// What comes of [`Form::submit`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Submit<Key> {
    /// Nothing is wrong. The program does it.
    Ready,
    /// The first field with a fault, for [`Form::jump`]. By now it is said at all of them.
    Wrong(Key),
    /// Nothing is wrong so far, and a check is still running. [`Form::answer`] says when to submit
    /// again.
    Waits,
}

/// A question that [`Form::ask`] has noted. It goes with the slow check and comes back with its
/// answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked<Key> {
    key: Key,
    number: u64,
}

impl<Key> Asked<Key> {
    /// Which field it is about.
    pub fn key(&self) -> &Key {
        &self.key
    }
}

impl<Key: Clone + PartialEq, Data> Form<Key, Data> {
    /// A form in which nobody was yet. `saved` is what the data are now, for
    /// [`is_changed`](Self::is_changed).
    pub fn new(saved: Data) -> Self {
        Self {
            id: Id::unique(),
            saved,
            order: Vec::new(),
            found: Vec::new(),
            left: Vec::new(),
            shown: Vec::new(),
            told: Vec::new(),
            asked: Vec::new(),
            number: 0,
            waits: false,
        }
    }

    /// Begins again with these data as the saved ones: after saving, and after throwing changes away.
    /// Answers that are still to come no longer count.
    pub fn begin(&mut self, saved: Data) {
        *self = Self {
            id: self.id.clone(),
            // An answer from before must not fit a new question.
            number: self.number,
            ..Self::new(saved)
        };
    }

    /// The data as they were saved, to go back to them.
    pub fn saved(&self) -> &Data {
        &self.saved
    }

    /// Whether the data are others than the saved ones.
    pub fn is_changed(&self, now: &Data) -> bool
    where
        Data: PartialEq,
    {
        self.saved != *now
    }

    /// The value of a field is another one now. What was said there goes if it is right, and nothing
    /// new is said. An answer that is still to come was about the old value and does not count.
    pub fn changed<W: Into<String>>(
        &mut self,
        key: &Key,
        rules: impl IntoIterator<Item = (Key, Option<W>)>,
    ) {
        self.take_back(key);
        self.asked.retain(|asked| asked.key != *key);
        self.waits = false;
        self.check(rules);
    }

    /// Somebody has left this field, see [`part`](Self::part). Now it is said what is wrong there, and
    /// at each field that somebody has left before.
    pub fn left<W: Into<String>>(
        &mut self,
        key: &Key,
        rules: impl IntoIterator<Item = (Key, Option<W>)>,
    ) {
        self.check(rules);
        if !self.left.contains(key) {
            self.left.push(key.clone());
        }
        self.say();
    }

    /// Somebody wants to send it. Now all that is wrong is said.
    #[must_use]
    pub fn submit<W: Into<String>>(
        &mut self,
        rules: impl IntoIterator<Item = (Key, Option<W>)>,
    ) -> Submit<Key> {
        self.check(rules);
        self.left.clone_from(&self.order);
        self.say();
        self.waits = false;
        let mut keys = self
            .order
            .iter()
            .chain(self.told.iter().map(|(key, _)| key));
        if let Some(key) = keys.find(|key| self.error(key).is_some()) {
            return Submit::Wrong(key.clone());
        }
        if self.asked.is_empty() {
            Submit::Ready
        } else {
            self.waits = true;
            Submit::Waits
        }
    }

    /// Notes that the program looks up something about this field that takes a while, such as whether
    /// a name is taken. A question before about the same field no longer counts.
    #[must_use]
    pub fn ask(&mut self, key: &Key) -> Asked<Key> {
        self.number += 1;
        let asked = Asked {
            key: key.clone(),
            number: self.number,
        };
        self.asked.retain(|asked| asked.key != *key);
        self.asked.push(asked.clone());
        asked
    }

    /// Whether an answer about this field is still to come.
    pub fn is_asked(&self, key: &Key) -> bool {
        self.asked.iter().any(|asked| asked.key == *key)
    }

    /// The answer: what is wrong, or `None`. It is said at once, in place of an answer before or of what
    /// [`tell`](Self::tell) has said there. When the value has changed since the question, nothing happens.
    ///
    /// Says whether a [`submit`](Self::submit) has waited for it. Then the program submits again.
    #[must_use]
    pub fn answer(&mut self, asked: &Asked<Key>, wrong: Option<impl Into<String>>) -> bool {
        let Some(at) = self.asked.iter().position(|one| one == asked) else {
            return false;
        };
        self.asked.remove(at);
        match wrong {
            Some(words) => self.tell(&asked.key, words),
            None => self.take_back(&asked.key),
        }
        self.asked.is_empty() && std::mem::take(&mut self.waits)
    }

    /// Says what is wrong with a field that no rule can know, such as what came back from saving. It
    /// holds until the value changes, [`take_back`](Self::take_back) is called or an
    /// [`answer`](Self::answer) comes.
    pub fn tell(&mut self, key: &Key, words: impl Into<String>) {
        self.take_back(key);
        self.told.push((key.clone(), words.into()));
    }

    /// What [`tell`](Self::tell) or an [`answer`](Self::answer) has said at this field no longer holds, such
    /// as that a server could not be reached. What a rule has found stays.
    pub fn take_back(&mut self, key: &Key) {
        self.told.retain(|(told, _)| told != key);
    }

    /// What is to be said at this field now, for [`Field::error`](crate::input::Field::error).
    pub fn error(&self, key: &Key) -> Option<&str> {
        let of = |all: &[(Key, String)]| all.iter().position(|(one, _)| one == key);
        let found = of(&self.found).filter(|_| self.shown.contains(key));
        let found = found.map(|at| &self.found[at]);
        let words = found.or_else(|| of(&self.told).map(|at| &self.told[at]));
        words.map(|(_, words)| words.as_str())
    }

    fn check<W: Into<String>>(&mut self, rules: impl IntoIterator<Item = (Key, Option<W>)>) {
        self.order.clear();
        self.found.clear();
        for (key, wrong) in rules {
            if let Some(words) = wrong {
                self.found.push((key.clone(), words.into()));
            }
            self.order.push(key);
        }
        let found = &self.found;
        self.shown
            .retain(|key| found.iter().any(|(one, _)| one == key));
    }

    /// Says what is wrong wherever somebody was.
    fn say(&mut self) {
        let wrong = self.found.iter().map(|(key, _)| key);
        let shown = wrong.filter(|key| self.left.contains(key));
        self.shown = shown.cloned().collect();
    }
}

impl<Key: Clone + PartialEq + Hash, Data> Form<Key, Data> {
    /// Goes round the control of a field and sends `on_left` when the keyboard leaves it, with Tab, a
    /// letter or a click elsewhere. [`jump`](Self::jump) finds the control by it.
    ///
    /// A [`Field`](crate::input::Field) shows itself what is wrong, with
    /// `.error(form.error(&key))`. For a control that cannot there is [`Part::says_error`].
    pub fn part<'a, Message, R>(
        &self,
        key: &Key,
        control: impl Into<Element<'a, Message, R>>,
        on_left: Message,
    ) -> Part<'a, Message, R> {
        let error = self.error(key).map(str::to_owned);
        Part::new(self.name(key), control.into(), on_left, error)
    }

    /// Gives the keyboard to the control of this field, and scrolls until all of its
    /// [`part`](Self::part) is in sight. A control that is disabled does not get it.
    ///
    /// The same form in two windows needs [`jump_in`](Self::jump_in).
    pub fn jump<T: Send + 'static>(&self, key: &Key) -> Task<T> {
        iced_runtime::task::widget(focus::lead(self.name(key)))
    }

    /// The same in one window, see [`focus::within`].
    pub fn jump_in<T: Send + 'static>(&self, window: window::Id, key: &Key) -> Task<T> {
        focus::within(window, focus::lead(self.name(key)))
    }

    fn name(&self, key: &Key) -> u64 {
        focus::key((&self.id, key))
    }
}

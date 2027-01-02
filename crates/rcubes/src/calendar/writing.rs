//! A title written into the calendar itself: of a new event, over the hours or days that are chosen,
//! or of one that is there. One line, written at its end; the arrows do not go through it.

use iced_core::Shell;
use iced_core::keyboard::{Key as Pressed, Modifiers, key::Named};

use super::entry::Slot;
use super::scene::Hit;
use super::widget::{Frame, State};
use super::{Chosen, Event};
use crate::focus::writes;

/// The most letters of a title.
const MOST: usize = 500;

pub(super) enum Writing<Key> {
    /// A new one.
    New { slot: Slot, text: String },
    /// Another one for this event.
    Name { key: Key, text: String, was: String },
}

/// What a key writes, without spaces alone and signs that nobody sees.
fn letters<'a>(key: &'a Pressed, text: Option<&'a str>, modifiers: Modifiers) -> Option<&'a str> {
    let words = match key {
        Pressed::Character(letter) => text.unwrap_or(letter.as_str()),
        Pressed::Named(Named::Space) => text.unwrap_or(" "),
        _ => return None,
    };
    let seen = !words.is_empty() && !words.chars().any(char::is_control);
    (seen && writes(modifiers)).then_some(words)
}

fn append(line: &mut String, words: &str) {
    if line.chars().count() + words.chars().count() <= MOST {
        line.push_str(words);
    }
}

impl<Key: Clone + Eq + 'static, Message, R> Frame<'_, Key, Message, R> {
    /// The first letter of a title: the box comes into what is chosen, or a month asks for the window
    /// of the event.
    pub(super) fn begin(
        &self,
        state: &mut State<Key>,
        key: &Pressed,
        text: Option<&str>,
        modifiers: Modifiers,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let words = letters(key, text, modifiers).filter(|words| !words.trim().is_empty());
        let (Some(words), Some(slot)) = (words, self.chosen_slot(state)) else {
            return false;
        };
        let text = words.to_owned();
        if state.view.has_hours() {
            state.writing = Some(Writing::New { slot, text });
        } else {
            self.say(shell, Event::New { slot, title: text });
        }
        true
    }

    /// The title of the chosen event is to be another one.
    pub(super) fn rename(&self, state: &mut State<Key>, shell: &mut Shell<'_, Message>) -> bool {
        let Some(key) = state.chosen.events().first().cloned() else {
            return false;
        };
        let Some(entry) = self.entry(&key) else {
            return false;
        };
        if entry.locked {
            self.say(shell, Event::Locked(key));
            return true;
        }
        self.choose(state, Chosen::Events(vec![key.clone()]), shell);
        if self.is_led() {
            self.say(shell, Event::Title(key));
            return true;
        }
        state.writing = Some(Writing::Name {
            key,
            text: entry.title.clone(),
            was: entry.title.clone(),
        });
        true
    }

    /// Ends the writing and says what came of it, if anything did.
    pub(super) fn finish(&self, state: &mut State<Key>, shell: &mut Shell<'_, Message>) {
        if self.is_led() {
            // The program has the text, and ends it.
            if state.writing.is_some() {
                self.say(shell, Event::Leave);
            }
            return;
        }
        match state.writing.take() {
            Some(Writing::New { slot, text }) => {
                let title = text.trim().to_owned();
                if !title.is_empty() {
                    self.say(shell, Event::Create { slot, title });
                }
            }
            Some(Writing::Name { key, text, was }) => {
                let title = text.trim().to_owned();
                if !title.is_empty() && title != was {
                    self.say(shell, Event::Rename { key, title });
                }
            }
            None => {}
        }
    }

    /// A key while somebody writes. All of them are for the title.
    pub(super) fn write(
        &self,
        state: &mut State<Key>,
        key: &Pressed,
        text: Option<&str>,
        modifiers: Modifiers,
        shell: &mut Shell<'_, Message>,
    ) {
        let command = modifiers.command() && !modifiers.alt();
        let letter =
            |one: &str| matches!(key, Pressed::Character(c) if c.eq_ignore_ascii_case(one));
        let line = match &mut state.writing {
            Some(Writing::New { text, .. } | Writing::Name { text, .. }) => text,
            None => return,
        };
        match key {
            Pressed::Named(Named::Enter) if !command && !modifiers.alt() => {
                self.finish(state, shell);
            }
            Pressed::Named(Named::Escape) => state.writing = None,
            // What was written goes, as in a text field.
            _ if command && letter("z") => state.writing = None,
            Pressed::Named(Named::Backspace) => {
                line.pop();
            }
            _ => {
                if let Some(words) = letters(key, text, modifiers) {
                    append(line, words);
                }
            }
        }
    }

    /// Whether a press belongs to the box that somebody writes in.
    pub(super) fn is_written_at(&self, state: &State<Key>, hit: &Hit) -> bool {
        match &state.writing {
            Some(Writing::New { slot, .. }) => super::drag::inside(Some(*slot), hit),
            Some(Writing::Name { key, .. }) => {
                let shown = self.shown(state);
                let on = hit.spot.event().and_then(|at| shown.get(at));
                on.is_some_and(|entry| entry.key == *key)
            }
            None => false,
        }
    }
}

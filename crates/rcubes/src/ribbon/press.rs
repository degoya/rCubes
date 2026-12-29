//! The keys of a ribbon in the hands of the program.

use iced_core::Event as Any;
use iced_core::keyboard::{self, Key, key::Named};

use super::Ribbon;
use super::command::Opens;
use super::face::{Act, say};
use super::letters::table;
use super::state::Change;
use crate::focus::Alone;
use crate::look;

/// What a key does with a ribbon, from [`Ribbon::press`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Pressed<Message> {
    /// What the ribbon would send, in this order. Each [`Event`](super::Event) goes into the state that the
    /// one before it left.
    pub messages: Vec<Message>,
    /// Nobody else should get the key.
    pub takes: bool,
}

/// Whether Escape went down just now, and is not only held.
pub(super) fn escape(event: &Any) -> Option<bool> {
    match event {
        Any::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Escape),
            modifiers,
            repeat,
            ..
        }) if modifiers.is_empty() => Some(!repeat),
        _ => None,
    }
}

impl<T: Clone + PartialEq, Message: Clone, R> Ribbon<'_, T, Message, R> {
    /// What this key does, for a program that asks at a place of its own among all that hears keys, and for
    /// tests without a window. It needs no more than the ribbon as the program makes it for its view, with
    /// [`led`](Self::led), and changes nothing: the program takes the messages as if they came from the view.
    ///
    /// Alt, F10 and the letters lead through the ribbon. Escape goes one step back: the letters, the menu, the
    /// list, and then a ribbon that is back [for now](super::State::is_peeking). All other keys are for the
    /// menu while one is open, and it takes them in the view.
    pub fn press(&self, event: &keyboard::Event) -> Pressed<Message> {
        let look = self.look.clone().unwrap_or_else(look::Ribbon::usual);
        let state = &self.state;
        let mut alone = Alone {
            alt: state.alt,
            covered: self.covered,
        };
        let table = table(self, &look);
        let event = Any::Keyboard(event.clone());
        // An open menu has all keys for itself, the panel of the program has not.
        let opened = self.opened().filter(|command| command.typing.is_none());
        let is_menu = opened.is_some_and(|one| matches!(one.opens, Some(Opens::Menu { .. })));
        let (mut acts, mut takes) = if is_menu {
            alone.alt = false;
            (Vec::new(), false)
        } else {
            let does = table.hears(&event, &state.tips, &mut alone, look.keeps_alt);
            (does.acts, does.takes)
        };
        if alone.alt != state.alt {
            acts.push(Act::Change(Change::Alt(alone.alt)));
        }
        if let Some(is_first) = escape(&event).filter(|_| !takes) {
            let back = if state.menu.is_some() {
                Some(Change::Menu(None))
            } else if state.more {
                Some(Change::More(false))
            } else {
                state.is_peeking().then_some(Change::Peek(false))
            };
            takes = back.is_some();
            // One that is held goes only one step.
            acts.extend(back.filter(|_| is_first).map(Act::Change));
        }
        let mut messages = Vec::new();
        for act in acts {
            say(act, state.is_open(), &*self.on_event, &mut |message| {
                messages.push(message);
            });
        }
        Pressed { messages, takes }
    }
}

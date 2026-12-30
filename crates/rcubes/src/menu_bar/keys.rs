//! The keys that lead into a menu bar, and through its titles.

use iced_core::keyboard::{self, Key, Location, Modifiers, key::Named};
use iced_core::{Event, Shell, mouse, window};

use super::{Lead, State, Title};
use crate::float::is_press;
use crate::focus::{Alone, Leaves, held, is_for_letters, is_written, meant};

/// What the bar knows of the keys between two views. The keys of a fast hand come together, before the view
/// shows what the first of them did.
#[derive(Default)]
pub(super) struct Ear {
    pub alone: Alone,
    pub leaves: Leaves,
    /// The same with what comes now and the bar has not heard yet.
    ahead: Alone,
    /// What comes now is for the menu that opens.
    pub holds: bool,
    /// That is what came.
    pub waits: Vec<Event>,
}

/// The title that one of these letters leads to.
pub(super) fn title<M>(
    titles: &[Title<M>],
    letters: impl IntoIterator<Item = char>,
) -> Option<usize> {
    let mut letters = letters.into_iter();
    letters.find_map(|letter| {
        let mut all = titles.iter();
        all.position(|title| title.label.letter == Some(letter))
    })
}

/// Where an event leads while nobody uses the bar.
fn leads<M>(
    event: &Event,
    alone: &mut Alone,
    Leaves(owned): &Leaves,
    (titles, lead): (&[Title<M>], Lead),
) -> Option<State> {
    let first = State(Some((0, false)));
    // A ribbon has Alt alone and F10.
    let is_own = !alone.covered && owned.is_none() && lead == Lead::All;
    match event {
        Event::Window(window::Event::Unfocused)
        | Event::Mouse(mouse::Event::WheelScrolled { .. }) => alone.alt = false,
        event if is_press(event) => alone.alt = false,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Alt),
            modifiers,
            repeat,
            ..
        }) => {
            if !repeat {
                alone.alt = is_own && (*modifiers - Modifiers::ALT).is_empty();
            }
        }
        Event::Keyboard(keyboard::Event::KeyReleased {
            key: Key::Named(Named::Alt),
            ..
        }) => return (std::mem::take(&mut alone.alt) && is_own).then_some(first),
        // With Alt and the number pad Windows writes special characters.
        Event::Keyboard(keyboard::Event::KeyPressed {
            location: Location::Numpad,
            ..
        }) => alone.alt = false,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            repeat: false,
            ..
        }) => {
            alone.alt = false;
            if *key == Key::Named(Named::F10) && modifiers.is_empty() {
                return is_own.then_some(first);
            }
            if held(*modifiers) && !alone.covered && lead != Lead::Pointer {
                let owned = owned.as_deref().unwrap_or(&[]);
                let letters = meant(key, *physical_key).filter(|letter| !owned.contains(letter));
                return title(titles, letters).map(|at| State(Some((at, true))));
            }
        }
        _ => {}
    }
    None
}

impl Ear {
    /// Before the events of a frame come.
    pub fn look_ahead(&mut self) {
        self.ahead = self.alone;
    }

    /// Where an event leads.
    pub fn hears<M>(&mut self, event: &Event, titles: (&[Title<M>], Lead)) -> Option<State> {
        leads(event, &mut self.alone, &self.leaves, titles)
    }

    /// Keeps a key for the menu that opens. Says whether nobody else gets it.
    pub fn keep(&mut self, event: &Event) -> bool {
        let keeps = is_for_letters(event);
        if keeps {
            self.waits.push(event.clone());
        }
        keeps
    }

    /// Hears an event above everything while nobody uses the bar. What comes at once after the key that leads
    /// there is for the bar and not for a field.
    pub fn listens<M>(
        &mut self,
        event: &Event,
        titles: (&[Title<M>], Lead),
        shell: &mut Shell<'_, impl Sized>,
    ) {
        if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            // The menu did not come.
            self.holds = false;
            self.waits.clear();
        }
        if let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event
            && *key != Key::Named(Named::Alt)
            && !self.holds
        {
            // What lies above may take it, and then Alt was not alone.
            self.alone.alt = false;
        }
        if shell.is_event_captured() {
            self.ahead.alt = false;
        } else if self.holds {
            if self.keep(event) {
                shell.capture_event();
            }
        } else if leads(event, &mut self.ahead, &self.leaves, titles).is_some() {
            self.holds = true;
            shell.request_redraw();
        }
    }
}

/// What an event does while the bar has the keys.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Does {
    /// It is for the open menu, or for nobody.
    Passes,
    /// Nobody else gets it.
    Nothing,
    /// The bar gives the keys back.
    Leave,
    /// To the title beside this one, back when it is true.
    Goes(bool),
    /// To the last title when it is true, else to the first.
    Ends(bool),
    /// The menu of the title opens.
    Opens,
    /// The title with one of these letters opens.
    Letters(Vec<char>),
}

pub(super) fn while_active(event: &Event, alone: &mut Alone, is_open: bool, lead: Lead) -> Does {
    match event {
        event if is_written(event) => Does::Nothing,
        Event::Keyboard(keyboard::Event::KeyReleased {
            key: Key::Named(Named::Alt),
            ..
        }) if std::mem::take(&mut alone.alt) => Does::Leave,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            repeat,
            ..
        }) => {
            let once = |does| if *repeat { Does::Nothing } else { does };
            let was_alone = std::mem::take(&mut alone.alt);
            match key {
                Key::Named(Named::Alt) => {
                    alone.alt = if *repeat {
                        was_alone
                    } else {
                        lead == Lead::All && (*modifiers - Modifiers::ALT).is_empty()
                    };
                    Does::Nothing
                }
                Key::Named(Named::F10) if modifiers.is_empty() => once(Does::Leave),
                Key::Named(Named::ArrowLeft) => Does::Goes(true),
                Key::Named(Named::ArrowRight) => Does::Goes(false),
                Key::Character(_) if held(*modifiers) && lead != Lead::All => {
                    once(Does::Letters(meant(key, *physical_key).collect()))
                }
                _ if is_open => Does::Passes,
                Key::Named(Named::Escape | Named::Tab) => once(Does::Leave),
                Key::Named(Named::Home) => Does::Ends(false),
                Key::Named(Named::End) => Does::Ends(true),
                Key::Named(Named::ArrowDown | Named::ArrowUp | Named::Enter | Named::Space) => {
                    once(Does::Opens)
                }
                _ => once(Does::Letters(meant(key, *physical_key).collect())),
            }
        }
        event if is_press(event) => {
            alone.alt = false;
            Does::Passes
        }
        _ => Does::Passes,
    }
}

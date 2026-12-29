//! The keys that lead to the letters of a ribbon, and through them.

use iced_core::keyboard::key::{Code, Named, Physical};
use iced_core::keyboard::{self, Key, Location, Modifiers};
use iced_core::{
    Clipboard, Event, Layout, Overlay, Shell, Size, Theme, input_method, layout, mouse, renderer,
    window,
};

use super::Ribbon;
use super::command::Command;
use super::face::{Act, act};
use super::state::Change;
use super::tips::{Hit, Letters, find};
use crate::float::is_press;
use crate::focus::{Alone, held, small};
use crate::look;

/// All letters with what they lead to. `None` is for what is disabled.
pub(super) struct Table<T, Message> {
    /// Of the tabs with the command before them, then of what stands beside them and in the quick access
    /// bars.
    pub tabs: Vec<(String, Option<Act<T, Message>>)>,
    pub commands: Vec<(String, Option<Act<T, Message>>)>,
    /// The chosen tab.
    tab: T,
    /// Something of the program lies above it.
    pub covered: bool,
}

/// The letters of a ribbon.
pub(super) fn table<T: Clone, Message: Clone, R>(
    ribbon: &Ribbon<'_, T, Message, R>,
    look: &look::Ribbon,
) -> Table<T, Message> {
    let does = |command: &Command<'_, Message>| {
        let acts = command.letters_act && command.has_two_parts() && command.is_enabled();
        let press = command.on_press.clone();
        let does = match press {
            Some(message) if acts || look.letters_always && !command.is_enabled() => {
                Some(Act::Run(message))
            }
            _ => act(command),
        };
        (command.letters.clone(), does)
    };
    let tabs = ribbon.tabs.iter().map(|tab| {
        let to = Act::Change(Change::Tab(tab.key.clone()));
        (tab.letters.clone(), Some(to))
    });
    let quick = ribbon.quick.iter().flat_map(|quick| &quick.commands);
    let beside = ribbon.beside.iter().chain(quick);
    let groups = ribbon.groups.iter().flat_map(|group| &group.commands);
    Table {
        tabs: { ribbon.first.iter().map(does) }
            .chain(tabs)
            .chain(beside.map(does))
            .collect(),
        commands: groups.map(does).collect(),
        tab: ribbon.state.tab.clone(),
        covered: ribbon.covered,
    }
}

/// What a key does with the letters.
#[derive(Debug)]
pub(super) struct Does<T, Message> {
    pub acts: Vec<Act<T, Message>>,
    /// Nobody else gets it.
    pub takes: bool,
}

/// The digit of a key, also where the keyboard writes something else with it, as a French one does.
fn digit(place: Physical) -> Option<char> {
    let Physical::Code(code) = place else {
        return None;
    };
    Some(match code {
        Code::Digit0 | Code::Numpad0 => '0',
        Code::Digit1 | Code::Numpad1 => '1',
        Code::Digit2 | Code::Numpad2 => '2',
        Code::Digit3 | Code::Numpad3 => '3',
        Code::Digit4 | Code::Numpad4 => '4',
        Code::Digit5 | Code::Numpad5 => '5',
        Code::Digit6 | Code::Numpad6 => '6',
        Code::Digit7 | Code::Numpad7 => '7',
        Code::Digit8 | Code::Numpad8 => '8',
        Code::Digit9 | Code::Numpad9 => '9',
        _ => return None,
    })
}

/// An input method writes this. The empty one only ends what it showed before.
fn is_written(event: &Event) -> bool {
    match event {
        Event::InputMethod(input_method::Event::Preedit(text, _)) => !text.is_empty(),
        Event::InputMethod(input_method::Event::Commit(_)) => true,
        _ => false,
    }
}

/// What a key may mean: what it writes, what a Latin keyboard has there, and its digit.
fn meant(key: &Key, place: Physical) -> impl Iterator<Item = char> {
    let own = match key {
        Key::Character(text) => {
            let mut chars = text.chars();
            chars.next().filter(|_| chars.next().is_none())
        }
        _ => None,
    };
    let all = [own, key.to_latin(place), digit(place)]
        .into_iter()
        .flatten();
    all.filter(|letter| letter.is_alphanumeric())
        .filter_map(small)
}

impl<T, Message> Table<T, Message> {
    /// Whether anything has letters where these stand.
    pub fn has(&self, tips: &Letters) -> bool {
        let (all, typed) = match tips {
            Letters::Commands(typed) => (&self.commands, typed.as_str()),
            Letters::Off | Letters::Tabs => (&self.tabs, ""),
        };
        let mut all = all.iter();
        all.any(|(letters, _)| !letters.is_empty() && letters.starts_with(typed))
    }
}

impl<T: Clone, Message: Clone> Table<T, Message> {
    /// `keeps_alt` takes Alt with a letter that no tab has, too.
    pub fn hears(
        &self,
        event: &Event,
        tips: &Letters,
        alone: &mut Alone,
        keeps_alt: bool,
    ) -> Does<T, Message> {
        let go = |to| Does {
            acts: vec![Act::Change(Change::Tips(to))],
            takes: true,
        };
        let nothing = |takes| Does {
            acts: Vec::new(),
            takes,
        };
        // Without letters, and below something with the keys, nothing begins.
        let shows = tips.on() || self.has(&Letters::Tabs) && !alone.covered && !self.covered;
        match event {
            Event::Window(window::Event::Unfocused)
            | Event::Mouse(mouse::Event::WheelScrolled { .. }) => alone.alt = false,
            event if is_press(event) => {
                alone.alt = false;
                if tips.on() {
                    // The click itself does what it always does.
                    return Does {
                        takes: false,
                        ..go(Letters::Off)
                    };
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Alt),
                modifiers,
                repeat,
                ..
            }) => {
                // One that is held was not alone any more if something came after it.
                if !repeat {
                    alone.alt = shows && (*modifiers - Modifiers::ALT).is_empty();
                }
            }
            Event::Keyboard(keyboard::Event::KeyReleased {
                key: Key::Named(Named::Alt),
                ..
            }) if std::mem::take(&mut alone.alt) && shows => return go(tips.toggled()),
            // Neither what an input method writes goes into a field, nor what somebody deletes.
            event if tips.on() && is_written(event) => return nothing(true),
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Backspace | Named::Delete),
                ..
            }) if tips.on() => {
                alone.alt = false;
                return nothing(true);
            }
            // With Alt and the number pad Windows writes special characters.
            Event::Keyboard(keyboard::Event::KeyPressed {
                location: Location::Numpad,
                ..
            }) if !tips.on() => alone.alt = false,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                physical_key,
                modifiers,
                repeat,
                text,
                ..
            }) => {
                alone.alt = false;
                if *key == Key::Named(Named::F10) && modifiers.is_empty() && shows {
                    return if *repeat {
                        nothing(true)
                    } else {
                        go(tips.toggled())
                    };
                }
                if *key == Key::Named(Named::Escape) && tips.on() {
                    return if *repeat {
                        nothing(true)
                    } else {
                        go(tips.back())
                    };
                }
                let mut letters = meant(key, *physical_key).peekable();
                let is_meant = if tips.on() {
                    // Everything that a field would write. Ctrl and Alt together are AltGr.
                    let chord = modifiers.logo() || modifiers.control() && !modifiers.alt();
                    let text = text.as_deref().unwrap_or_default();
                    let writes = text.chars().any(|char| !char.is_control());
                    !chord && (writes || matches!(key, Key::Character(_)))
                } else {
                    shows && held(*modifiers) && letters.peek().is_some()
                };
                if !is_meant {
                    return nothing(false);
                }
                if *repeat {
                    return nothing(tips.on());
                }
                for letter in letters {
                    if let Some(does) = self.letter(letter, tips) {
                        return does;
                    }
                }
                if tips.on() {
                    return nothing(true);
                }
                if keeps_alt {
                    return go(Letters::Tabs);
                }
            }
            _ => {}
        }
        nothing(false)
    }

    /// Without a tab or a command that has it, it does nothing.
    fn letter(&self, letter: char, tips: &Letters) -> Option<Does<T, Message>> {
        let (table, typed) = match tips {
            Letters::Commands(typed) => (&self.commands, typed.as_str()),
            Letters::Off | Letters::Tabs => (&self.tabs, ""),
        };
        let typed: String = typed.chars().chain(letter.to_uppercase()).collect();
        let to = |tips| Act::Change(Change::Tips(tips));
        let acts = match find(&typed, table.iter().map(|(letters, _)| letters.as_str())) {
            Hit::None => return None,
            Hit::Partly if matches!(tips, Letters::Commands(_)) => {
                vec![to(Letters::Commands(typed))]
            }
            Hit::Partly => return None,
            Hit::Whole(at) => match table[at].1.clone() {
                Some(act @ Act::Change(Change::Tab(_))) => {
                    vec![act, to(Letters::Commands(String::new()))]
                }
                Some(act) => vec![act],
                None => vec![to(Letters::Off)],
            },
        };
        Some(Does { acts, takes: true })
    }
}

/// What a ribbon knows of the keys between two views. The keys of a fast hand come together, before the
/// view shows what the first of them did.
#[derive(Default)]
pub(super) struct Ear {
    /// Alt went down, and nothing else since.
    pub alone: Alone,
    /// The same with what comes now and the ribbon has not heard yet.
    ahead: Alone,
    /// The letters that the next view has, after what was heard since this one.
    reached: Option<Letters>,
    /// What comes now is for the letters of the next view.
    holds: bool,
    /// That is what came.
    waits: Vec<Event>,
}

impl Ear {
    /// The view was built anew.
    pub fn renew(&mut self) {
        (self.reached, self.holds) = (None, false);
    }

    /// Keeps it for the next view. Says whether nobody else gets it.
    fn keep(&mut self, event: &Event) -> bool {
        let is_key = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed { .. })
                | Event::Keyboard(keyboard::Event::KeyReleased {
                    key: Key::Named(Named::Alt),
                    ..
                })
        ) || is_written(event);
        if is_key || is_press(event) {
            self.waits.push(event.clone());
        }
        is_key
    }
}

impl<T: Clone + PartialEq, Message: Clone> Table<T, Message> {
    /// The same as [`hears`](Self::hears) while the letters show. It knows what came since the view.
    fn follows(&self, event: &Event, tips: &Letters, ear: &mut Ear) -> Does<T, Message> {
        if ear.holds {
            return Does {
                acts: Vec::new(),
                takes: ear.keep(event),
            };
        }
        let now = ear.reached.as_ref().unwrap_or(tips);
        let does = self.hears(event, now, &mut ear.alone, false);
        for act in &does.acts {
            match act {
                Act::Change(Change::Tips(tips)) => ear.reached = Some(tips.clone()),
                // Its commands come with the next view, and so does a menu.
                Act::Change(Change::Tab(tab)) => ear.holds = *tab != self.tab,
                Act::Change(_) => ear.holds = true,
                Act::Run(_) | Act::Keep(_) => ear.reached = Some(Letters::Off),
            }
        }
        does
    }
}

/// Lies above everything while the letters show, and gets each key first: a field that has the
/// keyboard must not write them.
pub(super) struct Keys<'b, T, Message> {
    pub table: &'b Table<T, Message>,
    pub tips: &'b Letters,
    pub ear: &'b mut Ear,
}

/// Listens while no letters show. What lies above may take the next key, and then Alt was not alone. And
/// what comes at once after the key that shows the letters is for them, not for a field.
pub(super) struct Watch<'b, T, Message> {
    table: &'b Table<T, Message>,
    ear: &'b mut Ear,
    keeps_alt: bool,
}

impl<'b, T, Message> Watch<'b, T, Message> {
    pub fn new(table: &'b Table<T, Message>, ear: &'b mut Ear, keeps_alt: bool) -> Self {
        ear.ahead = ear.alone;
        Self {
            table,
            ear,
            keeps_alt,
        }
    }
}

impl<T, Message, R> Overlay<Act<T, Message>, Theme, R> for Watch<'_, T, Message>
where
    T: Clone,
    Message: Clone,
    R: iced_core::Renderer,
{
    fn layout(&mut self, _: &R, _: Size) -> layout::Node {
        layout::Node::new(Size::ZERO)
    }

    fn update(
        &mut self,
        event: &Event,
        _: Layout<'_>,
        _: mouse::Cursor,
        _: &R,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Act<T, Message>>,
    ) {
        if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            // The letters did not come.
            self.ear.renew();
            self.ear.waits.clear();
        }
        if let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event
            && *key != Key::Named(Named::Alt)
            && !self.ear.holds
        {
            self.ear.alone.alt = false;
        }
        if shell.is_event_captured() {
            self.ear.ahead.alt = false;
        } else if self.ear.holds {
            if self.ear.keep(event) {
                shell.capture_event();
            }
        } else {
            let (table, off) = (self.table, Letters::Off);
            let does = table.hears(event, &off, &mut self.ear.ahead, self.keeps_alt);
            let shows = |act: &Act<T, Message>| match act {
                Act::Change(Change::Tips(tips)) => tips.on(),
                _ => false,
            };
            self.ear.holds = does.acts.iter().any(shows);
            if self.ear.holds {
                // Should they not come after all, the next frame ends it.
                shell.request_redraw();
            }
        }
    }

    fn draw(&self, _: &mut R, _: &Theme, _: &renderer::Style, _: Layout<'_>, _: mouse::Cursor) {}
}

impl<T, Message, R> Overlay<Act<T, Message>, Theme, R> for Keys<'_, T, Message>
where
    T: Clone + PartialEq,
    Message: Clone,
    R: iced_core::Renderer,
{
    fn layout(&mut self, _: &R, _: Size) -> layout::Node {
        layout::Node::new(Size::ZERO)
    }

    fn update(
        &mut self,
        event: &Event,
        _: Layout<'_>,
        _: mouse::Cursor,
        _: &R,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Act<T, Message>>,
    ) {
        for event in std::mem::take(&mut self.ear.waits) {
            let does = self.table.follows(&event, self.tips, self.ear);
            does.acts.into_iter().for_each(|act| shell.publish(act));
        }
        let does = self.table.follows(event, self.tips, self.ear);
        does.acts.into_iter().for_each(|act| shell.publish(act));
        if does.takes {
            shell.capture_event();
        }
    }

    fn draw(&self, _: &mut R, _: &Theme, _: &renderer::Style, _: Layout<'_>, _: mouse::Cursor) {}
}

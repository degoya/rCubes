//! Which key does what in the text while it has the keyboard: the keys of word processors. What is
//! not named here - Escape, Ctrl+Enter, Alt with a letter - goes on to the program.

use iced_core::keyboard::{self, Key, Modifiers, key::Named};

use super::{
    content::Action,
    doc::{Align, List},
    edit::{Change, Move, Switch},
    view::Vertical,
};

/// The key that makes a letter a command: Cmd on a Mac, where Option writes.
pub(crate) fn command_held(modifiers: Modifiers, mac: bool) -> bool {
    if mac {
        modifiers.logo()
    } else {
        modifiers.control()
    }
}

/// What a key press asks for.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Input {
    Act(Action),
    Copy,
    /// Ctrl+Shift+C: the text alone, without formats.
    CopyText,
    Cut,
    /// `plain`: only the text, without formats.
    Paste {
        plain: bool,
    },
    /// Ctrl+K: a link.
    Link,
    /// Ctrl+D: the font.
    Font,
    /// Ctrl+H, Ctrl+F: find and replace.
    Find,
    /// The menu key, Shift+F10.
    Menu,
    /// Alt+Enter: opens the link the caret is in.
    Follow,
    /// The chosen picture, or the column of the table here, wider or narrower.
    Size {
        larger: bool,
    },
    /// The column of the table here, or those that the selection touches, from top to bottom.
    Column,
}

/// The letter keys with Ctrl.
fn letter(letter: char, shift: bool) -> Option<Input> {
    let change = match (letter, shift) {
        ('a', false) => return Some(Input::Act(Action::SelectAll)),
        ('c', false) => return Some(Input::Copy),
        ('c', true) => return Some(Input::CopyText),
        ('x', false) => return Some(Input::Cut),
        ('v', _) => return Some(Input::Paste { plain: shift }),
        ('z', false) => return Some(Input::Act(Action::Undo)),
        ('y', false) | ('z', true) => return Some(Input::Act(Action::Redo)),
        ('d', false) => return Some(Input::Font),
        ('k', false) => return Some(Input::Link),
        ('h' | 'f', false) => return Some(Input::Find),
        ('b', false) => Change::Switch(Switch::Bold),
        ('i', false) => Change::Switch(Switch::Italic),
        ('u', false) => Change::Switch(Switch::Underline),
        ('l', true) => Change::List(List::Bullets),
        ('l', false) => Change::Align(Align::Left),
        ('e', false) => Change::Align(Align::Center),
        ('r', false) => Change::Align(Align::Right),
        ('j', false) => Change::Align(Align::Justify),
        _ => return None,
    };
    Some(Input::Act(Action::Change(change)))
}

/// Ctrl+Shift+Plus and Ctrl+=, wherever the keyboard has the two signs: on a German
/// one Plus has a key of its own and `=` is Shift+0.
fn script(key: &Key, typed: &Key, shift: bool) -> Option<Switch> {
    let is = |key: &Key, sign: &str| matches!(key.as_ref(), Key::Character(c) if c == sign);
    if shift && (is(key, "+") || is(typed, "+")) {
        Some(Switch::Super)
    } else if is(typed, "=") {
        Some(Switch::Sub)
    } else {
        None
    }
}

/// The named keys.
fn named(key: Named, ctrl: bool, shift: bool) -> Option<Input> {
    let go = |step| Action::Go {
        step,
        extend: shift,
    };
    let vertical = |step| Action::Vertical {
        step,
        extend: shift,
    };
    let action = match key {
        Named::F3 if shift && !ctrl => Action::NextCase,
        Named::ContextMenu => return Some(Input::Menu),
        Named::F10 if shift && !ctrl => return Some(Input::Menu),
        Named::Insert if shift && !ctrl => return Some(Input::Paste { plain: false }),
        Named::Insert if ctrl && !shift => return Some(Input::Copy),
        Named::Delete if shift && !ctrl => return Some(Input::Cut),
        Named::Enter if ctrl => return None,
        Named::Enter if shift => Action::Break,
        Named::Enter => Action::Enter,
        Named::Tab if ctrl => return None,
        Named::Tab => Action::Tab { back: shift },
        Named::Space if ctrl => Action::Change(Change::Clear),
        Named::Backspace if ctrl => Action::Delete(Move::WordLeft),
        Named::Backspace => Action::Delete(Move::Left),
        Named::Delete if ctrl => Action::Delete(Move::WordRight),
        Named::Delete => Action::Delete(Move::Right),
        Named::ArrowLeft if ctrl => go(Move::WordLeft),
        Named::ArrowLeft => go(Move::Left),
        Named::ArrowRight if ctrl => go(Move::WordRight),
        Named::ArrowRight => go(Move::Right),
        Named::ArrowUp => vertical(Vertical::Up),
        Named::ArrowDown => vertical(Vertical::Down),
        Named::PageUp => vertical(Vertical::PageUp),
        Named::PageDown => vertical(Vertical::PageDown),
        Named::Home if ctrl => go(Move::Start),
        Named::Home => vertical(Vertical::LineStart),
        Named::End if ctrl => go(Move::End),
        Named::End => vertical(Vertical::LineEnd),
        _ => return None,
    };
    Some(Input::Act(action))
}

/// The named keys on a Mac: Option goes over words, Cmd to the ends of the line and of the text,
/// as in iced's fields. Cmd+Space is macOS' own: clearing the formats has Shift with it.
fn named_on_mac(key: Named, modifiers: Modifiers) -> Option<Input> {
    let (cmd, shift, option) = (modifiers.logo(), modifiers.shift(), modifiers.alt());
    let go = |step| Action::Go {
        step,
        extend: shift,
    };
    let to_end = |step| Action::Vertical {
        step,
        extend: shift,
    };
    let action = match key {
        Named::ArrowLeft if cmd && option && !shift => return Some(Input::Size { larger: false }),
        Named::ArrowRight if cmd && option && !shift => return Some(Input::Size { larger: true }),
        Named::PageUp | Named::PageDown if option && shift && !cmd => return Some(Input::Column),
        Named::ArrowLeft if cmd => to_end(Vertical::LineStart),
        Named::ArrowRight if cmd => to_end(Vertical::LineEnd),
        Named::ArrowUp if cmd => go(Move::Start),
        Named::ArrowDown if cmd => go(Move::End),
        Named::ArrowLeft if option => go(Move::WordLeft),
        Named::ArrowRight if option => go(Move::WordRight),
        Named::Backspace if cmd || option => Action::Delete(Move::WordLeft),
        Named::Delete if cmd || option => Action::Delete(Move::WordRight),
        Named::Space if cmd && shift => Action::Change(Change::Clear),
        Named::Enter if option => return (!cmd && !shift).then_some(Input::Follow),
        _ if option => return None,
        _ => return named(key, cmd, shift),
    };
    Some(Input::Act(action))
}

/// The Mac's own keys with Control, those iced's fields have.
fn control_on_mac(key: &Key, modifiers: Modifiers) -> Option<Input> {
    let Key::Character(letter) = key else {
        return None;
    };
    if modifiers.shift() || modifiers.alt() || modifiers.logo() {
        return None;
    }
    let named = match letter.as_str() {
        "a" => Named::Home,
        "e" => Named::End,
        "b" => Named::ArrowLeft,
        "f" => Named::ArrowRight,
        "h" => Named::Backspace,
        "d" => Named::Delete,
        _ => return None,
    };
    self::named(named, false, false)
}

/// What a key press does in the editor; `None` leaves it to the window.
pub(crate) fn of(event: &keyboard::Event, mac: bool) -> Option<Input> {
    let keyboard::Event::KeyPressed {
        key,
        modified_key,
        physical_key,
        modifiers,
        text,
        ..
    } = event
    else {
        return None;
    };
    if mac && modifiers.control() {
        return control_on_mac(key, *modifiers);
    }
    if !mac && modifiers.logo() {
        return None;
    }
    let (shift, alt) = (modifiers.shift(), modifiers.alt());
    let ctrl = command_held(*modifiers, mac);
    // All of the text: a dead key that joins to nothing gives two characters at once. With
    // AltGr (Ctrl and Alt on Windows) a key types, as `@` and the euro sign on a German one; so
    // it does with Option on a Mac.
    let typed: String = text
        .iter()
        .flat_map(|text| text.chars())
        .filter(|c| !c.is_control())
        .collect();
    let types = if mac { !ctrl } else { ctrl == alt };
    if types && !typed.is_empty() {
        return Some(Input::Act(Action::Insert(typed)));
    }
    if let Key::Named(key) = key
        && mac
    {
        return named_on_mac(*key, *modifiers);
    }
    if alt && shift && !ctrl {
        match key {
            Key::Named(Named::ArrowLeft) => return Some(Input::Size { larger: false }),
            Key::Named(Named::ArrowRight) => return Some(Input::Size { larger: true }),
            Key::Named(Named::PageUp | Named::PageDown) => return Some(Input::Column),
            _ => {}
        }
    }
    if alt {
        let enter = *key == Key::Named(Named::Enter) && !ctrl && !shift;
        return enter.then_some(Input::Follow);
    }
    if ctrl && let Some(switch) = script(key, modified_key, shift) {
        return Some(Input::Act(Action::Change(Change::Switch(switch))));
    }
    if ctrl && let Some(letter) = key.to_latin(*physical_key) {
        return self::letter(letter.to_ascii_lowercase(), shift).or(match modified_key.as_ref() {
            Key::Character(">") => Some(Input::Act(Action::Change(Change::Grow))),
            Key::Character("<") => Some(Input::Act(Action::Change(Change::Shrink))),
            _ => None,
        });
    }
    match key {
        Key::Named(key) => named(*key, ctrl, shift),
        _ => None,
    }
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;

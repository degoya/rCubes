use iced_core::keyboard::{
    Event, Key, Location, Modifiers,
    key::{Code, Named, Physical},
};

use super::{Input, of};
use crate::rich::{
    Action,
    doc::{Align, List},
    edit::{Change, Move, Switch},
    view::Vertical,
};

const CTRL: Modifiers = Modifiers::CTRL;
const SHIFT: Modifiers = Modifiers::SHIFT;

fn press(key: Key, modifiers: Modifiers, text: Option<&str>) -> Event {
    Event::KeyPressed {
        modified_key: key.clone(),
        key,
        physical_key: Physical::Code(Code::Lang5),
        location: Location::Standard,
        modifiers,
        text: text.map(Into::into),
        repeat: false,
    }
}

fn act(event: &Event) -> Option<Input> {
    of(event, false)
}

fn letter_on(letter: &str, modifiers: Modifiers, mac: bool) -> Option<Input> {
    of(&press(Key::Character(letter.into()), modifiers, None), mac)
}

fn letter(letter: &str, modifiers: Modifiers) -> Option<Input> {
    letter_on(letter, modifiers, false)
}

fn named_on(key: Named, modifiers: Modifiers, mac: bool) -> Option<Input> {
    of(&press(Key::Named(key), modifiers, None), mac)
}

fn named(key: Named, modifiers: Modifiers) -> Option<Input> {
    named_on(key, modifiers, false)
}

#[test]
fn the_keys_of_word_processors() {
    let change = |change| Some(Input::Act(Action::Change(change)));
    assert_eq!(letter("b", CTRL), change(Change::Switch(Switch::Bold)));
    assert_eq!(letter("i", CTRL), change(Change::Switch(Switch::Italic)));
    assert_eq!(letter("u", CTRL), change(Change::Switch(Switch::Underline)));
    assert_eq!(
        letter("l", CTRL | SHIFT),
        change(Change::List(List::Bullets))
    );
    assert_eq!(letter("e", CTRL), change(Change::Align(Align::Center)));
    assert_eq!(letter("z", CTRL), Some(Input::Act(Action::Undo)));
    assert_eq!(letter("y", CTRL), Some(Input::Act(Action::Redo)));
    assert_eq!(letter("Z", CTRL | SHIFT), Some(Input::Act(Action::Redo)));
    assert_eq!(letter("k", CTRL), Some(Input::Link));
    assert_eq!(letter("d", CTRL), Some(Input::Font));
    assert_eq!(letter("v", CTRL), Some(Input::Paste { plain: false }));
    assert_eq!(letter("c", CTRL), Some(Input::Copy));
    assert_eq!(letter("C", CTRL | SHIFT), Some(Input::CopyText));
    assert_eq!(
        letter("v", CTRL | SHIFT),
        Some(Input::Paste { plain: true })
    );
    assert_eq!(named(Named::Space, CTRL), change(Change::Clear));
    assert_eq!(
        named(Named::Insert, SHIFT),
        Some(Input::Paste { plain: false })
    );
    assert_eq!(named(Named::Delete, SHIFT), Some(Input::Cut));
    assert_eq!(
        named(Named::Tab, SHIFT),
        Some(Input::Act(Action::Tab { back: true }))
    );
    assert_eq!(
        named(Named::Backspace, CTRL),
        Some(Input::Act(Action::Delete(Move::WordLeft)))
    );
    assert_eq!(
        named(Named::ArrowUp, SHIFT),
        Some(Input::Act(Action::Vertical {
            step: Vertical::Up,
            extend: true
        }))
    );
}

#[test]
fn the_window_keeps_its_own() {
    assert_eq!(named(Named::Enter, CTRL), None, "the program's");
    assert_eq!(named(Named::Escape, Modifiers::empty()), None);
    assert_eq!(named(Named::F1, Modifiers::empty()), None);
    assert_eq!(letter("2", CTRL), None);
    assert_eq!(letter("m", CTRL | SHIFT), None, "nothing here");
    assert_eq!(letter("h", Modifiers::ALT), None, "the program's");
    assert_eq!(letter("b", Modifiers::LOGO), None);
}

#[test]
fn a_key_types_all_its_text_and_altgr_is_no_shortcut() {
    let typed = |text: &str| press(Key::Character("x".into()), Modifiers::empty(), Some(text));
    let insert = |text: &str| Some(Input::Act(Action::Insert(text.into())));
    assert_eq!(act(&typed("\u{e4}")), insert("\u{e4}"));
    assert_eq!(act(&typed("\u{b4}x")), insert("\u{b4}x"));
    let altgr = CTRL | Modifiers::ALT;
    let key = press(Key::Character("e".into()), altgr, Some("\u{20ac}"));
    assert_eq!(act(&key), insert("\u{20ac}"));
    // AltGr with a key that types nothing is nothing, not Ctrl+B.
    assert_eq!(letter("b", altgr), None);
}

#[test]
fn the_letter_counts_not_the_layout() {
    // Ctrl+C on a Russian keyboard, and the size keys as a German one sends them.
    let key = |key: &str, code, modified: &str, modifiers| Event::KeyPressed {
        key: Key::Character(key.into()),
        modified_key: Key::Character(modified.into()),
        physical_key: Physical::Code(code),
        location: Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    };
    assert_eq!(
        act(&key("\u{441}", Code::KeyC, "\u{441}", CTRL)),
        Some(Input::Copy)
    );
    // Plus and `=` on a German keyboard and on an American one.
    let script = |of: Switch| Some(Input::Act(Action::Change(Change::Switch(of))));
    let both = CTRL | SHIFT;
    for (at, code, modified, modifiers, wanted) in [
        ("+", Code::BracketRight, "*", both, script(Switch::Super)),
        ("0", Code::Digit0, "=", both, script(Switch::Sub)),
        ("=", Code::Equal, "+", both, script(Switch::Super)),
        ("=", Code::Equal, "=", CTRL, script(Switch::Sub)),
        ("+", Code::NumpadAdd, "+", both, script(Switch::Super)),
        // The view's size is the window's.
        ("+", Code::BracketRight, "+", CTRL, None),
        ("0", Code::Digit0, "0", CTRL, None),
    ] {
        assert_eq!(
            act(&key(at, code, modified, modifiers)),
            wanted,
            "{at} {modified}"
        );
    }
    assert_eq!(named(Named::F3, SHIFT), Some(Input::Act(Action::NextCase)));
    assert_eq!(named(Named::F3, Modifiers::empty()), None, "the search");
    let size = |modified| act(&key("<", Code::IntlBackslash, modified, CTRL | SHIFT));
    assert_eq!(size(">"), Some(Input::Act(Action::Change(Change::Grow))));
    assert_eq!(size("<"), Some(Input::Act(Action::Change(Change::Shrink))));
}

/// A Mac's keys, as iced's own fields have them there.
#[test]
fn on_a_mac_option_goes_over_words_and_cmd_to_the_ends() {
    const CMD: Modifiers = Modifiers::LOGO;
    const OPTION: Modifiers = Modifiers::ALT;
    let go = |step, extend| Some(Input::Act(Action::Go { step, extend }));
    let line = |step, extend| Some(Input::Act(Action::Vertical { step, extend }));
    let delete = |step| Some(Input::Act(Action::Delete(step)));
    let clear = Some(Input::Act(Action::Change(Change::Clear)));
    for (key, held, does) in [
        (Named::ArrowLeft, OPTION, go(Move::WordLeft, false)),
        (Named::ArrowRight, OPTION | SHIFT, go(Move::WordRight, true)),
        (Named::ArrowLeft, CMD, line(Vertical::LineStart, false)),
        (
            Named::ArrowRight,
            CMD | SHIFT,
            line(Vertical::LineEnd, true),
        ),
        (Named::ArrowUp, CMD, go(Move::Start, false)),
        (Named::ArrowDown, CMD, go(Move::End, false)),
        (Named::ArrowLeft, Modifiers::empty(), go(Move::Left, false)),
        (Named::Backspace, OPTION, delete(Move::WordLeft)),
        (Named::Delete, OPTION, delete(Move::WordRight)),
        (Named::Enter, OPTION, Some(Input::Follow)),
        (Named::Space, CMD | SHIFT, clear),
        // Spotlight, sending, and what is nobody's.
        (Named::Enter, CMD, None),
        (Named::ArrowLeft, CTRL, None),
    ] {
        assert_eq!(named_on(key, held, true), does, "{key:?} {held:?}");
    }
    assert_eq!(letter_on("c", CMD, true), Some(Input::Copy));
    assert_eq!(letter_on("f", CMD, true), Some(Input::Find));
    assert_eq!(letter_on("c", CTRL, true), None);
    // Control with a letter goes as in every field of a Mac.
    assert_eq!(letter_on("a", CTRL, true), line(Vertical::LineStart, false));
    assert_eq!(letter_on("f", CTRL, true), go(Move::Right, false));
    assert_eq!(letter_on("h", CTRL, true), delete(Move::Left));
    // Option+L writes an at sign on a German keyboard.
    let key = Key::Character("l".into());
    let written = of(&press(key.clone(), OPTION, Some("@")), true);
    assert_eq!(written, Some(Input::Act(Action::Insert("@".into()))));
    assert_eq!(
        of(&press(key, CMD, Some("l")), true),
        letter_on("l", CMD, true)
    );
    assert_eq!(named(Named::ArrowLeft, CTRL), go(Move::WordLeft, false));
}

#[test]
fn alt_and_shift_with_the_page_keys_choose_a_column() {
    let held = Modifiers::ALT | SHIFT;
    for key in [Named::PageUp, Named::PageDown] {
        for mac in [false, true] {
            assert_eq!(named_on(key, held, mac), Some(Input::Column));
            // What else they are is as before.
            assert_eq!(named_on(key, Modifiers::ALT, mac), None);
            assert!(matches!(
                named_on(key, SHIFT, mac),
                Some(Input::Act(Action::Vertical { extend: true, .. }))
            ));
        }
        assert_eq!(named(key, CTRL | held), None);
    }
}

#[test]
fn alt_and_shift_with_the_arrows_size_what_is_here() {
    let size = |larger| Some(Input::Size { larger });
    let held = Modifiers::ALT | SHIFT;
    assert_eq!(named(Named::ArrowLeft, held), size(false));
    assert_eq!(named(Named::ArrowRight, held), size(true));
    assert_eq!(named(Named::ArrowRight, Modifiers::ALT), None);
    // On a Mac these choose words, and Cmd with Option does it.
    let words = Some(Input::Act(Action::Go {
        step: Move::WordRight,
        extend: true,
    }));
    assert_eq!(named_on(Named::ArrowRight, held, true), words);
    let held = Modifiers::LOGO | Modifiers::ALT;
    assert_eq!(named_on(Named::ArrowRight, held, true), size(true));
}

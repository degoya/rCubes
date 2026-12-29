//! The program leads the keys, and knows and says what is open. All without a window.

use iced_core::Event;
use iced_core::keyboard::key::{Code, Named};
use iced_core::keyboard::{self, Key, Modifiers};

use super::small::{Small, below, open};
use super::{Message, Page, command, home, opens, words};
use crate::icon::Icon;
use crate::ribbon::{Bar, Display, Letters, Quick, Ribbon, State, Tab};

fn whole(state: &State<Page>) -> Ribbon<'static, Page, Message> {
    let tabs = vec![
        Tab::new(Page::Home, "Home").letters("H"),
        Tab::new(Page::View, "View").letters("W"),
    ];
    let mut groups = home();
    let paste = command("Insert", Icon::Paste).menu("Insert as", Vec::new);
    groups.push(crate::ribbon::Group::new("Act").large(paste.letters("I").letters_act()));
    let quick = Quick::above(
        "Quick access",
        [opens("Sort", Icon::Filter, ["A", "B"]).letters("1")],
    );
    let ribbon = Ribbon::new(words(), state, tabs, groups, Message::Ribbon);
    ribbon
        .first(opens("File", Icon::File, ["Open", "Close"]).letters("F"))
        .quick(quick)
}

fn ribbon(state: &State<Page>) -> Ribbon<'static, Page, Message> {
    whole(state).led()
}

fn pressed(key: Key, place: Code) -> keyboard::Event {
    let [Event::Keyboard(event), _] = super::key(key, place, Modifiers::empty(), None) else {
        panic!("no key")
    };
    event
}

fn named(name: Named) -> keyboard::Event {
    pressed(Key::Named(name), Code::F10)
}

/// Presses a key as the program does. Gives what the commands sent, and whether the key was taken.
fn press(state: &mut State<Page>, event: &keyboard::Event) -> (Vec<&'static str>, bool) {
    let pressed = ribbon(state).press(event);
    let mut done = Vec::new();
    for message in pressed.messages {
        match message {
            Message::Ribbon(event) => state.update(event),
            Message::Do(what) => done.push(what),
            _ => {}
        }
    }
    (done, pressed.takes)
}

fn typed(state: &mut State<Page>, letters: &str) -> Vec<&'static str> {
    let keys = letters.chars().map(|letter| letter.to_string());
    let keys = keys.map(|letter| pressed(Key::Character(letter.into()), Code::F10));
    keys.flat_map(|key| press(state, &key).0).collect()
}

#[test]
fn the_letters_lead_to_a_command_without_a_window() {
    let mut state = State::new(Page::View);
    assert!(press(&mut state, &named(Named::F10)).1);
    assert_eq!(*state.letters(), Letters::Tabs);
    assert_eq!(typed(&mut state, "HR"), [""; 0]);
    assert_eq!(*state.letters(), Letters::Commands("R".into()));
    assert_eq!(state.tab(), &Page::Home);
    assert_eq!(typed(&mut state, "N"), ["Rename"]);
    assert!(!state.is_open());
    // Without letters the key is not for the ribbon.
    assert!(!press(&mut state, &pressed(Key::Character("n".into()), Code::KeyN)).1);
}

#[test]
fn letters_open_the_menu_of_two_parts_or_act() {
    let mut state = State::new(Page::Home);
    state.show_letters(Letters::Commands(String::new()));
    assert_eq!(typed(&mut state, "V"), [""; 0]);
    assert_eq!(
        (state.opened(), state.opened_in()),
        (Some("Paste"), Some(Bar::Band))
    );
    state.show_letters(Letters::Commands(String::new()));
    assert_eq!(typed(&mut state, "I"), ["Insert"]);
    assert_eq!(state.opened(), None);
}

#[test]
fn a_digit_opens_at_the_quick_access_bar() {
    let mut state = State::new(Page::Home);
    state.show_letters(Letters::Tabs);
    typed(&mut state, "1");
    assert_eq!(
        (state.opened(), state.opened_in()),
        (Some("Sort"), Some(Bar::Quick))
    );
}

#[test]
fn escape_goes_back_one_step_at_a_time() {
    let mut state = State::new(Page::Home);
    state.show(Display::Away);
    state.peek(true);
    state.open_list(true);
    state.open_in(Bar::Band, "Sort");
    let escape = named(Named::Escape);
    assert!(press(&mut state, &escape).1);
    assert!(state.opened().is_none() && state.is_list_open());
    assert!(press(&mut state, &escape).1);
    assert!(!state.is_list_open() && state.is_peeking());
    assert!(press(&mut state, &escape).1);
    assert!(state.is_away());
    assert!(!press(&mut state, &escape).1);
}

#[test]
fn the_own_key_folds_and_brings_all_back() {
    let mut state = State::new(Page::Home);
    for (from, to) in [
        (Display::All, Display::Tabs),
        (Display::Tabs, Display::All),
        (Display::Away, Display::All),
    ] {
        state.show(from);
        state.turn();
        assert_eq!(state.display(), to);
    }
}

/// Numbers that look like chance and are the same each time.
struct Chance(u64);

impl Chance {
    fn below(&mut self, most: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap_or_default() % most
    }
}

#[test]
fn a_key_does_the_same_in_the_view_and_in_the_hands_of_the_program() {
    let view = |app: &Small| below(whole(&app.state));
    let is_key = |event: &Event| {
        let is_press = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
        is_press.then_some(Message::Grid)
    };
    let mut rig = open(400.0, view).unused(is_key);
    let mut state = State::new(Page::Home);
    let mut chance = Chance(7);
    let mut steps = Vec::new();
    for _ in 0..1000 {
        let letters = "FHWVXCUNRMSPIO1234Q";
        let letter = letters.chars().nth(chance.below(letters.len())).unwrap();
        let with = if chance.below(4) == 0 {
            crate::focus::HELD
        } else {
            Modifiers::empty()
        };
        let (key, with) = match chance.below(12) {
            0..=2 => (Key::Named(Named::Alt), Modifiers::ALT),
            3 => (Key::Named(Named::F10), Modifiers::empty()),
            4 | 5 => (Key::Named(Named::Escape), Modifiers::empty()),
            6 => (Key::Named(Named::Shift), Modifiers::SHIFT),
            _ => (
                Key::Character(letter.to_lowercase().collect::<String>().into()),
                with,
            ),
        };
        // An open menu has the letters for its entries, and all other keys it only takes.
        if state.opened().is_some() && matches!(key, Key::Character(_)) {
            continue;
        }
        let [down, up] = super::key(key.clone(), Code::Abort, with, None);
        // Sometimes something comes between the two, or the key is held.
        let mut held = down.clone();
        if let Event::Keyboard(keyboard::Event::KeyPressed { repeat, .. }) = &mut held {
            *repeat = true;
        }
        let events = match chance.below(7) {
            6 => vec![down, held.clone(), held, up],
            0 => vec![down],
            1 => vec![up],
            _ => vec![down, up],
        };
        for event in events {
            let Event::Keyboard(key_event) = &event else {
                unreachable!()
            };
            let is_press = matches!(key_event, keyboard::Event::KeyPressed { .. });
            let is_menu = state.opened().is_some();
            let (done, takes) = press(&mut state, key_event);
            rig.send(event.clone());
            let mut log = std::mem::take(&mut rig.app.log);
            let was_unused = log.last() == Some(&"unused");
            log.retain(|one| *one != "unused");
            steps.push(format!("{key:?} {with:?} {is_press}"));
            let last = &steps[steps.len().saturating_sub(6)..];
            assert_eq!(log, done, "{last:#?}");
            let seen = State {
                alt: state.alt,
                ..rig.app.state.clone()
            };
            assert_eq!(seen, state, "{last:#?}");
            assert!(
                !is_press || is_menu && !takes || was_unused != takes,
                "taken: {takes} {last:#?} {state:?}"
            );
        }
        // The program does something in between.
        let what = chance.below(80);
        for state in [&mut state, &mut rig.app.state] {
            match what {
                0 => state.show(Display::All),
                1 => state.show(Display::Tabs),
                2 => state.show(Display::Away),
                3 => state.peek(true),
                4 if !state.is_away() && !state.is_folded() => state.open_list(true),
                _ => {}
            }
        }
        rig.frame();
    }
}

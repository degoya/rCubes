//! Keys that come faster than the view, and those that belong to nobody while the letters show.

use iced_core::keyboard::key::{Code, Named, Physical};
use iced_core::keyboard::{self, Key, Location, Modifiers};
use iced_core::mouse::{self, Button};
use iced_core::{Event, Point, Theme, input_method, window};

use super::small::{Small, SmallRig, below, open};
use super::{Message, Page, alt, command, home, into_field, key, log, node, opens, rig, words};
use crate::focus::HELD;
use crate::icon::Icon;
use crate::ribbon::{Letters, Quick, Ribbon, Tab};

fn letter(letter: &str) -> [Event; 2] {
    let writes = Some(letter);
    let key_of = Key::Character(letter.into());
    key(key_of, Code::Abort, Modifiers::empty(), writes)
}

fn named(name: Named, modifiers: Modifiers) -> [Event; 2] {
    key(Key::Named(name), Code::Abort, modifiers, None)
}

fn letters(all: &str) -> Vec<Event> {
    let all = all.split("").filter(|one| !one.is_empty());
    all.flat_map(letter).collect()
}

fn repeated(mut event: Event) -> Event {
    if let Event::Keyboard(keyboard::Event::KeyPressed { repeat, .. }) = &mut event {
        *repeat = true;
    }
    event
}

/// All keys of a fast hand come with one frame.
#[test]
fn letters_that_come_together_are_read_one_after_the_other() {
    let f10 = || named(Named::F10, Modifiers::empty()).to_vec();
    for with_field in [false, true] {
        let mut rig = rig(1200.0);
        if with_field {
            into_field(&mut rig);
        }
        // With the letters of the commands there already.
        rig.together(&f10());
        rig.together(&letters("h"));
        rig.together(&letters("rn"));
        assert_eq!(log(&mut rig), ["Rename"], "{with_field}");
        // And all at once.
        rig.together(&[f10(), letters("hrn")].concat());
        rig.frame();
        assert_eq!(log(&mut rig), ["Rename"], "{with_field}");
        assert!(!rig.app.state.is_open());
        // The commands of another tab are only there with the next view.
        rig.together(&[f10(), letters("wg")].concat());
        rig.frame();
        rig.frame();
        assert!(rig.app.grid, "{with_field}");
        assert_eq!(*rig.app.state.tab(), Page::View);
        assert_eq!(rig.app.text, "", "nothing is written");
        rig.app.state.choose(Page::Home);
        rig.frame();
        // What comes after the last letter is for the field again.
        rig.together(&[f10(), letters("hxab")].concat());
        rig.frame();
        assert_eq!(log(&mut rig), ["Cut"]);
        assert!(!rig.app.state.is_open());
    }
}

#[test]
fn a_letter_right_after_alt_is_not_written() {
    let mut rig = rig(1200.0);
    into_field(&mut rig);
    let [down, up] = named(Named::Alt, Modifiers::ALT);
    rig.send(down.clone());
    rig.together(&[vec![up.clone()], letters("h")].concat());
    assert_eq!(rig.app.text, "");
    assert_eq!(*rig.app.state.letters(), Letters::Commands(String::new()));
    rig.named(Named::Escape);
    rig.named(Named::Escape);
    rig.together(&[vec![down, up], letters("hx")].concat());
    rig.frame();
    assert_eq!(log(&mut rig), ["Cut"]);
    rig.write("a");
    assert_eq!(rig.app.text, "a", "the field has its keys again");
}

/// A click after the letters ends them, as one that comes later does.
#[test]
fn a_click_that_comes_with_the_letters_ends_them() {
    let mut rig = rig(1200.0);
    let f10 = named(Named::F10, Modifiers::empty()).to_vec();
    let click = Event::Mouse(mouse::Event::ButtonPressed(Button::Left));
    rig.together(&[f10, letters("h"), vec![click]].concat());
    rig.frame();
    assert!(!rig.app.state.is_open());
}

/// Where no letters come, the field loses nothing for long.
#[test]
fn a_field_is_not_left_without_keys() {
    let mut rig = rig(1200.0);
    rig.app.panel = true;
    rig.frame();
    let at = node(&mut rig, "Inside").bounds.center();
    rig.click(at);
    rig.named(Named::F10);
    rig.write("ab");
    assert_eq!(rig.app.text, "ab");
}

fn with_digits(app: &Small) -> super::Element<'_, Message> {
    let tabs = vec![Tab::new(Page::Home, "Home").letters("H")];
    let save = command("Save", Icon::Save).alone().letters("1");
    let quick = Quick::above("Quick access", [save]);
    let ribbon = Ribbon::new(words(), &app.state, tabs, home(), Message::Ribbon);
    below(ribbon.quick(quick))
}

/// Alt with 0, 1, 6 on the number pad writes a sign on Windows.
#[test]
fn alt_with_the_number_pad_is_not_for_the_ribbon() {
    let mut rig = open(900.0, with_digits);
    let press = |place, location| {
        let key = Key::Character("1".into());
        Event::Keyboard(keyboard::Event::KeyPressed {
            modified_key: key.clone(),
            key,
            physical_key: Physical::Code(place),
            location,
            modifiers: HELD,
            text: None,
            repeat: false,
        })
    };
    let [down, up] = named(Named::Alt, Modifiers::ALT);
    rig.send(down);
    rig.send(press(Code::Numpad1, Location::Numpad));
    rig.send(up);
    assert!(rig.app.log.is_empty() && !rig.app.state.is_open());
    rig.send(press(Code::Digit1, Location::Standard));
    assert_eq!(rig.app.log, ["Save"]);
    // While the letters show, the pad has digits as well.
    rig.named(Named::F10);
    rig.send(press(Code::Numpad1, Location::Numpad));
    assert_eq!(rig.app.log, ["Save", "Save"]);
}

#[test]
fn neither_an_input_method_nor_backspace_changes_a_field_below_the_letters() {
    let mut rig = rig(1200.0);
    into_field(&mut rig);
    rig.write("ab");
    alt(&mut rig);
    rig.send(Event::InputMethod(input_method::Event::Preedit(
        "k".into(),
        None,
    )));
    rig.send(Event::InputMethod(input_method::Event::Commit("か".into())));
    assert_eq!(rig.app.text, "ab");
    rig.named(Named::Backspace);
    rig.named(Named::Delete);
    assert_eq!(rig.app.text, "ab");
    assert!(rig.app.state.is_open(), "the letters stay");
    rig.named(Named::Escape);
    rig.named(Named::Backspace);
    assert_eq!(rig.app.text, "a");
}

/// Else the state would swallow all keys, and nothing would show why.
#[test]
fn letters_that_lead_nowhere_any_more_are_gone() {
    let mut rig = rig(1200.0);
    into_field(&mut rig);
    alt(&mut rig);
    rig.write("hr");
    assert_eq!(*rig.app.state.letters(), Letters::Commands("R".into()));
    rig.app.state.tab = Page::View;
    rig.frame();
    assert!(!rig.app.state.is_open());
    rig.app.state.choose(Page::Home);
    rig.app.state.show_letters(Letters::Commands("Q".into()));
    rig.frame();
    assert!(!rig.app.state.is_open());
    // As somebody types it.
    rig.app.state.show_letters(Letters::Commands("r".into()));
    rig.frame();
    rig.write("n");
    assert_eq!(log(&mut rig), ["Rename"]);
}

#[test]
fn alt_that_is_held_for_something_else_shows_no_letters() {
    let [down, up] = named(Named::Alt, Modifiers::ALT);
    let button = Event::Mouse(mouse::Event::ButtonPressed(Button::Left));
    let wheel = Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
    });
    for between in [button, wheel] {
        let mut rig = rig(1200.0);
        rig.point(Point::new(600.0, 450.0));
        rig.send(down.clone());
        rig.send(between.clone());
        rig.send(repeated(down.clone()));
        rig.send(up.clone());
        assert!(!rig.app.state.is_open(), "{between:?}");
    }
    let mut rig = rig(1200.0);
    rig.send(down.clone());
    rig.send(repeated(down));
    rig.send(up);
    assert!(rig.app.state.is_open(), "held alone it still counts");
}

/// The first step takes one letter, so longer ones do not show there.
#[test]
fn letters_that_would_lead_nowhere_do_not_show() {
    /// `text` says whether these have letters.
    fn view(app: &Small) -> super::Element<'_, Message> {
        let long = |letters: &'static str| if app.text.is_empty() { "" } else { letters };
        let tabs = vec![
            Tab::new(Page::Home, "Home").letters("H"),
            Tab::new(Page::View, "View").letters(long("VW")),
        ];
        let one = |name| command(name, Icon::Save).alone().letters(long("AB"));
        let file = opens("File", Icon::File, ["Open", "Close"]);
        let ribbon = Ribbon::new(words(), &app.state, tabs, home(), Message::Ribbon)
            .first(file.letters(long("FI")))
            .beside([one("Window")])
            .quick(Quick::above("Quick access", [one("Save")]))
            .end(command("Settings", Icon::Settings).letters(long("E")));
        below(ribbon)
    }
    let mut rig = open(900.0, view);
    let before = rig.picture(&Theme::Light, 1.0);
    rig.named(Named::F10);
    let without = rig.picture(&Theme::Light, 1.0);
    assert!(before != without, "the H shows");
    rig.app.text = "long".into();
    rig.frame();
    assert!(rig.picture(&Theme::Light, 1.0) == without);
    let nodes = rig.result(crate::access::tree()).unwrap_or_default();
    for node in &nodes {
        if ["View", "Window", "Save", "File", "Settings"].contains(&&*node.info.label) {
            assert_eq!(node.info.state.letters, None, "{node:?}");
        }
    }
}

fn led(app: &Small) -> super::Element<'_, Message> {
    let tabs = vec![Tab::new(Page::Home, "Home").letters("H")];
    let ribbon = Ribbon::new(words(), &app.state, tabs, home(), Message::Ribbon);
    below(ribbon.led())
}

/// The program that leads the keys hears of nothing else, so the ribbon says it.
#[test]
fn the_pointer_and_another_window_end_the_letters_of_a_program_too() {
    let mut rig: SmallRig = open(900.0, led);
    let beside = Point::new(600.0, 450.0);
    rig.app.state.show_letters(Letters::Tabs);
    rig.click(beside);
    assert!(!rig.app.state.is_open());
    rig.app.state.hold_alt(true);
    rig.click(beside);
    assert!(!rig.app.state.is_alt_down());
    rig.app.state.hold_alt(true);
    rig.wheel(beside, -1.0);
    assert!(!rig.app.state.is_alt_down());
    rig.app.state.hold_alt(true);
    rig.send(Event::Window(window::Event::Unfocused));
    assert!(!rig.app.state.is_alt_down());
    // Nothing is said for nothing.
    assert!(rig.ask(Event::Window(window::Event::Unfocused)).is_empty());
}

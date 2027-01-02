//! Undo and the menu of text fields.

use std::time::Duration;

use iced_core::keyboard::{self, Location, Modifiers, key};
use iced_core::mouse::{self, Button};
use iced_core::{Event, input_method};
use iced_widget::text_editor::{Action, Content};
use iced_widget::{column, text};

use super::*;
use crate::float::{Combo, Popover};
use crate::input::edit_menu::{english, kept_down};
use crate::input::{EditMenu, search, text_area};

struct Two {
    name: String,
    code: String,
    note: Content,
    font: Option<String>,
    fonts: Vec<String>,
    heard: Vec<&'static str>,
    set: Set,
}

/// What the program wants.
#[derive(Default)]
struct Set {
    menu: Option<EditMenu>,
    /// A menu for the first field alone.
    own: Option<EditMenu>,
    window: Option<bool>,
    field: Option<bool>,
    disabled: bool,
    /// It writes capitals.
    loud: bool,
    /// It takes a name with a comma.
    takes: bool,
    /// It wants only digits.
    digits: bool,
    popover: bool,
    /// Another field stands at the place of the first one.
    other: bool,
}

#[derive(Debug, Clone)]
enum Said {
    Name(String),
    Code(String),
    Note(Action),
    Font(String),
    Heard(&'static str),
}

type TwoRig = Rig<Two, Said>;

fn view(two: &Two) -> Element<'_, Said> {
    let set = &two.set;
    let label = if set.other { "Other" } else { "Name" };
    let mut name = field(label, &two.name).on_cancel(Said::Heard("cancel"));
    let mut note = text_area("Note", &two.note).lines(6..=6);
    if !set.disabled {
        name = name.on_input(Said::Name);
        note = note.on_action(Said::Note);
    }
    if let Some(undo) = set.field {
        (name, note) = (name.undo(undo), note.undo(undo));
    }
    if let Some(own) = &set.own {
        name = name.menu(own);
    }
    let code = field("Code", &two.code)
        .reveal("Show it")
        .on_input(Said::Code);
    let find = search("Find", &two.name, "Empty it")
        .on_input(Said::Name)
        .on_submit(Said::Heard("found"));
    let font = Combo::new("Font", &two.fonts, two.font.clone(), |font| font);
    let font = Element::from(font).map(Said::Font);
    let more = Popover::new(
        button("More", Some(Said::Heard("more"))),
        "Options",
        set.popover
            .then(|| field("Inside", &two.code).on_input(Said::Code).into()),
        Said::Heard("closed"),
    );
    let page = column![name, note, code, find, font, more, text("Nothing")].spacing(12);
    let mut window = Window::new(page);
    if let Some(menu) = &set.menu {
        window = window.field_menu(menu);
    }
    if let Some(undo) = set.window {
        window = window.field_undo(undo);
    }
    window.into()
}

fn update(two: &mut Two, said: Said) -> Task<Said> {
    match said {
        Said::Name(name) if two.set.takes && name.ends_with(',') => two.name.clear(),
        Said::Name(name) if two.set.digits => {
            two.name = name.chars().filter(char::is_ascii_digit).collect();
        }
        Said::Name(name) if two.set.loud => two.name = name.to_uppercase(),
        Said::Name(name) => two.name = name,
        Said::Code(code) => two.code = code,
        Said::Note(action) => two.note.perform(action),
        Said::Font(font) => two.font = Some(font),
        Said::Heard(what) => two.heard.push(what),
    }
    Task::none()
}

fn two(set: Set) -> TwoRig {
    rcubes_test::load_font(crate::icon::FONT);
    let two = Two {
        name: String::new(),
        code: String::new(),
        note: Content::new(),
        font: None,
        fonts: vec!["Arial".to_owned(), "Fira".to_owned()],
        heard: Vec::new(),
        set,
    };
    Rig::new(two, view, update, (400.0, 700.0))
}

fn with_menu() -> TwoRig {
    two(Set {
        menu: Some(english()),
        ..Set::default()
    })
}

fn at(rig: &mut TwoRig, label: &str) -> Node {
    let mut nodes = nodes(rig).into_iter();
    let found = nodes.find(|node| node.info.label == label);
    found.unwrap_or_else(|| panic!("no {label}"))
}

fn into(rig: &mut TwoRig, label: &str) {
    let node = at(rig, label);
    let mut place = node.bounds.center();
    place.x = node.bounds.x + node.bounds.width * 0.6;
    rig.click(place);
    assert!(at(rig, label).focused, "{label}");
}

fn command(rig: &mut TwoRig, letter: &str) {
    rig.press(Key::Character(letter.into()), Modifiers::COMMAND);
}

fn redo(rig: &mut TwoRig) {
    let keys = Modifiers::COMMAND | Modifiers::SHIFT;
    rig.press(Key::Character("z".into()), keys);
}

pub(super) fn right<App, Message: Clone + Send + 'static>(rig: &mut Rig<App, Message>, at: Point) {
    rig.hold(at, Button::Right);
    rig.let_go(Button::Right);
}

/// The entries of the open menu, and which can be chosen.
fn entries(rig: &mut TwoRig) -> Vec<(String, bool)> {
    let entries = nodes(rig).into_iter();
    let entries = entries.filter(|node| node.info.role == Role::MenuItem);
    entries
        .map(|node| (node.info.label, !node.info.state.disabled))
        .collect()
}

fn enabled(rig: &mut TwoRig) -> Vec<String> {
    let entries = entries(rig).into_iter();
    entries
        .filter(|(_, can)| *can)
        .map(|(name, _)| name)
        .collect()
}

fn choose(rig: &mut TwoRig, entry: &str) {
    let place = at(rig, entry).bounds.center();
    rig.click(place);
    assert!(entries(rig).is_empty(), "it is closed");
}

#[test]
fn a_field_takes_back_and_does_again() {
    let mut rig = two(Set::default());
    into(&mut rig, "Name");
    rig.write("one two");
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "one ");
    // The caret is where it was.
    rig.write("x");
    assert_eq!(rig.app.name, "one x");
    command(&mut rig, "z");
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "");
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "");
    redo(&mut rig);
    assert_eq!(rig.app.name, "one ");
    command(&mut rig, "y");
    assert_eq!(rig.app.name, "one x");
    command(&mut rig, "y");
    assert_eq!(rig.app.name, "one x");
}

#[test]
fn a_pause_begins_a_step_and_marked_words_come_back_marked() {
    let mut rig = two(Set::default());
    into(&mut rig, "Name");
    rig.write("ab");
    crate::clock::pass(Duration::from_secs(3));
    rig.write("cd");
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "ab");
    command(&mut rig, "a");
    rig.write("xy");
    assert_eq!(rig.app.name, "xy");
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "ab");
    rig.write("z");
    assert_eq!(rig.app.name, "z", "it was marked again");
}

#[test]
fn paste_and_cut_are_steps_of_their_own() {
    let mut rig = two(Set::default());
    into(&mut rig, "Name");
    rig.write("ab");
    rig.copy("cd");
    command(&mut rig, "v");
    rig.write("e");
    assert_eq!(rig.app.name, "abcde");
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "abcd");
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "ab");
    command(&mut rig, "a");
    command(&mut rig, "x");
    assert_eq!((rig.app.name.as_str(), rig.copied()), ("", Some("ab")));
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "ab");
}

#[test]
fn the_keyboard_of_the_system_writes_steps_too() {
    let mut rig = two(Set::default());
    into(&mut rig, "Name");
    let commit = |text: &str| Event::InputMethod(input_method::Event::Commit(text.to_owned()));
    rig.send(commit("日本"));
    rig.send(commit(" "));
    rig.send(commit("語"));
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "日本 ");
}

#[test]
fn what_a_program_makes_of_the_text_is_no_step_of_its_own() {
    let mut rig = two(Set {
        loud: true,
        ..Set::default()
    });
    into(&mut rig, "Name");
    rig.write("ab");
    assert_eq!(rig.app.name, "AB");
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "");
    redo(&mut rig);
    assert_eq!(rig.app.name, "AB");
}

#[test]
fn another_text_offers_nothing_of_the_one_before() {
    let mut rig = two(Set {
        takes: true,
        ..Set::default()
    });
    into(&mut rig, "Name");
    rig.write("ab");
    rig.app.name = "filled".to_owned();
    rig.frame();
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "filled");
    rig.named(Named::End);
    rig.write("x,");
    assert_eq!(rig.app.name, "", "the program took it");
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "");

    rig.write("ab");
    rig.app.set.other = true;
    rig.frame();
    into(&mut rig, "Other");
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "ab", "another field");
}

#[test]
fn a_letter_that_is_refused_over_marked_words_can_be_taken_back() {
    let mut rig = two(Set {
        digits: true,
        ..Set::default()
    });
    into(&mut rig, "Name");
    rig.write("12");
    crate::clock::pass(Duration::from_secs(3));
    rig.write("3");
    command(&mut rig, "a");
    rig.write("x");
    assert_eq!(rig.app.name, "");
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "123");
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "12", "and what was before");
}

#[test]
fn many_presses_at_once_are_not_lost() {
    let mut rig = two(Set::default());
    into(&mut rig, "Name");
    for word in ["a ", "b ", "c "] {
        rig.write(word);
    }
    let physical_key = key::Physical::Unidentified(key::NativeCode::Unidentified);
    let z = Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Character("z".into()),
        modified_key: Key::Character("z".into()),
        physical_key,
        location: Location::Standard,
        modifiers: Modifiers::COMMAND,
        text: None,
        repeat: false,
    });
    rig.together(&[z.clone(), z]);
    rig.frame();
    assert_eq!(rig.app.name, "a ");
}

#[test]
fn undo_can_be_turned_off_and_then_the_key_is_free() {
    let heard = |event: &Event| {
        let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event else {
            return None;
        };
        (*key == Key::Character("z".into())).then_some(Said::Heard("z"))
    };
    for (window, field, works) in [
        (None, None, true),
        (Some(false), None, false),
        (None, Some(false), false),
        (Some(false), Some(true), true),
    ] {
        let mut rig = two(Set {
            window,
            field,
            menu: Some(english()),
            ..Set::default()
        })
        .unused(heard);
        for label in ["Name", "Note"] {
            into(&mut rig, label);
            rig.write("a");
            command(&mut rig, "z");
            let text = match label {
                "Name" => rig.app.name.clone(),
                _ => rig.app.note.text(),
            };
            assert_eq!(text.trim_end().is_empty(), works, "{label}");
            assert_eq!(rig.app.heard.is_empty(), works, "{label}");
            rig.app.heard.clear();
            let place = at(&mut rig, label).bounds.center();
            right(&mut rig, place);
            let has = entries(&mut rig).iter().any(|(name, _)| name == "Undo");
            assert_eq!(has, works, "{label}");
            rig.named(Named::Escape);
            rig.app.heard.clear();
        }
    }
}

#[test]
fn a_program_that_gives_no_words_has_no_menu() {
    let mut rig = two(Set::default());
    for label in ["Name", "Note"] {
        let place = at(&mut rig, label).bounds.center();
        right(&mut rig, place);
        assert!(entries(&mut rig).is_empty());
        assert!(!at(&mut rig, label).focused, "a right click does nothing");
        into(&mut rig, label);
        rig.named(Named::ContextMenu);
        assert!(entries(&mut rig).is_empty());
    }
}

#[test]
fn the_menu_opens_with_the_button_and_the_keys() {
    for label in ["Name", "Note", "Code", "Find"] {
        let mut rig = with_menu();
        let place = at(&mut rig, label).bounds.center();
        right(&mut rig, place);
        let all = [
            "Undo",
            "Redo",
            "Cut",
            "Copy",
            "Paste",
            "Delete",
            "Select all",
        ];
        let names: Vec<_> = entries(&mut rig).into_iter().map(|entry| entry.0).collect();
        assert_eq!(names, all, "{label}");
        let menu = at(&mut rig, "Edit");
        assert_eq!(menu.info.role, Role::Menu);
        rig.named(Named::Escape);
        assert!(entries(&mut rig).is_empty(), "{label}");
        assert!(at(&mut rig, label).focused, "{label} has the keyboard");
        assert!(rig.app.heard.is_empty(), "Escape was for the menu");

        rig.named(Named::ContextMenu);
        assert_eq!(entries(&mut rig).len(), all.len(), "{label}");
        rig.named(Named::Escape);
        rig.press(Key::Named(Named::F10), Modifiers::SHIFT);
        assert_eq!(entries(&mut rig).len(), all.len(), "{label}");
    }
}

#[test]
fn the_menu_offers_what_is_possible() {
    let mut rig = with_menu();
    let place = at(&mut rig, "Name").bounds.center();
    right(&mut rig, place);
    let paste: &[&str] = if crate::MAC { &["Paste"] } else { &[] };
    assert_eq!(enabled(&mut rig), paste);
    rig.named(Named::Escape);
    rig.write("one");
    rig.copy("two");
    rig.named(Named::ContextMenu);
    assert_eq!(enabled(&mut rig), ["Undo", "Paste", "Select all"]);
    choose(&mut rig, "Select all");
    rig.named(Named::ContextMenu);
    let more = ["Undo", "Cut", "Copy", "Paste", "Delete", "Select all"];
    assert_eq!(enabled(&mut rig), more);
    choose(&mut rig, "Copy");
    assert_eq!(rig.copied(), Some("one"));
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Cut");
    assert_eq!(rig.app.name, "");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Paste");
    assert_eq!(rig.app.name, "one");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Undo");
    assert_eq!(rig.app.name, "");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Undo");
    assert_eq!(rig.app.name, "one");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Delete");
    assert_eq!(rig.app.name, "", "what was cut is marked again");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Undo");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Redo");
    assert_eq!(rig.app.name, "");
}

#[test]
fn the_menu_can_be_used_with_the_keyboard_alone() {
    let mut rig = with_menu();
    into(&mut rig, "Name");
    rig.write("one");
    rig.named(Named::ContextMenu);
    // Its letter.
    rig.write("a");
    assert!(entries(&mut rig).is_empty());
    assert_eq!(rig.app.name, "one");
    rig.write("x");
    assert_eq!(rig.app.name, "x", "all was marked");
    rig.named(Named::ContextMenu);
    rig.named(Named::Enter);
    assert_eq!(rig.app.name, "one", "the first entry is Undo");
}

#[test]
fn a_right_click_leaves_marked_words_marked_only_below_it() {
    let mut rig = with_menu();
    into(&mut rig, "Name");
    rig.write("one");
    command(&mut rig, "a");
    let bounds = at(&mut rig, "Name").bounds;
    let word = Point::new(bounds.x + 14.0, bounds.center_y());
    right(&mut rig, word);
    assert!(enabled(&mut rig).contains(&"Copy".to_owned()));
    rig.named(Named::Escape);
    // A second click at once is no double click.
    rig.named(Named::End);
    right(&mut rig, word);
    assert!(!enabled(&mut rig).contains(&"Copy".to_owned()));
}

#[test]
fn a_right_click_takes_the_keyboard_from_the_other_field() {
    let mut rig = with_menu();
    into(&mut rig, "Name");
    let note = at(&mut rig, "Note").bounds.center();
    right(&mut rig, note);
    rig.named(Named::Escape);
    rig.write("a");
    assert_eq!(
        (rig.app.name.as_str(), rig.app.note.text().trim_end()),
        ("", "a")
    );
    let name = at(&mut rig, "Name").bounds.center();
    right(&mut rig, name);
    rig.named(Named::Escape);
    rig.write("b");
    assert_eq!(
        (rig.app.name.as_str(), rig.app.note.text().trim_end()),
        ("b", "a")
    );
    // Where nobody takes it, it stays.
    let nothing = rig.find("Nothing");
    right(&mut rig, nothing);
    assert!(at(&mut rig, "Name").focused);
}

/// Lets the password be seen, or hides it.
fn reveal(rig: &mut TwoRig) {
    let eye = at(rig, "Show it").bounds.center();
    rig.click(eye);
}

#[test]
fn a_password_gets_out_only_while_it_is_seen() {
    let mut rig = with_menu();
    into(&mut rig, "Code");
    rig.write("se cret");
    for shown in [false, true, false] {
        rig.copy("before");
        if at(&mut rig, "Show it").info.state.checked != Some(shown) {
            reveal(&mut rig);
        }
        let after = |rig: &TwoRig| {
            let cut = if shown { "" } else { "se cret" };
            assert_eq!(rig.app.code, cut, "shown: {shown}");
            let copied = if shown { "se cret" } else { "before" };
            assert_eq!(rig.copied(), Some(copied), "shown: {shown}");
        };
        // With the keys.
        command(&mut rig, "a");
        command(&mut rig, "x");
        after(&rig);
        if shown {
            command(&mut rig, "z");
        }
        rig.copy("before");
        command(&mut rig, "a");
        command(&mut rig, "c");
        assert_eq!(rig.copied() == Some("se cret"), shown);
        // With the menu.
        rig.copy("before");
        rig.named(Named::ContextMenu);
        let can = enabled(&mut rig);
        assert!(can.contains(&"Delete".to_owned()));
        for entry in ["Copy", "Cut"] {
            assert_eq!(can.contains(&entry.to_owned()), shown, "{entry}");
        }
        let told: Vec<_> = nodes(&mut rig).into_iter().map(|node| node.info).collect();
        assert!(!format!("{told:?}").contains("cret"));
        if shown {
            choose(&mut rig, "Copy");
            assert_eq!(rig.copied(), Some("se cret"));
            rig.copy("before");
            rig.named(Named::ContextMenu);
            choose(&mut rig, "Cut");
            after(&rig);
            command(&mut rig, "z");
        } else {
            rig.named(Named::Escape);
        }
        assert_eq!(rig.app.code, "se cret");
    }
    // A step does not tell where its blanks are.
    command(&mut rig, "z");
    assert_eq!(rig.app.code, "");
}

#[test]
fn a_menu_that_outlives_the_sight_of_a_password_copies_nothing() {
    for entry in ["Copy", "Cut"] {
        let mut rig = with_menu();
        into(&mut rig, "Code");
        rig.write("secret");
        rig.copy("before");
        reveal(&mut rig);
        command(&mut rig, "a");
        rig.named(Named::ContextMenu);
        assert!(enabled(&mut rig).contains(&entry.to_owned()));
        // The program takes the keyboard away, and the text is hidden again.
        let _: Option<()> = rig.result(focus(Id::new("nowhere")));
        rig.frame();
        assert_eq!(at(&mut rig, "Show it").info.state.checked, Some(false));
        assert!(!entries(&mut rig).is_empty(), "the menu is still open");
        choose(&mut rig, entry);
        assert_eq!(
            (rig.copied(), rig.app.code.as_str()),
            (Some("before"), "secret")
        );
    }
}

#[test]
fn a_disabled_field_has_neither() {
    let mut rig = with_menu();
    into(&mut rig, "Name");
    rig.write("a");
    rig.app.set.disabled = true;
    rig.frame();
    for label in ["Name", "Note"] {
        let place = at(&mut rig, label).bounds.center();
        right(&mut rig, place);
        assert!(entries(&mut rig).is_empty(), "{label}");
    }
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "a");
}

#[test]
fn the_menu_goes_when_its_field_is_disabled() {
    for label in ["Name", "Note"] {
        let mut rig = with_menu();
        let place = at(&mut rig, label).bounds.center();
        right(&mut rig, place);
        assert!(!entries(&mut rig).is_empty());
        rig.app.set.disabled = true;
        rig.frame();
        assert!(entries(&mut rig).is_empty(), "{label}");
        rig.app.set.disabled = false;
        rig.frame();
        assert!(entries(&mut rig).is_empty(), "{label}");
    }
}

#[test]
fn a_field_can_have_a_menu_of_its_own() {
    let mut rig = two(Set {
        own: Some(english().keys(|chord| format!("{chord:?}"))),
        ..Set::default()
    });
    let place = at(&mut rig, "Name").bounds.center();
    right(&mut rig, place);
    assert_eq!(entries(&mut rig).len(), 7);
    rig.named(Named::Escape);
    let place = at(&mut rig, "Note").bounds.center();
    right(&mut rig, place);
    assert!(entries(&mut rig).is_empty());
}

#[test]
fn the_words_go_when_the_program_takes_them_back() {
    let mut rig = with_menu();
    rig.app.set.menu = None;
    rig.frame();
    let place = at(&mut rig, "Name").bounds.center();
    right(&mut rig, place);
    assert!(entries(&mut rig).is_empty());
}

#[test]
fn fields_in_other_blocks_have_it_too() {
    // The search field. Its Escape still empties it, and then there is nothing to take back.
    let mut rig = with_menu();
    into(&mut rig, "Find");
    rig.write("one two");
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "one ");
    rig.named(Named::Escape);
    assert_eq!(rig.app.name, "");
    command(&mut rig, "z");
    assert_eq!(rig.app.name, "");

    // The combo, which keeps its text itself.
    while !at(&mut rig, "Font").focused {
        rig.named(Named::Tab);
    }
    rig.write("Ari x");
    command(&mut rig, "z");
    assert_eq!(
        at(&mut rig, "Font").info.state.value.as_deref(),
        Some("Ari ")
    );

    // A field in the overlay of iced.
    let mut rig = with_menu();
    rig.app.set.popover = true;
    rig.frame();
    let place = at(&mut rig, "Inside").bounds.center();
    right(&mut rig, place);
    assert_eq!(entries(&mut rig).len(), 7);
    rig.named(Named::Escape);
    assert!(rig.app.heard.is_empty(), "only the menu was closed");
    rig.write("ab");
    command(&mut rig, "z");
    assert_eq!(rig.app.code, "");
}

/// The rows of the open list of the combo.
fn rows(rig: &mut TwoRig) -> Vec<String> {
    let rows = nodes(rig).into_iter();
    let rows = rows.filter(|node| node.info.role == Role::ListItem);
    rows.map(|node| node.info.label).collect()
}

fn find(rig: &mut TwoRig) -> Option<String> {
    at(rig, "Font").info.state.value
}

#[test]
fn a_combo_has_the_menu_for_what_is_typed() {
    let mut rig = with_menu();
    let place = at(&mut rig, "Font").bounds.center();
    right(&mut rig, place);
    assert_eq!(entries(&mut rig).len(), 7);
    assert!(rows(&mut rig).is_empty(), "the list stays closed");
    rig.named(Named::Escape);
    assert!(entries(&mut rig).is_empty());
    assert!(at(&mut rig, "Font").focused);

    // Its list stays open below the menu, and the keys are for the menu alone.
    rig.write("ari");
    assert_eq!(rows(&mut rig), ["Arial"]);
    right(&mut rig, place);
    assert_eq!(rows(&mut rig), ["Arial"]);
    assert_eq!(enabled(&mut rig)[0], "Undo");
    rig.named(Named::ArrowDown);
    kept_down(Named::Escape)
        .into_iter()
        .for_each(|event| rig.send(event));
    assert!(entries(&mut rig).is_empty());
    assert_eq!(rows(&mut rig), ["Arial"], "Escape was for the menu");
    assert_eq!(find(&mut rig).as_deref(), Some("ari"));

    rig.named(Named::ContextMenu);
    choose(&mut rig, "Select all");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Cut");
    assert_eq!(rig.copied(), Some("ari"));
    assert_eq!(find(&mut rig).as_deref(), Some(""));
    assert_eq!(rows(&mut rig).len(), 2);
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Undo");
    assert_eq!(find(&mut rig).as_deref(), Some("ari"));
    assert_eq!(rows(&mut rig), ["Arial"]);
    rig.named(Named::Enter);
    assert_eq!(rig.app.font.as_deref(), Some("Arial"));
    // What was typed for the last search is gone, and with it its steps.
    rig.named(Named::ContextMenu);
    assert!(!enabled(&mut rig).contains(&"Undo".to_owned()));
}

#[test]
fn a_second_right_click_leaves_the_list_of_a_combo_open() {
    let mut rig = with_menu();
    let place = at(&mut rig, "Font").bounds.center();
    right(&mut rig, place);
    rig.named(Named::Escape);
    rig.write("ari");
    right(&mut rig, place);
    // Beside the menu, which opened to the right of the pointer.
    right(&mut rig, place - iced_core::Vector::new(20.0, 0.0));
    assert_eq!(entries(&mut rig).len(), 7);
    assert_eq!(rows(&mut rig), ["Arial"]);
    assert_eq!(find(&mut rig).as_deref(), Some("ari"));
    choose(&mut rig, "Undo");
    assert_eq!(find(&mut rig).as_deref(), Some(""));
}

#[test]
fn a_right_click_beside_the_menu_chooses_no_row_below_it() {
    let mut rig = with_menu();
    let field = at(&mut rig, "Font").bounds;
    right(&mut rig, field.center());
    rig.named(Named::Escape);
    rig.write("ari");
    let row = at(&mut rig, "Arial").bounds;
    right(&mut rig, field.center());
    // The menu opened to the right of the pointer, so the row can be seen beside it.
    right(&mut rig, Point::new(row.x + 8.0, row.center_y()));
    assert!(entries(&mut rig).is_empty());
    assert_eq!(rig.app.font, None);
}

#[test]
fn what_is_pasted_into_a_closed_combo_opens_its_list() {
    let mut rig = with_menu();
    rig.copy("fir");
    let place = at(&mut rig, "Font").bounds.center();
    right(&mut rig, place);
    choose(&mut rig, "Paste");
    assert_eq!(rows(&mut rig), ["Fira"]);
    rig.named(Named::Enter);
    assert_eq!(rig.app.font.as_deref(), Some("Fira"));
}

#[test]
fn a_combo_that_found_nothing_hears_escape_after_the_menu() {
    let mut rig = with_menu();
    let place = at(&mut rig, "Font").bounds.center();
    rig.click(place);
    rig.write("xyz");
    rig.named(Named::ContextMenu);
    kept_down(Named::Escape)
        .into_iter()
        .for_each(|event| rig.send(event));
    assert_eq!(find(&mut rig).as_deref(), Some("xyz"));
}

fn typed(rig: &TwoRig) -> String {
    rig.app.note.text().trim_end_matches('\n').to_owned()
}

#[test]
fn several_lines_take_back_and_do_again() {
    let mut rig = two(Set::default());
    into(&mut rig, "Note");
    rig.write("one two");
    rig.named(Named::Enter);
    rig.write("three");
    let whole = "one two\nthree";
    assert_eq!(typed(&rig), whole);
    let mut seen = Vec::new();
    for _ in 0..5 {
        command(&mut rig, "z");
        seen.push(rig.app.note.text());
    }
    assert_eq!(seen[0], "one two\n");
    assert_eq!(seen[1].trim_end(), "one two");
    assert_eq!(seen[2].trim_end_matches('\n'), "one ");
    assert_eq!(seen[3].trim_end(), "");
    for _ in 0..4 {
        redo(&mut rig);
    }
    assert_eq!(typed(&rig), whole);
    rig.write("!");
    assert_eq!(typed(&rig), "one two\nthree!", "the caret is there");
}

#[test]
fn a_change_in_the_middle_comes_back_at_its_place() {
    let text = "The first line is long enough to be broken into several of them in this field.\n\n\
                Ünïcödé 日本語 and\ttabs\n    indented  \nlast";
    let mut rig = two(Set::default());
    rig.app.note = Content::with_text(text);
    into(&mut rig, "Note");
    let before = rig.app.note.text();
    // At many places, marked and not.
    for steps in [0, 1, 7, 30, 61, 78, 80, 84, 88, 95, 104] {
        rig.press(Key::Named(Named::Home), super::area::JUMP);
        for _ in 0..steps {
            rig.named(Named::ArrowRight);
        }
        for marked in [0, 1, 6, 25] {
            for _ in 0..marked {
                rig.press(Key::Named(Named::ArrowRight), Modifiers::SHIFT);
            }
            let caret = rig.app.note.cursor();
            rig.write("x");
            let after = rig.app.note.text();
            command(&mut rig, "z");
            assert_eq!(rig.app.note.text(), before, "{steps} {marked}");
            assert_eq!(rig.app.note.cursor(), caret, "{steps} {marked}");
            redo(&mut rig);
            assert_eq!(rig.app.note.text(), after, "{steps} {marked}");
            command(&mut rig, "z");
            assert_eq!(rig.app.note.text(), before, "{steps} {marked}");
            if marked > 0 {
                rig.named(Named::ArrowLeft);
            }
        }
    }
}

#[test]
fn several_lines_of_another_text_have_no_steps() {
    let mut rig = two(Set::default());
    into(&mut rig, "Note");
    rig.write("ab");
    rig.app.note = Content::with_text("other");
    rig.frame();
    command(&mut rig, "z");
    assert_eq!(typed(&rig), "other");
    rig.write("ab");
    rig.app.note = Content::new();
    rig.frame();
    command(&mut rig, "z");
    assert_eq!(typed(&rig), "");
}

#[test]
fn several_lines_with_any_end_of_a_line_come_back() {
    for (text, lines) in [
        ("p1\rp2\nend", 3),
        ("p1\r\r\nend", 3),
        ("a\r\nb\r\n\r\nc", 4),
        ("a\n\rb\n\n\rc", 4),
        ("a\u{b}b\u{c}c\u{85}d", 1),
        ("a\u{2028}b\u{2029}c", 1),
    ] {
        let mut rig = with_menu();
        into(&mut rig, "Note");
        rig.write("one ");
        rig.copy(text);
        command(&mut rig, "v");
        let whole = format!("one {text}");
        assert_eq!(rig.app.note.text(), whole);
        assert_eq!(rig.app.note.line_count(), lines, "{text:?}");
        // From each place, and back to it.
        for steps in 0..8 {
            rig.press(Key::Named(Named::Home), super::area::JUMP);
            for _ in 0..steps {
                rig.named(Named::ArrowRight);
            }
            let before = rig.app.note.text();
            rig.press(Key::Named(Named::F10), Modifiers::SHIFT);
            assert_eq!(entries(&mut rig).len(), 7, "{text:?}");
            rig.named(Named::Escape);
            rig.write("x");
            command(&mut rig, "z");
            assert_eq!(rig.app.note.text(), before, "{text:?} {steps}");
        }
        command(&mut rig, "z");
        assert_eq!(rig.app.note.text().trim_end(), "one", "{text:?}");
        redo(&mut rig);
        assert_eq!(rig.app.note.text(), whole, "{text:?}");
    }
}

#[test]
fn an_empty_line_between_two_kinds_of_ends_stays_in_the_way() {
    // The line in the middle is empty, and its two ends together would be one.
    let mut rig = with_menu();
    into(&mut rig, "Note");
    rig.copy("p1\rp2\nend");
    command(&mut rig, "v");
    rig.named(Named::ArrowUp);
    rig.named(Named::End);
    rig.named(Named::Backspace);
    rig.named(Named::Backspace);
    assert_eq!(rig.app.note.text(), "p1\r\nend");
    assert_eq!(rig.app.note.line_count(), 3);
    rig.press(Key::Named(Named::Home), super::area::JUMP);
    rig.press(Key::Named(Named::End), super::area::JUMP);
    rig.press(Key::Named(Named::F10), Modifiers::SHIFT);
    assert_eq!(entries(&mut rig).len(), 7);
    rig.named(Named::Escape);
    rig.write("!");
    command(&mut rig, "z");
    assert_eq!(rig.app.note.text(), "p1\r\nend");
    command(&mut rig, "z");
    assert_eq!(rig.app.note.text(), "p1\rp2\nend");
}

#[test]
fn the_menu_offers_no_step_of_another_text() {
    let mut rig = with_menu();
    into(&mut rig, "Note");
    rig.write("ab");
    rig.app.note = Content::with_text("other");
    rig.frame();
    rig.named(Named::ContextMenu);
    assert!(!enabled(&mut rig).contains(&"Undo".to_owned()));
}

#[test]
fn the_menu_of_several_lines_does_what_it_says() {
    let mut rig = with_menu();
    into(&mut rig, "Note");
    rig.write("one");
    rig.named(Named::Enter);
    rig.write("two");
    rig.copy("x");
    rig.named(Named::ContextMenu);
    assert_eq!(enabled(&mut rig), ["Undo", "Paste", "Select all"]);
    choose(&mut rig, "Select all");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Cut");
    assert_eq!((typed(&rig).as_str(), rig.copied()), ("", Some("one\ntwo")));
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Paste");
    assert_eq!(typed(&rig), "one\ntwo");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Undo");
    assert_eq!(typed(&rig), "");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Undo");
    assert_eq!(typed(&rig), "one\ntwo");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Delete");
    assert_eq!(typed(&rig), "");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Undo");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Redo");
    assert_eq!(typed(&rig), "");
}

#[test]
fn a_right_click_puts_the_caret_into_the_line_below_it() {
    let mut rig = with_menu();
    rig.app.note = Content::with_text("one\ntwo\nthree");
    rig.frame();
    let bounds = at(&mut rig, "Note").bounds;
    // As high as the label, which has the same size.
    let high = rig.texts()[1].1.height;
    let line = |at: f32| Point::new(bounds.x + 14.0, bounds.y + 8.0 + high * (at + 0.5));
    let two = line(1.0);
    right(&mut rig, two);
    assert_eq!(rig.app.note.cursor().position.line, 1);
    rig.named(Named::Escape);
    rig.press(Key::Named(Named::End), Modifiers::SHIFT);
    right(&mut rig, two);
    assert!(
        enabled(&mut rig).contains(&"Copy".to_owned()),
        "still marked"
    );
    rig.named(Named::Escape);
    let one = line(0.0);
    right(&mut rig, one);
    assert!(!enabled(&mut rig).contains(&"Copy".to_owned()));
    assert_eq!(rig.app.note.cursor().position.line, 0);
}

#[test]
fn a_right_click_beside_a_field_is_not_for_it() {
    let mut rig = with_menu();
    let nothing = rig.find("Nothing");
    right(&mut rig, nothing);
    assert!(entries(&mut rig).is_empty());
    let messages = rig.ask(Event::Mouse(mouse::Event::ButtonPressed(Button::Left)));
    assert!(messages.is_empty());
}

#[test]
fn what_is_pasted_can_have_a_message_of_its_own() {
    #[derive(Clone)]
    enum Says {
        Typed(String),
        Pasted(String),
    }
    type Names = (String, usize);
    let view = |app: &Names| -> Element<'_, Says> {
        let name = field("To", app.0.clone());
        let name = name.on_input(Says::Typed).on_paste(Says::Pasted);
        Window::new(name).field_menu(&english()).into()
    };
    let update = |app: &mut Names, says| {
        match says {
            Says::Typed(text) => app.0 = text,
            Says::Pasted(text) => (app.0, app.1) = (text, app.1 + 1),
        }
        Task::none()
    };
    rcubes_test::load_font(crate::icon::FONT);
    let mut rig = Rig::new((String::new(), 0), view, update, (300.0, 300.0));
    rig.named(Named::Tab);
    rig.write("ab");
    assert_eq!(rig.app, ("ab".into(), 0));
    rig.press(Key::Character("a".into()), Modifiers::COMMAND);
    rig.press(Key::Character("c".into()), Modifiers::COMMAND);
    rig.named(Named::End);
    rig.press(Key::Character("v".into()), Modifiers::COMMAND);
    assert_eq!(rig.app, ("abab".into(), 1), "with the keys");
    rig.named(Named::ArrowLeft);
    rig.named(Named::ContextMenu);
    let paste = rig.find("Paste");
    rig.click(paste);
    rig.frame();
    assert_eq!(rig.app, ("abaabb".into(), 2), "from the menu, at the caret");
    rig.press(Key::Character("z".into()), Modifiers::COMMAND);
    rig.frame();
    assert_eq!(rig.app, ("abab".into(), 2), "and it can be taken back");
}

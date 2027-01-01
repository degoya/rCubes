use iced_core::keyboard::key::{NativeCode, Physical};
use iced_core::keyboard::{self, Key, Location, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::{Event as Input, Point, Rectangle, Vector, touch};
use iced_runtime::Task;
use iced_widget::{button, column};
use rcubes_test::{Element, Rig};

use super::{Chip, Chips, Event};
use crate::access::{self, Node, Role};
use crate::focus::{Stop, Window};
use crate::input::edit_menu::{english, kept_down};
use crate::look;

#[derive(Default)]
struct App {
    labels: Vec<String>,
    typed: String,
    said: Vec<Event>,
    look: Option<look::Chips>,
    locked: bool,
    /// The program does nothing of what it hears.
    deaf: bool,
    /// Its fields have a menu.
    menu: bool,
}

fn chip(label: &String) -> Chip<'_> {
    let chip = Chip::new(label);
    match label.as_str() {
        "Fixed" => chip.fixed(),
        "Wrong" => chip.wrong("not known"),
        "Far" => chip.note("external"),
        _ => chip,
    }
}

fn plain(label: &str) -> Stop<'_, Event> {
    let message = Event::Typed(label.to_owned());
    Stop::button(
        button(label).on_press(message.clone()),
        label,
        Some(message),
    )
}

fn view(app: &App) -> Element<'_, Event> {
    let chips: Vec<_> = app.labels.iter().map(chip).collect();
    let mut field = Chips::new("Labels", chips, &app.typed, |event| event)
        .cross("Remove")
        .placeholder("Add a label")
        .enabled(!app.locked);
    if let Some(look) = &app.look {
        field = field.look(look.clone());
    }
    let page = column![plain("First"), field, plain("Last")];
    let window = Window::new(page.spacing(10).padding(10));
    if app.menu {
        window.field_menu(&english()).into()
    } else {
        window.into()
    }
}

fn with(labels: &[&str], typed: &str) -> Rig<App, Event> {
    shown(
        App {
            labels: labels.iter().map(|label| (*label).to_owned()).collect(),
            typed: typed.to_owned(),
            ..App::default()
        },
        (400.0, 300.0),
    )
}

fn shown(app: App, size: (f32, f32)) -> Rig<App, Event> {
    rcubes_test::load_font(crate::icon::FONT);
    let update = |app: &mut App, event: Event| {
        app.said.push(event.clone());
        if !app.deaf {
            event.apply(&mut app.labels, &mut app.typed);
        }
        Task::none()
    };
    Rig::new(app, view, update, size)
}

/// The keyboard is in the field.
fn rig(labels: &[&str], typed: &str) -> Rig<App, Event> {
    let mut rig = with(labels, typed);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Labels");
    rig
}

fn nodes(rig: &mut Rig<App, Event>) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

/// What has the keyboard. It is never at two places.
fn focused(rig: &mut Rig<App, Event>) -> String {
    let mut nodes = nodes(rig);
    nodes.retain(|node| node.focused);
    assert!(nodes.len() <= 1, "at one place only: {nodes:?}");
    nodes.pop().map(|node| node.info.label).unwrap_or_default()
}

fn node(rig: &mut Rig<App, Event>, label: &str) -> Node {
    let nodes = nodes(rig);
    let found = nodes.iter().find(|node| node.info.label == label);
    found
        .unwrap_or_else(|| panic!("no {label}: {nodes:?}"))
        .clone()
}

fn cross(rig: &mut Rig<App, Event>, label: &str) -> Rectangle {
    let nodes = nodes(rig);
    let is_its = |node: &&Node| {
        node.info.label == "Remove" && node.info.description.as_deref() == Some(label)
    };
    nodes.iter().find(is_its).expect("its cross").bounds
}

fn held(rig: &mut Rig<App, Event>, key: Named) {
    rig.send(Input::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(key),
        modified_key: Key::Named(key),
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: Location::Standard,
        modifiers: Modifiers::empty(),
        text: None,
        repeat: true,
    }));
}

fn down(key: Key, text: Option<&str>) -> Input {
    Input::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: Location::Standard,
        modifiers: Modifiers::empty(),
        text: text.map(Into::into),
        repeat: false,
    })
}

fn paste(rig: &mut Rig<App, Event>, text: &str) {
    rig.copy(text);
    rig.press(Key::Character("v".into()), Modifiers::COMMAND);
}

const THREE: [&str; 3] = ["Ada", "Ben", "Cleo"];

#[test]
fn every_chip_is_reached_with_the_arrows() {
    let mut rig = rig(&THREE, "");
    for (key, to) in [
        (Named::ArrowLeft, "Cleo"),
        (Named::ArrowLeft, "Ben"),
        (Named::ArrowLeft, "Ada"),
        (Named::ArrowLeft, "Ada"),
        (Named::End, "Cleo"),
        (Named::Home, "Ada"),
        (Named::ArrowRight, "Ben"),
        (Named::ArrowRight, "Cleo"),
        (Named::ArrowRight, "Labels"),
        (Named::Backspace, "Cleo"),
        (Named::Escape, "Labels"),
    ] {
        rig.named(key);
        assert_eq!(focused(&mut rig), to, "{key:?}");
    }
    assert_eq!(rig.app.labels, THREE, "nothing happened to them");
}

#[test]
fn delete_takes_a_chip_out_and_the_keyboard_stays_beside_it() {
    for key in [Named::Delete, Named::Backspace] {
        let mut rig = rig(&THREE, "");
        rig.named(Named::ArrowLeft);
        rig.named(Named::ArrowLeft);
        rig.named(key);
        assert_eq!(rig.app.labels, ["Ada", "Cleo"]);
        assert_eq!(focused(&mut rig), "Cleo", "the one behind it");
        rig.named(key);
        assert_eq!(focused(&mut rig), "Ada", "else the last one");
        rig.named(key);
        assert!(rig.app.labels.is_empty());
        assert_eq!(focused(&mut rig), "Labels", "else the field");
        rig.write("x");
        assert_eq!(rig.app.typed, "x");
    }
}

#[test]
fn a_key_that_is_held_takes_nobody_out() {
    let mut rig = rig(&THREE, "ab");
    for _ in 0..5 {
        held(&mut rig, Named::Backspace);
    }
    // The text is gone, and there it ends.
    assert_eq!((rig.app.typed.as_str(), rig.app.labels.len()), ("", 3));
    assert_eq!(focused(&mut rig), "Labels");
    rig.named(Named::Backspace);
    assert_eq!(focused(&mut rig), "Cleo");
    for key in [Named::Backspace, Named::Delete, Named::Enter] {
        held(&mut rig, key);
        assert_eq!(rig.app.labels, THREE, "{key:?}");
    }
}

#[test]
fn enter_and_f2_open_a_chip_and_what_was_typed_becomes_one() {
    for key in [Named::Enter, Named::F2] {
        let mut rig = rig(&THREE, "Dora");
        rig.named(Named::Home);
        rig.named(Named::ArrowLeft);
        rig.named(Named::ArrowLeft);
        assert_eq!(focused(&mut rig), "Ben");
        rig.named(key);
        assert_eq!(rig.app.labels, ["Ada", "Cleo", "Dora"]);
        assert_eq!(rig.app.typed, "Ben");
        assert_eq!(focused(&mut rig), "Labels");
        rig.write("t");
        assert_eq!(rig.app.typed, "Bent", "the caret is at its end");
    }
}

#[test]
fn enter_makes_a_chip_and_with_nothing_typed_opens_the_last_one() {
    let mut rig = rig(&["Ada"], " Ben ");
    rig.named(Named::Enter);
    assert_eq!(
        (rig.app.labels.join("+"), rig.app.typed.as_str()),
        ("Ada+Ben".into(), "")
    );
    rig.named(Named::Enter);
    assert_eq!(
        (rig.app.labels.join("+"), rig.app.typed.as_str()),
        ("Ada".into(), "Ben")
    );
}

#[test]
fn typing_goes_on_in_the_field() {
    let mut rig = rig(&THREE, "ab");
    rig.named(Named::Home);
    rig.named(Named::ArrowLeft);
    assert_eq!(focused(&mut rig), "Cleo");
    rig.write("c");
    assert_eq!(
        (focused(&mut rig).as_str(), rig.app.typed.as_str()),
        ("Labels", "abc")
    );
    // With another key held these are no keys of the chips.
    rig.named(Named::Home);
    rig.press(Key::Named(Named::ArrowLeft), Modifiers::SHIFT);
    assert_eq!(focused(&mut rig), "Labels");
}

/// In the middle of a text and where something is marked the field has its keys itself.
#[test]
fn a_key_means_a_chip_only_at_the_start_of_the_text() {
    let mut rig = rig(&THREE, "ab");
    rig.named(Named::ArrowLeft);
    assert_eq!(focused(&mut rig), "Labels");
    rig.named(Named::Backspace);
    assert_eq!(
        (focused(&mut rig).as_str(), rig.app.typed.as_str()),
        ("Labels", "b")
    );
    rig.press(Key::Character("a".into()), Modifiers::COMMAND);
    rig.named(Named::Backspace);
    assert_eq!(
        (focused(&mut rig).as_str(), rig.app.typed.as_str()),
        ("Labels", "")
    );
    // Without chips there is nowhere to go.
    let mut alone = self::rig(&[], "");
    for key in [Named::ArrowLeft, Named::Backspace] {
        alone.named(key);
        assert_eq!(focused(&mut alone), "Labels");
    }
    alone.named(Named::Enter);
    assert!(alone.app.labels.is_empty() && alone.app.typed.is_empty());
}

#[test]
fn tab_passes_the_chips_over_and_goes_on_from_one() {
    let mut rig = rig(&THREE, "");
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Last");
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    assert_eq!(focused(&mut rig), "Labels");
    rig.named(Named::ArrowLeft);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Last");
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    rig.named(Named::ArrowLeft);
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    assert_eq!(focused(&mut rig), "Labels");
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    assert_eq!(focused(&mut rig), "First");
}

#[test]
fn a_separator_ends_a_chip() {
    let mut rig = rig(&[], "");
    rig.write("Ada; Ben,");
    assert_eq!(
        (rig.app.labels.join("+"), rig.app.typed.as_str()),
        ("Ada+Ben".into(), "")
    );
    rig.write(";;");
    assert_eq!((rig.app.labels.len(), rig.app.typed.as_str()), (2, ""));
    // In the middle of a text what stands behind it stays, with the caret before it.
    rig.write("CleoDora");
    for _ in 0..4 {
        rig.named(Named::ArrowLeft);
    }
    rig.write(";x");
    assert_eq!(
        (rig.app.labels.join("+"), rig.app.typed.as_str()),
        ("Ada+Ben+Cleo".into(), "xDora")
    );
}

/// A fast hand, or a slow machine: all of it comes with one frame.
#[test]
fn what_comes_within_one_frame_gets_all_its_chips() {
    let mut rig = rig(&[], "");
    let letters: Vec<_> = "a;b;cd;e"
        .chars()
        .map(|letter| {
            let letter = letter.to_string();
            down(Key::Character(letter.as_str().into()), Some(&letter))
        })
        .chain([down(Key::Named(Named::Enter), None)])
        .collect();
    rig.together(&letters);
    assert_eq!(
        (rig.app.labels.join("+"), rig.app.typed.as_str()),
        ("a+b+cd+e".into(), "")
    );
    // From the back, one after the other.
    let keys = [Named::Backspace, Named::Backspace, Named::Backspace];
    rig.together(&keys.map(|key| down(Key::Named(key), None)));
    assert_eq!(rig.app.labels.join("+"), "a+b");
    assert_eq!(focused(&mut rig), "b");
}

#[test]
fn what_is_pasted_becomes_one_chip_for_each_part() {
    let mut rig = rig(&["Ada"], "typed");
    paste(&mut rig, "Ben\r\nCleo Cotta\n\n Dora\tEve; Finn\n");
    let all = ["Ada", "Ben", "Cleo Cotta", "Dora", "Eve", "Finn"];
    assert_eq!(rig.app.labels, all);
    assert_eq!(rig.app.typed, "typed", "it stays");
    assert_eq!(rig.app.said.len(), 1, "all at once");
    // One piece goes to the caret.
    paste(&mut rig, " on");
    assert_eq!(
        (rig.app.typed.as_str(), rig.app.labels.len()),
        ("typed on", 6)
    );
    // Also from a chip.
    rig.named(Named::Home);
    rig.named(Named::ArrowLeft);
    paste(&mut rig, "Gus;Hal");
    assert_eq!(rig.app.labels[6..], ["Gus", "Hal"]);
    assert_eq!(focused(&mut rig), "Labels");
}

/// What the hand types right before and after it is there, too.
#[test]
fn nothing_is_lost_around_what_is_pasted() {
    let mut rig = rig(&[], "a");
    rig.copy("One\nTwo");
    let v = Key::Character("v".into());
    let pasted = Input::Keyboard(keyboard::Event::KeyPressed {
        key: v.clone(),
        modified_key: v,
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: Location::Standard,
        modifiers: Modifiers::COMMAND,
        text: None,
        repeat: false,
    });
    let letter = |letter: &str| down(Key::Character(letter.into()), Some(letter));
    rig.together(&[letter("b"), pasted, letter("c")]);
    assert_eq!(
        (rig.app.labels.join("+"), rig.app.typed.as_str()),
        ("One+Two".into(), "abc")
    );
}

#[test]
fn thousands_that_are_pasted_are_all_there() {
    let mut rig = rig(&[], "");
    let all: Vec<_> = (0..5000)
        .map(|at| format!("name{at}@example.org"))
        .collect();
    paste(&mut rig, &all.join("\n"));
    assert_eq!(rig.app.labels, all);
    let field = node(&mut rig, "Last").bounds.y;
    assert!(field < 200.0, "the field does not grow for ever: {field}");
    // The last ones are in sight, and only what is in sight is told.
    let mut told = nodes(&mut rig);
    told.retain(|node| node.info.role == Role::ListItem);
    assert!(told.len() < 30, "{}", told.len());
    let last = told.last().expect("some");
    assert_eq!(last.info.state.position, Some((5000, 5000)));
    rig.named(Named::ArrowLeft);
    rig.named(Named::Home);
    assert_eq!(node(&mut rig, &all[0]).info.state.position, Some((1, 5000)));
    assert_eq!(focused(&mut rig), all[0]);
}

#[test]
fn the_pointer_takes_out_opens_and_goes_to_a_chip() {
    let mut rig = with(&THREE, "");
    let ben = node(&mut rig, "Ben").bounds;
    rig.click(ben.position() + Vector::new(10.0, 12.0));
    assert_eq!(focused(&mut rig), "Ben");
    let ben = cross(&mut rig, "Ben");
    assert!(ben.width >= 24.0 && ben.height >= 24.0, "{ben:?}");
    // It comes up elsewhere.
    rig.hold(ben.center(), Button::Left);
    rig.point(Point::new(390.0, 290.0));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.labels, THREE);
    rig.click(ben.center());
    assert_eq!(rig.app.labels, ["Ada", "Cleo"]);
    assert_eq!(focused(&mut rig), "Labels");
    let ada = node(&mut rig, "Ada").bounds.position() + Vector::new(10.0, 12.0);
    rig.click(ada);
    rig.click(ada);
    assert_eq!(
        (rig.app.labels.join("+"), rig.app.typed.as_str()),
        ("Cleo".into(), "Ada")
    );
    // Beside the chips one types.
    let field = node(&mut rig, "Labels").bounds;
    rig.click(Point::new(field.x + field.width - 2.0, field.center_y()));
    assert_eq!(focused(&mut rig), "Labels");
}

#[test]
fn a_finger_takes_one_out_and_a_second_one_changes_nothing() {
    let mut rig = with(&THREE, "");
    let (ben, ada) = (cross(&mut rig, "Ben"), cross(&mut rig, "Ada"));
    let press = |id, position| {
        let id = touch::Finger(id);
        Input::Touch(touch::Event::FingerPressed { id, position })
    };
    let lift = |id, position| {
        let id = touch::Finger(id);
        Input::Touch(touch::Event::FingerLifted { id, position })
    };
    rig.send(press(1, ben.center()));
    rig.send(press(2, ada.center()));
    rig.send(lift(2, ada.center()));
    assert_eq!(rig.app.labels, THREE);
    rig.send(lift(1, ben.center()));
    assert_eq!(rig.app.labels, ["Ada", "Cleo"]);
}

#[test]
fn what_is_fixed_or_locked_stays() {
    let mut rig = rig(&["Ada", "Fixed"], "");
    let nodes = nodes(&mut rig);
    let crosses = nodes.iter().filter(|node| node.info.label == "Remove");
    assert_eq!(crosses.count(), 1);
    rig.named(Named::ArrowLeft);
    for key in [Named::Delete, Named::Enter, Named::F2] {
        rig.named(key);
        assert_eq!(
            (rig.app.labels.len(), focused(&mut rig).as_str()),
            (2, "Fixed")
        );
    }
    let mut locked = shown(
        App {
            labels: vec!["Ada".into()],
            locked: true,
            ..App::default()
        },
        (400.0, 300.0),
    );
    let place = node(&mut locked, "Ada").bounds;
    locked.click(place.center());
    locked.click(Point::new(place.x + place.width - 8.0, place.center_y()));
    locked.named(Named::Tab);
    locked.named(Named::Tab);
    assert_eq!(focused(&mut locked), "Last");
    assert_eq!(locked.app.labels, ["Ada"]);
    let told = node(&mut locked, "Ada").info.state;
    assert!(told.disabled);
}

#[test]
fn a_screen_reader_hears_what_a_chip_is() {
    let mut rig = with(&["Ada", "Wrong", "Far"], "x");
    let list = nodes(&mut rig);
    let list = list.iter().find(|node| node.info.role == Role::List);
    assert_eq!(list.expect("a list").info.label, "Labels");
    let wrong = node(&mut rig, "Wrong").info;
    assert_eq!(wrong.role, Role::ListItem);
    assert_eq!(wrong.description.as_deref(), Some("not known"));
    assert_eq!(
        (wrong.state.invalid, wrong.state.position),
        (true, Some((2, 3)))
    );
    assert!(!node(&mut rig, "Far").info.state.invalid);
    let field = node(&mut rig, "Labels").info;
    assert_eq!(field.role, Role::Field);
    assert_eq!(field.state.value.as_deref(), Some("x"));
    // Never by the colour alone.
    let texts = rig.texts();
    for words in ["Wrong \u{b7} not known", "Far \u{b7} external"] {
        assert!(
            texts.iter().any(|(text, _)| text == words),
            "{words}: {texts:?}"
        );
    }
}

#[test]
fn long_words_are_shortened_and_the_chosen_one_shows_all_it_can() {
    let long = "A very long name of somebody who has far too many given names";
    let mut rig = rig(&[long], "");
    let shows = |rig: &mut Rig<App, Event>| {
        let texts = rig.texts();
        let mut texts = texts.into_iter().map(|(text, _)| text);
        texts.find(|text| text.starts_with("A very")).expect("it")
    };
    assert!(shows(&mut rig).ends_with('\u{2026}'));
    assert_eq!(node(&mut rig, long).info.label, long);
    rig.named(Named::ArrowLeft);
    let more = shows(&mut rig);
    assert!(more.len() > 40, "{more}");
    // With the pointer there is a hint.
    rig.named(Named::Escape);
    let place = node(&mut rig, long).bounds;
    rig.point(place.position() + Vector::new(20.0, 12.0));
    rig.now += std::time::Duration::from_secs(2);
    rig.frame();
    rig.now += std::time::Duration::from_secs(2);
    rig.frame();
    let hints = nodes(&mut rig);
    let hint = hints.iter().find(|node| node.info.role == Role::Tooltip);
    assert_eq!(hint.expect("a hint").info.label, long);
    assert!(place.width <= 240.0);
}

/// In narrow and low windows, at each size of the words.
#[test]
fn nothing_is_cut_off_in_a_narrow_window() {
    for width in [120.0, 160.0, 320.0] {
        let labels = ["Ada Example", "Wrong", "Far", "A rather long name"];
        let app = App {
            labels: labels.map(str::to_owned).to_vec(),
            ..App::default()
        };
        let mut rig = shown(app, (width, 300.0));
        for node in nodes(&mut rig) {
            let place = node.bounds;
            assert!(
                place.x >= 0.0 && place.x + place.width <= width + 0.01,
                "{width}: {node:?}"
            );
        }
        let mut chips = nodes(&mut rig);
        chips.retain(|node| node.info.role == Role::ListItem);
        for (at, one) in chips.iter().enumerate() {
            assert!(one.bounds.height >= 24.0);
            for other in &chips[at + 1..] {
                assert!(one.bounds.intersection(&other.bounds).is_none());
            }
        }
    }
}

#[test]
fn more_lines_than_fit_scroll() {
    let labels: Vec<_> = (0..40).map(|at| format!("Label {at}")).collect();
    let app = App {
        labels,
        ..App::default()
    };
    let mut rig = shown(app, (300.0, 300.0));
    let field = nodes(&mut rig);
    let field = field.iter().find(|node| node.info.role == Role::List);
    let field = field.expect("a list").bounds;
    assert!(field.height < 130.0, "{field:?}");
    assert_eq!(node(&mut rig, "Label 0").info.state.position, Some((1, 40)));
    let at = field.center();
    for _ in 0..30 {
        rig.wheel(at, -1.0);
    }
    node(&mut rig, "Label 39");
    // A finger moves it back and takes nobody out by that.
    let id = touch::Finger(1);
    rig.send(Input::Touch(touch::Event::FingerPressed {
        id,
        position: at,
    }));
    let position = at + Vector::new(0.0, 900.0);
    rig.send(Input::Touch(touch::Event::FingerMoved { id, position }));
    rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
    node(&mut rig, "Label 0");
    assert_eq!(rig.app.labels.len(), 40);
    assert_eq!(focused(&mut rig), "", "it only scrolled");
    // The keyboard brings what it is on into sight.
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::ArrowLeft);
    let last = node(&mut rig, "Label 39");
    assert!(
        last.focused && field.contains(last.bounds.center()),
        "{last:?}"
    );
}

#[test]
fn one_line_scrolls_to_the_side() {
    let labels: Vec<_> = (0..20).map(|at| format!("Label {at}")).collect();
    let look = look::Chips::usual(crate::theme::Density::Normal).one_line();
    let app = App {
        labels,
        look: Some(look),
        ..App::default()
    };
    let mut rig = shown(app, (300.0, 300.0));
    let height = |rig: &mut Rig<App, Event>| node(rig, "Last").bounds.y;
    let before = height(&mut rig);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::ArrowLeft);
    let last = node(&mut rig, "Label 19");
    assert!(last.bounds.x > 0.0 && last.bounds.x + last.bounds.width <= 290.0);
    rig.named(Named::Home);
    assert!(node(&mut rig, "Label 0").bounds.x >= 10.0);
    assert!((height(&mut rig) - before).abs() < f32::EPSILON);
}

/// The program may take chips out by itself, or say no.
#[test]
fn the_keyboard_is_never_nowhere() {
    let mut rig = rig(&THREE, "");
    rig.named(Named::ArrowLeft);
    rig.app.labels.truncate(1);
    rig.frame();
    assert_eq!(focused(&mut rig), "Ada");
    rig.app.labels.clear();
    rig.frame();
    assert_eq!(focused(&mut rig), "Labels");
    rig.write("a");
    assert_eq!(rig.app.typed, "a");
    let mut deaf = self::rig(&THREE, "");
    deaf.app.deaf = true;
    deaf.named(Named::ArrowLeft);
    deaf.named(Named::Delete);
    assert_eq!(deaf.app.said, [Event::Removed(2)]);
    assert!(THREE.contains(&focused(&mut deaf).as_str()));
}

#[test]
fn every_state_of_a_chip_can_be_read() {
    use crate::theme::{Colors, Role as Color};
    for colors in Colors::ALL {
        let theme = colors.theme("Any");
        for bits in 0..16_u8 {
            let is = |bit| bits & bit != 0;
            let status = look::ChipStatus {
                chosen: is(1),
                hovered: is(2),
                wrong: is(4),
                noted: is(8),
                disabled: false,
                ..look::ChipStatus::default()
            };
            let style = look::ChipStyle::of(&theme, status);
            let Some(iced_core::Background::Color(ground)) = style.ground else {
                panic!("a plain ground");
            };
            let text = style.text.relative_contrast(ground);
            let cross = style.cross.relative_contrast(ground);
            assert!(text >= 4.5 && cross >= 3.0, "{status:?}: {text} {cross}");
            let edge = style.border.color;
            for behind in [ground, colors.get(Color::Surface).into()] {
                let edge = edge.relative_contrast(behind);
                assert!(edge >= 3.0, "{status:?}: {edge}");
            }
        }
    }
}

/// Typing goes on at once, whatever else is there.
#[test]
#[ignore = "a measurement"]
fn ten_thousand_chips_are_fluent() {
    let labels: Vec<_> = (0..10_000)
        .map(|at| format!("name{at}@example.org"))
        .collect();
    let mut rig = rig(&[], "");
    rig.copy(labels.join("\n"));
    let time = std::time::Instant::now();
    rig.press(Key::Character("v".into()), Modifiers::COMMAND);
    println!("pasted: {:?}", time.elapsed());
    assert_eq!(rig.app.labels.len(), 10_000);
    let time = std::time::Instant::now();
    rig.write("a");
    println!("a letter, five events: {:?}", time.elapsed());
    let time = std::time::Instant::now();
    let _ = rig.picture(&iced_core::Theme::Light, 1.0);
    println!("a picture: {:?}", time.elapsed());
}

#[test]
fn the_field_behind_the_chips_has_the_menu() {
    let mut rig = rig(&["One"], "");
    rig.app.menu = true;
    rig.frame();
    let choose = |rig: &mut Rig<App, Event>, name: &str| {
        let at = node(rig, name).bounds.center();
        rig.click(at);
    };
    let is_open = |rig: &mut Rig<App, Event>| {
        let nodes = nodes(rig);
        nodes.iter().any(|node| node.info.role == Role::MenuItem)
    };
    rig.write("ab cd");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Undo");
    assert_eq!(rig.app.typed, "ab ");
    let field = node(&mut rig, "Labels").bounds;
    let place = Point::new(field.x + field.width - 20.0, field.center_y());
    rig.hold(place, Button::Right);
    rig.let_go(Button::Right);
    assert!(is_open(&mut rig));
    // The first entry is Undo, and Enter is for the menu alone.
    rig.named(Named::ArrowDown);
    kept_down(Named::Enter)
        .into_iter()
        .for_each(|event| rig.send(event));
    assert_eq!((rig.app.typed.as_str(), rig.app.labels.len()), ("", 1));
    // Several at once become chips, as with the key.
    rig.copy("two\nthree");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Paste");
    assert_eq!(rig.app.labels, ["One", "two", "three"]);
    rig.copy("four");
    rig.named(Named::ContextMenu);
    choose(&mut rig, "Paste");
    assert_eq!(rig.app.typed, "four");
    // A chip has none.
    let chip = node(&mut rig, "One").bounds.center();
    rig.hold(chip, Button::Right);
    rig.let_go(Button::Right);
    assert!(!is_open(&mut rig));
}

#[test]
fn the_comma_of_the_keypad_takes_no_chip_out() {
    let mut rig = rig(&THREE, "");
    rig.named(Named::ArrowLeft);
    for event in crate::focus::keypad::num_lock(Named::Delete, ",") {
        rig.send(event);
    }
    assert_eq!(rig.app.labels, THREE);
}

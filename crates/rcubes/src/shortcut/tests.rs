use iced_core::keyboard::key::{Code, Named, NativeCode, Physical};
use iced_core::keyboard::{self, Key, Location, Modifiers};
use iced_core::window::RedrawRequest;
use iced_core::{Event, Theme};
use iced_runtime::Task;
use iced_widget::column;
use rcubes_test::{Element, Rig};

use super::{Chord, NotAChord, Record, Shortcut};
use crate::access::{self, Node, Role};
use crate::float::Popover;
use crate::focus::{HELD, Marked, Stop, Window};
use crate::layout::{dialog, over};

const ANY: Physical = Physical::Unidentified(NativeCode::Unidentified);

fn letter(text: &str) -> Key {
    Key::Character(text.into())
}

/// A key as the window reports it, and what it writes with its modifiers.
fn press(key: Key, writes: Key, physical_key: Physical, modifiers: Modifiers) -> keyboard::Event {
    keyboard::Event::KeyPressed {
        key,
        modified_key: writes,
        physical_key,
        location: Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    }
}

fn chord(key: Key, place: Physical, modifiers: Modifiers) -> Option<Chord> {
    Chord::with(&press(key.clone(), key, place, modifiers), false)
}

fn told(key: Key, place: Physical, modifiers: Modifiers) -> Option<String> {
    chord(key, place, modifiers).map(|chord| chord.to_string())
}

fn read(text: &str) -> Chord {
    text.parse().unwrap_or_else(|_| panic!("no chord: {text}"))
}

#[test]
fn named_keys_keep_their_names() {
    for (named, text) in [
        (Named::Tab, "Tab"),
        (Named::Enter, "Enter"),
        (Named::Backspace, "Backspace"),
        (Named::ArrowDown, "ArrowDown"),
        (Named::PageUp, "PageUp"),
        (Named::Insert, "Insert"),
        (Named::Space, "Space"),
        (Named::F5, "F5"),
        (Named::ContextMenu, "ContextMenu"),
        (Named::MediaPlayPause, "MediaPlayPause"),
    ] {
        let told = told(Key::Named(named), ANY, Modifiers::empty());
        assert_eq!(told.as_deref(), Some(text));
        assert_eq!(read(text).to_string(), text);
    }
}

#[test]
fn a_chord_is_the_same_pressed_and_read() {
    let pressed = told(letter("F"), ANY, Modifiers::CTRL | Modifiers::SHIFT);
    assert_eq!(pressed.as_deref(), Some("Ctrl+Shift+F"));
    let pressed = chord(letter("a"), ANY, Modifiers::ALT);
    assert_eq!(pressed, Some(read("Alt+A")));
    assert_eq!(read("shift+ctrl+f"), read("Ctrl+Shift+F"));
    assert_ne!(read("Ctrl+F"), read("Ctrl+Shift+F"));
    // The place is told, but does not count.
    let place = Physical::Code(Code::KeyA);
    let pressed = chord(letter("a"), place, Modifiers::ALT).expect("a chord");
    assert_eq!(pressed.place(), Some(Code::KeyA));
    assert_eq!(pressed, read("Alt+A"));
    assert!(read("F5").is_plain() && !pressed.is_plain());
}

#[test]
fn what_is_no_chord_is_not_read() {
    for text in [
        "", "+", "Ctrl+", "Ctrl++", "Win+A", "Ctrl+Foo", " ", "[]", "[a b]",
    ] {
        assert_eq!(text.parse::<Chord>(), Err(NotAChord(text.to_owned())));
    }
    assert_eq!(read("Ctrl+Plus").key(), "Plus");
}

#[test]
fn a_bare_modifier_the_windows_key_and_a_held_key_are_no_chord() {
    let shift = chord(Key::Named(Named::Shift), ANY, Modifiers::SHIFT);
    assert_eq!(shift, None);
    assert_eq!(chord(letter("e"), ANY, Modifiers::LOGO), None);
    assert_eq!(chord(Key::Unidentified, ANY, Modifiers::empty()), None);
    let held = keyboard::Event::KeyPressed {
        key: letter("e"),
        modified_key: letter("e"),
        physical_key: ANY,
        location: Location::Standard,
        modifiers: Modifiers::CTRL,
        text: None,
        repeat: true,
    };
    assert_eq!(Chord::with(&held, false), None);
}

#[test]
fn cmd_counts_as_ctrl_only_on_a_mac() {
    let r = |modifiers, mac| {
        let chord = Chord::with(&press(letter("r"), letter("r"), ANY, modifiers), mac);
        chord.map(|chord| chord.to_string())
    };
    assert_eq!(r(Modifiers::LOGO, true).as_deref(), Some("Ctrl+R"));
    assert_eq!(r(Modifiers::CTRL, true).as_deref(), Some("Ctrl+R"));
    let both = Modifiers::LOGO | Modifiers::SHIFT;
    assert_eq!(r(both, true).as_deref(), Some("Ctrl+Shift+R"));
    assert_eq!(r(Modifiers::LOGO, false), None);
    assert_eq!(r(Modifiers::CTRL, false).as_deref(), Some("Ctrl+R"));
}

#[test]
fn the_backslash_and_the_number_block_count_by_their_place() {
    let backslash = Physical::Code(Code::Backslash);
    for prints in ["\\", "#"] {
        let told = told(letter(prints), backslash, Modifiers::CTRL);
        assert_eq!(told.as_deref(), Some("Ctrl+\\"), "{prints}");
    }
    for (code, prints, name) in [
        (Code::NumpadAdd, "+", "NumAdd"),
        (Code::NumpadSubtract, "-", "NumSubtract"),
        (Code::NumpadMultiply, "*", "NumMultiply"),
        (Code::NumpadDivide, "/", "NumDivide"),
    ] {
        let told = told(letter(prints), Physical::Code(code), Modifiers::empty());
        assert_eq!(told.as_deref(), Some(name));
    }
    let plus = told(letter("+"), ANY, Modifiers::CTRL);
    assert_eq!(plus.as_deref(), Some("Ctrl+Plus"));
}

#[test]
fn a_dead_key_counts_by_its_place_and_only_with_ctrl_or_alt() {
    let quote = Physical::Code(Code::Quote);
    let told = |modifiers| told(Key::Unidentified, quote, modifiers);
    assert_eq!(told(Modifiers::CTRL).as_deref(), Some("Ctrl+[Quote]"));
    assert_eq!(told(Modifiers::empty()), None);
    assert_eq!(read("Ctrl+[Quote]").key(), "[Quote]");
}

#[test]
fn altgr_with_a_letter_that_writes_nothing_is_ctrl_and_alt() {
    let with = |key: &str, writes, modifiers| {
        let event = press(letter(key), writes, ANY, modifiers);
        Chord::with(&event, false).map(|chord| chord.to_string())
    };
    let none = Modifiers::empty();
    let told = with("f", Key::Unidentified, none);
    assert_eq!(told.as_deref(), Some("Ctrl+Alt+F"));
    let told = with("1", Key::Unidentified, none);
    assert_eq!(told.as_deref(), Some("Ctrl+Alt+1"));
    // It writes something, so it stays what it is.
    let told = with("q", letter("@"), none);
    assert_eq!(told.as_deref(), Some("Q"));
    let told = with("f", Key::Unidentified, Modifiers::CTRL);
    assert_eq!(told.as_deref(), Some("Ctrl+F"));
}

#[test]
fn a_digit_that_only_begins_an_accent_with_shift_is_no_altgr() {
    let event = press(letter("6"), Key::Unidentified, ANY, Modifiers::SHIFT);
    let told = Chord::with(&event, false).map(|chord| chord.to_string());
    assert_eq!(told.as_deref(), Some("Shift+6"));
}

#[test]
fn a_letter_whose_capital_is_another_one_stays_small() {
    for (key, shown) in [
        ("\u{df}", "Ctrl+\u{df}"),
        ("\u{131}", "Ctrl+\u{131}"),
        ("\u{3c2}", "Ctrl+\u{3c2}"),
        ("\u{f6}", "Ctrl+\u{d6}"),
        ("\u{130}", "Ctrl+\u{130}"),
    ] {
        let pressed = chord(letter(key), ANY, Modifiers::CTRL).expect(key);
        assert_eq!(pressed.to_string(), shown);
        assert_eq!(pressed.words(|_| None), shown);
        assert_eq!(shown.parse(), Ok(pressed), "{key}");
    }
}

/// A few words of a German keyboard.
fn german(key: &str) -> Option<String> {
    let word = match key {
        "Ctrl" => "Strg",
        "Shift" => "Umschalt",
        "Delete" => "Entf",
        "Space" => "Leertaste",
        _ => return None,
    };
    Some(word.to_owned())
}

#[test]
fn the_words_are_those_of_the_program() {
    for (chord, english, words) in [
        (
            "Ctrl+Shift+Delete",
            "Ctrl+Shift+Delete",
            "Strg+Umschalt+Entf",
        ),
        ("Alt+F7", "Alt+F7", "Alt+F7"),
        ("Ctrl+Plus", "Ctrl++", "Strg++"),
        ("ctrl+\u{f6}", "Ctrl+\u{d6}", "Strg+\u{d6}"),
    ] {
        let chord = read(chord);
        assert_eq!(chord.words(|_| None), english);
        assert_eq!(chord.words(german), words);
    }
}

#[test]
fn a_mac_shows_signs_in_the_order_of_its_menus() {
    let signs = |chord: &str, cmd| read(chord).signs(cmd, |_| None);
    assert_eq!(signs("Ctrl+Shift+F", true), "\u{21e7}\u{2318}F");
    assert_eq!(signs("Alt+F7", true), "\u{2325}F7");
    assert_eq!(signs("Ctrl+ArrowUp", true), "\u{2318}\u{2191}");
    assert_eq!(signs("F5", true), "F5");
    assert_eq!(signs("Ctrl+Plus", true), "\u{2318}+");
    // Where Cmd is left to the system Ctrl is Control, the first of all.
    assert_eq!(signs("Ctrl+Shift+F", false), "\u{2303}\u{21e7}F");
    assert_eq!(signs("Ctrl+Alt+F", false), "\u{2303}\u{2325}F");
    assert_eq!(read("Ctrl+Space").signs(true, german), "\u{2318}Leertaste");
}

#[derive(Default)]
struct App {
    keys: Option<Chord>,
    records: bool,
    problem: Option<String>,
    others: u32,
    unused: u32,
    disabled: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Record,
    Cancel,
    Pressed(Chord),
    Clear,
    Other,
    Unused,
}

/// What another command has already.
const TAKEN: &str = "Ctrl+S";

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Record => app.records = true,
        Message::Cancel => {
            app.records = false;
            app.problem = None;
        }
        Message::Pressed(chord) if chord == read(TAKEN) => {
            app.problem = Some(format!("{chord} saves"));
        }
        Message::Pressed(chord) => {
            app.keys = Some(chord);
            app.records = false;
            app.problem = None;
        }
        Message::Clear => app.keys = None,
        Message::Other => app.others += 1,
        Message::Unused => app.unused += 1,
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let keys = app.keys.as_ref();
    let keys = keys.map(|keys| keys.words(|_| None)).unwrap_or_default();
    let on_record = (!app.disabled).then_some(Message::Record);
    let field = Shortcut::new("Open", keys, on_record, Message::Pressed, Message::Cancel)
        .recording(app.records, "Press the keys")
        .problem(app.problem.clone())
        .clear("Remove", Message::Clear);
    // no-keyboard: the stop goes round it
    let other = iced_widget::button("Other").on_press(Message::Other);
    let other = Stop::button(other, "Other", Some(Message::Other));
    let other = other.letter(Marked::parse("&Other").letter);
    Window::new(column![other, field].spacing(20).padding(20)).into()
}

type Tested = Rig<App, Message>;

fn rig(app: App) -> Tested {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new(app, view, update, (400.0, 300.0)).unused(|event| {
        let key = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
        key.then_some(Message::Unused)
    })
}

fn field(rig: &mut Tested) -> Node {
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let mut all = nodes.into_iter();
    let field = all.find(|node| node.info.label == "Open");
    field.expect("the field")
}

#[test]
fn the_next_shortcut_is_recorded() {
    let mut rig = rig(App::default());
    let at = field(&mut rig).bounds.center();
    rig.click(at);
    assert!(rig.app.records);
    rig.find("Press the keys");
    // Shift alone is not enough yet.
    rig.press(Key::Named(Named::Shift), Modifiers::SHIFT);
    assert!(rig.app.records);
    rig.press(letter("k"), Modifiers::CTRL | Modifiers::SHIFT);
    assert!(!rig.app.records);
    assert_eq!(rig.app.keys, Some(read("Ctrl+Shift+K")));
    rig.find("Ctrl+Shift+K");
    let state = field(&mut rig).info.state;
    assert_eq!(state.value.as_deref(), Some("Ctrl+Shift+K"));
}

#[test]
fn a_taken_one_is_named_and_the_recording_goes_on() {
    let mut rig = rig(App::default());
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert!(field(&mut rig).focused);
    rig.named(Named::Enter);
    assert!(rig.app.records, "the Enter that begins is no shortcut");
    rig.press(letter("s"), Modifiers::CTRL);
    rig.find("Ctrl+S saves");
    let info = field(&mut rig).info;
    assert!(info.state.invalid);
    assert_eq!(
        info.description.as_deref(),
        Some("Press the keys\nCtrl+S saves")
    );
    assert!(rig.app.records);
    rig.named(Named::F9);
    assert_eq!(rig.app.keys, Some(read("F9")));
    assert!(field(&mut rig).focused, "the keyboard stays there");
    assert!(!field(&mut rig).info.state.invalid);
}

#[test]
fn no_key_does_anything_else_while_it_records() {
    let mut rig = rig(App::default());
    // What presses the other button while nothing records.
    let other = if crate::MAC { "Ctrl+Alt+O" } else { "Alt+O" };
    for (key, modifiers, chord) in [
        (letter("o"), HELD, other),
        (Key::Named(Named::Tab), Modifiers::empty(), "Tab"),
        (Key::Named(Named::Enter), Modifiers::empty(), "Enter"),
        (Key::Named(Named::ArrowUp), Modifiers::empty(), "ArrowUp"),
        (Key::Named(Named::Escape), Modifiers::SHIFT, "Shift+Escape"),
    ] {
        rig.app.records = true;
        rig.frame();
        rig.press(key, modifiers);
        assert_eq!(rig.app.keys, Some(read(chord)));
    }
    assert_eq!((rig.app.others, rig.app.unused), (0, 0));
    // Afterwards they do what they always do.
    rig.press(letter("o"), HELD);
    assert_eq!(rig.app.others, 1);
}

#[test]
fn escape_and_a_click_elsewhere_cancel() {
    let app = App {
        keys: Some(read("F2")),
        ..App::default()
    };
    let mut rig = rig(app);
    let at = field(&mut rig).bounds.center();
    rig.click(at);
    rig.press(letter("s"), Modifiers::CTRL);
    rig.named(Named::Escape);
    assert!(!rig.app.records && rig.app.problem.is_none());
    rig.click(at);
    assert!(rig.app.records);
    rig.click(iced_core::Point::new(390.0, 290.0));
    assert!(!rig.app.records);
    // A second click on it does the same.
    rig.click(at);
    rig.click(at);
    assert!(!rig.app.records);
    assert_eq!(rig.app.keys, Some(read("F2")), "it stays what it was");
    assert_eq!(rig.app.unused, 0);
}

#[test]
fn it_can_be_taken_away_and_disabled() {
    let app = App {
        keys: Some(read("F2")),
        ..App::default()
    };
    let mut rig = rig(app);
    let names = |rig: &mut Tested| {
        let nodes = rig.result(access::tree()).unwrap_or_default();
        let buttons = nodes.iter().filter(|node| node.info.role == Role::Button);
        buttons
            .map(|node| node.info.label.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&mut rig), ["Other", "Open", "Remove"]);
    for _ in 0..3 {
        rig.named(Named::Tab);
    }
    rig.named(Named::Space);
    assert_eq!(rig.app.keys, None);
    assert_eq!(names(&mut rig), ["Other", "Open"], "nothing to take away");
    rig.app.disabled = true;
    let field = field(&mut rig);
    assert!(field.info.state.disabled);
    rig.click(field.bounds.center());
    assert!(!rig.app.records);
}

#[test]
fn a_recording_goes_round_anything() {
    let update = |app: &mut Vec<String>, message: String| {
        app.push(message);
        Task::none()
    };
    let view = |_: &Vec<String>| -> Element<'_, String> {
        let table = iced_widget::text("A table");
        let record = Record::new(table, true, |chord| chord.to_string(), "-".into());
        Window::new(record).into()
    };
    let mut rig = Rig::new(Vec::new(), view, update, (300.0, 100.0));
    rig.press(letter("a"), Modifiers::CTRL);
    // Only what goes round a field ends with a click elsewhere.
    rig.click(iced_core::Point::new(200.0, 90.0));
    rig.named(Named::Escape);
    assert_eq!(rig.app, ["Ctrl+A", "-"]);
}

#[test]
fn a_resting_field_draws_nothing_and_shows_that_it_records() {
    let mut rig = rig(App::default());
    let before = rig.picture(&Theme::Light, 1.0).1;
    rig.app.records = true;
    assert_ne!(rig.picture(&Theme::Light, 1.0).1, before);
    assert_eq!(rig.frame(), RedrawRequest::Wait);
}

/// A field that records, in something that Escape closes. Each of them says what it hears.
fn told_in(open: Wrap) -> Rig<(bool, OpenIn), String> {
    let view = |app: &(bool, OpenIn)| -> Element<'_, String> {
        let field = Shortcut::new(
            "Find",
            "F2",
            Some("record".to_owned()),
            |chord| chord.to_string(),
            "cancel".into(),
        );
        // no-keyboard: the stop goes round it
        let other = iced_widget::button("Other").on_press("other".to_owned());
        let other = Stop::button(other, "Other", Some("other".to_owned())).letter(Some('o'));
        let inside = column![field.recording(app.0, "Press the keys"), other].into();
        Window::new((app.1.open)(inside)).into()
    };
    let update = |app: &mut (bool, OpenIn), message: String| {
        if message == "cancel" {
            app.0 = false;
        }
        app.1.log.push(message);
        Task::none()
    };
    rcubes_test::load_font(crate::icon::FONT);
    let log = Vec::new();
    Rig::new((true, OpenIn { open, log }), view, update, (400.0, 300.0))
}

type Wrap = fn(Element<'_, String>) -> Element<'_, String>;

struct OpenIn {
    open: Wrap,
    log: Vec<String>,
}

fn in_a_dialog(inside: Element<'_, String>) -> Element<'_, String> {
    let open = dialog("Shortcuts", inside).close("Close", "close".to_owned());
    over("A page", [open])
}

fn in_a_popover(inside: Element<'_, String>) -> Element<'_, String> {
    Popover::new("Below", "Shortcuts", Some(inside), "close".to_owned()).into()
}

#[test]
fn in_a_dialog_and_a_popover_all_keys_belong_to_the_recording() {
    let wraps: [Wrap; 2] = [in_a_dialog, in_a_popover];
    for open in wraps {
        let mut rig = told_in(open);
        rig.press(letter("o"), Modifiers::ALT);
        rig.named(Named::Tab);
        rig.named(Named::Escape);
        // The same Escape, still held, does not close it.
        rig.send(Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Escape),
            modified_key: Key::Named(Named::Escape),
            physical_key: ANY,
            location: Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat: true,
        }));
        assert_eq!(rig.app.1.log, ["Alt+O", "Tab", "cancel"]);
        rig.named(Named::Escape);
        assert_eq!(rig.app.1.log.last().map(String::as_str), Some("close"));
    }
}

#[test]
fn the_keypad_is_no_delete_while_it_writes() {
    let [pressed, _] = crate::focus::keypad::num_lock(Named::Delete, ",");
    let iced_core::Event::Keyboard(pressed) = pressed else {
        unreachable!();
    };
    assert_eq!(Chord::of(&pressed), Some(read(",")));
}

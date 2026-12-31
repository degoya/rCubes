//! What a menu bar does.

use iced_core::keyboard::key::{NativeCode, Physical};
use iced_core::keyboard::{self, Key, Location, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::widget::Id;
use iced_core::widget::operation::focusable;
use iced_core::{Event, Point, Rectangle, Size, Theme, touch};
use iced_runtime::Task;
use iced_widget::{Column, button, stack, text_input};
use rcubes_test::{Element, Rig, load_font};

use super::{Lead, MenuBar, State, Title};
use crate::access::{self, Node, Role};
use crate::float::{Entry, Item};
use crate::focus::{Area, HELD, Stop, Window};
use crate::look;

#[derive(Default)]
struct App {
    menu: State,
    text: String,
    log: Vec<&'static str>,
    dialog: bool,
    /// The program says that the dialog is there.
    grey: bool,
    /// The bar stands below the field.
    below: bool,
    /// How many titles are left out.
    fewer: usize,
    /// The last menu has forty entries more.
    long: bool,
    in_place: bool,
    lead: Lead,
}

#[derive(Debug, Clone)]
enum Message {
    Menu(State),
    Typed(String),
    Do(&'static str),
    Dialog(bool),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Menu(state) => app.menu = state,
        Message::Typed(text) => app.text = text,
        Message::Do(what) => app.log.push(what),
        Message::Dialog(open) => app.dialog = open,
    }
    Task::none()
}

fn entry(name: &'static str) -> Item<Message> {
    Entry::new(name, Some(Message::Do(name))).into()
}

fn titles() -> Vec<Title<Message>> {
    vec![
        Title::new(
            "&File",
            vec![
                entry("New"),
                Entry::submenu("Recent", vec![entry("Minutes"), entry("Plan")]).into(),
                Entry::new("Paste", None).into(),
                Entry::new("Ask", Some(Message::Dialog(true))).into(),
            ],
        ),
        Title::new("&Edit", vec![entry("Undo"), entry("Redo")]),
        Title::new("&View", vec![entry("Zoom")]),
        Title::new("&Help", vec![entry("About")]),
    ]
}

fn view(app: &App) -> Element<'_, Message> {
    let mut titles = titles();
    if app.long {
        let more = (0..40).map(|at| {
            let words = format!("Entry {at} with a name of some length");
            let entry = Entry::new(words, Some(Message::Do("long")));
            entry.shortcut("Ctrl+Shift+Page Down").into()
        });
        titles[3].items.extend(more);
    }
    titles.truncate(4 - app.fewer);
    let bar = MenuBar::new("Menu", titles, app.menu, Message::Menu).more("More menus");
    let bar = bar.enabled(!app.grey).led_by(app.lead);
    let bar = if app.in_place { bar.in_place() } else { bar };
    let field = text_input("", &app.text)
        .on_input(Message::Typed)
        .id("name");
    let field = Stop::field(field, "Name");
    let ok = Stop::button(
        button("Go").on_press(Message::Do("Go")),
        "Go",
        Some(Message::Do("Go")),
    );
    let rest = if app.below {
        Column::new().push(field).push(ok).push(bar)
    } else {
        Column::new().push(bar).push(field).push(ok)
    };
    let dialog = app.dialog.then(|| {
        let close = Message::Dialog(false);
        let button = button("Close").on_press(close.clone());
        Area::new(Stop::button(button, "Close", Some(close)), "Question")
    });
    Window::new(stack![rest.spacing(20)].push(dialog)).into()
}

fn rig_with(app: App, width: f32) -> Rig<App, Message> {
    load_font(crate::icon::FONT);
    let mut rig = Rig::new(app, view, update, (width, 500.0));
    rig.result(focusable::focus::<()>(Id::new("name")));
    rig.frame();
    rig
}

/// The field has the focus.
fn rig() -> Rig<App, Message> {
    rig_with(App::default(), 600.0)
}

fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

/// Everything that has the keyboard, which must never be more than one.
fn focused(rig: &mut Rig<App, Message>) -> String {
    let all = nodes(rig).into_iter().filter(|node| node.focused);
    let all: Vec<_> = all.map(|node| node.info.label).collect();
    all.join(" and ")
}

fn node(rig: &mut Rig<App, Message>, label: &str) -> Node {
    let mut all = nodes(rig).into_iter();
    all.find(|node| node.info.label == label)
        .unwrap_or_else(|| panic!("no {label}"))
}

/// The entries of the open menus.
fn entries(rig: &mut Rig<App, Message>) -> Vec<String> {
    let nodes = nodes(rig).into_iter();
    let below = nodes.skip_while(|node| node.info.role != Role::Menu);
    let below = below.filter(|node| node.info.role == Role::MenuItem);
    below.map(|node| node.info.label).collect()
}

fn alt(rig: &mut Rig<App, Message>, letter: &str) {
    rig.press(Key::Character(letter.into()), HELD);
}

fn click(rig: &mut Rig<App, Message>, label: &str) {
    let at = node(rig, label).bounds.center();
    rig.click(at);
}

fn pressed(key: Key, modifiers: Modifiers, repeat: bool) -> Event {
    let text = match &key {
        Key::Character(text) if modifiers.is_empty() => Some(text.clone()),
        _ => None,
    };
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: Location::Standard,
        modifiers,
        text,
        repeat,
    })
}

#[test]
fn a_click_opens_and_then_the_menu_follows_the_pointer() {
    let mut rig = rig();
    let edit = node(&mut rig, "Edit").bounds.center();
    rig.point(edit);
    assert!(!rig.app.menu.is_open(), "only a click opens");
    click(&mut rig, "File");
    assert_eq!(entries(&mut rig), ["New", "Recent", "Paste", "Ask"]);
    assert_eq!(focused(&mut rig), "File", "no entry is lit yet");
    rig.point(edit);
    assert_eq!(entries(&mut rig), ["Undo", "Redo"]);
    let menu = node(&mut rig, "Undo").bounds;
    let title = node(&mut rig, "Edit").bounds;
    assert!(menu.y > title.y + title.height && menu.x < title.x + title.width);
    let view = node(&mut rig, "View").bounds.center();
    rig.point(view);
    assert_eq!(entries(&mut rig), ["Zoom"]);
    // The gap between two titles changes nothing.
    rig.point(Point::new(title.x + title.width + 5.0, title.center_y()));
    assert_eq!(entries(&mut rig), ["Zoom"]);
    click(&mut rig, "Zoom");
    assert_eq!(rig.app.log, ["Zoom"]);
    assert_eq!(rig.app.menu, State::default());
    assert_eq!(focused(&mut rig), "Name");
}

#[test]
fn a_click_on_the_open_title_or_elsewhere_closes() {
    let mut rig = rig();
    click(&mut rig, "File");
    click(&mut rig, "File");
    assert!(!rig.app.menu.is_active());
    assert_eq!(focused(&mut rig), "Name");
    click(&mut rig, "File");
    let go = node(&mut rig, "Go").bounds;
    rig.click(Point::new(500.0, go.center_y()));
    assert!(!rig.app.menu.is_active());
    assert_eq!(focused(&mut rig), "Name");
    assert!(rig.app.log.is_empty());
}

#[test]
fn the_arrows_go_from_menu_to_menu() {
    let mut rig = rig();
    rig.write("a");
    rig.named(Named::F10);
    assert_eq!(focused(&mut rig), "File");
    assert!(rig.app.menu.is_active() && !rig.app.menu.is_open());
    rig.named(Named::ArrowRight);
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig), "View");
    rig.named(Named::Home);
    rig.named(Named::ArrowLeft);
    assert_eq!(focused(&mut rig), "Help", "round the end");
    rig.named(Named::ArrowRight);
    rig.named(Named::ArrowDown);
    assert_eq!(focused(&mut rig), "New");
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig), "Minutes", "a submenu comes first");
    rig.named(Named::ArrowLeft);
    assert_eq!(focused(&mut rig), "Recent");
    rig.named(Named::ArrowRight);
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig), "Undo", "on from the submenu");
    rig.named(Named::ArrowLeft);
    assert_eq!(focused(&mut rig), "New");
    rig.named(Named::ArrowLeft);
    assert_eq!(focused(&mut rig), "About");
    rig.named(Named::Enter);
    assert_eq!(rig.app.log, ["About"]);
    assert_eq!(focused(&mut rig), "Name");
    // The caret is where it was.
    rig.write("b");
    assert_eq!(rig.app.text, "ab");
}

#[test]
fn a_letter_chooses_and_escape_leads_back() {
    let mut rig = rig();
    rig.named(Named::F10);
    rig.write("e");
    assert_eq!(focused(&mut rig), "Undo");
    rig.write("r");
    assert_eq!(rig.app.log, ["Redo"]);
    for keys in [&[Named::F10][..], &[Named::F10, Named::ArrowDown]] {
        for back in [Named::Escape, Named::F10, Named::Alt] {
            keys.iter().for_each(|key| rig.named(*key));
            assert!(rig.app.menu.is_active());
            rig.named(back);
            assert_eq!(rig.app.menu, State::default(), "{back:?}");
            assert_eq!(focused(&mut rig), "Name");
        }
    }
    rig.named(Named::F10);
    rig.write("q");
    assert_eq!(focused(&mut rig), "File", "nobody has this letter");
    assert_eq!((rig.app.text.as_str(), rig.app.log.len()), ("", 1));
}

#[test]
fn alt_with_a_letter_opens_and_writes_nothing() {
    for below in [false, true] {
        let app = App {
            below,
            ..App::default()
        };
        let mut rig = rig_with(app, 600.0);
        alt(&mut rig, "e");
        assert_eq!(focused(&mut rig), "Undo");
        rig.named(Named::Escape);
        assert_eq!(focused(&mut rig), "Name");
        alt(&mut rig, "q");
        assert!(!rig.app.menu.is_active());
        // The keys of a fast hand come before the next view.
        rig.together(&[
            pressed(Key::Character("f".into()), HELD, false),
            pressed(Key::Character("r".into()), Modifiers::empty(), false),
            pressed(Key::Character("p".into()), Modifiers::empty(), false),
        ]);
        rig.frame();
        rig.frame();
        assert_eq!(
            (rig.app.text.as_str(), &rig.app.log[..]),
            ("", &["Plan"][..])
        );
        rig.write("x");
        assert_eq!(rig.app.text, "x");
    }
}

#[test]
fn a_key_that_is_still_held_chooses_nothing() {
    let mut rig = rig();
    rig.app.fewer = 0;
    let letter = || Key::Character("e".into());
    rig.send(pressed(letter(), HELD, false));
    rig.send(pressed(letter(), HELD, true));
    rig.send(pressed(letter(), Modifiers::empty(), true));
    assert_eq!(focused(&mut rig), "Undo");
    rig.named(Named::Escape);
    rig.named(Named::F10);
    rig.send(pressed(Key::Named(Named::Enter), Modifiers::empty(), false));
    rig.send(pressed(Key::Named(Named::Enter), Modifiers::empty(), true));
    assert_eq!(focused(&mut rig), "New");
    assert!(rig.app.log.is_empty() && rig.app.text.is_empty());
}

#[test]
fn alt_alone_leads_there_but_not_with_another_key() {
    let mut rig = rig();
    rig.named(Named::Alt);
    assert_eq!(focused(&mut rig), "File");
    rig.named(Named::Alt);
    assert_eq!(focused(&mut rig), "Name");
    let key = |key, down| {
        let (modifiers, physical_key) = (HELD, Physical::Unidentified(NativeCode::Unidentified));
        if down {
            pressed(Key::Named(key), Modifiers::ALT, false)
        } else {
            Event::Keyboard(keyboard::Event::KeyReleased {
                key: Key::Named(key),
                modified_key: Key::Named(key),
                physical_key,
                location: Location::Standard,
                modifiers,
            })
        }
    };
    rig.send(key(Named::Alt, true));
    rig.send(key(Named::F4, true));
    rig.send(key(Named::Alt, false));
    assert_eq!(focused(&mut rig), "Name");
}

#[test]
fn a_dialog_has_all_keys_and_the_bar_is_grey() {
    for grey in [false, true] {
        let mut rig = rig();
        (rig.app.dialog, rig.app.grey) = (true, grey);
        rig.frame();
        alt(&mut rig, "e");
        rig.named(Named::F10);
        rig.named(Named::Alt);
        assert!(!rig.app.menu.is_active());
        assert_eq!(focused(&mut rig), "Close");
        if grey {
            assert!(node(&mut rig, "File").info.state.disabled);
            let at = node(&mut rig, "File").bounds.center();
            rig.click(at);
            assert!(!rig.app.menu.is_active());
        }
    }
    // A menu that is open when it becomes grey stays closed afterwards.
    let mut rig = rig();
    alt(&mut rig, "e");
    rig.app.grey = true;
    rig.frame();
    assert_eq!(rig.app.menu, State::default());
    assert!(entries(&mut rig).is_empty());
}

#[test]
fn a_dialog_that_an_entry_opens_gives_the_focus_back_to_the_field() {
    let mut rig = rig();
    alt(&mut rig, "f");
    rig.write("a");
    assert_eq!(focused(&mut rig), "Close");
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "Name");
}

#[test]
fn titles_without_room_are_behind_a_button() {
    let mut rig = rig();
    let ends = node(&mut rig, "Help").bounds;
    let all = ends.x + ends.width;
    let mut before = 4;
    for width in (20..=all.ceil() as u16 + 2).rev() {
        let width = f32::from(width);
        rig.resize((width, 500.0));
        let nodes = nodes(&mut rig);
        let faces: Vec<_> = nodes
            .iter()
            .filter(|node| node.info.role == Role::MenuItem)
            .collect();
        let titles = faces.iter().filter(|node| node.info.label != "More menus");
        let count = titles.count();
        assert!(count <= before, "never one more in less room");
        assert_eq!(faces.len(), count + usize::from(count < 4), "{width}");
        for face in &faces {
            let Rectangle { x, width: wide, .. } = face.bounds;
            assert!(x + wide <= width.max(24.0) + 0.5, "{width}: {face:?}");
            assert!(face.bounds.width >= 24.0 && face.bounds.height >= 24.0);
        }
        before = count;
    }
    assert_eq!(before, 0);
}

#[test]
fn the_button_opens_the_menus_of_the_others() {
    let mut rig = rig_with(App::default(), 120.0);
    click(&mut rig, "More menus");
    assert_eq!(entries(&mut rig), ["View", "Help"]);
    rig.named(Named::Escape);
    // The letters open them at once.
    alt(&mut rig, "h");
    assert_eq!(focused(&mut rig), "About");
    rig.named(Named::ArrowLeft);
    assert_eq!(focused(&mut rig), "Help");
    rig.named(Named::ArrowLeft);
    assert_eq!(focused(&mut rig), "Undo", "to the title before the button");
    rig.named(Named::ArrowLeft);
    rig.named(Named::Escape);
    rig.named(Named::F10);
    rig.named(Named::End);
    assert_eq!(focused(&mut rig), "More menus");
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowRight);
    rig.named(Named::Enter);
    assert_eq!(rig.app.log.len(), 1);
    assert_eq!(focused(&mut rig), "Name");
    // With more room the button goes, and its menu with it.
    click(&mut rig, "More menus");
    assert!(rig.app.menu.is_open());
    rig.resize((600.0, 500.0));
    assert_eq!(rig.app.menu, State::default());
}

/// The longest menu stays in every window, and the keys lead to its end.
#[test]
fn a_long_menu_stays_in_the_window() {
    for size in [(600.0, 160.0), (240.0, 500.0), (200.0, 160.0)] {
        let app = App {
            long: true,
            ..App::default()
        };
        let mut rig = rig_with(app, size.0);
        rig.resize(size);
        alt(&mut rig, "h");
        assert_eq!(focused(&mut rig), "About");
        let window = Rectangle::with_size(size.into());
        let menus = nodes(&mut rig).into_iter();
        let menus: Vec<_> = menus.filter(|node| node.info.role == Role::Menu).collect();
        assert!(!menus.is_empty());
        for menu in menus {
            assert!(menu.bounds.is_within(&window), "{size:?}: {menu:?}");
        }
        rig.named(Named::End);
        assert_eq!(focused(&mut rig), "Entry 39 with a name of some length");
        let last = node(&mut rig, "Entry 39 with a name of some length");
        assert!(last.bounds.is_within(&window), "{size:?}: {last:?}");
        rig.named(Named::Enter);
        assert_eq!(rig.app.log, ["long"]);
        assert_eq!(focused(&mut rig), "Name");
    }
}

#[test]
fn one_finger_is_enough() {
    let mut rig = rig();
    let id = touch::Finger(1);
    let tap = |rig: &mut Rig<App, Message>, label: &str| {
        let position = node(rig, label).bounds.center();
        rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
        rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
    };
    tap(&mut rig, "File");
    tap(&mut rig, "Recent");
    assert_eq!(entries(&mut rig).len(), 6);
    tap(&mut rig, "Edit");
    assert_eq!(entries(&mut rig), ["Undo", "Redo"]);
    tap(&mut rig, "Redo");
    assert_eq!(rig.app.log, ["Redo"]);
}

#[test]
fn every_part_says_what_it_is() {
    let mut rig = rig();
    assert_eq!(node(&mut rig, "Menu").info.role, Role::MenuBar);
    let file = node(&mut rig, "File").info;
    assert_eq!(file.role, Role::MenuItem);
    assert_eq!(file.state.expanded, Some(false));
    assert_eq!(file.state.letters.as_deref(), Some("F"));
    alt(&mut rig, "f");
    assert_eq!(node(&mut rig, "File").info.state.expanded, Some(true));
}

/// The menu closes as the first thing, so an entry may open something of its own.
#[test]
fn the_state_comes_before_the_entry() {
    let mut rig = rig();
    alt(&mut rig, "e");
    let messages = rig.ask(pressed(Key::Named(Named::Enter), Modifiers::empty(), false));
    let [Message::Menu(state), Message::Do("Undo")] = &messages[..] else {
        panic!("{messages:?}");
    };
    assert!(!state.is_active());
}

#[test]
fn a_right_click_or_another_window_leaves_the_titles() {
    let mut rig = rig();
    rig.named(Named::F10);
    let go = node(&mut rig, "Go").bounds.center();
    rig.click(go);
    assert_eq!(rig.app.log, ["Go"], "the click is not lost");
    assert!(!rig.app.menu.is_active());
    let file = node(&mut rig, "File").bounds.center();
    rig.hold(file, Button::Right);
    rig.let_go(Button::Right);
    assert!(!rig.app.menu.is_active());
}

/// The number of the button is that of the last title and one more, whatever the program takes away.
#[test]
fn titles_that_go_close_their_menu() {
    let mut rig = rig();
    alt(&mut rig, "h");
    assert!(rig.app.menu.is_open());
    rig.app.fewer = 1;
    rig.frame();
    assert_eq!(rig.app.menu, State::default());
    rig.app.fewer = 4;
    rig.frame();
    rig.named(Named::F10);
    assert_eq!(focused(&mut rig), "Name");
}

/// The letters show while Alt is held and while the keyboard is in the bar.
#[test]
fn the_letters_are_underlined_only_for_the_keyboard() {
    let mut rig = rig();
    let picture = |rig: &mut Rig<App, Message>| rig.picture(&Theme::Light, 1.0).1;
    let plain = picture(&mut rig);
    let held = |modifiers| Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers));
    rig.send(held(HELD));
    assert_ne!(picture(&mut rig), plain);
    rig.send(held(Modifiers::empty()));
    assert_eq!(picture(&mut rig), plain);
}

/// Whatever keys and clicks come, at most one part has the keyboard, no letter for the bar reaches the
/// field, and in the end the focus is where it was.
#[test]
fn whatever_comes_only_one_has_the_keyboard() {
    let mut seed = 7_u64;
    let mut dice = |end: usize| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(seed >> 40).unwrap() % end
    };
    for width in [600.0, 130.0, 60.0] {
        let mut rig = rig_with(App::default(), width);
        for _ in 0..120 {
            let was = rig.app.menu.is_active();
            let text = rig.app.text.clone();
            let keys = [
                Named::ArrowLeft,
                Named::ArrowRight,
                Named::ArrowDown,
                Named::ArrowUp,
                Named::Enter,
                Named::Escape,
                Named::F10,
                Named::Alt,
                Named::Home,
                Named::End,
            ];
            match dice(14) {
                // A field of iced gives the focus up with it.
                5 if !was => {}
                10 => alt(&mut rig, ["f", "e", "v", "h", "q"][dice(5)]),
                11 => rig.write(["n", "r", "e", "p"][dice(4)]),
                12 => {
                    let at = Point::new(dice(300) as f32, dice(24) as f32);
                    rig.point(at);
                }
                13 => {
                    let faces = nodes(&mut rig);
                    let faces = faces.iter().filter(|node| node.info.role == Role::MenuItem);
                    let faces: Vec<_> = faces.map(|node| node.bounds.center()).collect();
                    rig.click(faces[dice(faces.len())]);
                }
                at => rig.named(keys[at]),
            }
            if rig.app.dialog {
                rig.app.dialog = false;
                rig.frame();
            }
            if was {
                assert_eq!(rig.app.text, text, "the bar has the keys");
            }
            let on = focused(&mut rig);
            assert!(!on.contains(" and ") && !on.is_empty(), "{on:?}");
            assert_eq!(rig.app.menu.is_active(), on != "Name", "{on}");
        }
        assert_eq!(rig.size(), Size::new(width, 500.0));
    }
}

fn in_place(width: f32) -> Rig<App, Message> {
    let app = App {
        in_place: true,
        ..App::default()
    };
    rig_with(app, width)
}

#[test]
fn a_submenu_opens_in_place() {
    let mut rig = in_place(600.0);
    click(&mut rig, "File");
    let closed = ["New", "Recent", "Paste", "Ask"];
    assert_eq!(entries(&mut rig), closed);
    assert_eq!(node(&mut rig, "Recent").info.state.expanded, Some(false));
    click(&mut rig, "Recent");
    let open = ["New", "Recent", "Minutes", "Plan", "Paste", "Ask"];
    assert_eq!(entries(&mut rig), open);
    assert_eq!(node(&mut rig, "Recent").info.state.expanded, Some(true));
    let (outer, inner) = (node(&mut rig, "Recent"), node(&mut rig, "Minutes"));
    assert_eq!(inner.bounds.x, outer.bounds.x, "in the same menu");
    assert!(inner.bounds.y > outer.bounds.y);
    click(&mut rig, "Recent");
    assert_eq!(entries(&mut rig), closed);
    click(&mut rig, "Recent");
    click(&mut rig, "Plan");
    assert_eq!(rig.app.log, ["Plan"]);
    assert!(!rig.app.menu.is_active());
    // It is closed the next time.
    click(&mut rig, "File");
    assert_eq!(entries(&mut rig), closed);
}

#[test]
fn the_keys_open_a_submenu_in_place_and_close_it() {
    let mut rig = in_place(600.0);
    for back in [Named::ArrowLeft, Named::Escape] {
        alt(&mut rig, "f");
        rig.named(Named::ArrowDown);
        rig.named(Named::ArrowRight);
        assert_eq!(focused(&mut rig), "Minutes");
        rig.named(Named::ArrowDown);
        rig.named(back);
        assert_eq!(focused(&mut rig), "Recent", "{back:?}");
        assert_eq!(entries(&mut rig).len(), 4);
        rig.named(Named::Escape);
        assert!(!rig.app.menu.is_active());
        assert_eq!(focused(&mut rig), "Name");
    }
    alt(&mut rig, "f");
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig), "Undo", "on from the submenu");
    rig.named(Named::ArrowLeft);
    assert_eq!(entries(&mut rig).len(), 4, "it begins anew");
}

#[test]
fn a_finger_opens_a_submenu_in_place() {
    let mut rig = in_place(600.0);
    for (at, label) in ["File", "Recent", "Minutes"].into_iter().enumerate() {
        let position = node(&mut rig, label).bounds.center();
        let id = touch::Finger(at as u64);
        rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
        rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
        rig.frame();
    }
    assert_eq!(rig.app.log, ["Minutes"]);
}

#[test]
fn titles_behind_the_button_open_in_place_too() {
    let mut rig = in_place(130.0);
    alt(&mut rig, "h");
    assert_eq!(focused(&mut rig), "About");
    let shown = entries(&mut rig);
    assert!(shown.contains(&"View".to_owned()), "{shown:?}");
    assert!(!shown.contains(&"Zoom".to_owned()), "{shown:?}");
    rig.named(Named::Escape);
    assert_eq!(focused(&mut rig), "Help");
    rig.write("v");
    assert_eq!(focused(&mut rig), "Zoom");
    rig.named(Named::Enter);
    assert_eq!(rig.app.log, ["Zoom"]);
}

#[test]
fn the_program_chooses_which_keys_lead_there() {
    for lead in [Lead::Letters, Lead::Pointer] {
        let app = App {
            lead,
            ..App::default()
        };
        let mut rig = rig_with(app, 600.0);
        for key in [Named::Alt, Named::F10] {
            rig.named(key);
            assert!(!rig.app.menu.is_active(), "{lead:?} {key:?}");
            assert_eq!(focused(&mut rig), "Name");
        }
        alt(&mut rig, "e");
        assert_eq!(rig.app.menu.is_open(), lead == Lead::Letters);
        if lead == Lead::Pointer {
            click(&mut rig, "Edit");
        }
        alt(&mut rig, "f");
        assert_eq!(focused(&mut rig), "New", "from menu to menu");
        alt(&mut rig, "n");
        assert!(rig.app.menu.is_open() && rig.app.log.is_empty());
        rig.named(Named::F10);
        assert!(!rig.app.menu.is_active());
        assert_eq!(rig.app.text, "");
    }
}

/// Together with a ribbon in one window, above it or below.
#[cfg(feature = "ribbon")]
mod beside {
    use super::*;
    use crate::icon::Icon;
    use crate::ribbon::{self, Command, Group, Letters, Ribbon, Tab, Words};

    struct Both {
        menu: State,
        ribbon: ribbon::State<u8>,
        text: String,
        log: Vec<&'static str>,
        above: bool,
        /// The tabs have no letters.
        bare: bool,
        /// It wants every letter with Alt.
        greedy: bool,
    }

    #[derive(Debug, Clone)]
    enum Say {
        Menu(State),
        Ribbon(ribbon::Event<u8>),
        Typed(String),
        Do(&'static str),
    }

    fn update(app: &mut Both, message: Say) -> Task<Say> {
        match message {
            Say::Menu(state) => app.menu = state,
            Say::Ribbon(event) => app.ribbon.update(event),
            Say::Typed(text) => app.text = text,
            Say::Do(what) => app.log.push(what),
        }
        Task::none()
    }

    fn view(app: &Both) -> Element<'_, Say> {
        let entry = |name| Entry::new(name, Some(Say::Do(name))).into();
        let titles = vec![
            Title::new("&File", vec![entry("New")]),
            Title::new("&Edit", vec![entry("Undo")]),
        ];
        let bar = MenuBar::new("Menu", titles, app.menu, Say::Menu);
        let words = Words::new("Commands").all_tabs("All tabs").more("More");
        let letters = |letters| if app.bare { "" } else { letters };
        let tabs = vec![
            Tab::new(0, "Start").letters(letters("S")),
            Tab::new(1, "Extra").letters(letters("E")),
        ];
        let print = Command::new("Print", "Print", Icon::Print, Some(Say::Do("Print")));
        let groups = vec![Group::new("Paper").large(print.letters("F"))];
        let ribbon = Ribbon::new(words, &app.ribbon, tabs, groups, Say::Ribbon);
        let ribbon = if app.greedy {
            ribbon.look(crate::look::Ribbon::default().takes_alt())
        } else {
            ribbon
        };
        let field = text_input("", &app.text).on_input(Say::Typed).id("name");
        let field = Stop::field(field, "Name");
        let all = if app.above {
            Column::new().push(bar).push(ribbon).push(field)
        } else {
            Column::new().push(ribbon).push(bar).push(field)
        };
        Window::new(all.spacing(20)).into()
    }

    fn rig(above: bool, bare: bool) -> Rig<Both, Say> {
        load_font(crate::icon::FONT);
        let app = Both {
            menu: State::default(),
            ribbon: ribbon::State::new(0),
            text: String::new(),
            log: Vec::new(),
            above,
            bare,
            greedy: false,
        };
        let mut rig = Rig::new(app, view, update, (700.0, 400.0));
        rig.result(focusable::focus::<()>(Id::new("name")));
        rig.frame();
        rig
    }

    fn focused(rig: &mut Rig<Both, Say>) -> String {
        let all = rig.result(access::tree()).unwrap_or_default().into_iter();
        let all: Vec<_> = all.filter(|node| node.focused).collect();
        let all: Vec<_> = all.into_iter().map(|node| node.info.label).collect();
        all.join(" and ")
    }

    /// Whether the letters of the ribbon show.
    fn shows(rig: &Rig<Both, Say>) -> bool {
        *rig.app.ribbon.letters() != Letters::Off
    }

    #[test]
    fn the_ribbon_has_alt_and_its_letters_and_the_bar_the_others() {
        for above in [true, false] {
            let mut rig = rig(above, false);
            for key in [Named::Alt, Named::F10] {
                rig.named(key);
                assert!(shows(&rig) && !rig.app.menu.is_active());
                // While its letters show, all are for the ribbon.
                rig.write("f");
                assert!(!rig.app.menu.is_active());
                rig.named(Named::Escape);
                assert!(!shows(&rig));
            }
            rig.press(Key::Character("f".into()), HELD);
            assert_eq!(focused(&mut rig), "New");
            assert!(!shows(&rig));
            for key in [Named::Alt, Named::F10] {
                rig.press(Key::Character("f".into()), HELD);
                rig.named(key);
                assert!(!rig.app.menu.is_active(), "it closes the menu");
                assert!(!shows(&rig), "and nothing more");
                assert_eq!(focused(&mut rig), "Name");
            }
            rig.press(Key::Character("e".into()), HELD);
            assert_eq!(rig.app.ribbon.tab(), &1, "both have it");
            assert!(!rig.app.menu.is_active());
            rig.write("f");
            assert_eq!(
                (&rig.app.log[..], rig.app.text.as_str()),
                (&["Print"][..], "")
            );
            assert_eq!(focused(&mut rig), "Name");
        }
    }

    #[test]
    fn a_ribbon_without_letters_leaves_all_to_the_bar() {
        for above in [true, false] {
            let mut rig = rig(above, true);
            rig.named(Named::Alt);
            assert_eq!(focused(&mut rig), "File");
            rig.named(Named::Alt);
            rig.press(Key::Character("e".into()), HELD);
            assert_eq!(focused(&mut rig), "Undo");
        }
    }

    /// It leaves none to what comes after it, so the bar has to stand above it.
    #[test]
    fn a_ribbon_that_takes_every_letter_leaves_those_of_the_bar_above_it() {
        for above in [true, false] {
            let mut rig = rig(above, false);
            rig.app.greedy = true;
            rig.frame();
            rig.press(Key::Character("f".into()), HELD);
            assert_eq!(rig.app.menu.is_open(), above);
            assert_eq!(shows(&rig), !above, "one of the two has it");
            if above {
                assert_eq!(focused(&mut rig), "New");
            }
            rig.named(Named::Escape);
            assert_eq!(focused(&mut rig), "Name");
            rig.press(Key::Character("x".into()), HELD);
            assert!(shows(&rig) && !rig.app.menu.is_active());
            assert_eq!(rig.app.text, "");
        }
    }
}

/// A program can have them always.
#[test]
fn the_letters_can_stay_underlined() {
    let shown = |app: &App| -> Element<'_, Message> {
        let look = look::MenuBar::new(look::TitleStyle::of, look::Menu::new(look::MenuStyle::of));
        let look = if app.long { look.letters() } else { look };
        MenuBar::new("Menu", titles(), app.menu, Message::Menu)
            .look(look)
            .into()
    };
    let picture = |always: bool, alt: bool| {
        load_font(crate::icon::FONT);
        let app = App {
            long: always,
            ..App::default()
        };
        let mut rig = Rig::new(app, shown, update, (600.0, 60.0));
        if alt {
            rig.send(Event::Keyboard(keyboard::Event::ModifiersChanged(HELD)));
        }
        rig.picture(&Theme::Light, 1.0).1
    };
    assert_eq!(picture(true, false), picture(false, true));
    assert_ne!(picture(true, false), picture(false, false));
}

//! A menu in which typing searches, one that asks a question, and one without ticks.

use iced_core::{InputMethod, input_method};

use super::*;
use crate::float::Typed;
use crate::focus::PAUSE;
use crate::look;
use crate::shortcut::Chord;
use crate::theme::{Colors, EDGE, Role as Colour, TEXT};

struct App {
    open: bool,
    /// Typing searches.
    seeks: bool,
    typed: String,
    said: Vec<Typed>,
    names: Vec<&'static str>,
    /// The entry that holds.
    on: Option<&'static str>,
    /// It has a submenu, too, and whether that is open.
    more: Option<bool>,
    /// Entries for the text come only when the test says so.
    slow: bool,
    asks: bool,
    page: usize,
    no_ticks: bool,
    look: Option<look::Menu>,
    /// So far down stands the button.
    down: f32,
    done: Vec<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Open,
    Close,
    Typed(Typed),
    More(bool),
    Do(String),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Open => app.open = true,
        Message::Close => {
            app.open = false;
            app.typed.clear();
        }
        Message::Typed(typed) => {
            typed.change(&mut app.typed);
            app.said.push(typed);
        }
        Message::More(open) => {
            app.more = Some(open);
            app.done.push(format!("more {open}"));
        }
        Message::Do(what) => app.done.push(what),
    }
    Task::none()
}

fn items(app: &App) -> Vec<Item<Message>> {
    let entry = |name: &str| Entry::new(name, Some(Message::Do(name.to_owned())));
    let fits = |name: &&&str| app.slow || name.to_lowercase().contains(&app.typed);
    let entries = app.names.iter().filter(fits).map(|name| {
        let entry = entry(name);
        match app.on {
            Some(on) => entry.checked(on == *name),
            None => entry,
        }
        .into()
    });
    let mut items = vec![Item::Heading("Folders".into())];
    items.push(Entry::new("Locked", None).into());
    items.extend(entries);
    if let Some(open) = app.more {
        let more = Entry::submenu("More", vec![entry("Deep").into()]);
        items.push(more.expanded(open, Message::More).into());
    }
    items
}

fn view(app: &App) -> Element<'_, Message> {
    let items = app.open.then(|| items(app));
    let menu = Menu::new(
        plain("Edit", Message::Open),
        "Folders before",
        items,
        Message::Close,
    );
    let menu = menu.page(app.page).asks(app.asks);
    let menu = match &app.look {
        Some(look) => menu.look(look.clone()),
        None => menu,
    };
    let menu = if app.no_ticks {
        menu.without_ticks()
    } else {
        menu
    };
    let menu = if app.seeks {
        menu.on_type(&app.typed, Message::Typed)
    } else {
        menu
    };
    let above = space().width(1).height(app.down);
    Window::new(iced_widget::column![above, menu]).into()
}

const NAMES: [&str; 5] = ["Documents", "Letters", "Music", "Pictures 2026", "Work"];

fn rig(change: impl FnOnce(&mut App)) -> Rig<App, Message> {
    load_icons();
    let mut app = App {
        open: false,
        seeks: true,
        typed: String::new(),
        said: Vec::new(),
        names: NAMES.to_vec(),
        on: None,
        more: None,
        slow: false,
        asks: false,
        page: 0,
        no_ticks: false,
        look: None,
        down: 0.0,
        done: Vec::new(),
    };
    change(&mut app);
    Rig::new(app, view, update, (500.0, 400.0))
}

/// Opened with the keyboard.
fn open(change: impl FnOnce(&mut App)) -> Rig<App, Message> {
    let mut rig = rig(change);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(rig.app.open);
    rig
}

fn labels(rig: &mut Rig<App, Message>) -> Vec<String> {
    let entries = of_role(rig, Role::MenuItem).into_iter();
    entries.map(|node| node.info.label).collect()
}

fn menu(rig: &mut Rig<App, Message>) -> Node {
    of_role(rig, Role::Menu).remove(0)
}

fn down(key: Key, text: Option<&str>, modifiers: Modifiers, repeat: bool) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: Location::Standard,
        modifiers,
        text: text.map(Into::into),
        repeat,
    })
}

fn letter(text: &str, repeat: bool) -> Event {
    let key = Key::Character(text.into());
    down(key, Some(text), Modifiers::empty(), repeat)
}

fn named(key: Named, repeat: bool) -> Event {
    down(Key::Named(key), None, Modifiers::empty(), repeat)
}

#[test]
fn what_is_typed_goes_to_the_program_and_the_first_entry_waits() {
    let mut rig = open(|_| ());
    assert_eq!(focused(&mut rig), "Documents");
    rig.named(Named::End);
    // It is the letter of an entry, and the only one that begins with it.
    rig.write("m");
    assert!(rig.app.open && rig.app.done.is_empty());
    assert_eq!(rig.app.said, [Typed::Text("m".into())]);
    assert_eq!(labels(&mut rig), ["Locked", "Documents", "Music"]);
    assert_eq!(focused(&mut rig), "Documents", "past the disabled one");
    rig.named(Named::ArrowDown);
    assert_eq!(focused(&mut rig), "Music");
    rig.write("u");
    assert_eq!(focused(&mut rig), "Music");
    rig.named(Named::Backspace);
    assert_eq!(
        (rig.app.typed.clone(), focused(&mut rig)),
        ("m".to_owned(), "Documents".to_owned())
    );
    rig.named(Named::End);
    assert_eq!(focused(&mut rig), "Music");
    rig.named(Named::Home);
    rig.named(Named::Enter);
    assert_eq!(rig.app.done, ["Documents"]);
    assert!(!rig.app.open);
}

#[test]
fn space_and_signs_belong_to_what_is_typed() {
    let mut rig = open(|_| ());
    rig.write("2");
    rig.named(Named::Space);
    rig.write("-Ä");
    assert_eq!(rig.app.typed, "2 -Ä");
    assert!(rig.app.open && rig.app.done.is_empty());
    // Before anything is typed Space chooses, as ever.
    let mut rig = open(|_| ());
    rig.named(Named::Backspace);
    assert!(rig.app.said.is_empty(), "there is nothing to take away");
    rig.named(Named::Space);
    assert_eq!(rig.app.done, ["Documents"]);
}

#[test]
fn escape_clears_first_and_closes_then() {
    let mut rig = open(|_| ());
    rig.write("mu");
    rig.send(named(Named::Escape, false));
    assert_eq!(rig.app.said.last(), Some(&Typed::Clear));
    assert_eq!(labels(&mut rig).len(), 6);
    for _ in 0..3 {
        rig.send(named(Named::Escape, true));
    }
    assert!(rig.app.open, "it is still held");
    rig.named(Named::Escape);
    assert!(!rig.app.open);
    assert_eq!(rig.app.said.len(), 3);
}

#[test]
fn keys_with_ctrl_and_alt_write_nothing_and_choose_nothing() {
    let mut rig = open(|_| ());
    for modifiers in [Modifiers::CTRL, Modifiers::ALT, Modifiers::LOGO] {
        typed(&mut rig, "m", modifiers);
        rig.press(Key::Named(Named::Backspace), modifiers);
    }
    assert!(rig.app.said.is_empty() && rig.app.done.is_empty() && rig.app.open);
    // AltGr is both of them in Windows, and it writes.
    let both = Modifiers::CTRL | Modifiers::ALT;
    rig.send(down(Key::Character("@".into()), Some("@"), both, false));
    assert_eq!(rig.app.typed, "@");
    // The same with the letters of the look.
    let mut rig = open(|app| {
        app.look = Some(look::Menu::new(look::MenuStyle::of).first_letters());
    });
    rig.write("w");
    assert_eq!((rig.app.typed.as_str(), rig.app.done.len()), ("w", 0));
}

/// A letter that chooses nothing is not underlined.
#[test]
fn no_letter_is_underlined() {
    let picture = |seeks: bool, look: look::Menu| {
        let mut rig = open(|app| (app.seeks, app.look) = (seeks, Some(look)));
        rig.picture(&Theme::Dark, 1.0)
    };
    let usual = || look::Menu::usual(Default::default());
    assert!(picture(true, usual()) == picture(false, usual().first_letters()));
    assert!(picture(true, usual()) != picture(false, usual()));
}

#[test]
fn a_submenu_closes_when_somebody_types_and_the_program_hears_of_it() {
    let mut rig = open(|app| app.more = Some(false));
    rig.named(Named::End);
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig), "Deep");
    rig.write("d");
    assert_eq!(rig.app.done, ["more true", "more false"]);
    assert_eq!(of_role(&mut rig, Role::Menu).len(), 1);
    assert_eq!(
        (rig.app.typed.clone(), focused(&mut rig)),
        ("d".to_owned(), "Documents".to_owned())
    );
    // Escape clears there as well.
    rig.named(Named::End);
    rig.named(Named::ArrowRight);
    rig.named(Named::Escape);
    assert_eq!((rig.app.open, rig.app.typed.as_str()), (true, ""));
    assert_eq!(focused(&mut rig), "Documents");
}

#[test]
fn a_list_gets_empty_and_full_again() {
    let mut rig = open(|_| ());
    rig.write("mx");
    assert_eq!(labels(&mut rig), ["Locked"]);
    for key in [Named::Enter, Named::ArrowDown, Named::End] {
        rig.named(key);
    }
    assert!(rig.app.open && rig.app.done.is_empty());
    rig.named(Named::Backspace);
    assert_eq!(focused(&mut rig), "Documents");
    assert_eq!(rig.restless(), None);
}

/// A program that searches elsewhere says at once what is typed, and has the entries later.
#[test]
fn entries_that_come_later_begin_at_the_first_one_too() {
    let mut rig = open(|app| app.slow = true);
    rig.write("w");
    rig.app.names.clear();
    rig.frame();
    assert_eq!(focused(&mut rig), "Edit", "nothing is there");
    rig.app.names = vec!["Work", "Network", "Wood"];
    rig.frame();
    assert_eq!(focused(&mut rig), "Work");
    // Somebody has gone on already.
    rig.named(Named::ArrowDown);
    rig.app.names.push("World");
    rig.frame();
    assert_eq!(focused(&mut rig), "Network");
}

#[test]
fn it_keeps_its_width_and_its_side() {
    for (from, above) in [(0.0, false), (230.0, true)] {
        let mut rig = open(|app| {
            app.down = from;
            app.names
                .push("The folder with all pictures of the journey");
        });
        let before = menu(&mut rig).bounds;
        let button = node(&mut rig, "Edit").bounds;
        assert_eq!(before.y < button.y, above);
        // So few that they would have room below, too.
        rig.write("mus");
        let after = menu(&mut rig).bounds;
        assert!(after.height < before.height);
        assert_eq!((after.x, after.width), (before.x, before.width));
        if above {
            let ends = |menu: Rectangle| menu.y + menu.height;
            assert!((ends(after) - ends(before)).abs() < 0.01);
        } else {
            assert_eq!(after.y, before.y);
        }
        // Another page may be as wide as it wants.
        rig.app.page = 1;
        rig.frame();
        assert!(menu(&mut rig).bounds.width < before.width);
    }
}

#[test]
fn a_key_that_is_held_writes_again_but_not_the_one_that_opened_it() {
    let mut rig = open(|_| ());
    rig.send(letter("x", false));
    rig.send(letter("x", true));
    assert_eq!(rig.app.typed, "xx");
    for repeat in [false, true, true, true] {
        rig.send(named(Named::Backspace, repeat));
    }
    assert_eq!((rig.app.typed.as_str(), rig.app.open), ("", true));
    // The program opens it with a letter.
    let mut rig = self::rig(|_| ());
    assert!(rig.ask(letter("h", false)).is_empty());
    rig.app.open = true;
    rig.frame();
    rig.send(letter("h", true));
    assert_eq!(rig.app.typed, "");
}

/// The program answers only after all of them.
#[test]
fn keys_that_come_in_one_frame_are_not_lost_and_take_nothing_unseen() {
    let mut rig = open(|_| ());
    rig.together(&[
        letter("m", false),
        letter("u", false),
        named(Named::Enter, false),
    ]);
    assert_eq!((rig.app.typed.as_str(), rig.app.done.len()), ("mu", 0));
    rig.named(Named::Enter);
    assert_eq!(rig.app.done, ["Music"]);
    let mut rig = open(|_| ());
    rig.together(&[letter("m", false), named(Named::Escape, false)]);
    assert_eq!((rig.app.typed.as_str(), rig.app.open), ("", true));
}

#[test]
fn it_tells_what_is_typed_and_how_many_entries_there_are() {
    let mut rig = open(|_| ());
    assert_eq!(menu(&mut rig).info.state.value, None);
    rig.write("mu");
    assert_eq!(menu(&mut rig).info.state.value.as_deref(), Some("mu"));
    let music = node(&mut rig, "Music").info;
    assert_eq!(music.state.position, Some((2, 2)), "without the heading");
    let mut rig = open(|app| app.seeks = false);
    assert_eq!(node(&mut rig, "Music").info.state.position, None);
}

#[test]
fn an_input_method_and_a_dead_key_write() {
    let told = Event::InputMethod;
    let mut rig = open(|_| ());
    rig.send(told(input_method::Event::Opened));
    rig.send(told(input_method::Event::Preedit("mu".into(), None)));
    let InputMethod::Enabled { preedit, .. } = rig.input_method() else {
        panic!("somebody can write");
    };
    assert_eq!(preedit.expect("what is not finished").content, "mu");
    assert_eq!(rig.app.typed, "");
    rig.send(told(input_method::Event::Preedit(String::new(), None)));
    rig.send(told(input_method::Event::Commit("音楽".into())));
    assert_eq!(rig.app.typed, "音楽");
    // The accent alone is nothing yet.
    rig.send(down(Key::Unidentified, None, Modifiers::empty(), false));
    let accent = down(
        Key::Character("e".into()),
        Some("é"),
        Modifiers::empty(),
        false,
    );
    rig.send(accent);
    assert_eq!(rig.app.typed, "音楽é");
    rig.named(Named::Escape);
    rig.named(Named::Escape);
    assert!(!rig.input_method().is_enabled());
    let rig = open(|app| app.seeks = false);
    assert!(!rig.input_method().is_enabled());
}

#[test]
fn a_letter_of_several_signs_goes_as_one() {
    let mut typed = "ne\u{301}".to_owned();
    Typed::Back.change(&mut typed);
    assert_eq!(typed, "n");
    Typed::Back.change(&mut typed);
    Typed::Back.change(&mut typed);
    assert_eq!(typed, "");
}

#[test]
fn a_program_that_has_the_keys_keeps_them() {
    let mut rig = open(|app| {
        let look = look::Menu::new(look::MenuStyle::of);
        app.look = Some(look.focus(look::Focus::Program));
    });
    rig.write("m");
    assert!(rig.app.said.is_empty() && rig.app.done.is_empty());
}

#[test]
fn a_question_takes_no_click_at_first_but_every_key() {
    let ask = |app: &mut App| (app.seeks, app.asks) = (false, true);
    let mut rig = open(ask);
    let at = rig.find("Documents");
    rig.click(at);
    touch(&mut rig, at);
    lift(&mut rig, at);
    rig.click(Point::new(490.0, 390.0));
    assert!(rig.app.open && rig.app.done.is_empty());
    // One that begins too early is none later.
    rig.hold(at, Button::Left);
    crate::clock::pass(PAUSE);
    rig.let_go(Button::Left);
    assert!(rig.app.done.is_empty());
    rig.click(at);
    assert_eq!(rig.app.done, ["Documents"]);

    let mut rig = open(ask);
    rig.named(Named::Enter);
    assert_eq!(rig.app.done, ["Documents"], "a key at once");

    let mut rig = open(|app| app.seeks = false);
    let at = rig.find("Documents");
    rig.click(at);
    assert_eq!(rig.app.done, ["Documents"], "it asks nothing");
}

#[test]
fn the_question_of_another_page_begins_the_time_anew() {
    let mut rig = open(|app| app.seeks = false);
    crate::clock::pass(PAUSE);
    (rig.app.asks, rig.app.page) = (true, 1);
    rig.frame();
    let at = rig.find("Documents");
    rig.click(at);
    assert!(rig.app.done.is_empty(), "the first question");
    crate::clock::pass(PAUSE);
    rig.app.page = 2;
    rig.frame();
    rig.click(at);
    assert!(rig.app.done.is_empty(), "the second one");
    crate::clock::pass(PAUSE);
    rig.click(at);
    assert_eq!(rig.app.done, ["Documents"]);
}

#[test]
fn without_ticks_the_words_begin_at_the_edge_and_the_keyboard_on_the_one_that_holds() {
    let holds = |app: &mut App| (app.on, app.no_ticks) = (Some("Music"), true);
    let mut rig = open(holds);
    assert_eq!(focused(&mut rig), "Music");
    assert_eq!(node(&mut rig, "Music").info.state.checked, Some(true));
    // The long name is what makes the menu wide.
    let width = |on: Option<&'static str>, no_ticks| {
        let mut rig = open(|app| {
            (app.on, app.no_ticks) = (on, no_ticks);
            app.names
                .push("The folder with all pictures of the journey");
        });
        menu(&mut rig).bounds.width
    };
    assert_eq!(width(Some("Music"), true), width(None, false));
    assert!(width(Some("Music"), false) > width(None, false));
    // Typing leads to the first one, and without it the keyboard is where it began.
    rig.write("u");
    assert_eq!(focused(&mut rig), "Documents");
    rig.named(Named::Backspace);
    assert_eq!(focused(&mut rig), "Music");
    rig.named(Named::Enter);
    assert_eq!(rig.app.done, ["Music"]);
    let mut rig = open(holds);
    rig.named(Named::Enter);
    assert_eq!(rig.app.done, ["Music"], "at once, too");
    // With ticks it only closes.
    let mut rig = open(|app| {
        app.on = Some("Music");
        app.look = Some(look::Menu::usual(Default::default()).at_ticked());
    });
    rig.named(Named::Enter);
    assert!(rig.app.done.is_empty() && !rig.app.open);
}

/// The one that holds, the pointer and the keyboard are told apart in every design, alone and together.
#[test]
fn the_ground_of_the_one_that_holds_is_like_no_other() {
    for colors in Colors::ALL {
        let theme = colors.theme("one of four");
        let style = look::MenuStyle::of(&theme);
        let rgb = |role| colors.get(role);
        assert_eq!(style.on, rgb(Colour::Background).into());
        for text in [Colour::Text, Colour::TextMuted] {
            assert!(rgb(text).contrast(rgb(Colour::Background)) >= TEXT);
        }
        let mut rig = open(|app| (app.on, app.no_ticks) = (Some("Music"), true));
        let row = |rig: &mut Rig<App, Message>, label: &str| {
            let row = node(rig, label).bounds;
            let (size, dots) = rig.picture(&theme, 1.0);
            // Left of the words, in the middle and near the edge.
            let line = |y: f32| {
                let from = y as usize * size.width as usize + row.x as usize;
                dots[4 * from..4 * (from + 8)].to_vec()
            };
            [line(row.center_y()), line(row.y + 1.0)]
        };
        let both = row(&mut rig, "Music");
        let plain = row(&mut rig, "Letters");
        rig.named(Named::ArrowUp);
        let (holds, keyboard) = (row(&mut rig, "Music"), row(&mut rig, "Letters"));
        let at = rig.find("Letters");
        rig.point(at);
        let pointer = row(&mut rig, "Letters");
        let at = rig.find("Music");
        rig.point(at);
        let under = row(&mut rig, "Music");
        let all = [both, plain, holds, keyboard, pointer, under];
        for (at, one) in all.iter().enumerate() {
            assert!(!all[..at].contains(one), "{at}");
        }
        // The bar can be seen on each ground.
        let grounds = [Colour::Background, Colour::Surface, Colour::Selection].map(rgb);
        let bar = rgb(Colour::Accent).readable(&grounds, EDGE);
        let bar: iced_core::Color = bar.into();
        let bar = bar.into_rgba8();
        for one in [&all[0], &all[2], &all[5]] {
            assert!(one[0].as_chunks::<4>().0.contains(&bar));
        }
    }
}

#[test]
fn a_program_gives_the_one_that_holds_its_own_colours() {
    let red = iced_core::Color::from_rgb8(255, 0, 0); // fixed-colour: to find it in the picture
    let count = |on: iced_core::Color| {
        let mut rig = open(|app| {
            (app.on, app.seeks) = (Some("Music"), false);
            let style = move |theme: &Theme| look::MenuStyle {
                on,
                ..look::MenuStyle::of(theme)
            };
            app.look = Some(look::Menu::new(style).without_ticks());
        });
        let row = node(&mut rig, "Music").bounds;
        let (_, dots) = rig.picture(&Theme::Light, 1.0);
        let dots = dots.as_chunks::<4>().0.iter();
        let found = dots.filter(|dot| **dot == red.into_rgba8()).count();
        (found as f32, row.width * row.height)
    };
    let (found, all) = count(red);
    assert!(found > all * 0.5, "{found} of {all}");
    assert_eq!(count(iced_core::Color::TRANSPARENT).0, 0.0);
}

/// Room for one thing: the detail, unless there are keys.
#[test]
fn a_detail_at_the_right_edge_stays_whole() {
    fn view<'a>(app: &'a (bool, &'static str)) -> Element<'a, ()> {
        let name = "A drive with quite a long name for this window";
        let entry = Entry::new(name, Some(())).detail("120 GB free");
        let entry = entry.shortcut(app.1);
        let entry = if app.0 { entry.detail_right() } else { entry };
        let look = look::Menu::usual(Default::default()).width(240.0, 240.0);
        let button = plain("Drives", ());
        let entries = vec![entry.into()];
        Menu::new(button, "Drives", Some(entries), ())
            .look(look)
            .into()
    }
    // How many columns of the last 70 have ink.
    let ink = |app| {
        let mut rig = Rig::new(app, view, |_, ()| Task::none(), (400.0, 200.0));
        let node = of_role(&mut rig, Role::MenuItem).remove(0);
        let told = node.info.description.expect("the detail");
        assert!(told.starts_with("120 GB free"));
        let row = node.bounds;
        let (size, dots) = rig.picture(&Theme::Light, 1.0);
        let dot = |x: usize, y: usize| &dots[4 * (y * size.width as usize + x)..][..4];
        let (left, right) = (row.x as usize, (row.x + row.width) as usize - 8);
        let lines = row.y as usize + 6..(row.y + row.height) as usize - 6;
        let ground = dot(left + 5, lines.start).to_vec();
        let inked = |x: &usize| lines.clone().any(|y| dot(*x, y) != ground);
        // The gap before the detail, from the right.
        let mut columns = (left..right).rev();
        let words: Vec<_> = (left..right).filter(inked).collect();
        let gap = columns.position(|x| (0..12).all(|by| !inked(&(x - by))));
        (words.len(), gap)
    };
    let (_, right) = ink((true, ""));
    let right = right.expect("a gap before the detail");
    assert!((50..110).contains(&right), "{right}");
    // Behind the label there is no room for it.
    assert_ne!(ink((false, "")).1, Some(right));
    assert_eq!(ink((true, "F5")), ink((false, "F5")), "the keys come first");
}

#[test]
fn an_entry_keeps_the_keys_that_write_nothing() {
    #[expect(clippy::ptr_arg, reason = "the window hands it on like this")]
    fn view(app: &Vec<String>) -> Element<'_, String> {
        let chord = |keys: &str| keys.parse::<Chord>().expect("a chord");
        let entry = Entry::new("One", Some("one".to_owned()))
            .on_key(chord("Delete"), "delete".into())
            .on_key(chord("x"), "x".into());
        let typed = app.iter().filter(|said| said.starts_with("Text")).count();
        let typed = "x".repeat(typed);
        let says = |typed| format!("{typed:?}");
        Menu::new("Edit", "Edit", Some(vec![entry.into()]), "close".into())
            .on_type(typed, says)
            .into()
    }
    let update = |app: &mut Vec<String>, said| {
        app.push(said);
        Task::none()
    };
    load_icons();
    let mut rig = Rig::new(Vec::new(), view, update, (300.0, 200.0));
    rig.write("x");
    rig.named(Named::Delete);
    assert_eq!(rig.app, ["Text(\"x\")", "delete"]);
}

#[test]
fn an_entry_that_goes_with_its_key_leaves_the_keyboard_to_the_next_one() {
    struct Pages {
        names: Vec<&'static str>,
        typed: String,
    }
    #[derive(Debug, Clone)]
    enum Said {
        Typed(Typed),
        Away(&'static str),
        Nothing,
    }
    fn view(app: &Pages) -> Element<'_, Said> {
        let fits = |name: &&&str| name.to_lowercase().contains(&app.typed);
        let entries = app.names.iter().filter(fits).map(|name| {
            let entry = Entry::new(*name, Some(Said::Nothing)).checked(*name == "Three");
            let delete = "Delete".parse::<Chord>().expect("a chord");
            entry.on_key(delete, Said::Away(name)).into()
        });
        Menu::new("Pages", "Pages", Some(entries.collect()), Said::Nothing)
            .on_type(app.typed.clone(), Said::Typed)
            .look(look::Menu::usual(Default::default()).at_ticked())
            .into()
    }
    let update = |app: &mut Pages, said| {
        match said {
            Said::Typed(typed) => typed.change(&mut app.typed),
            Said::Away(gone) => app.names.retain(|name| *name != gone),
            Said::Nothing => {}
        }
        Task::none()
    };
    load_icons();
    let app = Pages {
        names: vec!["One", "Two", "Three", "Four", "Five"],
        typed: String::new(),
    };
    let mut rig = Rig::new(app, view, update, (300.0, 300.0));
    rig.write("o");
    rig.named(Named::Backspace);
    assert_eq!(rig.app.typed, "");
    // The keyboard is on the one that holds again.
    rig.named(Named::Delete);
    assert_eq!(rig.app.names, ["One", "Two", "Four", "Five"]);
    rig.named(Named::Delete);
    assert_eq!(rig.app.names, ["One", "Two", "Five"], "the next one");
}

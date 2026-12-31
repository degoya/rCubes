//! What the entries of a menu can show, and a menu that begins anew.

use std::time::Instant;

use iced_core::{Color, Font, Pixels};

use super::*;
use crate::float::REACH;
use crate::icon::Icon;
use crate::look;
use crate::shortcut::Chord;
use crate::theme::{Colors, Density, EDGE, Role as Colour, TEXT};

struct App {
    open: bool,
    page: usize,
    items: fn(&App) -> Vec<Item<Message>>,
    look: Option<look::Menu>,
    done: Vec<String>,
    closed: usize,
}

#[derive(Debug, Clone)]
enum Message {
    Open,
    Close,
    Do(String),
    Page(usize),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Open => app.open = true,
        Message::Close => (app.open, app.closed) = (false, app.closed + 1),
        Message::Do(what) => app.done.push(what),
        Message::Page(page) => app.page = page,
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let items = app.open.then(|| (app.items)(app));
    let menu = Menu::new(
        plain("Edit", Message::Open),
        "Edit menu",
        items,
        Message::Close,
    );
    let menu = menu.page(app.page);
    let menu = match &app.look {
        Some(look) => menu.look(look.clone()),
        None => menu,
    };
    Window::new(menu).into()
}

fn entry(label: impl Into<String>) -> Entry<Message> {
    let label = label.into();
    Entry::new(label.clone(), Some(Message::Do(label)))
}

fn rig(items: fn(&App) -> Vec<Item<Message>>, size: (f32, f32)) -> Rig<App, Message> {
    load_icons();
    let app = App {
        open: false,
        page: 0,
        items,
        look: None,
        done: Vec::new(),
        closed: 0,
    };
    Rig::new(app, view, update, size)
}

/// Opened with the keyboard.
fn open(items: fn(&App) -> Vec<Item<Message>>) -> Rig<App, Message> {
    let mut rig = rig(items, (600.0, 400.0));
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(rig.app.open);
    rig
}

fn down(rig: &mut Rig<App, Message>, key: Key, repeat: bool) {
    rig.send(Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: Location::Standard,
        modifiers: Modifiers::empty(),
        text: None,
        repeat,
    }));
}

const RED: Color = Color::from_rgb(0.8, 0.1, 0.1);
const WHY: &str = "There is nothing in the clipboard that could be put in here";

/// One of each kind, and all of it at one.
fn kinds(_: &App) -> Vec<Item<Message>> {
    vec![
        Item::Heading("Kinds".into()),
        entry("Plain").into(),
        entry("Red").swatch(RED).into(),
        entry("Ticked red").checked(true).swatch(RED).into(),
        entry("Large")
            .font(Font::MONOSPACE, Some(Pixels(20.0)))
            .into(),
        entry("Other letters").font(Font::MONOSPACE, None).into(),
        entry("Rare").sign(Icon::Info).into(),
        entry("Rare with keys")
            .sign(Icon::Info)
            .shortcut("Ctrl+R")
            .into(),
        Entry::submenu("More", vec![entry("Deep").into()])
            .sign(Icon::Info)
            .into(),
        Item::Line,
        Entry::new("Paste", None)
            .shortcut("Ctrl+V")
            .reason(WHY)
            .into(),
        Entry::new("Nothing", None).into(),
        entry("Allowed").reason(WHY).into(),
        Entry::new("All", None)
            .checked(true)
            .swatch(RED)
            .font(Font::MONOSPACE, Some(Pixels(18.0)))
            .sign(Icon::Info)
            .shortcut("F9")
            .reason("Not now")
            .into(),
    ]
}

/// So many, for each page others.
fn pages(app: &App) -> Vec<Item<Message>> {
    let page = app.page;
    let turn = Entry::new(format!("&Turn {page}"), Some(Message::Page(page + 1)));
    let more = Entry::submenu("More", vec![entry("Deep").into()]);
    let rest = (0..60).map(|at| entry(format!("Entry {page}.{at}")).into());
    [turn.stays().into(), more.into()]
        .into_iter()
        .chain(rest)
        .collect()
}

#[test]
fn another_page_begins_anew_without_closing() {
    let mut rig = open(pages);
    rig.named(Named::End);
    assert_eq!(focused(&mut rig), "Entry 0.59");
    let menu = of_role(&mut rig, Role::Menu)[0].bounds;
    assert!(
        !node(&mut rig, "Turn 0").bounds.is_within(&menu),
        "scrolled"
    );
    rig.app.page = 1;
    rig.frame();
    assert_eq!(focused(&mut rig), "Turn 1");
    assert!(node(&mut rig, "Turn 1").bounds.is_within(&menu));
    assert_eq!((rig.app.open, rig.app.closed), (true, 0));
    // Submenus belong to the entries before.
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig), "Deep");
    rig.app.page = 2;
    rig.frame();
    assert_eq!(of_role(&mut rig, Role::Menu).len(), 1);
    assert_eq!(focused(&mut rig), "Turn 2");
    assert_eq!(rig.restless(), None);
}

#[test]
fn on_the_same_page_a_menu_stays_where_it_is() {
    fn more(app: &App) -> Vec<Item<Message>> {
        let count = 40 + app.done.len();
        (0..count)
            .map(|at| entry(format!("Entry {at}")).into())
            .collect()
    }
    let mut rig = open(more);
    rig.named(Named::End);
    rig.app.done.push("one more".into());
    rig.frame();
    assert_eq!(focused(&mut rig), "Entry 39");
}

/// The key that brought the other entries would else choose the first of them at once.
#[test]
fn a_key_that_is_held_chooses_nothing_on_the_next_page() {
    for key in [
        Key::Named(Named::Enter),
        Key::Named(Named::Space),
        Key::Character("t".into()),
    ] {
        let mut rig = open(pages);
        down(&mut rig, key.clone(), false);
        assert_eq!(rig.app.page, 1, "{key:?}");
        for _ in 0..3 {
            down(&mut rig, key.clone(), true);
        }
        assert_eq!((rig.app.page, rig.app.open), (1, true), "{key:?} held");
        assert_eq!(focused(&mut rig), "Turn 1");
        rig.press(key.clone(), Modifiers::empty());
        assert_eq!(rig.app.page, 2, "{key:?} anew");
    }
    // One that only moves goes on.
    let mut rig = open(pages);
    down(&mut rig, Key::Named(Named::ArrowDown), false);
    rig.app.page = 1;
    rig.frame();
    down(&mut rig, Key::Named(Named::ArrowDown), true);
    assert_eq!(focused(&mut rig), "More");
}

/// The key that opened it would else choose the first entry at once, when it is held a little.
#[test]
fn the_key_that_opened_it_chooses_nothing_while_it_is_held() {
    let mut rig = rig(pages, (600.0, 400.0));
    rig.named(Named::Tab);
    for repeat in [false, true, true] {
        down(&mut rig, Key::Named(Named::Enter), repeat);
        assert_eq!((rig.app.open, rig.app.page), (true, 0));
    }
    rig.named(Named::Enter);
    assert_eq!(rig.app.page, 1);
}

#[test]
fn a_press_under_way_hits_nothing_on_the_next_page() {
    let mut rig = open(pages);
    let at = rig.find("Entry 0.3");
    rig.hold(at, Button::Left);
    rig.app.page = 1;
    rig.frame();
    rig.let_go(Button::Left);
    assert!(rig.app.open && rig.app.done.is_empty());
    assert_eq!(
        focused(&mut rig),
        "Edit",
        "the pointer has it, so no entry is marked"
    );
    touch(&mut rig, at);
    rig.app.page = 2;
    rig.frame();
    lift(&mut rig, at);
    assert!(rig.app.open && rig.app.done.is_empty());
    touch(&mut rig, at);
    lift(&mut rig, at);
    assert_eq!(rig.app.done, ["Entry 2.3"]);
}

#[test]
fn everything_an_entry_shows_has_words_too() {
    let mut rig = open(kinds);
    let paste = node(&mut rig, "Paste").info;
    assert!(paste.state.disabled);
    assert_eq!(paste.description.as_deref(), Some(WHY));
    assert_eq!(paste.state.keys.as_deref(), Some("Ctrl+V"));
    let allowed = node(&mut rig, "Allowed").info;
    assert_eq!(allowed.description, None, "it can be used");
    let keys = node(&mut rig, "Rare with keys").info;
    assert_eq!(keys.description.as_deref(), Some("Ctrl+R"));
    assert_eq!(keys.state.keys, None, "as before");
    // Only told, not shown.
    let shown = |rig: &mut Rig<App, Message>| rig.texts().iter().any(|(text, _)| text == WHY);
    assert!(shown(&mut rig));
    let high = |rig: &mut Rig<App, Message>, label| node(rig, label).bounds.height;
    assert!(high(&mut rig, "Paste") > high(&mut rig, "Nothing"));
    rig.app.look = Some(look::Menu::new(look::MenuStyle::of).reasons_unseen());
    rig.app.open = false;
    rig.frame();
    rig.app.open = true;
    rig.frame();
    assert!(!shown(&mut rig));
    assert!((high(&mut rig, "Paste") - high(&mut rig, "Nothing")).abs() < f32::EPSILON);
    assert_eq!(
        node(&mut rig, "Paste").info.description.as_deref(),
        Some(WHY)
    );
}

#[test]
fn every_kind_of_entry_can_be_chosen_and_disabled_ones_are_passed() {
    let mut rig = open(kinds);
    let mut walked = Vec::new();
    for _ in 0..9 {
        walked.push(focused(&mut rig));
        rig.named(Named::ArrowDown);
    }
    let usable = [
        "Plain",
        "Red",
        "Ticked red",
        "Large",
        "Other letters",
        "Rare",
        "Rare with keys",
        "More",
        "Allowed",
    ];
    assert_eq!(walked, usable);
    // The reason belongs to the entry that cannot be used, and a click on it does nothing.
    let at = rig.find(WHY);
    rig.click(at);
    assert!(rig.app.open && rig.app.done.is_empty());
    for label in ["Red", "Large", "Rare"] {
        rig.app.open = true;
        rig.frame();
        let at = rig.find(label);
        touch(&mut rig, at);
        lift(&mut rig, Point::new(at.x + REACH / 2.0, at.y));
        assert_eq!(rig.app.done.last().map(String::as_str), Some(label));
    }
}

#[test]
fn larger_words_have_a_higher_row() {
    let mut rig = open(kinds);
    let row = |rig: &mut Rig<App, Message>, label| node(rig, label).bounds;
    assert!(row(&mut rig, "Large").height >= 26.0);
    let plain = row(&mut rig, "Plain").height;
    assert!((row(&mut rig, "Other letters").height - plain).abs() < f32::EPSILON);
    // Each row begins where the one before ends.
    let all = of_role(&mut rig, Role::MenuItem);
    for two in all.windows(2) {
        let gap = two[1].bounds.y - two[0].bounds.y - two[0].bounds.height;
        assert!((-0.1..=9.1).contains(&gap), "{two:?}");
    }
}

#[test]
fn it_can_be_read_in_every_look_and_in_a_small_window() {
    fn long(app: &App) -> Vec<Item<Message>> {
        let name = "The folder with all the pictures of the long journey round the lakes";
        let mut items = kinds(app);
        items.push(entry(name).swatch(RED).sign(Icon::Info).into());
        items.push(
            entry(name)
                .font(Font::MONOSPACE, None)
                .shortcut("Ctrl+Shift+L")
                .into(),
        );
        items.push(
            Entry::new(name, None)
                .reason(format!("{WHY}. {WHY}."))
                .into(),
        );
        items
    }
    for colors in Colors::ALL {
        let theme = colors.theme("one of four");
        for size in [
            (700.0, 700.0),
            (330.0, 700.0),
            (240.0, 180.0),
            (700.0, 120.0),
        ] {
            let mut rig = open(long);
            rig.resize(size);
            rig.frame();
            assert_eq!(rig.restless(), None);
            if size.1 > 600.0 {
                assert_eq!(rig.misfits(&theme), Vec::<String>::new(), "{size:?}");
                continue;
            }
            // Here it scrolls, and only the entry of the keyboard has to be there as a whole.
            let first = focused(&mut rig);
            loop {
                let here = format!("{:?} ", focused(&mut rig));
                let faults = rig.misfits(&theme);
                let cut = faults.iter().find(|fault| fault.starts_with(&here));
                assert_eq!(cut, None, "{size:?}");
                rig.named(Named::ArrowDown);
                rig.frame();
                if focused(&mut rig) == first {
                    break;
                }
            }
        }
        let ground = colors.get(Colour::Surface);
        // The reason and the sign, and the edge of a spot that is as dark or light as the menu.
        assert!(colors.get(Colour::TextMuted).contrast(ground) >= TEXT.max(EDGE));
    }
}

/// The colour that is most different from the ground of the menu, in the place of the spot.
#[test]
fn a_spot_in_the_colour_of_the_menu_has_an_edge() {
    fn pale(_: &App) -> Vec<Item<Message>> {
        let white = Colors::LIGHT.get(Colour::Surface).into();
        vec![entry("Pale").swatch(white).into(), entry("Other").into()]
    }
    let mut rig = open(pale);
    let mut colours = |label: &str| {
        let row = node(&mut rig, label).bounds;
        let (size, dots) = rig.picture(&Theme::Light, 1.0);
        let x = row.x as usize + 8..row.x as usize + 24;
        let y = row.center_y() as usize;
        let mut all: Vec<_> = x
            .map(|x| dots[4 * (y * size.width as usize + x)..][..3].to_vec())
            .collect();
        all.sort_unstable();
        all.dedup();
        all.len()
    };
    assert!(colours("Pale") > 1);
    assert_eq!(colours("Other"), 1);
}

#[test]
fn a_menu_of_none_and_of_one() {
    let mut rig = open(|_| Vec::new());
    assert!(of_role(&mut rig, Role::MenuItem).is_empty());
    for key in [Named::ArrowDown, Named::End, Named::Enter] {
        rig.named(key);
    }
    rig.app.page = 1;
    rig.frame();
    rig.named(Named::Escape);
    assert_eq!((rig.app.open, rig.app.closed), (false, 1));
    let mut rig = open(|_| vec![entry("Only").swatch(RED).into()]);
    rig.named(Named::ArrowUp);
    assert_eq!(focused(&mut rig), "Only");
    rig.named(Named::Enter);
    assert_eq!(rig.app.done, ["Only"]);
}

type Items = fn(&App) -> Vec<Item<Message>>;

/// Some of each kind.
fn many(count: usize, app: &App) -> Vec<Item<Message>> {
    let row = |at: usize| match at % 4 {
        0 => entry(format!("Font {at}")).font(Font::MONOSPACE, None),
        1 => entry(format!("Colour {at}")).swatch(RED),
        2 => entry(format!("Rare {at}")).sign(Icon::Info),
        _ => Entry::new(format!("Lost {at}"), None).reason("Not on this computer"),
    };
    let page = app.page;
    (0..count).map(|at| row(at + page).into()).collect()
}

/// `CARGO_PROFILE_TEST_OPT_LEVEL=3 cargo test -- --ignored --nocapture how_long`
#[test]
#[ignore = "a measurement"]
fn how_long_a_step_takes() {
    fn time(what: &str, mut act: impl FnMut()) {
        // The first one may have to measure letters that nobody has seen yet.
        act();
        let mut all: Vec<_> = (0..41)
            .map(|_| {
                let start = Instant::now();
                act();
                start.elapsed()
            })
            .collect();
        all.sort();
        println!("  {what}: {:?}, at most {:?}", all[20], all[40]);
    }
    let counts: [(usize, Items); 3] = [
        (20, |app| many(20, app)),
        (1000, |app| many(1000, app)),
        (5000, |app| many(5000, app)),
    ];
    for (count, items) in counts {
        println!("{count} entries");
        let start = Instant::now();
        let mut rig = open(items);
        println!("  opened: {:?}", start.elapsed());
        let arrow = Key::Named(Named::ArrowDown);
        // An event and a frame, so the view is built twice.
        time("a key", || down(&mut rig, arrow.clone(), true));
        rig.point(Point::new(60.0, 200.0));
        time("the wheel", || rig.wheel(Point::new(60.0, 200.0), -1.0));
        time("a frame", || {
            rig.frame();
        });
        time("an operation", || {
            rig.texts();
        });
        time("the entries alone", || {
            std::hint::black_box(items(&rig.app));
        });
        time("the view alone", || {
            std::hint::black_box(view(&rig.app));
        });
        time("a picture", || {
            std::hint::black_box(rig.picture(&Theme::Light, 1.0));
        });
    }
}

/// Of many entries those out of sight cost next to nothing once they are measured.
#[test]
fn five_thousand_entries_stay_quick() {
    let start = Instant::now();
    let mut rig = open(|app| many(5000, app));
    let opened = start.elapsed();
    let start = Instant::now();
    for _ in 0..10 {
        rig.named(Named::ArrowDown);
        rig.wheel(Point::new(60.0, 200.0), -3.0);
    }
    let each = start.elapsed() / 20;
    rig.named(Named::End);
    assert_eq!(focused(&mut rig), "Rare 4998");
    rig.app.page = 1;
    rig.frame();
    assert_eq!(focused(&mut rig), "Colour 1");
    println!("opened in {opened:?}, each step {each:?}");
    // Far more than it needs, also without optimizing and on a busy machine.
    assert!(opened < Duration::from_secs(30) && each < Duration::from_secs(6));
}

/// The values of a list and what is turned on and off in it.
fn values(app: &App) -> Vec<Item<Message>> {
    let value = |at: usize| entry(format!("Value {at}")).checked(at == 2 && app.page != 1);
    match app.page {
        0 | 1 => (0..4).map(|at| value(at).into()).collect(),
        2 => vec![
            entry("Off").checked(false).stays().into(),
            entry("Do").into(),
        ],
        _ => {
            let on = entry("On").checked(true).stays();
            vec![entry("Do").into(), on.into()]
        }
    }
}

#[test]
fn a_look_begins_on_the_entry_that_is_on_and_enter_leaves_it() {
    let begin = |page: usize, look: bool| {
        let mut rig = rig(values, (600.0, 400.0));
        let style = look::Menu::new(look::MenuStyle::of);
        rig.app.look = Some(if look { style.at_ticked() } else { style });
        rig.app.page = page;
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        rig
    };
    for (page, usual, ticked) in [
        (0, "Value 0", "Value 2"),
        // None is on: nothing is to be chosen by accident.
        (1, "Value 0", "Edit"),
        (2, "Off", "Off"),
        (3, "Do", "On"),
    ] {
        assert_eq!(focused(&mut begin(page, false)), usual, "{page}");
        assert_eq!(focused(&mut begin(page, true)), ticked, "{page}");
    }
    // Enter keeps it on, Space turns it off.
    let mut rig = begin(3, true);
    rig.named(Named::Enter);
    assert!(rig.app.done.is_empty() && !rig.app.open);
    let mut rig = begin(3, true);
    rig.named(Named::Space);
    assert_eq!((rig.app.done.len(), rig.app.open), (1, true));
    rig.named(Named::Enter);
    assert_eq!(rig.app.done.len(), 2, "from now on it is meant");
    // Somebody went away from it and came back.
    let mut rig = begin(3, true);
    rig.named(Named::ArrowUp);
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(rig.app.done, ["On"]);
    // The pointer marks nothing at all.
    let mut rig = rig_with_pointer();
    assert_eq!(focused(&mut rig), "");
}

fn rig_with_pointer() -> Rig<App, Message> {
    let mut rig = rig(values, (600.0, 400.0));
    rig.app.look = Some(look::Menu::new(look::MenuStyle::of).at_ticked());
    let at = rig.find("Edit");
    rig.click(at);
    assert!(rig.app.open);
    rig
}

/// An act among values keeps their column also without them, and is none of them.
#[test]
fn an_act_stands_where_the_values_do() {
    fn alone(app: &App) -> Vec<Item<Message>> {
        let other = entry("Other colour...");
        vec![if app.page == 0 { other } else { other.acts() }.into()]
    }
    let width = |page| {
        let mut rig = rig(alone, (400.0, 300.0));
        rig.app.look = Some(look::Menu::usual(Default::default()).width(0.0, 900.0));
        (rig.app.open, rig.app.page) = (true, page);
        rig.frame();
        node(&mut rig, "Edit menu").bounds.width
    };
    let more = width(1) - width(0);
    assert!((more - 24.0).abs() < 1.1, "an icon and its gap: {more}");

    fn mixed(app: &App) -> Vec<Item<Message>> {
        let other = entry("Other colour...").checked(false);
        let other = if app.page == 0 { other } else { other.acts() };
        vec![entry("Red").checked(false).into(), other.into()]
    }
    let begins = |page| {
        let mut rig = rig(mixed, (400.0, 300.0));
        rig.app.look = Some(look::Menu::usual(Default::default()).at_ticked());
        (rig.app.open, rig.app.page) = (true, page);
        rig.frame();
        focused(&mut rig)
    };
    assert_ne!(begins(0), "Red", "only values");
    assert_eq!(begins(1), "Red");
}

/// The program opens a submenu and hears when it opens or closes otherwise.
mod kept_submenu {
    use super::*;

    #[derive(Default)]
    struct Nest {
        open: bool,
        far: bool,
        /// It does not follow what the menu says.
        deaf: bool,
        said: Vec<String>,
    }

    #[derive(Debug, Clone)]
    enum Says {
        Close,
        Far(bool),
        Do(#[expect(dead_code, reason = "it is only printed")] &'static str),
    }

    fn update(app: &mut Nest, message: Says) -> Task<Says> {
        app.said.push(format!("{message:?}"));
        match message {
            Says::Close => (app.open, app.far) = (false, false),
            Says::Far(open) if !app.deaf => app.far = open,
            Says::Far(_) | Says::Do(_) => {}
        }
        Task::none()
    }

    fn view(app: &Nest) -> Element<'_, Says> {
        let entry = |words| Entry::new(words, Some(Says::Do(words))).into();
        let far = Entry::submenu("Far", vec![entry("Home"), entry("End")]);
        let far = far.expanded(app.far, Says::Far);
        let near = Entry::submenu("Near", vec![entry("Here")]);
        let items = vec![entry("Copy"), far.into(), near.into()];
        let items = app.open.then_some(items);
        Window::new(Menu::new(
            plain("Edit", Says::Close),
            "Edit menu",
            items,
            Says::Close,
        ))
        .into()
    }

    fn rig() -> Rig<Nest, Says> {
        load_icons();
        let app = Nest {
            open: true,
            ..Nest::default()
        };
        let mut rig = Rig::new(app, view, update, (600.0, 400.0));
        rig.frame();
        rig
    }

    fn said(rig: &mut Rig<Nest, Says>) -> Vec<String> {
        std::mem::take(&mut rig.app.said)
    }

    #[test]
    fn it_hears_what_the_keys_and_the_pointer_do() {
        let mut rig = rig();
        rig.named(Named::ArrowDown);
        rig.named(Named::ArrowRight);
        assert_eq!(said(&mut rig), ["Far(true)"]);
        rig.named(Named::ArrowLeft);
        assert_eq!(said(&mut rig), ["Far(false)"]);
        assert_eq!(focused(&mut rig), "Far");
        // One of which it does not want to hear.
        rig.named(Named::ArrowDown);
        rig.named(Named::ArrowRight);
        assert!(said(&mut rig).is_empty());
        let at = rig.find("Far");
        rig.click(at);
        assert_eq!(said(&mut rig), ["Far(true)"]);
        rig.named(Named::Escape);
        assert_eq!(said(&mut rig), ["Close"], "that says all");
    }

    #[test]
    fn it_opens_and_closes_it() {
        let mut rig = rig();
        rig.app.far = true;
        rig.frame();
        assert_eq!(focused(&mut rig), "Home");
        rig.app.far = false;
        rig.frame();
        assert_eq!(focused(&mut rig), "Far");
        rig.app.far = true;
        rig.frame();
        rig.named(Named::Enter);
        assert_eq!(said(&mut rig), ["Close", "Do(\"Home\")"]);
        // Open from the start.
        (rig.app.open, rig.app.far) = (true, true);
        rig.frame();
        assert_eq!(focused(&mut rig), "Home");
    }

    #[test]
    fn a_program_that_does_not_follow_leaves_it_to_the_menu() {
        let mut rig = rig();
        rig.app.deaf = true;
        rig.named(Named::ArrowDown);
        rig.named(Named::ArrowRight);
        rig.frame();
        assert_eq!(focused(&mut rig), "Home");
    }
}

/// The dot of the one that holds stands where the tick would, so nothing else moves.
#[test]
fn a_dot_takes_the_place_of_the_tick() {
    fn sizes(of: fn(Entry<Message>, bool) -> Entry<Message>) -> Vec<Item<Message>> {
        let small = of(entry("Small"), false);
        vec![small.into(), of(entry("Large"), true).into()]
    }
    let mut ticked = open(|_| sizes(Entry::checked));
    let mut dotted = open(|_| sizes(Entry::chosen));
    let state = |rig: &mut _, name| node(rig, name).info.state.checked;
    assert_eq!(state(&mut dotted, "Small"), Some(false));
    assert_eq!(state(&mut dotted, "Large"), Some(true));
    let place = |rig: &mut _| node(rig, "Large").bounds;
    let row = place(&mut dotted);
    assert_eq!(row, place(&mut ticked));
    let (size, tick) = ticked.picture(&Theme::Light, 1.0);
    let (_, dot) = dotted.picture(&Theme::Light, 1.0);
    let others = tick.chunks(4).zip(dot.chunks(4)).enumerate();
    let others = others.filter(|(_, (tick, dot))| tick != dot);
    let places: Vec<_> = others
        .map(|(at, _)| (at as u32 % size.width, at as u32 / size.width))
        .collect();
    assert!(places.len() > 20, "a dot is no tick");
    for (x, y) in places {
        let at = Point::new(x as f32, y as f32);
        let mark = Rectangle { width: 26.0, ..row };
        assert!(mark.contains(at), "{at:?} is outside of {mark:?}");
    }
}

/// Keys are drawn only when the program wants it, and the words before them keep their room.
#[test]
fn keys_are_drawn_as_keys() {
    fn items(_: &App) -> Vec<Item<Message>> {
        let deep = Entry::submenu("Send to", vec![entry("Archive").into()]);
        vec![
            entry("Copy").shortcut("Ctrl+C").into(),
            entry("Paste without the formats")
                .shortcut("Ctrl+Alt+V")
                .into(),
            deep.into(),
            Entry::new("Undo", None).shortcut("Ctrl+Z").into(),
        ]
    }
    let mut words = open(items);
    let mut keys = open(items);
    for density in Density::ALL {
        keys.app.look = Some(look::Menu::usual(density).drawn_keys());
        keys.frame();
        assert!(keys.misfits(&Theme::Light).is_empty());
    }
    keys.app.look = Some(look::Menu::usual(Density::default()).drawn_keys());
    keys.frame();
    let picture = |rig: &mut Rig<App, Message>| rig.picture(&Theme::Light, 1.0).1;
    assert_ne!(picture(&mut words), picture(&mut keys));
    let wide = |rig: &mut _| node(rig, "Copy").bounds.width;
    assert!(wide(&mut keys) > 200.0);
    // Whoever cannot see them hears the same.
    let told = |rig: &mut Rig<App, Message>| node(rig, "Copy").info;
    assert_eq!(told(&mut words), told(&mut keys));
}

/// The tabs of a program, the second in a folder, with keys to take one away and to move it.
fn tabs(app: &App) -> Vec<Item<Message>> {
    let mut names = vec!["Letter", "Notes", "Plan"];
    for done in &app.done {
        if let Some(name) = done.strip_prefix("close ") {
            names.retain(|own| *own != name);
        } else if let Some(name) = done.strip_prefix("up ") {
            let at = names.iter().position(|own| *own == name).expect("a tab");
            names.swap(at, at.saturating_sub(1));
        }
    }
    let chord = |keys: &str| keys.parse::<Chord>().expect("a chord");
    let tab = |name: &str| {
        let does = |what: &str| Message::Do(format!("{what} {name}"));
        let entry = entry(name).detail("/work/of/somebody");
        let entry = entry.inward(usize::from(name == "Notes"));
        let entry = entry.on_key(chord("Delete"), does("close"));
        let entry = entry.on_key(chord("Ctrl+ArrowUp"), does("up"));
        entry.on_key(chord("Shift+F10"), does("menu")).into()
    };
    names.into_iter().map(tab).collect()
}

#[test]
fn an_entry_has_keys_of_its_own_and_the_keyboard_stays_with_it() {
    let mut rig = open(tabs);
    let press = |rig: &mut Rig<App, Message>, key, modifiers| {
        rig.press(Key::Named(key), modifiers);
    };
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowDown);
    assert_eq!(focused(&mut rig), "Plan");
    press(&mut rig, Named::ArrowUp, Modifiers::CTRL);
    assert_eq!(
        focused(&mut rig),
        "Plan",
        "moved up, and the keyboard with it"
    );
    rig.named(Named::ArrowDown);
    assert_eq!(focused(&mut rig), "Notes");
    press(&mut rig, Named::F10, Modifiers::SHIFT);
    rig.named(Named::Delete);
    assert_eq!(focused(&mut rig), "Plan", "the last one is gone");
    rig.named(Named::Delete);
    assert_eq!(focused(&mut rig), "Letter");
    assert!(rig.app.open, "the menu stays");
    let wanted = ["up Plan", "menu Notes", "close Notes", "close Plan"];
    assert_eq!(rig.app.done, wanted);
}

#[test]
fn paler_words_stand_behind_the_label_and_are_told() {
    let mut rig = open(tabs);
    let all = nodes(&mut rig);
    let entry = all.iter().find(|node| node.info.label == "Letter");
    let info = &entry.expect("the entry").info;
    assert_eq!(info.description.as_deref(), Some("/work/of/somebody"));
    let wide = |items: fn(&App) -> Vec<Item<Message>>| {
        let mut rig = open(items);
        of_role(&mut rig, Role::Menu)[0].bounds.width
    };
    const LONG: &str = "Notes about everything of the last year";
    let plain = wide(|_| vec![entry_of(LONG, "", 0)]);
    let inward = wide(|_| vec![entry_of(LONG, "", 1)]);
    let more = wide(|_| vec![entry_of(LONG, "/work/of/somebody/with/a/long/name", 0)]);
    assert!(plain < inward && inward < more, "{plain} {inward} {more}");
    // In a window that is too narrow the label stays whole and is painted as before.
    let shown = |detail: &'static str| {
        let items: fn(&App) -> Vec<Item<Message>> = if detail.is_empty() {
            |_| vec![entry_of("Notes", "", 0)]
        } else {
            |_| vec![entry_of("Notes", "/work/of/somebody/with/a/long/name", 0)]
        };
        let mut rig = super::entries::rig(items, (120.0, 200.0));
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        let row = of_role(&mut rig, Role::MenuItem)[0].bounds;
        let (size, dots) = rig.picture(&Theme::Light, 1.0);
        let line = |y: usize| {
            let from = (y * size.width as usize + row.x as usize + 4) * 4;
            dots[from..from + 30 * 4].to_vec()
        };
        let top = row.y as usize;
        (top + 2..top + row.height as usize - 2)
            .flat_map(line)
            .collect::<Vec<_>>()
    };
    assert_eq!(shown(""), shown("long"));
}

fn entry_of(name: &str, detail: &str, inward: usize) -> Item<Message> {
    entry(name).detail(detail).inward(inward).into()
}

/// Drives. A right click on the first two is told, the last one has nothing for it.
fn drives(app: &App) -> Vec<Item<Message>> {
    let first = if app.done.iter().any(|done| done == "gone") {
        "Moved"
    } else {
        "Music"
    };
    let own = |name: &str| {
        let entry = entry(name);
        entry.on_right_click(Message::Do(format!("menu {name}")))
    };
    let more = Entry::submenu("More", vec![entry("Tapes").into()]);
    let more = more.on_right_click(Message::Do("menu More".to_owned()));
    vec![own(first).into(), more.into(), entry("System").into()]
}

fn drives_with(look: Option<look::Menu>) -> Rig<App, Message> {
    let mut rig = rig(drives, (600.0, 400.0));
    rig.app.look = look;
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig
}

#[test]
fn a_right_click_on_an_entry_is_told_and_the_menu_stays() {
    let looks = [
        None,
        Some(look::Menu::new(look::MenuStyle::of).on_press()),
        Some(look::Menu::new(look::MenuStyle::of).any_click_closes()),
    ];
    for look in looks {
        let mut rig = drives_with(look);
        let at = node(&mut rig, "Music").bounds.center();
        rig.hold(at, Button::Right);
        rig.let_go(Button::Right);
        assert_eq!(rig.app.done, ["menu Music"], "told once and not chosen");
        assert!(rig.app.open);
        // One with a submenu does not open it.
        let more = node(&mut rig, "More").bounds.center();
        rig.hold(more, Button::Right);
        rig.let_go(Button::Right);
        assert_eq!(rig.app.done, ["menu Music", "menu More"]);
        // The left button chooses as ever.
        rig.click(at);
        assert_eq!(rig.app.done.last().map(String::as_str), Some("Music"));
        assert!(!rig.app.open);
    }
}

#[test]
fn a_right_click_that_ends_elsewhere_does_nothing() {
    let mut rig = drives_with(None);
    let [music, system] = ["Music", "System"].map(|name| node(&mut rig, name).bounds.center());
    rig.hold(music, Button::Right);
    rig.point(system);
    rig.let_go(Button::Right);
    assert!(rig.app.done.is_empty() && rig.app.open);
    // Another entry has come to its place meanwhile.
    rig.hold(music, Button::Right);
    rig.app.done.push("gone".to_owned());
    rig.frame();
    rig.let_go(Button::Right);
    assert_eq!(rig.app.done, ["gone"]);
    assert!(rig.app.open);
}

#[test]
fn an_entry_without_its_own_right_click_is_as_before() {
    let mut rig = drives_with(None);
    let system = node(&mut rig, "System").bounds.center();
    rig.hold(system, Button::Right);
    rig.let_go(Button::Right);
    assert_eq!(rig.app.done, ["System"]);
    assert!(!rig.app.open);
}

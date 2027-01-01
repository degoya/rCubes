use iced::Event;
use iced::keyboard::{self, key::Named};
use rcubes::Element;
use rcubes::float::{Entry, Item, Menu, Typed};
use rcubes::icon::Icon;
use rcubes::input;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Open,
    Close,
    Copy,
    Move(&'static str),
    Hidden(bool),
    CloseTab(&'static str),
    Typed(Typed),
    Sure,
    CloseOthers,
}

fn items(hidden: bool) -> Vec<Item<Message>> {
    let copy = Entry::new("&Copy", Some(Message::Copy));
    let to = |folder| Entry::new(folder, Some(Message::Move(folder))).into();
    vec![
        copy.icon(Icon::Copy).shortcut("Ctrl+C").into(),
        // Without a message it is disabled.
        Entry::new("&Paste", None).icon(Icon::Paste).into(),
        Entry::submenu("&Move to", vec![to("Archive"), to("Pictures")]).into(),
        Item::Line,
        Item::Heading("View".to_owned()),
        Entry::new("&Hidden files", Some(Message::Hidden(!hidden)))
            .checked(hidden)
            .into(),
    ]
}

/// A button that opens the menu.
fn edit(open: bool, hidden: bool) -> Element<'static, Message> {
    let edit = input::button("Edit", Some(Message::Open)).stop().expanded(open);
    Menu::new(edit, "Edit", open.then(|| items(hidden)), Message::Close).into()
}

/// The same menu at the pointer, for a row of a list.
fn row_of_a_list(open: bool, hidden: bool) -> Element<'static, Message> {
    let items = open.then(|| items(hidden));
    let row = input::button("Minutes.docx", Some(Message::Copy));
    Menu::context(row, "Edit", items, Message::Open, Message::Close).into()
}

/// All tabs of a program. Delete closes the one that the keyboard is on.
fn all_tabs(open: bool, tabs: &[(&'static str, &'static str, usize)]) -> Element<'static, Message> {
    let entry = |&(name, folder, steps): &(&'static str, &'static str, usize)| {
        let entry = Entry::new(name, Some(Message::Move(name)));
        let entry = entry.detail(folder).inward(steps);
        match "Delete".parse() {
            Ok(delete) => entry.on_key(delete, Message::CloseTab(name)),
            Err(_) => entry,
        }
        .into()
    };
    let items = open.then(|| tabs.iter().map(entry).collect());
    let button = input::button("Tabs", Some(Message::Open)).stop().expanded(open);
    Menu::new(button, "All tabs", items, Message::Close).into()
}

const FOLDERS: [&str; 4] = ["/letters", "/letters/2026", "/pictures", "/work"];

/// The folders that somebody was in. Typing searches, and the one that is open has a ground of its own.
fn folders(open: bool, typed: &str, here: &str) -> Element<'static, Message> {
    let fits = |path: &&str| path.to_lowercase().contains(&typed.to_lowercase());
    let entry = |path: &'static str| {
        let entry = Entry::new(path, Some(Message::Move(path)));
        entry.checked(path == here).into()
    };
    let items = open.then(|| {
        let mut items: Vec<_> = FOLDERS.into_iter().filter(fits).map(entry).collect();
        if items.is_empty() {
            items.push(Item::Heading("No such folder".to_owned()));
        }
        items
    });
    let button = input::button("Folders", Some(Message::Open)).stop().expanded(open);
    Menu::new(button, "Folders", items, Message::Close)
        .without_ticks()
        .on_type(typed, Message::Typed)
        .into()
}

/// Does what was typed with the text that the program keeps.
fn typed(text: &mut String, typed: &Typed) {
    typed.change(text);
}

/// A menu whose last entry shows a question in its place, with another page.
fn tab_menu(open: bool, sure: bool) -> Element<'static, Message> {
    let items = if sure {
        vec![
            Item::Heading("Close all other tabs?".to_owned()),
            Entry::new("Close 4 tabs", Some(Message::CloseOthers)).into(),
            Entry::new("Keep them", Some(Message::Close)).into(),
        ]
    } else {
        let others = Entry::new("Close all others", Some(Message::Sure));
        vec![
            Entry::new("Copy", Some(Message::Copy)).into(),
            others.stays().into(),
        ]
    };
    let button = input::button("Tab", Some(Message::Open)).stop().expanded(open);
    Menu::new(button, "Tab", open.then_some(items), Message::Close)
        .page(usize::from(sure))
        .asks(sure)
        .into()
}

/// A field with a list below it. Somebody types in the field, so the program has the keyboard.
struct Sizes {
    text: String,
    open: bool,
    /// The row that the keyboard is on.
    at: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Key {
    Up,
    Down,
    Enter,
    Escape,
}

#[derive(Debug, Clone, PartialEq)]
enum Change {
    Text(String),
    Take(&'static str),
    Close,
    Key(Key),
}

const SIZES: [&str; 6] = ["9", "10", "12", "14", "18", "24"];

impl Sizes {
    fn view(&self) -> Element<'_, Change> {
        let entry = |size: &'static str| Entry::new(size, Some(Change::Take(size))).into();
        let items = self.open.then(|| SIZES.into_iter().map(entry).collect());
        let field = input::field("Size", &self.text).on_input(Change::Text);
        Menu::new(field, "Sizes", items, Change::Close)
            .lit(self.at)
            .as_wide()
            .foot("Or type another one")
            .foot_icon(Icon::Info)
            .into()
    }

    fn update(&mut self, change: Change) {
        match change {
            Change::Text(text) => {
                self.at = SIZES.iter().position(|size| *size == text);
                (self.text, self.open) = (text, true);
            }
            Change::Take(size) => size.clone_into(&mut self.text),
            Change::Close | Change::Key(Key::Escape) => self.open = false,
            Change::Key(Key::Down) => {
                self.open = true;
                self.at = Some(self.at.map_or(0, |at| (at + 1).min(SIZES.len() - 1)));
            }
            Change::Key(Key::Up) => self.at = self.at.map(|at| at.saturating_sub(1)),
            Change::Key(Key::Enter) => {
                if let Some(at) = self.at.filter(|_| self.open) {
                    SIZES[at].clone_into(&mut self.text);
                }
                self.open = false;
            }
        }
    }
}

/// What a key means.
fn key(event: &Event) -> Option<Change> {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event else {
        return None;
    };
    let key = match key {
        keyboard::Key::Named(Named::ArrowUp) => Key::Up,
        keyboard::Key::Named(Named::ArrowDown) => Key::Down,
        keyboard::Key::Named(Named::Enter) => Key::Enter,
        keyboard::Key::Named(Named::Escape) => Key::Escape,
        _ => return None,
    };
    Some(Change::Key(key))
}

/// The keys come from what your program listens to. A field uses Escape itself, so that one always counts.
fn keys() -> iced::Subscription<Change> {
    iced::event::listen_with(|event, status, _| {
        let is_free = status == iced::event::Status::Ignored;
        key(&event).filter(|change| is_free || *change == Change::Key(Key::Escape))
    })
}

// Below: only for the picture and the test.

use iced::mouse::Button;
use iced::{Point, Task};
use rcubes_test::Rig;

use super::{Shoot, framed};

struct App {
    is_context: bool,
    open: bool,
    hidden: bool,
    sent: Vec<Message>,
    /// When there are some, their menu is what shows.
    tabs: Vec<(&'static str, &'static str, usize)>,
}

fn view(app: &App) -> Element<'_, Message> {
    framed(if !app.tabs.is_empty() {
        all_tabs(app.open, &app.tabs)
    } else if app.is_context {
        row_of_a_list(app.open, app.hidden)
    } else {
        edit(app.open, app.hidden)
    })
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Open => app.open = true,
        Message::Close => app.open = false,
        Message::Hidden(on) => app.hidden = on,
        Message::CloseTab(name) => app.tabs.retain(|tab| tab.0 != name),
        _ => {}
    }
    app.sent.push(message);
    Task::none()
}

fn open(is_context: bool, size: (f32, f32)) -> Rig<App, Message> {
    let app = App {
        is_context,
        open: false,
        hidden: true,
        sent: Vec::new(),
        tabs: Vec::new(),
    };
    let mut rig = Rig::new(app, view, update, size);
    if is_context {
        rig.hold(Point::new(70.0, 34.0), Button::Right);
        rig.let_go(Button::Right);
    } else {
        rig.named(Named::Tab);
        rig.named(Named::Enter);
    }
    rig
}

fn tabs() -> Rig<App, Message> {
    let mut rig = open(false, (400.0, 200.0));
    rig.named(Named::Escape);
    rig.app.tabs = vec![
        ("Letters", "/work", 0),
        ("Minutes.docx", "/work/letters", 1),
        ("Offer.docx", "/work/letters", 1),
        ("Pictures", "/home", 0),
    ];
    rig.frame();
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig.named(Named::ArrowDown);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("menu", || {
        let mut rig = open(false, (400.0, 230.0));
        rig.named(Named::ArrowDown);
        rig.named(Named::ArrowRight);
        rig
    });
    shoot.take("menu-context", || {
        let mut rig = open(true, (300.0, 220.0));
        let copy = rig.find("Copy");
        rig.point(copy);
        rig
    });
    shoot.take("menu-tabs", tabs);
    shoot.all_looks("menu-led", || {
        let mut rig = sizes();
        for _ in 0..3 {
            rig.named(Named::ArrowDown);
        }
        let at = rig.find("18");
        rig.point(at);
        rig
    });
    shoot.take("menu-search", || {
        let mut rig = searched();
        rig.named(Named::ArrowDown);
        rig
    });
}

/// The menu of the folders, open.
fn searched() -> Rig<Other, Message> {
    let mut rig = Rig::new(Other::default(), others, does, (400.0, 190.0));
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig
}

/// The field of sizes with the keyboard in it.
fn sizes() -> Rig<Sizes, Change> {
    let app = Sizes {
        text: String::new(),
        open: false,
        at: None,
    };
    let does = |app: &mut Sizes, change| {
        app.update(change);
        Task::none()
    };
    let mut rig = Rig::new(app, |app| framed(app.view()), does, (300.0, 290.0)).unused(key);
    rig.named(Named::Tab);
    rig
}

#[test]
fn the_field_keeps_the_letters_and_the_arrows_go_through_its_list() {
    drop(keys());
    let mut rig = sizes();
    rig.write("12");
    assert_eq!((&*rig.app.text, rig.app.at), ("12", Some(2)));
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!((&*rig.app.text, rig.app.open), ("14", false));
    rig.named(Named::ArrowUp);
    rig.named(Named::ArrowDown);
    assert!(rig.app.open);
    let at = rig.find("24");
    rig.click(at);
    assert_eq!((&*rig.app.text, rig.app.open), ("24", false));
}

#[test]
fn delete_closes_the_tab_and_the_menu_stays() {
    let mut rig = tabs();
    rig.named(Named::Delete);
    assert_eq!(rig.app.sent.last(), Some(&Message::CloseTab("Minutes.docx")));
    assert!(rig.app.open);
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent.last(), Some(&Message::Move("Offer.docx")));
}

#[test]
fn the_keys_choose_and_the_menu_closes_first() {
    let mut rig = open(false, (400.0, 230.0));
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowRight);
    rig.named(Named::Enter);
    let sent = [Message::Open, Message::Close, Message::Move("Archive")];
    assert_eq!(rig.app.sent, sent);
    assert!(!rig.app.open);
    rig.named(Named::Enter);
    rig.write("h");
    assert!(!rig.app.hidden, "the letter chooses");
}

#[test]
fn a_right_click_opens_it_at_the_pointer() {
    let mut rig = open(true, (300.0, 220.0));
    assert!(rig.app.open);
    let copy = rig.find("Copy");
    rig.click(copy);
    let sent = [Message::Open, Message::Close, Message::Copy];
    assert_eq!(rig.app.sent, sent);
}

/// The menus that search and ask.
#[derive(Default)]
struct Other {
    /// The one that asks, else the one of the folders.
    asks: bool,
    open: bool,
    sure: bool,
    text: String,
    sent: Vec<Message>,
}

fn others(app: &Other) -> Element<'_, Message> {
    framed(if app.asks {
        tab_menu(app.open, app.sure)
    } else {
        folders(app.open, &app.text, "/work")
    })
}

fn does(app: &mut Other, message: Message) -> Task<Message> {
    match &message {
        Message::Open => app.open = true,
        Message::Close => (app.open, app.sure) = (false, false),
        Message::Sure => app.sure = true,
        Message::Typed(what) => typed(&mut app.text, what),
        _ => {}
    }
    app.sent.push(message);
    Task::none()
}

#[test]
fn typing_searches_the_folders() {
    let mut rig = searched();
    rig.write("LET");
    assert_eq!(rig.app.text, "LET");
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent.last(), Some(&Message::Move("/letters")));
}

#[test]
fn the_second_click_does_not_answer_the_question() {
    let app = Other {
        asks: true,
        ..Other::default()
    };
    let mut rig = Rig::new(app, others, does, (400.0, 230.0));
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    let at = rig.find("Close all others");
    rig.click(at);
    let at = rig.find("Close 4 tabs");
    rig.click(at);
    assert!(rig.app.open && rig.app.sent.last() == Some(&Message::Sure));
    // The pointer is on it, and a key counts at once.
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent.last(), Some(&Message::CloseOthers));
}

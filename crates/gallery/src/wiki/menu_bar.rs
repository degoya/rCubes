use iced::widget::column;
use rcubes::Element;
use rcubes::float::{Entry, Item};
use rcubes::input;
use rcubes::menu_bar::{self, MenuBar, Title};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Bar(menu_bar::State),
    New,
    Open(&'static str),
    Copy,
    Hidden(bool),
    Order(usize),
    Name(String),
}

const ORDERS: [&str; 3] = ["By &name", "By &date", "By &size"];

#[derive(Default)]
struct App {
    /// Which menu is open. Only the bar knows what is in it.
    bar: menu_bar::State,
    hidden: bool,
    order: usize,
    name: String,
}

impl App {
    fn titles(&self) -> Vec<Title<Message>> {
        let open = |name| Entry::new(name, Some(Message::Open(name))).into();
        let new = Entry::new("&New", Some(Message::New)).shortcut("Ctrl+N");
        let recent = Entry::submenu("&Recent", vec![open("Minutes"), open("Plan")]);
        let copy = Entry::new("&Copy", Some(Message::Copy)).shortcut("Ctrl+C");
        let hidden = Entry::new("&Hidden files", Some(Message::Hidden(!self.hidden)));
        let mut view = vec![hidden.checked(self.hidden).into(), Item::Line];
        // One of several holds: a dot says which, not a tick.
        view.extend(ORDERS.iter().enumerate().map(|(at, words)| {
            let order = Entry::new(*words, Some(Message::Order(at)));
            order.chosen(self.order == at).into()
        }));
        vec![
            Title::new("&File", vec![new.into(), recent.into()]),
            // Without a message an entry is disabled.
            Title::new("&Edit", vec![copy.into(), Entry::new("&Paste", None).into()]),
            Title::new("&View", view),
        ]
    }

    fn view(&self) -> Element<'_, Message> {
        let bar = MenuBar::new("Menu bar", self.titles(), self.bar, Message::Bar).more("More menus");
        let name = input::field("Name", &self.name).on_input(Message::Name);
        column![bar, name].spacing(space::MEDIUM).into()
    }

    fn update(&mut self, message: Message) {
        match message {
            // It comes before the message of an entry.
            Message::Bar(state) => self.bar = state,
            Message::Hidden(on) => self.hidden = on,
            Message::Order(order) => self.order = order,
            Message::Name(name) => self.name = name,
            Message::New | Message::Open(_) | Message::Copy => {}
        }
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::Key;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{LETTER, Shoot, framed, shows};

fn open(size: (f32, f32)) -> Rig<App, Message> {
    let update = |app: &mut App, message| {
        app.update(message);
        Task::none()
    };
    Rig::new(App::default(), |app| framed(app.view()), update, size)
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("menu-bar", || {
        let mut rig = open((400.0, 240.0));
        rig.press(Key::Character("v".into()), LETTER);
        rig.named(Named::ArrowDown);
        rig
    });
    shoot.take("menu-bar-narrow", || {
        let mut rig = open((150.0, 240.0));
        for key in [Named::F10, Named::ArrowLeft, Named::ArrowDown] {
            rig.named(key);
        }
        rig
    });
}

#[test]
fn a_letter_opens_a_menu_and_the_field_gets_nothing() {
    let mut rig = open((400.0, 240.0));
    rig.named(Named::Tab);
    rig.write("a");
    assert_eq!(rig.app.name, "a");
    rig.press(Key::Character("v".into()), LETTER);
    assert!(rig.app.bar.is_open());
    rig.write("d");
    assert_eq!((rig.app.order, rig.app.name.as_str()), (1, "a"));
    assert!(!rig.app.bar.is_active());
    rig.write("b");
    assert_eq!(rig.app.name, "ab", "the field has the keyboard again");
}

#[test]
fn an_open_menu_follows_the_pointer() {
    let mut rig = open((400.0, 240.0));
    let file = rig.find("File");
    rig.click(file);
    assert!(shows(&mut rig, "Recent"));
    let view = rig.find("View");
    rig.point(view);
    assert!(shows(&mut rig, "By date") && !shows(&mut rig, "Recent"));
}

use iced::widget::{row, text};
use rcubes::Element;
use rcubes::icon::Icon;
use rcubes::list::{Arrows, Chosen, Event, Hand, Keys, List};
use rcubes::rail::{Place, rail};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Files,
    Search,
    People,
    Settings,
}

struct App {
    page: Page,
    /// The search has found something that nobody has seen yet.
    found: bool,
    named: bool,
}

fn view(app: &App) -> Element<'_, Page> {
    let place = |icon, name, page| Place::new(icon, name, Some(page)).chosen(app.page == page);
    let search = place(Icon::Search, "Search", Page::Search);
    rail(
        "Pages",
        "More pages",
        [
            place(Icon::Folder, "Files", Page::Files),
            search.dot(app.found.then_some("new results")),
            place(Icon::User, "People", Page::People),
        ],
    )
    .apart([place(Icon::Settings, "Settings", Page::Settings)])
    .named(app.named)
    .into()
}

/// Letters beside the places. One that is dragged onto the calendar becomes a date.
struct Letters {
    names: Vec<&'static str>,
    chosen: Chosen<&'static str>,
    held: Vec<&'static str>,
    hand: Option<Hand>,
    dates: Vec<&'static str>,
}

#[derive(Debug, Clone)]
enum Message {
    Letters(Event<&'static str>),
    Go,
    ToCalendar,
    LetGo,
}

impl Letters {
    fn view(&self) -> Element<'_, Message> {
        let hand = self.hand.as_ref();
        let places = [
            Place::new(Icon::Send, "Letters", Some(Message::Go)).chosen(true),
            Place::new(Icon::Calendar, "Calendar", Some(Message::Go)).on_put(Message::ToCalendar),
            Place::new(Icon::User, "People", Some(Message::Go)),
        ];
        let keys = Keys::from(&self.names[..]);
        let name = |row: usize| self.names[row].to_owned();
        let letter = |row: usize| text(self.names[row]).into();
        let letters = List::new("Letters", keys, &self.chosen, name, letter);
        row![
            rail("Places", "More places", places).takes(hand, Message::LetGo),
            letters.on_event(Message::Letters).gives(hand),
        ]
        .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Letters(Event::Take { keys, hand }) => {
                (self.held, self.hand) = (keys, Some(hand));
            }
            Message::ToCalendar => {
                self.dates.append(&mut self.held);
                self.hand = None;
            }
            Message::Letters(Event::LetGo) | Message::LetGo => self.hand = None,
            Message::Letters(event) => {
                let keys = Keys::from(&self.names[..]);
                self.chosen.follow(&event, Arrows::Choose, &keys);
            }
            Message::Go => {}
        }
    }
}

// Below: only for the picture and the test.

use iced::keyboard::{Key, Modifiers, key::Named};
use iced::mouse::Button;
use iced::{Point, Task};
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(named: bool) -> Rig<App, Page> {
    let app = App {
        page: Page::Files,
        found: true,
        named,
    };
    Rig::new(
        app,
        |app| framed(view(app)),
        |app, page| {
            app.page = page;
            Task::none()
        },
        (if named { 120.0 } else { 80.0 }, 300.0),
    )
}

fn letters() -> Rig<Letters, Message> {
    let letters = Letters {
        names: vec![
            "The meeting on Friday",
            "A bill",
            "Summer party",
            "Minutes",
            "Greetings",
        ],
        chosen: Chosen::default(),
        held: Vec::new(),
        hand: None,
        dates: Vec::new(),
    };
    Rig::new(
        letters,
        |letters| framed(letters.view()),
        |letters, message| {
            letters.update(message);
            Task::none()
        },
        (320.0, 200.0),
    )
}

/// The middle of the second place.
const CALENDAR: Point = Point::new(40.0, 80.0);

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("navigation-bar-put", || {
        let mut rig = letters();
        let from = rig.find("Summer party");
        rig.hold(from, Button::Left);
        rig.point(CALENDAR);
        rig
    });
    shoot.take("navigation-bar", || open(false));
    shoot.take("navigation-bar-names", || open(true));
}

#[test]
fn the_arrows_go_and_enter_leads_there() {
    let mut rig = open(false);
    rig.named(Named::Tab);
    rig.named(Named::ArrowUp);
    rig.named(Named::Enter);
    assert_eq!(rig.app.page, Page::Settings);
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowDown);
    rig.named(Named::Space);
    assert_eq!(rig.app.page, Page::Search);
}

#[test]
fn a_letter_goes_into_the_calendar() {
    let mut rig = letters();
    let from = rig.find("Summer party");
    rig.hold(from, Button::Left);
    rig.point(CALENDAR);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.dates, ["Summer party"]);
    assert_eq!(rig.app.hand, None);
    // The same with the keyboard.
    let from = rig.find("Minutes");
    rig.click(from);
    rig.press(Key::Character("x".into()), Modifiers::COMMAND);
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    rig.press(Key::Character("v".into()), Modifiers::COMMAND);
    assert_eq!(rig.app.dates, ["Summer party", "Minutes"]);
}

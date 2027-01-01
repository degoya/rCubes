use iced::Fill;
use iced::widget::{container, mouse_area, row, text};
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

/// A program that has the keyboard and drags things itself.
struct Driven {
    /// The place that the keyboard is on.
    keyboard: Option<usize>,
    /// The place that the pointer is on.
    over: Option<usize>,
    /// The same, but a finger that is lifted leaves it here until the drop is done.
    last: Option<usize>,
    /// Something is on its way.
    drags: bool,
    /// The place where it was put.
    put: Option<usize>,
}

#[derive(Debug, Clone)]
enum Moves {
    Go,
    Over(Option<usize>),
    Moved,
    Drop,
}

impl Driven {
    fn view(&self) -> Element<'_, Moves> {
        let places = [
            (Icon::Send, "Letters"),
            (Icon::Calendar, "Calendar"),
            (Icon::User, "People"),
        ];
        let place = |(at, (icon, name))| {
            Place::new(icon, name, Some(Moves::Go))
                .chosen(at == 0)
                .lit(self.keyboard == Some(at))
                .on_hover(Moves::Over(Some(at)), Moves::Over(None))
                .aimed(self.drags && self.over == Some(at))
        };
        let rail = rail("Places", "More places", places.into_iter().enumerate().map(place));
        // no-keyboard: it only hears the pointer. It goes round the whole window and speaks after the bar.
        mouse_area(container(rail).width(Fill).height(Fill))
            .on_move(|_| Moves::Moved)
            .on_release(Moves::Drop)
            .into()
    }

    fn update(&mut self, moves: Moves) {
        match moves {
            Moves::Go => {}
            Moves::Over(place) => {
                self.over = place;
                // It may be a finger that is lifted, and then the drop comes next.
                self.last = place.or(self.last);
            }
            Moves::Moved => self.last = self.over,
            Moves::Drop => {
                if std::mem::take(&mut self.drags) {
                    self.put = self.last;
                }
            }
        }
    }
}

// Below: only for the picture and the test.

use iced::keyboard::{Key, Modifiers, key::Named};
use iced::mouse::Button;
use iced::touch::{self, Finger};
use iced::{Event as Input, Point, Task};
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
    shoot.all_looks("navigation-bar-driven", || {
        let mut rig = driven();
        rig.point(CALENDAR);
        rig
    });
    shoot.take("navigation-bar", || open(false));
    shoot.take("navigation-bar-names", || open(true));
}

fn driven() -> Rig<Driven, Moves> {
    let app = Driven {
        keyboard: Some(2),
        over: None,
        last: None,
        drags: true,
        put: None,
    };
    let does = |app: &mut Driven, moves| {
        app.update(moves);
        Task::none()
    };
    Rig::new(app, |app| framed(app.view()), does, (80.0, 200.0))
}

#[test]
fn a_program_that_drags_hears_where_the_pointer_is() {
    let mut rig = driven();
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(rig.app.drags, "no key is for the bar");
    rig.point(CALENDAR);
    assert_eq!(rig.app.over, Some(1));
    rig.point(Point::new(79.0, 199.0));
    assert_eq!(rig.app.over, None);
}

#[test]
fn a_finger_puts_it_where_it_is_lifted() {
    let beside = Point::new(40.0, 175.0);
    for (to, put) in [(CALENDAR, Some(1)), (beside, None)] {
        let mut rig = driven();
        let id = Finger(1);
        for position in [Point::new(40.0, 40.0), CALENDAR, to] {
            rig.send(Input::Touch(touch::Event::FingerMoved { id, position }));
        }
        rig.send(Input::Touch(touch::Event::FingerLifted { id, position: to }));
        assert_eq!((rig.app.put, rig.app.drags), (put, false));
        assert_eq!(rig.app.over, None, "the finger is gone");
    }
    // The same with the mouse, which stays there.
    let mut rig = driven();
    rig.point(CALENDAR);
    rig.let_go(Button::Left);
    assert_eq!((rig.app.put, rig.app.over), (Some(1), Some(1)));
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

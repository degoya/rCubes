use iced_core::keyboard::{self, Modifiers};
use iced_core::mouse::{Button, Interaction};
use iced_core::{Event as Input, Point, Size, touch};
use iced_runtime::Task;
use iced_widget::{column, container, row, space};
use rcubes_test::{Element, Rig};

use super::sign::place;
use super::{Effect, There, Words};
use crate::access::{self, Role};
use crate::chips::{Chip, Chips};
use crate::float::Popover;
use crate::focus::Window;
use crate::icon::Icon;
use crate::list::{Arrows, Chosen, Event, Hand, Keys, List, goal};
use crate::rail::{Place, rail};
use crate::tabs::{Tab, Tabs};
use crate::theme::{self, Colors};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    List(Event<usize>),
    Put,
}

/// Three rows at the left, a goal at the right, and nothing between them.
#[derive(Default)]
struct App {
    chosen: Chosen<usize>,
    hand: Option<Hand>,
    effects: Vec<Effect>,
    wordless: bool,
    signless: bool,
    heard: Vec<Message>,
}

const NAMES: [&str; 3] = ["Lake", "Hill", "Wood"];

fn view(app: &App) -> Element<'_, Message> {
    let keys = Keys::new(NAMES.len(), |row| row);
    let name = |row: usize| NAMES[row].to_owned();
    let list = List::new("Places", keys, &app.chosen, name, |row| {
        iced_widget::text(NAMES[row]).into()
    });
    let list = list
        .on_event(Message::List)
        .sortable()
        .gives(app.hand.as_ref());
    let content = row![
        container(list).width(200).height(200),
        space().width(100),
        goal(
            space().width(200).height(200),
            app.hand.as_ref(),
            Message::Put
        ),
    ];
    let window = Window::new(content).drag_sign(!app.signless);
    let words = Words::default();
    if app.wordless {
        window.into()
    } else {
        window.drag_words(&words).into()
    }
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    app.heard.push(message.clone());
    match message {
        Message::List(event) => {
            let keys = Keys::new(NAMES.len(), |row| row);
            app.chosen.follow(&event, Arrows::Choose, &keys);
            match event {
                Event::Take { hand, .. } => app.hand = Some(hand.effects(app.effects.clone())),
                Event::LetGo | Event::Move { .. } => app.hand = None,
                _ => {}
            }
        }
        Message::Put => app.hand = None,
    }
    Task::none()
}

fn rig(app: App) -> Rig<App, Message> {
    Rig::new(app, view, update, (500.0, 300.0))
}

/// What a screen reader hears of the sign.
pub(crate) fn told<App, Message: Send + 'static>(rig: &mut Rig<App, Message>) -> Option<String> {
    let nodes = rig.result(access::tree()).expect("at once").into_iter();
    let mut all = nodes.filter(|node| node.info.role == Role::Status);
    all.next().map(|node| node.info.label)
}

fn hold(rig: &mut Rig<App, Message>, modifiers: Modifiers) {
    rig.send(Input::Keyboard(keyboard::Event::ModifiersChanged(
        modifiers,
    )));
}

const FIRST: Point = Point::new(40.0, 15.0);
const LOW: Point = Point::new(60.0, 95.0);
const BETWEEN: Point = Point::new(250.0, 100.0);
const GOAL: Point = Point::new(400.0, 100.0);

fn taken(app: App) -> Rig<App, Message> {
    let mut rig = rig(app);
    rig.hold(FIRST, Button::Left);
    rig.point(LOW);
    rig.frame();
    rig
}

#[test]
fn the_sign_goes_along_through_the_whole_window() {
    let effects = vec![Effect::Move, Effect::Copy];
    let mut rig = taken(App {
        effects,
        ..App::default()
    });
    assert!(
        told(&mut rig).is_some_and(|told| told.contains("Lake") && told.ends_with("Put it here"))
    );
    rig.point(BETWEEN);
    assert_eq!(told(&mut rig).as_deref(), Some("Lake, Not possible here"));
    rig.point(GOAL);
    assert_eq!(told(&mut rig).as_deref(), Some("Lake, Move here"));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.heard.last(), Some(&Message::Put));
    assert_eq!(told(&mut rig), None, "nothing is dragged any more");
}

#[test]
fn a_key_changes_the_effect_at_once() {
    let effects = vec![Effect::Copy, Effect::Move];
    let mut rig = taken(App {
        effects,
        ..App::default()
    });
    rig.point(GOAL);
    assert_eq!(told(&mut rig).as_deref(), Some("Lake, Copy here"));
    let moves = if cfg!(target_os = "macos") {
        Modifiers::LOGO
    } else {
        Modifiers::SHIFT
    };
    hold(&mut rig, moves);
    assert_eq!(told(&mut rig).as_deref(), Some("Lake, Move here"));
    hold(&mut rig, Modifiers::empty());
    assert_eq!(told(&mut rig).as_deref(), Some("Lake, Copy here"));
}

#[test]
fn a_goal_hears_the_effect_and_may_refuse() {
    #[derive(Default)]
    struct Two {
        hand: Option<Hand>,
        heard: Vec<Effect>,
        full: bool,
    }
    fn view(two: &Two) -> Element<'_, Effect> {
        let does = goal(
            space().width(200).height(200),
            two.hand.as_ref(),
            Effect::Order,
        )
        .name("Pictures")
        .effects([Effect::Copy, Effect::Move], |effect| effect)
        .refuses(two.full.then_some("It is full"));
        Window::new(does).drag_words(&Words::default()).into()
    }
    let update = |two: &mut Two, effect| {
        two.heard.push(effect);
        Task::none()
    };
    let moves = if cfg!(target_os = "macos") {
        Modifiers::LOGO
    } else {
        Modifiers::SHIFT
    };
    for (held, full, heard) in [
        (Modifiers::empty(), false, &[Effect::Copy][..]),
        (moves, false, &[Effect::Move]),
        (Modifiers::empty(), true, &[]),
    ] {
        let two = Two {
            full,
            ..Two::default()
        };
        let mut rig = Rig::new(two, view, update, (300.0, 300.0));
        // Held before anything is dragged.
        rig.send(Input::Keyboard(keyboard::Event::ModifiersChanged(held)));
        rig.hold(Point::new(250.0, 250.0), Button::Left);
        rig.app.hand = Some(Hand::new("Lake"));
        rig.frame();
        rig.point(Point::new(100.0, 100.0));
        rig.frame();
        let looks = rig.interaction();
        assert_eq!(looks == Interaction::NotAllowed, full, "{looks:?}");
        rig.let_go(Button::Left);
        assert_eq!(rig.app.heard, heard);
    }
}

#[test]
fn the_pointer_says_it_too() {
    let effects = vec![Effect::Copy];
    let mut rig = taken(App {
        effects,
        ..App::default()
    });
    assert_eq!(rig.interaction(), Interaction::Grabbing);
    rig.point(BETWEEN);
    assert_eq!(rig.interaction(), Interaction::NotAllowed);
    rig.point(GOAL);
    assert_eq!(rig.interaction(), Interaction::Copy);
}

#[test]
fn nothing_is_said_that_nobody_knows() {
    let mut rig = taken(App::default());
    rig.point(GOAL);
    assert_eq!(
        told(&mut rig).as_deref(),
        Some("Lake"),
        "no effect was given"
    );
    let mut rig = taken(App {
        wordless: true,
        effects: vec![Effect::Copy],
        ..App::default()
    });
    rig.point(GOAL);
    assert_eq!(
        told(&mut rig).as_deref(),
        Some("Lake"),
        "no words were given"
    );
}

#[test]
fn escape_takes_it_away() {
    let mut rig = taken(App::default());
    rig.point(GOAL);
    rig.named(keyboard::key::Named::Escape);
    rig.frame();
    assert_eq!(told(&mut rig), None);
    rig.let_go(Button::Left);
    assert!(!rig.app.heard.contains(&Message::Put));
}

#[test]
fn a_program_can_do_without_the_sign() {
    let mut rig = taken(App {
        signless: true,
        ..App::default()
    });
    assert_eq!(told(&mut rig), None);
    rig.point(BETWEEN);
    assert_eq!(
        rig.interaction(),
        Interaction::NotAllowed,
        "the list says so"
    );
}

#[test]
fn keys_ask_only_for_what_can_be_done() {
    use Effect::{Copy, Link, Move};
    let (moves, copies) = if cfg!(target_os = "macos") {
        (Modifiers::LOGO, Modifiers::ALT)
    } else {
        (Modifiers::SHIFT, Modifiers::CTRL)
    };
    let none = Modifiers::empty();
    assert_eq!(Effect::asked(moves | copies), Some(Link));
    for (of, goal, held, chosen) in [
        (&[Copy, Move][..], &[][..], none, Some(Copy)),
        (&[Copy, Move], &[], moves, Some(Move)),
        (&[Copy, Move], &[Move], none, Some(Move)),
        (&[Copy, Move], &[Move], copies, Some(Move)),
        (&[Copy], &[Move], none, None),
        (&[], &[Link], none, Some(Link)),
        (&[], &[], moves, None),
    ] {
        assert_eq!(Effect::chosen(of, goal, held), chosen, "{of:?} {goal:?}");
    }
}

#[test]
fn the_sign_never_leaves_the_window() {
    let (size, window) = (Size::new(200.0, 40.0), Size::new(500.0, 300.0));
    for at in [
        (0.0, 0.0),
        (499.0, 10.0),
        (10.0, 299.0),
        (499.0, 299.0),
        (250.0, 150.0),
    ] {
        let at = Point::from(at);
        let place = place(at, size, window);
        assert!(
            place.x >= 0.0 && place.x + place.width <= window.width,
            "{at:?}"
        );
        assert!(
            place.y >= 0.0 && place.y + place.height <= window.height,
            "{at:?}"
        );
        assert!(!place.contains(at), "it lies below the pointer: {at:?}");
    }
}

/// Something that the program itself holds over what can take it.
#[derive(Default)]
struct Goals {
    hand: Option<Hand>,
    put: Vec<&'static str>,
    effects: Vec<Option<Effect>>,
}

#[derive(Debug, Clone)]
enum Put {
    On(&'static str),
    Effect(Option<Effect>),
    Nothing,
}

fn goals(app: &Goals) -> Element<'_, Put> {
    let tab = |name: &'static str| Tab::new(name, name).fixed();
    let hand = app.hand.as_ref();
    let tabs = Tabs::new("Pages", vec![tab("Open"), tab("Shut")], "Open", |_| {
        Put::Nothing
    })
    .goals(hand, |tab| *tab == "Open", Put::On);
    let place = |name| Place::new(Icon::Folder, name, Some(Put::Nothing));
    let places = [place("Inbox").on_put(Put::On("Inbox")), place("Search")];
    let rail = rail("Places", "More", places)
        .named(true)
        .takes(hand, Put::Nothing);
    let chips = Chips::new("To", vec![Chip::new("Ada")], "", |_| Put::Nothing).moves(hand);
    let content = column![
        tabs,
        row![container(rail).height(200), container(chips).width(200)].spacing(50),
    ];
    Window::new(content)
        .drag_words(&Words::default())
        .on_effect(Put::Effect)
        .into()
}

#[test]
fn tabs_places_and_chips_say_whether_they_take_it() {
    let update = |app: &mut Goals, message| {
        match message {
            Put::On(name) => app.put.push(name),
            Put::Effect(effect) => app.effects.push(effect),
            Put::Nothing => {}
        }
        Task::none()
    };
    let mut rig = Rig::new(Goals::default(), goals, update, (600.0, 400.0));
    let goal = |rig: &mut Rig<Goals, Put>, name: &str| {
        let nodes = rig.result(access::tree()).expect("at once").into_iter();
        let mut all = nodes.filter(|node| node.info.label == name);
        all.next().map(|node| node.bounds.center()).expect(name)
    };
    let places = ["Open", "Shut", "Inbox", "Search", "To"].map(|name| (name, goal(&mut rig, name)));
    rig.hold(Point::new(590.0, 390.0), Button::Left);
    rig.app.hand = Some(Hand::new("Lake").effects([Effect::Move, Effect::Copy]));
    rig.frame();
    for (name, at) in places {
        rig.point(at);
        rig.frame();
        let takes = !["Shut", "Search"].contains(&name);
        let words = if takes {
            format!("Lake, Move to {name}")
        } else {
            "Lake, Not possible here".to_owned()
        };
        assert_eq!(told(&mut rig), Some(words));
        let looks = if takes {
            Interaction::Grabbing
        } else {
            Interaction::NotAllowed
        };
        assert_eq!(rig.interaction(), looks, "{name}");
    }
    let (moves, none) = (Some(Effect::Move), None);
    assert_eq!(rig.app.effects, [moves, none, moves, none, moves]);
    let copies = if cfg!(target_os = "macos") {
        Modifiers::ALT
    } else {
        Modifiers::CTRL
    };
    rig.send(Input::Keyboard(keyboard::Event::ModifiersChanged(copies)));
    assert_eq!(rig.app.effects.last(), Some(&Some(Effect::Copy)));
    assert_eq!(told(&mut rig).as_deref(), Some("Lake, Copy to To"));
    // From one field to another it moves, also when nobody says so.
    rig.send(Input::Keyboard(keyboard::Event::ModifiersChanged(
        Modifiers::empty(),
    )));
    rig.app.hand = Some(Hand::new("Lake"));
    rig.frame();
    assert_eq!(told(&mut rig).as_deref(), Some("Lake, Move to To"));
}

#[test]
fn a_finger_sees_it_too() {
    let effects = vec![Effect::Copy];
    let mut rig = rig(App {
        effects,
        ..App::default()
    });
    let id = touch::Finger(1);
    rig.send(Input::Touch(touch::Event::FingerPressed {
        id,
        position: FIRST,
    }));
    for _ in 0..2 {
        rig.now += std::time::Duration::from_millis(300);
        rig.frame();
    }
    for (position, words) in [
        (GOAL, "Lake, Copy here"),
        (BETWEEN, "Lake, Not possible here"),
    ] {
        rig.send(Input::Touch(touch::Event::FingerMoved { id, position }));
        rig.frame();
        assert_eq!(told(&mut rig).as_deref(), Some(words));
    }
    rig.send(Input::Touch(touch::Event::FingerLifted {
        id,
        position: BETWEEN,
    }));
    rig.frame();
    assert_eq!(told(&mut rig), None);
}

#[test]
fn it_lies_above_what_is_open() {
    fn open(app: &App) -> Element<'_, Message> {
        let keys = Keys::new(NAMES.len(), |row| row);
        let name = |row: usize| NAMES[row].to_owned();
        let list = List::new("Places", keys, &app.chosen, name, |row| {
            iced_widget::text(NAMES[row]).into()
        });
        let list = list.on_event(Message::List).sortable();
        let inside = container(list).width(200).height(150);
        let button = iced_widget::button("More").on_press(Message::Put);
        let popover = Popover::new(button, "More", Some(inside.into()), Message::Put);
        Window::new(popover)
            .drag_sign(!app.signless)
            .drag_words(&Words::default())
            .into()
    }
    let pictures = [false, true].map(|signless| {
        let app = App {
            signless,
            ..App::default()
        };
        let mut rig = Rig::new(app, open, update, (500.0, 300.0));
        rig.frame();
        let (from, to) = (rig.find("Lake"), rig.find("Wood"));
        rig.hold(from, Button::Left);
        rig.point(Point::new(to.x, to.y + 6.0));
        rig.frame();
        assert_eq!(told(&mut rig).is_some(), !signless);
        rig.picture(&iced_core::Theme::Light, 1.0).1
    });
    assert!(pictures[0] != pictures[1], "it is seen");
}

/// A list whose rows are folders, and a list in a popover above something that takes what is in the hand.
#[derive(Default)]
struct Folders {
    hand: Option<Hand>,
    put: Vec<(usize, Effect)>,
    effects: Vec<Option<Effect>>,
    /// Folders that came only during the drag.
    late: bool,
    signless: bool,
}

#[derive(Debug, Clone)]
enum Folder {
    Put(usize, Effect),
    Effect(Option<Effect>),
    Nothing,
}

fn folders(app: &Folders) -> Element<'_, Folder> {
    static NOBODY: std::sync::LazyLock<Chosen<usize>> = std::sync::LazyLock::new(Chosen::default);
    let shown = if app.late && app.hand.is_none() {
        0
    } else {
        NAMES.len()
    };
    let name = |row: usize| NAMES[row].to_owned();
    let row_of = |row: usize| {
        let inside = container(iced_widget::text(NAMES[row])).width(200);
        let goal = goal(inside, app.hand.as_ref(), Folder::Nothing).name(NAMES[row]);
        goal.effects([Effect::Copy, Effect::Move], move |effect| {
            Folder::Put(row, effect)
        })
        .into()
    };
    let list = List::new(
        "Folders",
        Keys::new(shown, |row| row),
        &NOBODY,
        name,
        row_of,
    );
    Window::new(container(list).width(200).height(200))
        .drag_words(&Words::default())
        .drag_sign(!app.signless)
        .on_effect(Folder::Effect)
        .into()
}

fn folder(app: &mut Folders, message: Folder) -> Task<Folder> {
    match message {
        Folder::Put(row, effect) => {
            app.put.push((row, effect));
            app.hand = None;
        }
        Folder::Effect(effect) => app.effects.push(effect),
        Folder::Nothing => {}
    }
    Task::none()
}

/// What moves, and not only copies, on this system.
const MOVES: Modifiers = if cfg!(target_os = "macos") {
    Modifiers::LOGO
} else {
    Modifiers::SHIFT
};

#[test]
fn a_goal_in_a_row_says_it_too() {
    let mut rig = Rig::new(Folders::default(), folders, folder, (400.0, 300.0));
    let hill = rig.find("Hill");
    rig.hold(Point::new(350.0, 250.0), Button::Left);
    rig.app.hand = Some(Hand::new("Boat"));
    rig.frame();
    rig.point(hill);
    rig.frame();
    assert_eq!(told(&mut rig).as_deref(), Some("Boat, Copy to Hill"));
    assert_eq!(rig.interaction(), Interaction::Copy);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.put, [(1, Effect::Copy)]);
}

#[test]
fn a_goal_that_comes_later_does_what_the_sign_says() {
    let app = Folders {
        late: true,
        ..Folders::default()
    };
    let mut rig = Rig::new(app, folders, folder, (400.0, 300.0));
    rig.hold(Point::new(350.0, 250.0), Button::Left);
    rig.send(Input::Keyboard(keyboard::Event::ModifiersChanged(MOVES)));
    rig.app.hand = Some(Hand::new("Boat"));
    rig.frame();
    let hill = rig.find("Hill");
    rig.point(hill);
    rig.frame();
    assert_eq!(told(&mut rig).as_deref(), Some("Boat, Move to Hill"));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.put, [(1, Effect::Move)]);
}

#[test]
fn a_program_without_the_sign_hears_the_effect() {
    let app = Folders {
        signless: true,
        ..Folders::default()
    };
    let mut rig = Rig::new(app, folders, folder, (400.0, 300.0));
    let hill = rig.find("Hill");
    rig.hold(Point::new(350.0, 250.0), Button::Left);
    rig.app.hand = Some(Hand::new("Boat"));
    rig.frame();
    rig.point(hill);
    rig.frame();
    assert_eq!(rig.app.effects, [Some(Effect::Copy)]);
    assert_eq!(told(&mut rig), None);
}

#[test]
fn what_can_do_nothing_of_it_takes_nothing() {
    let mut rig = Rig::new(Folders::default(), folders, folder, (400.0, 300.0));
    let hill = rig.find("Hill");
    rig.hold(Point::new(350.0, 250.0), Button::Left);
    rig.app.hand = Some(Hand::new("Boat").effects([Effect::Link]));
    rig.app.signless = true;
    rig.frame();
    rig.point(hill);
    rig.frame();
    // The colour of the edge, which a goal that takes it has.
    let edge = |rig: &mut Rig<Folders, Folder>| {
        let accent = Colors::of(&iced_core::Theme::Light).get(theme::Role::Accent);
        let accent = iced_core::Color::from(accent).into_rgba8();
        let dots = rig.picture(&iced_core::Theme::Light, 1.0).1;
        dots.chunks(4).filter(|dot| **dot == accent).count()
    };
    assert_eq!(edge(&mut rig), 0);
    let hand = rig.app.hand.replace(Hand::new("Boat"));
    rig.frame();
    assert!(edge(&mut rig) > 100);
    rig.app.hand = hand;
    rig.app.signless = false;
    rig.point(Point::new(hill.x + 1.0, hill.y));
    rig.frame();
    assert_eq!(told(&mut rig).as_deref(), Some("Boat, Not possible here"));
    assert_eq!(rig.interaction(), Interaction::NotAllowed);
    rig.let_go(Button::Left);
    assert!(rig.app.put.is_empty() && rig.app.hand.is_some());
}

#[test]
fn the_sign_stays_with_the_finger_that_drags() {
    let mut rig = rig(App::default());
    let (other, id) = (touch::Finger(1), touch::Finger(2));
    let away = Point::new(450.0, 280.0);
    rig.send(Input::Touch(touch::Event::FingerPressed {
        id: other,
        position: away,
    }));
    rig.send(Input::Touch(touch::Event::FingerPressed {
        id,
        position: FIRST,
    }));
    for _ in 0..2 {
        rig.now += std::time::Duration::from_millis(300);
        rig.frame();
    }
    rig.send(Input::Touch(touch::Event::FingerMoved {
        id,
        position: LOW,
    }));
    rig.frame();
    let sign = |rig: &mut Rig<App, Message>| {
        let nodes = rig.result(access::tree()).expect("at once").into_iter();
        let mut all = nodes.filter(|node| node.info.role == Role::Status);
        all.next().map(|node| node.bounds.position())
    };
    assert_eq!(sign(&mut rig), Some(LOW));
    rig.send(Input::Touch(touch::Event::FingerLifted {
        id: other,
        position: away,
    }));
    rig.frame();
    assert_eq!(sign(&mut rig), Some(LOW));
}

#[test]
fn several_things_are_counted_once() {
    let mut rig = rig(App {
        wordless: true,
        ..App::default()
    });
    rig.app.chosen.all(&Keys::new(NAMES.len(), |row| row));
    rig.hold(FIRST, Button::Left);
    rig.point(GOAL);
    rig.frame();
    assert_eq!(told(&mut rig).as_deref(), Some("Lake +2"));
}

#[test]
fn nothing_below_a_popover_takes_it() {
    fn both(app: &App) -> Element<'_, Message> {
        let keys = Keys::new(NAMES.len(), |row| row);
        let name = |row: usize| NAMES[row].to_owned();
        let list = List::new("Places", keys, &app.chosen, name, |row| {
            iced_widget::text(NAMES[row]).into()
        });
        let hand = app.hand.as_ref();
        let list = list.on_event(Message::List).gives(hand);
        let inside = column![container(list).width(200).height(90), space().height(80)];
        let button = iced_widget::button("More").on_press(Message::Put);
        let popover = Popover::new(button, "More", Some(inside.into()), Message::Put);
        let below = goal(space().width(500).height(250), hand, Message::Put);
        Window::new(column![popover, below])
            .drag_words(&Words::default())
            .into()
    }
    let mut rig = Rig::new(App::default(), both, update, (500.0, 300.0));
    rig.frame();
    let (from, low) = (rig.find("Lake"), rig.find("Wood"));
    rig.hold(from, Button::Left);
    rig.point(Point::new(low.x, low.y + 10.0));
    rig.frame();
    rig.app.heard.clear();
    for by in [70.0, 72.0] {
        rig.point(Point::new(low.x, low.y + by));
        rig.frame();
    }
    assert_eq!(told(&mut rig).as_deref(), Some("Lake, Not possible here"));
    rig.let_go(Button::Left);
    assert!(
        !rig.app.heard.contains(&Message::Put),
        "{:?}",
        rig.app.heard
    );
}

#[test]
fn room_below_the_rows_takes_it_too() {
    fn view(app: &App) -> Element<'_, Message> {
        let keys = Keys::new(NAMES.len(), |row| row);
        let name = |row: usize| NAMES[row].to_owned();
        let list = List::new("Places", keys, &app.chosen, name, |row| {
            iced_widget::text(NAMES[row]).into()
        });
        let list = list.on_event(Message::List).sortable();
        let look = crate::look::List::new(|_, _| crate::look::RowStyle::default());
        let list = list.look(look.drag(crate::look::Drag::default().below(40.0)));
        let list = container(list).width(200).height(100);
        Window::new(list).drag_words(&Words::default()).into()
    }
    let mut rig = Rig::new(App::default(), view, update, (500.0, 300.0));
    rig.hold(FIRST, Button::Left);
    rig.point(Point::new(60.0, 120.0));
    rig.frame();
    let words = told(&mut rig).expect("a sign");
    assert!(!words.contains("Not possible"), "{words}");
    rig.let_go(Button::Left);
    assert!(
        rig.app
            .heard
            .iter()
            .any(|one| matches!(one, Message::List(Event::Move { .. })))
    );
}

/// A program that has the keyboard for itself and drags with code of its own, with a goal at the left.
#[derive(Default)]
struct Own {
    led: bool,
    hand: Option<Hand>,
    there: Option<There>,
    effects: Vec<Option<Effect>>,
    pressed: usize,
    unused: usize,
}

#[derive(Debug, Clone)]
enum Act {
    Press,
    Put,
    Effect(Option<Effect>),
    Unused,
}

fn own(app: Own) -> Rig<Own, Act> {
    fn view(app: &Own) -> Element<'_, Act> {
        let stop = |name| {
            let button = iced_widget::button(name).on_press(Act::Press);
            crate::focus::Stop::button(button, name, Some(Act::Press))
        };
        let goal = goal(space().width(200).height(200), app.hand.as_ref(), Act::Put);
        Window::new(column![goal.name("Notes"), stop("One"), stop("Two")])
            .leads(app.led)
            .drags(app.hand.as_ref(), app.there.as_ref())
            .drag_words(&Words::default())
            .on_effect(Act::Effect)
            .into()
    }
    let update = |app: &mut Own, act| {
        match act {
            Act::Press => app.pressed += 1,
            Act::Put => app.hand = None,
            Act::Effect(effect) => app.effects.push(effect),
            Act::Unused => app.unused += 1,
        }
        Task::none()
    };
    Rig::new(app, view, update, (500.0, 300.0)).unused(|event| {
        matches!(event, Input::Keyboard(keyboard::Event::KeyPressed { .. })).then_some(Act::Unused)
    })
}

#[test]
fn what_the_program_drags_has_the_same_sign() {
    let mut rig = own(Own::default());
    let free = Point::new(400.0, 100.0);
    rig.hold(free, Button::Left);
    rig.app.hand = Some(Hand::new("Letter"));
    rig.frame();
    assert_eq!(told(&mut rig).as_deref(), Some("Letter, Not possible here"));
    for (there, sign, looks) in [
        (
            There::new(Effect::Move).named("Archive"),
            "Letter, Move to Archive",
            Interaction::Grabbing,
        ),
        (
            There::new(Effect::Copy),
            "Letter, Copy here",
            Interaction::Copy,
        ),
        (
            There::says(Icon::Add, "Make a note of it"),
            "Letter, Make a note of it",
            Interaction::Grabbing,
        ),
        (
            There::refuses("It is locked"),
            "Letter, It is locked",
            Interaction::NotAllowed,
        ),
        (
            There::refuses(""),
            "Letter, Not possible here",
            Interaction::NotAllowed,
        ),
        (There::rests(), "Letter", Interaction::Grabbing),
    ] {
        rig.app.there = Some(there);
        rig.frame();
        assert_eq!(told(&mut rig).as_deref(), Some(sign));
        assert_eq!(rig.interaction(), looks, "{sign}");
    }
    let heard = [Some(Effect::Move), Some(Effect::Copy), None];
    assert_eq!(rig.app.effects, heard);
    // Over a block of the library that one says it, when the program does not.
    rig.app.there = None;
    rig.point(Point::new(100.0, 100.0));
    rig.frame();
    assert_eq!(told(&mut rig).as_deref(), Some("Letter, Notes"));
    rig.let_go(Button::Left);
    assert_eq!(told(&mut rig), None);
}

#[test]
fn a_program_may_keep_the_keyboard_for_itself() {
    use iced_core::keyboard::key::Named;
    let focused = |rig: &mut Rig<Own, Act>| {
        let nodes = rig.result(access::tree()).expect("at once");
        nodes.iter().any(|node| node.focused)
    };
    for led in [true, false] {
        let mut rig = own(Own {
            led,
            ..Own::default()
        });
        rig.named(Named::Tab);
        assert_eq!(
            (focused(&mut rig), rig.app.unused),
            (led, usize::from(!led))
        );
        rig.named(Named::Escape);
        rig.press(
            iced_core::keyboard::Key::Character("o".into()),
            iced_core::keyboard::Modifiers::ALT,
        );
        if !led {
            assert_eq!(rig.app.unused, 3, "all keys are for the program");
        }
        // The pointer presses the same as ever, and that gives no focus.
        let one = rig.find("One");
        rig.click(one);
        assert_eq!((rig.app.pressed, focused(&mut rig)), (1, false));
    }
}

#[test]
#[ignore = "a measurement"]
fn what_a_move_costs_while_a_button_is_down() {
    fn view(signless: &bool) -> Element<'_, ()> {
        static NOBODY: std::sync::LazyLock<Chosen<usize>> =
            std::sync::LazyLock::new(Chosen::default);
        let name = |row: usize| format!("Row {row}");
        let row_of = |row: usize| iced_widget::text(format!("Row {row}")).into();
        let list = List::new("Rows", Keys::new(100_000, |at| at), &NOBODY, name, row_of);
        let buttons = (0..300).map(|_| iced_widget::button("Press").on_press(()).into());
        let buttons = iced_widget::Row::with_children(buttons).wrap();
        let content = row![container(list).width(300), buttons];
        Window::new(content).drag_sign(!signless).into()
    }
    for (signless, pressed) in [(true, true), (false, true), (false, false)] {
        let mut rig = Rig::new(signless, view, |_, ()| Task::none(), (1600.0, 1000.0));
        let at = |step: u16| Point::new(1590.0, 900.0 + f32::from(step % 50));
        rig.point(at(0));
        if pressed {
            rig.send(Input::Mouse(iced_core::mouse::Event::ButtonPressed(
                Button::Left,
            )));
        }
        let begun = std::time::Instant::now();
        for step in 0..2_000 {
            rig.point(at(step));
        }
        let each = begun.elapsed() / 2_000;
        println!("without a sign {signless}, button down {pressed}: {each:?} for a move");
    }
}

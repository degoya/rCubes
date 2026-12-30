use std::time::Duration;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::{Button, Interaction};
use iced_core::touch::{self, Finger};
use iced_core::{Color, Event as Input, Point, Rectangle, window};
use iced_runtime::Task;
use iced_widget::{column, scrollable};
use rcubes_test::{Element, Rig};

use crate::access::{self, Node, Role};
use crate::chips::{Chip, Chips, Event, line};
use crate::focus::Window;
use crate::list::Hand;

const FIELDS: [&str; 3] = ["To", "Copy", "Locked"];

#[derive(Default)]
struct App {
    fields: [Vec<String>; 3],
    typed: [String; 3],
    /// From which field, which chip, and the hand.
    held: Option<(usize, usize, Hand)>,
    said: Vec<&'static str>,
    over: Option<usize>,
}

type Said = (usize, Event);

fn view(app: &App) -> Element<'_, Said> {
    let hand = app.held.as_ref().map(|(_, _, hand)| hand);
    let field = |at: usize| {
        let chips = app.fields[at].iter().map(|words| {
            let chip = Chip::new(words);
            if words == "Fixed" { chip.fixed() } else { chip }
        });
        let chips: Vec<_> = chips.collect();
        Chips::new(FIELDS[at], chips, &app.typed[at], move |event| (at, event))
            .cross("Remove")
            .moves(hand)
            .enabled(at != 2)
    };
    let page = column![field(0), field(1), field(2)]
        .spacing(20)
        .padding(10);
    Window::new(scrollable(page)).into()
}

fn update(app: &mut App, (at, event): Said) -> Task<Said> {
    match event {
        Event::Take { at: chip, hand } => {
            app.said.push("take");
            app.held = Some((at, chip, hand));
        }
        Event::Put => {
            app.said.push("put");
            let (from, chip, _) = app.held.take().expect("something is in the hand");
            let moved = app.fields[from].remove(chip);
            app.fields[at].push(moved);
        }
        Event::LetGo => {
            app.said.push("let go");
            app.held = None;
        }
        Event::Over(is_over) => app.over = is_over.then_some(at),
        event => event.apply(&mut app.fields[at], &mut app.typed[at]),
    }
    Task::none()
}

fn rig() -> Rig<App, Said> {
    rcubes_test::load_font(crate::icon::FONT);
    let words = |all: &[&str]| all.iter().map(|one| (*one).to_owned()).collect();
    let app = App {
        fields: [
            words(&["Ada", "Bo", "Fixed"]),
            words(&["Cy"]),
            words(&["Di"]),
        ],
        ..App::default()
    };
    Rig::new(app, view, update, (400.0, 300.0))
}

fn nodes<A, M: Send + 'static>(rig: &mut Rig<A, M>) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn place<A, M: Send + 'static>(rig: &mut Rig<A, M>, role: Role, label: &str) -> Rectangle {
    let nodes = nodes(rig);
    let mut found = nodes.iter().filter(|node| node.info.role == role);
    let found = found.find(|node| node.info.label == label);
    found
        .unwrap_or_else(|| panic!("no {label}: {nodes:?}"))
        .bounds
}

fn chip(rig: &mut Rig<App, Said>, label: &str) -> Point {
    let place = place(rig, Role::ListItem, label);
    Point::new(place.x + 8.0, place.center_y())
}

fn field(rig: &mut Rig<App, Said>, label: &str) -> Point {
    let place = place(rig, Role::Field, label);
    Point::new(place.x + place.width - 6.0, place.center_y())
}

fn touch_at(rig: &mut Rig<App, Said>, event: fn(Finger, Point) -> touch::Event, at: Point) {
    rig.send(Input::Touch(event(Finger(1), at)));
}

fn moved(id: Finger, position: Point) -> touch::Event {
    touch::Event::FingerMoved { id, position }
}

fn pressed(id: Finger, position: Point) -> touch::Event {
    touch::Event::FingerPressed { id, position }
}

fn lifted(id: Finger, position: Point) -> touch::Event {
    touch::Event::FingerLifted { id, position }
}

#[test]
fn a_chip_goes_to_the_field_where_it_is_let_go() {
    let mut rig = rig();
    let (ada, copy) = (chip(&mut rig, "Ada"), field(&mut rig, "Copy"));
    rig.point(ada);
    assert_eq!(rig.interaction(), Interaction::Grab);
    rig.hold(ada, Button::Left);
    rig.point(Point::new(ada.x + 3.0, ada.y));
    assert!(rig.app.held.is_none(), "it only slips");
    rig.point(Point::new(ada.x + 9.0, ada.y));
    assert_eq!(rig.app.said, ["take"]);
    rig.point(copy);
    assert_eq!(rig.interaction(), Interaction::Grabbing);
    assert_eq!(rig.app.over, Some(1), "and the program knows where");
    assert_eq!(
        rig.app.fields[0].len(),
        3,
        "it stays until it is put somewhere"
    );
    rig.let_go(Button::Left);
    assert_eq!(rig.app.said, ["take", "put"]);
    assert_eq!(rig.app.fields[0], ["Bo", "Fixed"]);
    assert_eq!(rig.app.fields[1], ["Cy", "Ada"]);
    rig.frame();
    assert_eq!(rig.app.said.len(), 2, "nobody says more");
}

#[test]
fn elsewhere_in_its_own_field_and_in_a_locked_one_nothing_changes() {
    for to in ["beside", "To", "Locked", "Escape", "away"] {
        let mut rig = rig();
        let before = rig.app.fields.clone();
        let ada = chip(&mut rig, "Ada");
        let at = match to {
            "To" => field(&mut rig, "To"),
            "Locked" => chip(&mut rig, "Di"),
            _ => Point::new(200.0, 280.0),
        };
        rig.hold(ada, Button::Left);
        rig.point(at);
        match to {
            "Escape" => rig.named(Named::Escape),
            "away" => rig.send(Input::Window(window::Event::Unfocused)),
            _ => {}
        }
        if to == "Locked" {
            assert_eq!(rig.interaction(), Interaction::NotAllowed);
        }
        rig.let_go(Button::Left);
        rig.frame();
        assert_eq!(rig.app.fields, before, "{to}");
        assert!(rig.app.held.is_none(), "{to}");
        assert!(
            rig.app.said.ends_with(&["let go"]),
            "{to}: {:?}",
            rig.app.said
        );
    }
    // What is fixed never leaves, and neither does one of a locked field.
    for label in ["Fixed", "Di"] {
        let mut rig = rig();
        let (from, copy) = (chip(&mut rig, label), field(&mut rig, "Copy"));
        rig.hold(from, Button::Left);
        rig.point(copy);
        rig.let_go(Button::Left);
        assert!(rig.app.said.is_empty(), "{label}: {:?}", rig.app.said);
    }
}

#[test]
fn a_finger_that_rests_takes_it_and_one_that_moves_does_not() {
    let mut rig = rig();
    let (ada, copy) = (chip(&mut rig, "Ada"), field(&mut rig, "Copy"));
    touch_at(&mut rig, pressed, ada);
    touch_at(&mut rig, moved, copy);
    touch_at(&mut rig, lifted, copy);
    assert!(rig.app.said.is_empty(), "that scrolls: {:?}", rig.app.said);

    touch_at(&mut rig, pressed, ada);
    rig.frame();
    rig.now += Duration::from_millis(600);
    rig.frame();
    assert_eq!(rig.app.said, ["take"]);
    touch_at(&mut rig, moved, copy);
    // Another finger changes nothing.
    rig.send(Input::Touch(lifted(Finger(2), ada)));
    assert!(rig.app.held.is_some());
    touch_at(&mut rig, lifted, copy);
    assert_eq!(rig.app.said, ["take", "put"]);
    assert_eq!(rig.app.fields[1], ["Cy", "Ada"]);
}

#[test]
fn the_keyboard_does_the_same() {
    let mut rig = rig();
    let command = |rig: &mut Rig<App, Said>, letter: &str| {
        rig.press(Key::Character(letter.into()), Modifiers::COMMAND);
    };
    rig.named(Named::Tab);
    rig.named(Named::Home);
    rig.named(Named::ArrowLeft);
    command(&mut rig, "x");
    assert!(rig.app.said.is_empty(), "that one is fixed");
    rig.named(Named::ArrowLeft);
    command(&mut rig, "x");
    assert_eq!(rig.app.said, ["take"]);
    command(&mut rig, "v");
    assert_eq!(rig.app.said, ["take"], "it is there already");
    rig.named(Named::Tab);
    command(&mut rig, "v");
    assert_eq!(rig.app.said, ["take", "put"]);
    assert_eq!(rig.app.fields[0], ["Ada", "Fixed"]);
    assert_eq!(rig.app.fields[1], ["Cy", "Bo"]);

    rig.named(Named::ArrowLeft);
    command(&mut rig, "x");
    assert_eq!(rig.app.said.len(), 3);
    rig.named(Named::Escape);
    assert_eq!(rig.app.said.last(), Some(&"let go"));
    assert_eq!(rig.app.fields[1], ["Cy", "Bo"]);
}

/// Whatever the hand does, each entry is there once.
#[test]
fn nothing_gets_lost_and_nothing_is_there_twice() {
    let mut rig = rig();
    let mut seed = 7_u32;
    let mut next = |most: usize| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) as usize % most
    };
    let mut puts = 0;
    for _ in 0..200 {
        let from = next(3);
        let count = rig.app.fields[from].len();
        let Some(label) = count
            .checked_sub(1)
            .map(|_| rig.app.fields[from][next(count)].clone())
        else {
            continue;
        };
        let start = chip(&mut rig, &label);
        rig.hold(start, Button::Left);
        for _ in 0..next(4) {
            let (x, y) = (next(400), next(300));
            #[expect(clippy::cast_precision_loss, reason = "they are small")]
            rig.point(Point::new(x as f32, y as f32));
        }
        let to = field(&mut rig, ["To", "Copy"][next(2)]);
        rig.point(to);
        if next(5) == 0 {
            rig.named(Named::Escape);
        }
        rig.let_go(Button::Left);
        rig.frame();
        assert!(rig.app.held.is_none());
        puts = rig.app.said.iter().filter(|said| **said == "put").count();
        let mut all = rig.app.fields.concat();
        all.sort();
        assert_eq!(all, ["Ada", "Bo", "Cy", "Di", "Fixed"]);
    }
    assert!(puts > 10, "{puts}");
}

const NAMES: [&str; 4] = ["Work", "Family and friends", "Travel", "Bills"];

fn row(shown: &()) -> Element<'_, ()> {
    let () = shown;
    let chips = NAMES.map(|name| Chip::new(name).color(Color::from_rgb8(200, 30, 30)));
    Window::new(line("Categories", chips.to_vec(), None)).into()
}

fn row_rig(width: f32) -> Rig<(), ()> {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new((), row, |(), ()| Task::none(), (width, 60.0))
}

#[test]
fn a_line_shows_what_fits_and_counts_the_others() {
    let mut before = 0;
    for width in 80_u16..=500 {
        let mut rig = row_rig(f32::from(width));
        let texts: Vec<_> = rig.texts().into_iter().collect();
        let more = texts.iter().find(|(words, _)| words.starts_with('+'));
        let shown = texts.len() - usize::from(more.is_some());
        assert!(
            shown >= before.max(1),
            "{width}: a wider one never shows less"
        );
        before = shown;
        match more {
            Some((words, _)) => assert_eq!(*words, format!("+{}", 4 - shown), "{width}"),
            None => assert_eq!(shown, 4, "{width}"),
        }
        for (words, place) in &texts {
            assert!(
                place.x + place.width <= f32::from(width) + 0.5,
                "{width}: {words}"
            );
        }
        let items = nodes(&mut rig).into_iter();
        let items = items.filter(|node| node.info.role == Role::ListItem);
        assert_eq!(items.count(), 4, "{width}: a screen reader hears of all");
    }
    assert_eq!(before, 4);
}

#[test]
fn a_line_is_no_stop_and_tells_the_others_to_the_pointer() {
    let mut rig = row_rig(120.0);
    rig.named(Named::Tab);
    assert!(nodes(&mut rig).iter().all(|node| !node.focused));
    let texts = rig.texts();
    let (words, place) = texts
        .iter()
        .find(|(words, _)| words.starts_with('+'))
        .expect("more");
    assert_eq!(words, "+3");
    rig.point(place.center());
    rig.now += Duration::from_secs(2);
    rig.frame();
    rig.frame();
    let hint = rig.texts().into_iter().map(|(words, _)| words);
    let hint: Vec<_> = hint.filter(|words| words.contains("Bills")).collect();
    assert_eq!(
        hint.last().map(String::as_str),
        Some("Family and friends\nTravel\nBills")
    );
}

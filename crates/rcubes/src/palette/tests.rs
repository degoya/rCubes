use std::hint::black_box;
use std::time::{Duration, Instant};

use iced_core::keyboard::key::Named;
use iced_core::{Event as Input, Length, Point, Rectangle, Size, touch};
use iced_runtime::Task;
use iced_widget::{button, column, container};
use rcubes_test::Rig;

use super::*;
use crate::access::{self, Node, Role};
use crate::focus::{PAUSE, Stop, Window};
use crate::layout::over;
use crate::look;
use crate::{Element, clock};

fn commands() -> Vec<Entry<&'static str>> {
    vec![
        Entry::new("Copy", Some("copy"))
            .group("Edit")
            .keys("Ctrl+C"),
        Entry::new("Delete", Some("delete")).keys("Del, F8"),
        Entry::new("Paste", None).group("Edit").keys("Ctrl+V"),
        Entry::new("Sort by name", Some("name"))
            .group("View")
            .keys("Ctrl+F3"),
        Entry::new("Sort by size", Some("size")).keywords("order bytes"),
    ]
}

fn labels(finder: &Finder<&'static str>) -> Vec<String> {
    let found = finder.found();
    found.map(|entry| entry.label().to_owned()).collect()
}

fn typed(finder: &mut Finder<&'static str>, text: &str) {
    assert_eq!(finder.update(Event::Typed(text.into())), Outcome::Stay);
}

fn many(count: usize) -> Finder<usize> {
    let entry = |at| Entry::new(format!("Entry {at}"), Some(at));
    Finder::new((0..count).map(entry).collect())
}

#[test]
fn typing_narrows_by_name_group_keys_and_keywords() {
    let mut finder = Finder::new(commands());
    assert_eq!(labels(&finder).len(), 5);
    for (text, wanted) in [
        ("SORT size", &["Sort by size"][..]),
        ("ctrl+f3", &["Sort by name"]),
        ("  edit ", &["Copy", "Paste"]),
        ("bytes", &["Sort by size"]),
        ("edit sort", &[]),
        (
            "",
            &["Copy", "Delete", "Paste", "Sort by name", "Sort by size"],
        ),
    ] {
        typed(&mut finder, text);
        assert_eq!(labels(&finder), wanted, "{text}");
        assert_eq!((finder.chosen, finder.typed()), (Some(0), text));
    }
    typed(&mut finder, "none of them");
    assert_eq!(finder.update(Event::Take), Outcome::Stay);
    assert!(finder.chosen().is_none());
}

#[test]
fn the_arrows_choose_and_stay_in_the_list() {
    let mut finder = Finder::new(commands());
    for (event, chosen) in [
        (Event::Step(-1), "Copy"),
        (Event::Step(1), "Delete"),
        (Event::Page(1), "Sort by size"),
        (Event::Step(1), "Sort by size"),
        (Event::Page(-1), "Copy"),
        (Event::Step(3), "Sort by name"),
    ] {
        assert_eq!(finder.update(event.clone()), Outcome::Stay);
        let now = finder.chosen().map(Entry::label);
        assert_eq!(now, Some(chosen), "{event:?}");
    }
    assert_eq!(finder.update(Event::Take), Outcome::Run("name"));
    assert_eq!(finder.update(Event::Close), Outcome::Close);
}

#[test]
fn a_disabled_entry_is_shown_and_does_nothing() {
    let mut finder = Finder::new(commands());
    typed(&mut finder, "paste");
    assert_eq!(labels(&finder), ["Paste"]);
    assert_eq!(finder.update(Event::Take), Outcome::Stay);
    assert_eq!(finder.update(Event::Pick(0)), Outcome::Stay);
    assert_eq!(finder.update(Event::Pick(7)), Outcome::Stay, "past the end");
}

#[test]
fn a_program_learns_which_of_its_entries_were_found() {
    let entries = commands();
    let names: Vec<String> = entries
        .iter()
        .map(|entry| entry.label().to_owned())
        .collect();
    let last = entries[3].action().cloned().expect("an action");
    let mut finder = Finder::new(entries).recent(&[last]);
    for text in ["", "paste", "sort"] {
        typed(&mut finder, text);
        let places: Vec<usize> = finder.found_places().collect();
        let found: Vec<&str> = places.iter().map(|at| names[*at].as_str()).collect();
        assert_eq!(found, labels(&finder), "{text}");
    }
    finder.update(Event::Step(1));
    assert_eq!(finder.chosen_at(), Some(1));
    finder.behind(vec![Entry::new("A setting", None)]);
    assert_eq!(finder.found_places().last(), Some(names.len()));
    typed(&mut finder, "nothing has this");
    assert_eq!(finder.chosen_at(), None);
}

#[test]
fn what_was_used_last_stands_first_and_what_is_gone_nowhere() {
    let mut finder = Finder::new(commands()).recent(&["size", "gone", "copy", "size"]);
    let all = ["Sort by size", "Copy", "Delete", "Paste", "Sort by name"];
    assert_eq!(
        (labels(&finder), finder.parted()),
        (all.map(str::to_owned).into(), 2)
    );
    typed(&mut finder, "sort");
    assert_eq!(finder.parted(), 0, "who types looks for one of all");
    assert_eq!(labels(&finder), ["Sort by size", "Sort by name"]);
    // The words that find an entry moved with it.
    typed(&mut finder, "bytes");
    assert_eq!(labels(&finder), ["Sort by size"]);
}

/// The wheel moves the entries and leaves the chosen one; the arrows bring that back into sight.
#[test]
fn the_wheel_moves_the_page() {
    let mut finder = many(40);
    for (by, first) in [(5, 5), (-9, 0), (isize::MAX, 28)] {
        let _ = finder.update(Event::Turn(by));
        assert_eq!((finder.first, finder.chosen), (first, Some(0)));
    }
    let _ = finder.update(Event::Step(1));
    assert_eq!((finder.first, finder.chosen), (1, Some(1)));
    let _ = finder.update(Event::Page(1));
    assert_eq!((finder.first, finder.chosen), (2, Some(13)));
    let mut few = many(3);
    let _ = few.update(Event::Turn(1));
    assert_eq!(few.first, 0);
}

#[test]
fn a_question_has_nothing_chosen_until_somebody_does() {
    let mut finder = Finder::new(commands()).asking(None);
    assert!(finder.chosen().is_none() && !finder.is_touched());
    assert_eq!(finder.update(Event::Take), Outcome::Stay);
    assert!(finder.unchosen);
    typed(&mut finder, "sort");
    assert!(!finder.unchosen && finder.is_touched());
    assert_eq!(finder.update(Event::Take), Outcome::Run("name"));
    typed(&mut finder, "");
    assert!(finder.chosen().is_none() && !finder.is_touched());
    let _ = finder.update(Event::Step(-1));
    assert_eq!(finder.chosen().map(Entry::label), Some("Sort by size"));
    let mut begins = Finder::new(commands()).asking(Some(1));
    assert!(!begins.is_touched());
    assert_eq!(begins.update(Event::Take), Outcome::Run("delete"));
}

#[test]
fn what_the_program_found_stands_behind_and_goes_with_the_next_letter() {
    let mut finder = Finder::new(commands());
    typed(&mut finder, "size");
    finder.behind(vec![Entry::new("Text", Some("setting"))]);
    finder.behind(vec![Entry::new("Icons", Some("icons"))]);
    assert_eq!(labels(&finder), ["Sort by size", "Icons"]);
    assert_eq!(finder.update(Event::Pick(1)), Outcome::Run("icons"));
    typed(&mut finder, "sizes");
    assert_eq!(labels(&finder), [""; 0]);
}

struct App {
    open: Option<Finder<&'static str>>,
    ran: Vec<&'static str>,
    pressed: usize,
    title: bool,
    look: Option<look::Palette>,
}

#[derive(Debug, Clone)]
enum Message {
    Open,
    Palette(Event),
}

fn view(app: &App) -> Element<'_, Message> {
    let page = button("Below").on_press(Message::Open);
    let page = column![Stop::button(page, "Below", Some(Message::Open))];
    let palette = app.open.as_ref().map(|finder| {
        let mut palette = Palette::new("Commands", finder, Message::Palette)
            .placeholder("Type a command")
            .empty("Nothing found")
            .parts("Used last", "All")
            .more(|count| format!("{count} more"))
            .choose_first("Choose one first");
        if app.title {
            palette = palette.title("Where to?");
        }
        if let Some(look) = &app.look {
            palette = palette.look(look.clone());
        }
        Element::from(palette)
    });
    Window::new(over(page.width(Length::Fill), palette)).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Open => app.pressed += 1,
        Message::Palette(event) => match app.open.as_mut().map(|open| open.update(event)) {
            Some(Outcome::Run(ran)) => {
                app.ran.push(ran);
                app.open = None;
            }
            Some(Outcome::Close) => app.open = None,
            _ => {}
        },
    }
    Task::none()
}

fn rig(open: Finder<&'static str>) -> Rig<App, Message> {
    rcubes_test::load_font(crate::icon::FONT);
    let app = App {
        open: None,
        ran: Vec::new(),
        pressed: 0,
        title: false,
        look: None,
    };
    let mut rig = Rig::new(app, view, update, (700.0, 500.0));
    rig.named(Named::Tab);
    rig.app.open = Some(open);
    rig.frame();
    clock::pass(PAUSE);
    rig
}

fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn rows(rig: &mut Rig<App, Message>) -> Vec<Node> {
    let mut nodes = nodes(rig);
    nodes.retain(|node| node.info.role == Role::ListItem);
    nodes
}

fn focused(rig: &mut Rig<App, Message>) -> Option<String> {
    let nodes = nodes(rig);
    nodes
        .into_iter()
        .rfind(|node| node.focused)
        .map(|node| node.info.label)
}

fn long() -> Finder<&'static str> {
    let entry = |at| Entry::new(format!("Entry {at}"), Some("entry"));
    Finder::new((0..40).map(entry).collect())
}

#[test]
fn it_is_worked_without_leaving_the_keyboard() {
    let mut rig = rig(Finder::new(commands()));
    assert_eq!(focused(&mut rig).as_deref(), Some("Commands"));
    rig.write("sort");
    assert_eq!(rows(&mut rig).len(), 2);
    rig.named(Named::ArrowDown);
    assert_eq!(focused(&mut rig).as_deref(), Some("Commands"));
    rig.named(Named::Enter);
    assert_eq!(
        (rig.app.ran.as_slice(), rig.app.open.is_none()),
        (&["size"][..], true)
    );
    assert_eq!(focused(&mut rig).as_deref(), Some("Below"), "back again");
}

#[test]
fn escape_and_a_click_beside_close_it_and_nothing_below_hears_of_it() {
    let mut rig = rig(Finder::new(commands()));
    rig.named(Named::Tab);
    assert_eq!(
        focused(&mut rig).as_deref(),
        Some("Commands"),
        "it stays inside"
    );
    rig.named(Named::Escape);
    assert!(rig.app.open.is_none());
    rig.app.open = Some(Finder::new(commands()));
    rig.frame();
    let below = Point::new(10.0, 10.0);
    rig.click(below);
    assert!(rig.app.open.is_some(), "the second click of a double click");
    clock::pass(PAUSE);
    rig.click(below);
    assert!(rig.app.open.is_none());
    assert_eq!(rig.app.pressed, 0);
}

#[test]
fn a_click_runs_the_entry_that_it_went_down_on() {
    let mut rig = rig(Finder::new(commands()));
    let places: Vec<_> = rows(&mut rig)
        .iter()
        .map(|row| row.bounds.center())
        .collect();
    rig.click(places[2]);
    assert!(rig.app.open.is_some(), "disabled");
    rig.hold(places[1], iced_core::mouse::Button::Left);
    rig.point(places[0]);
    rig.let_go(iced_core::mouse::Button::Left);
    assert!(rig.app.ran.is_empty());
    rig.click(places[1]);
    assert_eq!(rig.app.ran, ["delete"]);
}

fn finger(rig: &mut Rig<App, Message>, from: Point, to: Point) {
    let id = touch::Finger(1);
    let middle = Point::new(to.x, f32::midpoint(from.y, to.y));
    rig.send(Input::Touch(touch::Event::FingerPressed {
        id,
        position: from,
    }));
    for position in [middle, to] {
        rig.send(Input::Touch(touch::Event::FingerMoved { id, position }));
    }
    rig.send(Input::Touch(touch::Event::FingerLifted {
        id,
        position: to,
    }));
}

#[test]
fn a_finger_moves_the_entries_and_a_tap_takes_one() {
    let mut rig = rig(long());
    let places = rows(&mut rig);
    let height = places[1].bounds.y - places[0].bounds.y;
    let (from, to) = (places[8].bounds.center(), places[3].bounds.center());
    finger(&mut rig, from, to);
    assert!(rig.app.ran.is_empty());
    assert_eq!(rows(&mut rig)[0].info.label, "Entry 5", "{height}");
    finger(&mut rig, to, to);
    assert_eq!(rig.app.ran, ["entry"]);
}

#[test]
fn every_entry_says_what_it_is() {
    let mut rig = rig(Finder::new(commands()));
    let told = rows(&mut rig);
    let first = &told[0].info;
    assert_eq!(first.label, "Copy");
    assert_eq!(first.description.as_deref(), Some("Edit\nCtrl+C"));
    assert_eq!(
        (first.state.checked, first.state.position),
        (Some(true), Some((1, 5)))
    );
    assert!(told[2].info.state.disabled);
    rig.write("xyz");
    let nodes = nodes(&mut rig);
    let status = nodes.iter().find(|node| node.info.role == Role::Status);
    assert_eq!(status.map(|node| &*node.info.label), Some("Nothing found"));
    assert!(nodes.iter().all(|node| node.info.role != Role::List));
}

#[test]
fn the_headings_stand_above_their_parts_until_somebody_types() {
    let mut rig = rig(Finder::new(commands()).recent(&["size"]));
    let headings = |rig: &mut Rig<App, Message>| {
        let mut nodes = nodes(rig);
        nodes.retain(|node| node.info.role == Role::Heading);
        nodes
    };
    let told = headings(&mut rig);
    let entries = rows(&mut rig);
    assert_eq!(told.len(), 2);
    assert!(told[0].bounds.y < entries[0].bounds.y);
    assert!(entries[0].bounds.y < told[1].bounds.y && told[1].bounds.y < entries[1].bounds.y);
    rig.write("s");
    assert!(headings(&mut rig).is_empty());
}

#[test]
fn a_question_says_what_it_asks_and_that_one_has_to_be_chosen() {
    let mut rig = rig(Finder::new(commands()).asking(None));
    rig.app.title = true;
    rig.named(Named::Enter);
    let texts: Vec<_> = rig.texts().into_iter().map(|(text, _)| text).collect();
    assert!(texts.contains(&"Where to?".to_owned()), "{texts:?}");
    assert!(texts.contains(&"Choose one first".to_owned()));
    assert!(rig.app.open.is_some());
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(rig.app.ran, ["copy"]);
}

/// The rows, and whether each lies in the window.
fn all_in_sight(rig: &mut Rig<App, Message>, size: Size) -> usize {
    let window = Rectangle::with_size(size);
    let rows = rows(rig);
    for row in &rows {
        assert!(row.bounds.is_within(&window), "{size:?}: {row:?}");
    }
    assert!(rows.iter().any(|row| row.info.state.checked == Some(true)));
    rows.len()
}

#[test]
fn a_low_window_shows_less_and_always_the_chosen_one() {
    let mut rig = rig(long());
    assert_eq!(all_in_sight(&mut rig, Size::new(700.0, 500.0)), 12);
    for _ in 0..11 {
        rig.named(Named::ArrowDown);
    }
    for (size, least) in [
        ((260.0, 300.0), 2),
        ((700.0, 220.0), 1),
        ((700.0, 500.0), 12),
    ] {
        rig.resize(size);
        let shown = all_in_sight(&mut rig, size.into());
        assert!(shown >= least && (shown < 12 || least == 12), "{shown}");
        rig.named(Named::PageDown);
        all_in_sight(&mut rig, size.into());
    }
}

/// With headings that come and go while it moves, the number of entries may not go to and fro.
#[test]
fn a_low_window_comes_to_rest_with_headings() {
    let mut rig = rig(Finder::new(commands()).recent(&["size", "copy"]));
    for height in 150_u16..400 {
        rig.resize((400.0, f32::from(height)));
        rig.named(Named::ArrowDown);
        if height % 5 == 0 {
            rig.named(Named::PageUp);
        }
    }
}

#[test]
fn with_a_look_the_program_can_have_the_keys() {
    let mut rig = rig(Finder::new(commands()));
    let look = look::Palette::new(
        look::PaletteStyle::of,
        |_, _| look::RowStyle::default(),
        look::Field::new(iced_widget::text_input::default),
    );
    let program = look.focus(look::Focus::Program);
    rig.app.look = Some(program.clone().click_beside_stays().on_press());
    rig.frame();
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    rig.click(Point::new(10.0, 300.0));
    assert!(rig.app.open.is_some());
    assert_eq!(rig.app.open.as_ref().and_then(|open| open.chosen), Some(0));
    let place = rows(&mut rig)[1].bounds.center();
    rig.hold(place, iced_core::mouse::Button::Left);
    assert_eq!(rig.app.ran, ["delete"]);
}

#[test]
fn as_a_panel_it_has_no_card() {
    fn view<'a>(finder: &'a Finder<&'static str>) -> Element<'a, Event> {
        let palette = Palette::new("Folders", finder, |event| event).title("Where to?");
        Window::new(container(palette.panel()).width(300)).into()
    }
    let finder = Finder::new(commands());
    let update = |finder: &mut Finder<_>, event| {
        let _ = finder.update(event);
        Task::none()
    };
    let mut rig = Rig::new(finder, view, update, (400.0, 400.0));
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let list = nodes.iter().find(|node| node.info.role == Role::List);
    assert_eq!(list.map(|list| list.bounds.width), Some(300.0));
    assert!(rig.texts().iter().all(|(text, _)| text != "Where to?"));
    rig.named(Named::Tab);
    rig.write("del");
    assert_eq!(labels(&rig.app), ["Delete"]);
}

/// `cargo test --release -- --ignored`
#[test]
#[ignore = "a measurement"]
fn a_hundred_thousand() {
    let mut finder = many(100_000);
    let began = Instant::now();
    for text in ["e", "en", "ent", "entry 9", "entry 99 7", ""] {
        let _ = black_box(finder.update(Event::Typed(text.into())));
    }
    let each: Duration = began.elapsed() / 6;
    println!("a letter: {each:?}");
}

#[test]
fn what_comes_later_keeps_a_choice() {
    let some = |count: usize| (0..count).map(|at| Entry::new("Found", Some(at)));
    let mut finder = many(3);
    finder.behind(some(5).collect());
    let _ = finder.update(Event::Step(10));
    finder.behind(some(1).collect());
    assert!(finder.chosen().is_some());
}

#[test]
fn a_second_finger_does_not_end_the_way_of_the_first() {
    let mut rig = rig(long());
    let places = rows(&mut rig);
    let (from, to) = (places[8].bounds.center(), places[3].bounds.center());
    let mut touched = |event| {
        rig.send(Input::Touch(event));
    };
    let [one, two] = [touch::Finger(1), touch::Finger(2)];
    touched(touch::Event::FingerPressed {
        id: one,
        position: from,
    });
    touched(touch::Event::FingerMoved {
        id: one,
        position: Point::new(from.x, from.y - 12.0),
    });
    touched(touch::Event::FingerPressed {
        id: two,
        position: from,
    });
    touched(touch::Event::FingerLost {
        id: two,
        position: from,
    });
    touched(touch::Event::FingerMoved {
        id: one,
        position: to,
    });
    touched(touch::Event::FingerLifted {
        id: one,
        position: to,
    });
    assert_eq!(rows(&mut rig)[0].info.label, "Entry 5");
}

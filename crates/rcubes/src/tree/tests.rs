use std::collections::BTreeSet;

use iced_core::keyboard::key::Named;
use iced_core::mouse::Button;
use iced_core::{Event as Input, Point, touch};
use iced_runtime::Task;
use iced_widget::text;
use rcubes_test::{Element, Rig};

use super::{Level, Tree, open_rows};
use crate::access;
use crate::focus::Window;
use crate::list::{Arrows, Chosen, Event, Keys};
use crate::look;

const ROW: f32 = 20.0;

/// Folders by their paths. A path is the key.
struct App {
    folders: Vec<&'static str>,
    open: BTreeSet<&'static str>,
    chosen: Chosen<&'static str>,
    shape: look::Tree,
    /// How much of a row is the room below it.
    below: f32,
    heard: Vec<Event<&'static str>>,
}

impl App {
    fn has_more(&self, folder: &str) -> bool {
        let inside = format!("{folder}/");
        self.folders.iter().any(|one| one.starts_with(&inside))
    }

    fn shown(&self) -> Vec<&'static str> {
        let rows = open_rows(
            self.folders.len(),
            |row| depth(self.folders[row]),
            |row| self.open.contains(self.folders[row]),
        );
        rows.into_iter().map(|row| self.folders[row]).collect()
    }
}

fn depth(folder: &str) -> usize {
    folder.matches('/').count()
}

fn update(app: &mut App, event: Event<&'static str>) -> Task<Event<&'static str>> {
    let shown = app.shown();
    app.chosen
        .follow(&event, Arrows::Choose, &Keys::from(&shown[..]));
    if let Event::Turn { key, open } = &event {
        if *open {
            app.open.insert(key);
        } else {
            app.open.remove(key);
        }
    }
    app.heard.push(event);
    Task::none()
}

fn view(app: &App) -> Element<'_, Event<&'static str>> {
    let shown = app.shown();
    let keys = {
        let shown = shown.clone();
        Keys::new(shown.len(), move |row| shown[row])
    };
    let level = {
        let shown = shown.clone();
        move |row: usize| Level {
            depth: depth(shown[row]),
            open: app
                .has_more(shown[row])
                .then(|| app.open.contains(shown[row])),
        }
    };
    let names = shown.clone();
    let name = move |row: usize| names[row].rsplit('/').next().unwrap_or_default().to_owned();
    let row = move |row: usize| text(shown[row]).size(12).into();
    let line = look::Line {
        above: app.below,
        ..look::Line::default()
    };
    let look = look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0);
    let look = look.line(line, |_| iced_core::Color::BLACK);
    let tree = Tree::new("Folders", keys, &app.chosen, level, name, row)
        .on_event(|event| event)
        .shape(app.shape)
        .look(look);
    Window::new(tree).into()
}

/// `Mail` with two folders, of which `Mail/In` has one more, and `Notes`.
fn rig() -> Rig<App, Event<&'static str>> {
    let app = App {
        folders: vec!["Mail", "Mail/In", "Mail/In/Old", "Mail/Out", "Notes"],
        open: BTreeSet::new(),
        chosen: Chosen::one("Mail"),
        shape: look::Tree::new(10.0, 16.0),
        below: 0.0,
        heard: Vec::new(),
    };
    Rig::new(app, view, update, (300.0, 200.0))
}

fn cursor(rig: &Rig<App, Event<&'static str>>) -> &'static str {
    rig.app.chosen.cursor().expect("a cursor")
}

/// The sign of the row at this place, which is so deep.
fn sign(place: u8, depth: u8) -> Point {
    Point::new(
        12.0 + 10.0 * f32::from(depth),
        (f32::from(place) + 0.5) * ROW,
    )
}

#[test]
fn what_is_in_a_closed_row_is_left_out() {
    let depths = [0, 1, 2, 1, 0];
    let shown = |open: &[usize]| open_rows(5, |row| depths[row], |row| open.contains(&row));
    assert_eq!(shown(&[]), [0, 4]);
    assert_eq!(shown(&[0]), [0, 1, 3, 4]);
    assert_eq!(shown(&[0, 1]), [0, 1, 2, 3, 4]);
    assert_eq!(shown(&[1]), [0, 4], "an open one in a closed one");
}

#[test]
fn right_opens_and_goes_in_and_left_closes_and_goes_out() {
    let mut rig = rig();
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.shown(), ["Mail", "Mail/In", "Mail/Out", "Notes"]);
    assert_eq!(cursor(&rig), "Mail", "the first one only opens");
    rig.named(Named::ArrowRight);
    assert_eq!(cursor(&rig), "Mail/In");
    rig.named(Named::ArrowRight);
    rig.named(Named::ArrowRight);
    assert_eq!(cursor(&rig), "Mail/In/Old");
    // Nothing is in it.
    rig.named(Named::ArrowRight);
    assert_eq!(cursor(&rig), "Mail/In/Old");
    rig.named(Named::ArrowLeft);
    assert_eq!(cursor(&rig), "Mail/In", "out of it");
    rig.named(Named::ArrowLeft);
    assert_eq!(rig.app.shown().len(), 4, "closed");
    rig.named(Named::ArrowLeft);
    rig.named(Named::ArrowLeft);
    assert_eq!((cursor(&rig), rig.app.shown().len()), ("Mail", 2));
    rig.named(Named::ArrowLeft);
    assert_eq!(cursor(&rig), "Mail");
}

#[test]
fn a_press_on_the_sign_turns_the_row_and_chooses_nothing() {
    let mut rig = rig();
    rig.app.chosen = Chosen::one("Notes");
    rig.frame();
    rig.click(sign(0, 0));
    let turn = |key, open| Event::Turn { key, open };
    assert_eq!(rig.app.heard, [turn("Mail", true)]);
    assert_eq!(cursor(&rig), "Notes");
    // One without anything in it is chosen by a click there.
    rig.click(sign(2, 1));
    assert_eq!(cursor(&rig), "Mail/Out");
    // A finger does the same.
    let (id, position) = (touch::Finger(1), sign(1, 1));
    rig.send(Input::Touch(touch::Event::FingerPressed { id, position }));
    rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(rig.app.heard.last(), Some(&turn("Mail/In", true)));
}

#[test]
fn the_cursor_does_not_vanish_with_what_is_closed() {
    let mut rig = rig();
    rig.app.open = ["Mail", "Mail/In"].into();
    rig.app.chosen = Chosen::one("Mail/In/Old");
    rig.frame();
    rig.click(sign(0, 0));
    assert_eq!((cursor(&rig), rig.app.shown().len()), ("Mail", 2));
}

#[test]
fn the_line_below_a_sign_is_no_part_of_it() {
    let mut rig = rig();
    rig.app.below = 6.0;
    rig.frame();
    rig.click(Point::new(12.0, 17.0));
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
    rig.click(Point::new(12.0, 7.0));
    assert_eq!(rig.app.heard.len(), 1);
}

#[test]
fn before_an_inset_row_there_is_nothing_to_press() {
    let mut rig = rig();
    rig.app.shape = look::Tree::new(30.0, 16.0).inset();
    rig.app.open = ["Mail"].into();
    rig.frame();
    let at = |x: f32| Point::new(x, 1.5 * ROW);
    rig.click(at(20.0));
    rig.hold(at(20.0), Button::Right);
    rig.let_go(Button::Right);
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
    rig.click(at(60.0));
    assert_eq!(cursor(&rig), "Mail/In");
}

#[test]
fn a_reader_hears_how_deep_a_row_is_and_whether_it_is_open() {
    let mut rig = rig();
    rig.app.open = ["Mail"].into();
    rig.frame();
    let nodes = rig.result(access::tree()).expect("a tree");
    let rows = nodes
        .iter()
        .filter(|node| node.info.role == access::Role::Row);
    let said: Vec<_> = rows
        .map(|node| {
            (
                &*node.info.label,
                node.info.state.level,
                node.info.state.expanded,
            )
        })
        .collect();
    let all = [
        ("Mail", Some(1), Some(true)),
        ("In", Some(2), Some(false)),
        ("Out", Some(2), None),
        ("Notes", Some(1), None),
    ];
    assert_eq!(said, all);
}

/// A deleted folder takes what is in it along, and the cursor goes to the next one that stays.
#[test]
fn the_cursor_goes_on_when_its_row_is_deleted() {
    let mut rig = rig();
    rig.app.open = ["Mail", "Mail/In"].into();
    rig.app.chosen = Chosen::one("Mail/In/Old");
    rig.frame();
    let shown = rig.app.shown();
    let gone = ["Mail/In", "Mail/In/Old"].into();
    rig.app.chosen.without(&gone, &Keys::from(&shown[..]));
    rig.app.folders.retain(|folder| !gone.contains(folder));
    rig.frame();
    assert_eq!(cursor(&rig), "Mail/Out");
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    assert_eq!(cursor(&rig), "Notes");
}

/// Prints how long a turn of the wheel takes when every row is open. The program finds the rows
/// that are to be seen each time, as `open_rows` does it here.
/// `cargo test --release -p rcubes tests::measure -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn measure() {
    fn depth(row: usize) -> usize {
        usize::from(row % 10 != 0)
    }
    fn view(app: &(usize, Chosen<usize>)) -> Element<'_, Event<usize>> {
        let shown = open_rows(app.0, depth, |_| true);
        let keys = Keys::new(shown.len(), move |row| shown[row]);
        let level = |row| Level {
            depth: depth(row),
            open: (depth(row) == 0).then_some(true),
        };
        let row = |row: usize| text(format!("Folder {row}")).size(12).into();
        let name = |row: usize| format!("Folder {row}");
        let tree = Tree::new("Folders", keys, &app.1, level, name, row).on_event(|event| event);
        Window::new(tree).into()
    }
    for count in [100, 100_000, 1_000_000] {
        let app = (count, Chosen::default());
        let mut rig = Rig::new(app, view, |_, _| Task::none(), (300.0, 400.0));
        rig.picture(&iced_core::Theme::Light, 1.0);
        let start = std::time::Instant::now();
        for _ in 0..200 {
            rig.wheel(Point::new(50.0, 50.0), -1.0);
        }
        println!("{count:>9} rows: {:?} a turn", start.elapsed() / 200);
    }
}

mod moving;

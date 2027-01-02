//! Rows that are dragged into each other, and what a tree has as a list has it.

use std::time::Duration;

use iced_core::keyboard::{Key, Modifiers};
use iced_core::{Padding, Theme, mouse, window};

use super::*;
use crate::list::{Heights, Naming, Rename, Scrolled, Sight, count_tall};
use crate::theme::{Colors, Role};
use crate::tree::{Draft, Spot};

type Row = (u32, usize);

/// Folders have a number below 100, what is in them has one above.
#[derive(Default)]
struct App {
    rows: Vec<Row>,
    open: BTreeSet<u32>,
    chosen: Chosen<u32>,
    /// A folder is no goal.
    closed_to: Option<u32>,
    words: bool,
    stays: bool,
    tall: Vec<u32>,
    edge: bool,
    /// A third of a row in its middle means into it, not a half.
    thirds: bool,
    /// The row itself shows that something would go into it, and no words go along.
    quiet: bool,
    /// Where a new one stands, and what is typed.
    draft: Option<(usize, usize, String)>,
    wrong: Option<&'static str>,
    heard: Vec<Event<u32>>,
    said: Vec<Naming>,
    scrolled: Vec<Scrolled>,
    sights: Vec<Sight>,
}

#[derive(Debug, Clone)]
enum Told {
    Tree(Event<u32>),
    Name(Naming),
    Scrolled(Scrolled),
    Sight(Sight),
}

impl App {
    fn shown(&self) -> Vec<u32> {
        let is_open = |row: usize| self.open.contains(&self.rows[row].0);
        let rows = open_rows(self.rows.len(), |row| self.rows[row].1, is_open);
        rows.into_iter().map(|row| self.rows[row].0).collect()
    }

    fn level(&self, key: u32) -> Level {
        let at = self.rows.iter().position(|row| row.0 == key);
        let at = at.expect("a row");
        let depth = self.rows[at].1;
        let more = self.rows.get(at + 1).is_some_and(|next| next.1 > depth);
        Level {
            depth,
            open: more.then(|| self.open.contains(&key)),
        }
    }
}

fn update(app: &mut App, told: Told) -> Task<Told> {
    match told {
        Told::Tree(event) => {
            let shown = app.shown();
            app.chosen
                .follow(&event, Arrows::Choose, &Keys::from(&shown[..]));
            match &event {
                Event::Turn { key, open: true } => _ = app.open.insert(*key),
                Event::Turn { key, open: false } => _ = app.open.remove(key),
                Event::Nest { keys, spot } => {
                    spot.bring(&mut app.rows, keys, |row| row.0, |row| &mut row.1);
                }
                _ => {}
            }
            app.heard.push(event);
        }
        Told::Name(naming) => {
            match (&naming, &mut app.draft) {
                (Naming::Typed(text), Some((.., typed))) => typed.clone_from(text),
                (Naming::Drop | Naming::Take, _) if app.wrong.is_none() => app.draft = None,
                _ => {}
            }
            app.said.push(naming);
        }
        Told::Scrolled(scrolled) => app.scrolled.push(scrolled),
        Told::Sight(sight) => app.sights.push(sight),
    }
    Task::none()
}

/// What a program may paint a row in that something would go into.
const TARGET: iced_core::Color = iced_core::Color::from_rgb(1.0, 0.0, 1.0);

fn view(app: &App) -> Element<'_, Told> {
    let shown = app.shown();
    let keys = {
        let shown = shown.clone();
        Keys::new(shown.len(), move |row| shown[row])
    };
    let levels = shown.clone();
    let names = shown.clone();
    let edges = shown.clone();
    let look = look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0);
    let look = if app.thirds {
        look.drag(look::Drag::default().into_row(1.0 / 3.0))
    } else {
        look
    };
    let look = if app.quiet {
        let style = |_: &Theme, status: look::RowStatus| look::RowStyle {
            ground: status.goal.then(|| TARGET.into()),
            ..look::RowStyle::default()
        };
        let drag = look::Drag::default().no_words().no_edge();
        look::List::new(style).row(ROW, 4.0).drag(drag)
    } else {
        look
    };
    let may = |keys: &[u32], spot: &Spot<u32>| {
        let is_folder = spot.parent.is_none_or(|parent| parent < 100);
        assert!(!keys.is_empty());
        is_folder && (spot.parent.is_none() || spot.parent != app.closed_to)
    };
    let mut tree = Tree::new(
        "Places",
        keys,
        &app.chosen,
        move |row| app.level(levels[row]),
        move |row| format!("Row {}", names[row]),
        move |row| text(format!("Row {}", shown[row])).size(12).into(),
    )
    .on_event(Told::Tree)
    .on_scroll(Told::Scrolled)
    .on_sight(Told::Sight)
    .shape(look::Tree::new(20.0, 16.0))
    .look(look)
    .sortable(may);
    if app.words {
        tree = tree.drag_words(|keys, spot| format!("{keys:?} into {:?}", spot.parent));
    }
    if app.stays {
        tree = tree.stays();
    }
    if !app.tall.is_empty() {
        tree = tree.heights(Heights::some_higher(ROW, ROW, &app.tall));
    }
    if app.edge {
        tree =
            tree.row_edge(move |row| Padding::ZERO.left(if edges[row] == 2 { 150.0 } else { 0.0 }));
    }
    let draft = app.draft.as_ref().map(|(at, depth, typed)| {
        let field = Rename::new((), "New folder", typed, Told::Name).error(app.wrong);
        Draft::new(*at, *depth, field)
    });
    Window::new(tree.draft(draft)).into()
}

/// 1 with 2 and 101 in it, of which 2 has 102, then 3 with 103, which is closed, 104 and 4.
fn app() -> App {
    let rows = [
        (1, 0),
        (2, 1),
        (102, 2),
        (101, 1),
        (3, 0),
        (103, 1),
        (104, 0),
        (4, 0),
    ];
    App {
        rows: rows.into(),
        open: [1, 2].into(),
        chosen: Chosen::one(1),
        ..App::default()
    }
}

fn open(app: App) -> Rig<App, Told> {
    Rig::new(app, view, update, (300.0, 240.0))
}

/// So far down in the row with this key, and so far from the left.
fn on(rig: &Rig<App, Told>, key: u32, part: f32, x: f32) -> Point {
    let row = rig.app.shown().iter().position(|row| *row == key);
    let row = u16::try_from(row.expect("in sight")).expect("a few");
    Point::new(x, (f32::from(row) + part) * ROW)
}

/// Drags a row to a place and lets it go there.
fn drag(rig: &mut Rig<App, Told>, key: u32, to: Point) {
    let from = on(rig, key, 0.5, 200.0);
    rig.hold(from, Button::Left);
    rig.point(from + iced_core::Vector::new(8.0, 0.0));
    rig.point(to);
    rig.let_go(Button::Left);
}

fn nested(rig: &Rig<App, Told>) -> Vec<(&[u32], Spot<u32>)> {
    let heard = rig.app.heard.iter();
    let nested = heard.filter_map(|event| match event {
        Event::Nest { keys, spot } => Some((&keys[..], *spot)),
        _ => None,
    });
    nested.collect()
}

fn spot(parent: u32, before: u32) -> Spot<u32> {
    let some = |key| Some(key).filter(|key| *key > 0);
    Spot {
        parent: some(parent),
        before: some(before),
    }
}

fn wait(rig: &mut Rig<App, Told>, times: usize) {
    for _ in 0..times {
        rig.now += Duration::from_millis(100);
        rig.frame();
    }
}

#[test]
fn a_row_goes_into_a_folder_and_between_two_rows() {
    let mut rig = open(app());
    let to = on(&rig, 3, 0.5, 60.0);
    drag(&mut rig, 104, to);
    assert_eq!(nested(&rig), [(&[104][..], spot(3, 0))]);
    let rows = [(3, 0), (103, 1), (104, 1), (4, 0)];
    assert_eq!(rig.app.rows[4..], rows);
    // Before one in another folder.
    let to = on(&rig, 101, 0.2, 200.0);
    drag(&mut rig, 4, to);
    assert_eq!(nested(&rig)[1], (&[4][..], spot(1, 101)));
    // It takes what is in it along, and the outermost level is a goal, too.
    let to = on(&rig, 1, 0.1, 5.0);
    drag(&mut rig, 2, to);
    assert_eq!(nested(&rig)[2], (&[2][..], spot(0, 1)));
    assert_eq!(rig.app.rows[..3], [(2, 0), (102, 1), (1, 0)]);
}

#[test]
fn the_program_says_how_much_of_a_folder_means_into_it() {
    for (thirds, wanted) in [(false, Some(1)), (true, None)] {
        for part in [0.3, 0.7] {
            let mut rig = open(App { thirds, ..app() });
            let shown = rig.app.shown();
            let last = *shown.last().expect("a row");
            let to = on(&rig, 1, part, 4.0);
            drag(&mut rig, last, to);
            let into = nested(&rig).last().map(|(_, spot)| spot.parent);
            let into = into.expect("it goes somewhere");
            let is_before = part < 0.5;
            // Behind an open folder is its first place.
            let wanted = if is_before { wanted } else { Some(1) };
            assert_eq!(into, wanted, "{thirds} {part}");
        }
    }
}

#[test]
fn behind_the_last_one_of_a_folder_the_pointer_picks_the_level() {
    // 102 is the last one in 2, and that is the last one in 1.
    let two = || {
        let mut app = app();
        app.rows.remove(3);
        open(app)
    };
    for (x, goal) in [(200.0, spot(2, 0)), (30.0, spot(1, 0)), (10.0, spot(0, 3))] {
        let mut rig = two();
        let to = on(&rig, 102, 0.9, x);
        drag(&mut rig, 104, to);
        assert_eq!(nested(&rig), [(&[104][..], goal)], "at {x}");
    }
    // Moved to the left alone it leaves its folder.
    let mut rig = two();
    let to = on(&rig, 102, 0.5, 30.0);
    drag(&mut rig, 102, to);
    assert_eq!(nested(&rig), [(&[102][..], spot(1, 0))]);
}

#[test]
fn below_the_last_row_is_the_end_of_the_outermost_level() {
    let mut rig = open(app());
    drag(&mut rig, 101, Point::new(200.0, 200.0));
    assert_eq!(nested(&rig), [(&[101][..], spot(0, 0))]);
    // There it is already.
    drag(&mut rig, 101, Point::new(200.0, 200.0));
    assert_eq!(nested(&rig).len(), 1);
}

#[test]
fn all_chosen_ones_go_and_none_twice() {
    let mut rig = open(app());
    rig.app.chosen = Chosen::one(102);
    for key in [2, 104, 101] {
        rig.app.chosen.toggle(key);
    }
    rig.frame();
    let to = on(&rig, 4, 0.5, 60.0);
    drag(&mut rig, 104, to);
    // 102 goes with 2.
    assert_eq!(nested(&rig), [(&[2, 101, 104][..], spot(4, 0))]);
    let rows = [
        (1, 0),
        (3, 0),
        (103, 1),
        (4, 0),
        (2, 1),
        (102, 2),
        (101, 1),
        (104, 1),
    ];
    assert_eq!(rig.app.rows, rows);
}

#[test]
fn nothing_goes_where_it_may_not_or_into_itself() {
    let mut rig = open(app());
    rig.app.closed_to = Some(3);
    rig.frame();
    let from = on(&rig, 1, 0.5, 200.0);
    rig.hold(from, Button::Left);
    // Over what is in it nothing would change.
    rig.point(on(&rig, 102, 0.5, 200.0));
    rig.let_go(Button::Left);
    assert!(nested(&rig).is_empty(), "{:?}", nested(&rig));
    // 3 takes nothing, so its halves are the places beside it. 104 takes nothing either.
    let to = on(&rig, 3, 0.6, 200.0);
    drag(&mut rig, 4, to);
    assert_eq!(nested(&rig), [(&[4][..], spot(0, 104))]);
    // In 3 nothing may be, and the pointer says so.
    rig.app.open.insert(3);
    rig.frame();
    let from = on(&rig, 104, 0.5, 200.0);
    rig.hold(from, Button::Left);
    rig.point(on(&rig, 103, 0.4, 200.0));
    assert_eq!(rig.interaction(), mouse::Interaction::NotAllowed);
    rig.let_go(Button::Left);
    assert_eq!(nested(&rig).len(), 1);
}

#[test]
fn a_closed_folder_opens_under_a_hand_that_rests() {
    let mut rig = open(app());
    let from = on(&rig, 104, 0.5, 200.0);
    rig.hold(from, Button::Left);
    rig.point(on(&rig, 3, 0.5, 200.0));
    wait(&mut rig, 5);
    assert!(!rig.app.open.contains(&3), "too soon");
    // At its edge it is about the place beside it.
    rig.point(on(&rig, 3, 0.1, 200.0));
    wait(&mut rig, 9);
    assert!(!rig.app.open.contains(&3), "at the edge");
    rig.point(on(&rig, 3, 0.5, 200.0));
    wait(&mut rig, 9);
    assert!(rig.app.open.contains(&3));
    let turns = |rig: &Rig<App, Told>| {
        let heard = rig.app.heard.iter();
        heard
            .filter(|event| matches!(event, Event::Turn { .. }))
            .count()
    };
    assert_eq!(turns(&rig), 1);
    // The row is still in the hand and goes on into it.
    rig.point(on(&rig, 103, 0.2, 200.0));
    rig.let_go(Button::Left);
    assert_eq!(nested(&rig), [(&[104][..], spot(3, 103))]);
    // Without anything in the hand none opens.
    rig.app.open.clear();
    rig.point(on(&rig, 3, 0.5, 200.0));
    wait(&mut rig, 9);
    assert_eq!(turns(&rig), 1);
}

#[test]
fn escape_and_a_drop_elsewhere_move_nothing() {
    let mut rig = open(app());
    let from = on(&rig, 104, 0.5, 200.0);
    let to = on(&rig, 1, 0.5, 200.0);
    rig.hold(from, Button::Left);
    rig.point(to);
    rig.named(Named::Escape);
    rig.let_go(Button::Left);
    rig.hold(from, Button::Left);
    rig.point(to);
    rig.send(Input::Window(window::Event::Unfocused));
    rig.let_go(Button::Left);
    drag(&mut rig, 104, Point::new(200.0, -20.0));
    assert!(nested(&rig).is_empty(), "{:?}", nested(&rig));
    // The next one counts again.
    drag(&mut rig, 104, to);
    assert_eq!(nested(&rig).len(), 1);
}

#[test]
fn a_finger_that_rests_takes_a_row_into_a_folder() {
    let mut rig = open(app());
    let id = touch::Finger(1);
    let from = on(&rig, 104, 0.5, 200.0);
    let to = on(&rig, 3, 0.5, 60.0);
    let press = |position| Input::Touch(touch::Event::FingerPressed { id, position });
    let go = |position| Input::Touch(touch::Event::FingerMoved { id, position });
    let lift = |position| Input::Touch(touch::Event::FingerLifted { id, position });
    // One that moves at once scrolls.
    rig.send(press(from));
    rig.send(go(to));
    rig.send(lift(to));
    assert!(nested(&rig).is_empty());
    rig.send(press(from));
    wait(&mut rig, 6);
    rig.send(go(to));
    // It opens a folder, too.
    wait(&mut rig, 9);
    assert!(rig.app.open.contains(&3));
    rig.send(lift(to));
    assert_eq!(nested(&rig), [(&[104][..], spot(3, 0))]);
}

#[test]
fn the_keyboard_moves_rows_beside_into_and_out() {
    let mut rig = open(app());
    let alt = |rig: &mut Rig<App, Told>, key| rig.press(Key::Named(key), Modifiers::ALT);
    rig.named(Named::Tab);
    rig.app.chosen = Chosen::one(104);
    rig.frame();
    alt(&mut rig, Named::ArrowUp);
    assert_eq!(nested(&rig), [(&[104][..], spot(0, 3))]);
    alt(&mut rig, Named::ArrowDown);
    alt(&mut rig, Named::ArrowDown);
    assert_eq!(rig.app.rows[6..], [(4, 0), (104, 0)]);
    alt(&mut rig, Named::ArrowDown);
    assert_eq!(nested(&rig).len(), 3, "it is the last one");
    // Into the nearest folder above, which is empty, and out behind it again.
    alt(&mut rig, Named::ArrowRight);
    assert_eq!(rig.app.rows[6..], [(4, 0), (104, 1)]);
    assert!(rig.app.shown().contains(&104), "the folder is opened");
    alt(&mut rig, Named::ArrowLeft);
    assert_eq!(rig.app.rows[6..], [(4, 0), (104, 0)]);
    // What may not be is passed over.
    rig.app.closed_to = Some(4);
    rig.frame();
    alt(&mut rig, Named::ArrowRight);
    assert_eq!(rig.app.rows[4..7], [(3, 0), (103, 1), (104, 1)]);
    alt(&mut rig, Named::Home);
    assert_eq!(rig.app.rows[4..7], [(3, 0), (104, 1), (103, 1)]);
    alt(&mut rig, Named::End);
    assert_eq!(rig.app.rows[4..7], [(3, 0), (103, 1), (104, 1)]);
    assert_eq!(rig.app.chosen, Chosen::one(104));
    // Without Alt they lead as ever.
    rig.named(Named::ArrowLeft);
    assert_eq!(rig.app.chosen, Chosen::one(3));
}

#[test]
fn at_the_edge_it_scrolls() {
    let mut app = app();
    app.rows.extend((200..300).map(|key| (key, 0)));
    let mut rig = open(app);
    let from = on(&rig, 104, 0.5, 200.0);
    rig.hold(from, Button::Left);
    rig.point(Point::new(200.0, 236.0));
    wait(&mut rig, 60);
    let last = rig.app.scrolled.last().expect("told");
    assert!(last.offset > 500.0, "{last:?}");
    rig.let_go(Button::Left);
    let at = rig.app.rows.iter().position(|row| row.0 == 104);
    assert!(at.is_some_and(|at| at > 30), "{at:?}");
}

/// Far more than somebody does: rows are dragged about at random while folders open and close.
#[test]
fn no_drag_puts_a_row_into_itself_or_loses_one() {
    let mut seed = 11_u32;
    let mut random = |below: usize| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) as usize % below
    };
    let mut rig = open(app());
    let mut before: Vec<u32> = rig.app.rows.iter().map(|row| row.0).collect();
    before.sort_unstable();
    for _ in 0..250 {
        let shown = rig.app.shown();
        let from = shown[random(shown.len())];
        if random(3) == 0 {
            rig.app.chosen.toggle(shown[random(shown.len())]);
        }
        if random(4) == 0 {
            let key = shown[random(shown.len())];
            if !rig.app.open.remove(&key) {
                rig.app.open.insert(key);
            }
        }
        rig.frame();
        if !rig.app.shown().contains(&from) {
            continue;
        }
        rig.hold(on(&rig, from, 0.5, 200.0), Button::Left);
        let to = |random: &mut dyn FnMut(usize) -> usize| {
            Point::new(random(300) as f32, random(240) as f32)
        };
        rig.point(to(&mut random));
        wait(&mut rig, random(9));
        rig.point(to(&mut random));
        rig.let_go(Button::Left);
        let mut keys: Vec<u32> = rig.app.rows.iter().map(|row| row.0).collect();
        keys.sort_unstable();
        assert_eq!(keys, before);
        let mut most = 0;
        for (key, depth) in &rig.app.rows {
            assert!(*depth <= most, "{:?}", rig.app.rows);
            // Nothing is ever in what takes nothing.
            most = depth + usize::from(*key < 100);
        }
        assert_eq!(rig.app.rows[0].1, 0);
    }
    assert!(nested(&rig).len() > 60, "{} moved", nested(&rig).len());
}

#[test]
fn a_program_paints_the_row_that_something_goes_into() {
    let line = Colors::of(&Theme::Light).get(Role::Accent);
    let line = iced_core::Color::from(line).into_rgba8();
    let mut rig = open(App {
        quiet: true,
        ..app()
    });
    let count = |rig: &mut Rig<App, Told>, color: [u8; 4]| {
        let (_, dots) = rig.picture(&Theme::Light, 1.0);
        dots.chunks(4).filter(|dot| **dot == color).count()
    };
    let last = *rig.app.shown().last().expect("a row");
    let (from, into, beside) = (
        on(&rig, last, 0.5, 30.0),
        on(&rig, 1, 0.5, 30.0),
        on(&rig, 1, 0.1, 30.0),
    );
    rig.hold(from, Button::Left);
    rig.point(into);
    assert!(count(&mut rig, TARGET.into_rgba8()) > 1000, "the whole row");
    assert_eq!(count(&mut rig, line), 0, "no edge and no words");
    rig.point(beside);
    assert_eq!(count(&mut rig, TARGET.into_rgba8()), 0);
    assert!(count(&mut rig, line) > 0, "the line stays");
    rig.let_go(Button::Left);
}

/// The dots of a picture that are not there without the hand.
#[test]
fn a_line_shows_the_level_and_an_edge_the_folder() {
    let line = Colors::of(&Theme::Light).get(Role::Accent);
    let color = iced_core::Color::from(line).into_rgba8();
    let count = |rig: &mut Rig<App, Told>, x: std::ops::Range<usize>, y: std::ops::Range<usize>| {
        let (size, dots) = rig.picture(&Theme::Light, 1.0);
        let wide = size.width as usize;
        let is = |x: usize, y: usize| dots[(y * wide + x) * 4..][..4] == color;
        y.flat_map(|y| x.clone().map(move |x| (x, y)))
            .filter(|(x, y)| is(*x, *y))
            .count()
    };
    let mut app = app();
    app.rows.remove(3);
    let mut rig = open(app);
    rig.hold(on(&rig, 104, 0.5, 200.0), Button::Left);
    // The line of the second level begins at 24, below the third row.
    rig.point(on(&rig, 102, 0.9, 30.0));
    assert!(count(&mut rig, 30..290, 58..62) > 400);
    assert_eq!(count(&mut rig, 0..17, 55..65), 0);
    rig.point(on(&rig, 102, 0.9, 5.0));
    assert!(count(&mut rig, 4..17, 55..65) > 20);
    // The edge of a folder has nothing in its middle.
    rig.point(on(&rig, 1, 0.5, 200.0));
    assert!(count(&mut rig, 10..150, 0..2) > 200);
    assert_eq!(count(&mut rig, 80..150, 5..15), 0);
    // Where nothing would change nothing is shown.
    rig.point(on(&rig, 104, 0.4, 200.0));
    assert_eq!(count(&mut rig, 0..150, 0..240), 0);
}

#[test]
fn the_sign_names_the_folder_it_goes_into() {
    let mut rig = open(app());
    let told = crate::carry::told::<App, Told>;
    rig.hold(on(&rig, 104, 0.5, 200.0), Button::Left);
    rig.point(on(&rig, 1, 0.5, 100.0));
    let into = told(&mut rig).expect("a sign");
    assert!(into.ends_with(", Row 1"), "{into}");
    rig.point(on(&rig, 102, 0.9, 30.0));
    let between = told(&mut rig).expect("a sign");
    assert!(!between.contains(", "), "only its name: {between}");
}

#[test]
fn the_program_says_the_words_at_the_pointer() {
    let mut rig = open(app());
    let usual = {
        rig.hold(on(&rig, 104, 0.5, 200.0), Button::Left);
        rig.point(on(&rig, 1, 0.5, 100.0));
        rig.picture(&Theme::Light, 1.0)
    };
    rig.app.words = true;
    rig.frame();
    assert!(rig.picture(&Theme::Light, 1.0).1 != usual.1, "other words");
}

#[test]
fn it_stays_and_scrolls_and_has_heights_as_a_list() {
    let mut app = app();
    app.rows.extend((200..300).map(|key| (key, 0)));
    app.stays = true;
    let mut rig = open(app);
    assert_eq!(rig.app.scrolled.last().map(|now| now.offset), Some(0.0));
    rig.app.chosen = Chosen::one(290);
    rig.frame();
    assert_eq!(rig.app.scrolled.last().map(|now| now.offset), Some(0.0));
    rig.app.stays = false;
    rig.app.chosen = Chosen::one(291);
    rig.frame();
    assert!(
        rig.app
            .scrolled
            .last()
            .is_some_and(|now| now.offset > 1_000.0)
    );

    let mut rig = open(super::moving::app());
    rig.app.tall = count_tall(rig.app.shown().iter().map(|key| *key == 2));
    rig.app.edge = true;
    rig.frame();
    // 2 is as high as two others, and takes a click only at its right.
    rig.click(Point::new(200.0, 2.5 * ROW));
    assert_eq!(rig.app.chosen, Chosen::one(2));
    rig.click(Point::new(200.0, 3.5 * ROW));
    assert_eq!(rig.app.chosen, Chosen::one(102));
    rig.click(Point::new(100.0, 2.5 * ROW));
    assert_eq!(rig.app.chosen, Chosen::one(102));
    // The middle of a high one is where something goes into it.
    rig.hold(Point::new(200.0, 6.5 * ROW), Button::Left);
    rig.point(Point::new(200.0, 2.0 * ROW));
    rig.let_go(Button::Left);
    assert_eq!(nested(&rig), [(&[104][..], spot(2, 0))]);
}

mod draft {
    use super::*;

    fn typing(at: usize, depth: usize) -> Rig<App, Told> {
        let mut rig = open(app());
        rig.named(Named::Tab);
        rig.app.draft = Some((at, depth, String::new()));
        rig.frame();
        rig.frame();
        rig
    }

    #[test]
    fn it_stands_at_its_place_and_gets_what_is_typed() {
        let mut rig = typing(1, 1);
        rig.write("New");
        assert_eq!(rig.app.draft, Some((1, 1, "New".into())));
        // All others stand one further down, and are what they were.
        assert_eq!((rig.find("Row 1").y / ROW).floor(), 0.0);
        assert_eq!((rig.find("Row 2").y / ROW).floor(), 2.0);
        rig.named(Named::Enter);
        let typed = ["N", "Ne", "New"].map(|text| Naming::Typed(text.into()));
        assert_eq!(rig.app.said[..3], typed);
        assert_eq!(rig.app.said[3..], [Naming::Take]);
        // The tree has the keyboard again.
        rig.named(Named::ArrowDown);
        assert_eq!(rig.app.chosen, Chosen::one(2));
    }

    #[test]
    fn escape_drops_it_and_a_press_elsewhere_leaves_it() {
        let mut rig = typing(8, 0);
        rig.named(Named::Escape);
        assert_eq!(rig.app.said, [Naming::Drop]);
        assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
        let mut rig = typing(3, 2);
        // Row 101 stands below it.
        rig.click(Point::new(200.0, 4.5 * ROW));
        assert_eq!(rig.app.said, [Naming::Left]);
        assert_eq!(rig.app.chosen, Chosen::one(101));
        // The program kept it, so it has the keyboard again.
        rig.write("a");
        assert_eq!(rig.app.said[1..], [Naming::Typed("a".into())]);
    }

    #[test]
    fn it_is_brought_into_sight_and_tells_when_it_goes() {
        let mut app = app();
        app.rows.extend((200..300).map(|key| (key, 0)));
        let mut rig = open(app);
        rig.app.draft = Some((60, 0, "Far".into()));
        rig.frame();
        rig.frame();
        assert!(rig.texts().iter().any(|(text, _)| text == "Row 252"));
        assert!(rig.app.said.is_empty(), "{:?}", rig.app.said);
        rig.wheel(Point::new(100.0, 100.0), 99.0);
        rig.frame();
        assert_eq!(rig.app.said, [Naming::Gone]);
        // What is built is counted without it.
        rig.wheel(Point::new(100.0, 100.0), -999.0);
        rig.frame();
        let sight = rig.app.sights.last().expect("told");
        assert_eq!(sight.rows.end, rig.app.shown().len());
    }

    #[test]
    fn nothing_chooses_it_and_the_arrows_pass_over_it() {
        let mut rig = typing(1, 1);
        rig.app.wrong = Some("There is one of this name.");
        rig.frame();
        // Beside its field, which begins at 40.
        rig.click(Point::new(10.0, 1.5 * ROW));
        assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
        // Without the field in sight the keys are for the tree.
        let shown = rig.app.shown();
        let keys = Keys::from(&shown[..]);
        assert_eq!(keys.find(&2), Some(1));
        drop(keys);
        let mut app = super::app();
        app.rows.extend((200..300).map(|key| (key, 0)));
        app.stays = true;
        app.draft = Some((1, 1, String::new()));
        let mut rig = open(app);
        rig.wheel(Point::new(100.0, 100.0), -999.0);
        rig.click(Point::new(200.0, 230.0));
        rig.app.chosen = Chosen::one(1);
        rig.frame();
        rig.named(Named::ArrowDown);
        assert_eq!(rig.app.chosen, Chosen::one(2));
        rig.app.chosen = Chosen::one(1);
        rig.frame();
        rig.named(Named::ArrowRight);
        assert_eq!(rig.app.chosen, Chosen::one(2));
        rig.named(Named::ArrowUp);
        assert_eq!(rig.app.chosen, Chosen::one(1));
    }

    #[test]
    fn a_reader_hears_the_row_the_field_and_what_is_wrong() {
        let mut rig = typing(1, 1);
        rig.app.wrong = Some("There is one of this name.");
        rig.frame();
        let nodes = rig.result(access::tree()).expect("a tree");
        let own: Vec<_> = nodes
            .iter()
            .filter(|node| node.info.label == "New folder")
            .collect();
        let [row, field] = own[..] else {
            panic!("{own:?}");
        };
        assert_eq!(row.info.role, access::Role::Row);
        assert_eq!(row.info.state.level, Some(2));
        assert_eq!(row.info.state.position, Some((2, 8)));
        assert_eq!(field.info.role, access::Role::Field);
        assert!(field.info.state.invalid);
        let about = field.info.description.as_deref();
        assert_eq!(about, Some("There is one of this name."));
        // One thing alone has the keyboard.
        assert_eq!(nodes.iter().filter(|node| node.focused).count(), 1);
        assert!(field.focused);
    }

    #[test]
    fn rows_are_moved_while_it_is_there() {
        // It stands before 102 in 2, and is no place of its own.
        let mut rig = typing(2, 2);
        let from = Point::new(200.0, 6.5 * ROW);
        rig.hold(from, Button::Left);
        rig.point(Point::new(200.0, 2.5 * ROW));
        rig.let_go(Button::Left);
        assert_eq!(nested(&rig), [(&[104][..], spot(2, 102))]);
    }
}

#[test]
fn a_new_row_has_no_edge_of_the_program() {
    let rows = app().rows.len();
    let mut rig = open(App {
        edge: true,
        ..app()
    });
    let shown = rig.app.shown().len();
    assert!(shown < rows + 1);
    rig.app.draft = Some((shown, 0, String::new()));
    rig.carry_out(Vec::new());
    // The program would be asked for a row that it does not have.
    rig.point(Point::new(60.0, ROW * (shown as f32 + 0.5)));
    rig.click(Point::new(60.0, ROW * (shown as f32 + 0.5)));
}

#[test]
fn what_the_program_says_of_a_row_keeps_its_number_below_a_new_one() {
    type Heard = (Chosen<u32>, Vec<Event<u32>>);
    fn view(app: &Heard) -> Element<'_, Option<Event<u32>>> {
        let keys = Keys::new(100, |row| 10 * (row as u32 + 1));
        let keys = keys.found_by(|key| (*key as usize / 10).checked_sub(1));
        let level = |_| Level {
            depth: 0,
            open: None,
        };
        let name = |row: usize| row.to_string();
        let row = move |row| text(name(row)).into();
        let swipe = |row: usize, _| {
            let swipe = || crate::list::Swipe::new(crate::icon::Icon::Delete, "Away");
            (row == 1).then(swipe)
        };
        let field = Rename::new((), "New", "", |_| None);
        let tree = Tree::new("Places", keys, &app.0, level, name, row)
            .look(look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0))
            .on_event(Some)
            .swipes(swipe)
            .stays()
            .draft(Some(Draft::new(1, 0, field)));
        Window::new(tree).into()
    }
    let update = |app: &mut Heard, event: Option<Event<u32>>| {
        app.1.extend(event);
        Task::none()
    };
    let app = (Chosen::one(20), Vec::new());
    let mut rig = Rig::new(app, view, update, (300.0, 200.0));
    // 20 stands third, below the field.
    for (y, x) in [(2.5, 100.0), (3.5, 100.0)] {
        let id = touch::Finger(1);
        let at = |x| Point::new(x, y * ROW);
        let down = touch::Event::FingerPressed {
            id,
            position: at(280.0),
        };
        rig.send(Input::Touch(down));
        let position = at(x);
        rig.send(Input::Touch(touch::Event::FingerMoved { id, position }));
        rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
    }
    let side = crate::list::Side::Left;
    assert_eq!(rig.app.1, [Event::Swiped { key: 20, side }]);
    rig.app.1.clear();
    // While the field is in sight it keeps the keyboard.
    rig.wheel(Point::new(100.0, 100.0), -999.0);
    rig.click(Point::new(200.0, 130.0));
    rig.app.0 = Chosen::one(20);
    rig.frame();
    rig.app.1.clear();
    rig.named(Named::ArrowDown);
    let is_next = matches!(rig.app.1[..], [Event::Go { key: 30, .. }]);
    assert!(is_next, "{:?}", rig.app.1);
}

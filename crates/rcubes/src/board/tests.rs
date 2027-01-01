use std::time::{Duration, Instant};

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::mouse::{Button, Interaction};
use iced_core::touch::{self, Finger};
use iced_core::{Event as Input, Point, Rectangle, Size, Theme, Vector};
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::change::Magnets;
use super::{
    Board, Change, Deed, Drawn, Event, Fill, Grip, Item, Plan, Shape, View, around, board,
};
use crate::access::{self, Role};
use crate::focus::Window;

type Sent = Event<usize>;

struct App {
    items: Vec<(Rectangle, Shape)>,
    chosen: Vec<usize>,
    view: View,
    grid: f32,
    overview: bool,
    /// Nothing goes left of this line.
    wall: Option<f32>,
    opened: Vec<Option<usize>>,
    menus: Vec<(Option<usize>, Point)>,
    changes: Vec<Change<usize>>,
    views: usize,
    drawn: Vec<Drawn>,
    removed: usize,
    lines: Vec<Vec<Point>>,
    pen: bool,
}

fn at(x: f32, y: f32) -> Point {
    Point::new(x, y)
}

fn place(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle::new(at(x, y), Size::new(width, height))
}

/// Three items: two beside each other and one below the first. The board is 600 by 400 and shows
/// its items where the numbers say.
fn app() -> App {
    let items = [
        place(100.0, 100.0, 100.0, 60.0),
        place(300.0, 100.0, 100.0, 60.0),
        place(100.0, 250.0, 100.0, 60.0),
    ];
    App {
        items: items.map(|place| (place, Shape::Box)).to_vec(),
        chosen: Vec::new(),
        view: View::At {
            middle: at(300.0, 200.0),
            zoom: 1.0,
        },
        grid: 0.0,
        overview: false,
        wall: None,
        opened: Vec::new(),
        menus: Vec::new(),
        changes: Vec::new(),
        views: 0,
        drawn: Vec::new(),
        removed: 0,
        lines: Vec::new(),
        pen: false,
    }
}

const NAMES: [&str; 3] = ["Well", "Shed", "Compost"];

fn view(app: &App) -> Element<'_, Sent> {
    let items = app.items.iter().enumerate().map(|(key, (place, shape))| {
        let name = NAMES.get(key).copied().unwrap_or("Plant");
        Item::new(key, name, *place).shape(*shape)
    });
    let mut board: Board<'_, usize, Sent> = board("Garden", app.view, items)
        .chosen(app.chosen.iter().copied())
        .grid(app.grid, true)
        .on_event(|event| event);
    if app.overview {
        board = board.overview("Overview");
    }
    if let Some(wall) = app.wall {
        board = board.rule(move |change| {
            let is_free = change.items.iter().all(|one| one.place.x >= wall);
            is_free.then_some(change)
        });
    }
    Window::new(board).into()
}

type Tested = Rig<App, Sent>;

fn rig(app: App) -> Tested {
    let update = |app: &mut App, event: Sent| {
        match event {
            Event::View(view) => (app.view, app.views) = (view, app.views + 1),
            Event::Choose(chosen) => app.chosen = chosen,
            Event::Change(change) => {
                for one in &change.items {
                    app.items[one.item].0 = one.place;
                }
                app.changes.push(change);
            }
            Event::Open { item, .. } => app.opened.push(item),
            Event::Menu { item, place, .. } => app.menus.push((item, place)),
            Event::Draw(drawn) => app.drawn.push(drawn),
            Event::Remove => app.removed += 1,
        }
        Task::none()
    };
    Rig::new(app, view, update, (600.0, 400.0))
}

fn pull(rig: &mut Tested, from: Point, to: Point) {
    rig.hold(from, Button::Left);
    rig.point(from + (to - from) * 0.5);
    rig.point(to);
}

fn drag(rig: &mut Tested, from: Point, to: Point) {
    pull(rig, from, to);
    rig.let_go(Button::Left);
}

fn corner(rig: &Tested, item: usize) -> (f32, f32) {
    let place = rig.app.items[item].0;
    (place.x, place.y)
}

fn hold_keys(rig: &mut Tested, modifiers: Modifiers) {
    rig.send(Input::Keyboard(keyboard::Event::ModifiersChanged(
        modifiers,
    )));
}

fn seen(view: View) -> (Point, f32) {
    match view {
        View::At { middle, zoom } => (middle, zoom),
        View::Fit(_) | View::Top { .. } => panic!("not answered"),
    }
}

fn picture(rig: &mut Tested) -> Vec<u8> {
    rig.picture(&Theme::Light, 1.0).1
}

#[test]
fn an_item_goes_with_the_mouse() {
    let mut rig = rig(app());
    let before = picture(&mut rig);
    pull(&mut rig, at(150.0, 130.0), at(187.0, 173.0));
    // It is seen there, and nothing is sent yet.
    assert!(rig.app.changes.is_empty());
    assert_ne!(picture(&mut rig), before);
    assert_eq!(rig.interaction(), Interaction::Grabbing);
    rig.let_go(Button::Left);
    assert_eq!(corner(&rig, 0), (137.0, 143.0));
    assert_eq!(rig.app.chosen, [0]);
    assert_eq!(rig.app.changes[0].deed, Deed::Move);
    assert_eq!(rig.restless(), None);
}

#[test]
fn escape_puts_back_what_is_held() {
    let mut rig = rig(app());
    rig.click(at(350.0, 130.0));
    let before = picture(&mut rig);
    pull(&mut rig, at(350.0, 130.0), at(450.0, 230.0));
    rig.named(Named::Escape);
    assert_eq!(picture(&mut rig), before);
    rig.let_go(Button::Left);
    assert!(rig.app.changes.is_empty());
    // The frame gives back what was chosen before.
    pull(&mut rig, at(20.0, 20.0), at(210.0, 330.0));
    assert_eq!(rig.app.chosen, [0, 2]);
    rig.named(Named::Escape);
    assert_eq!(rig.app.chosen, [1]);
}

#[test]
fn a_click_chooses_and_a_frame_chooses_several() {
    let mut rig = rig(app());
    rig.click(at(150.0, 130.0));
    assert_eq!(rig.app.chosen, [0]);
    hold_keys(&mut rig, Modifiers::COMMAND);
    rig.click(at(350.0, 130.0));
    assert_eq!(rig.app.chosen, [0, 1]);
    rig.click(at(150.0, 130.0));
    assert_eq!(rig.app.chosen, [1]);
    // With the key a frame adds.
    drag(&mut rig, at(20.0, 20.0), at(120.0, 120.0));
    assert_eq!(rig.app.chosen, [0, 1]);
    hold_keys(&mut rig, Modifiers::empty());
    drag(&mut rig, at(150.0, 130.0), at(160.0, 150.0));
    assert_eq!(
        (corner(&rig, 0), corner(&rig, 1)),
        ((110.0, 120.0), (310.0, 120.0))
    );
    rig.click(at(500.0, 350.0));
    assert!(rig.app.chosen.is_empty());
}

#[test]
fn only_the_form_of_an_item_is_hit() {
    let mut app = app();
    app.items[0].1 = Shape::Diamond;
    app.items[1].1 = Shape::Round;
    let mut rig = rig(app);
    for corner in [at(104.0, 104.0), at(304.0, 104.0)] {
        rig.click(corner);
        assert!(rig.app.chosen.is_empty());
    }
    rig.click(at(150.0, 130.0));
    assert_eq!(rig.app.chosen, [0]);
    rig.click(at(350.0, 130.0));
    assert_eq!(rig.app.chosen, [1]);
}

#[test]
fn a_grip_changes_the_size() {
    let mut rig = rig(app());
    rig.click(at(150.0, 130.0));
    rig.point(at(200.0, 160.0));
    assert_eq!(rig.interaction(), Interaction::ResizingDiagonallyDown);
    drag(&mut rig, at(200.0, 160.0), at(237.0, 203.0));
    assert_eq!(rig.app.items[0].0, place(100.0, 100.0, 137.0, 103.0));
    assert_eq!(rig.app.changes[0].deed, Deed::Size(Grip::LowerRight));
    // From the left the right edge stays, and it never turns over.
    drag(&mut rig, at(100.0, 151.0), at(500.0, 151.0));
    assert_eq!(rig.app.items[0].0, place(221.0, 100.0, 16.0, 103.0));
}

#[test]
fn neighbours_and_the_grid_pull_but_not_with_alt() {
    let mut rig = rig(app());
    // 4 points beside the line of the second one.
    drag(&mut rig, at(150.0, 280.0), at(346.0, 290.0));
    assert_eq!(corner(&rig, 2), (300.0, 260.0));
    hold_keys(&mut rig, Modifiers::ALT);
    drag(&mut rig, at(350.0, 290.0), at(353.0, 300.0));
    assert_eq!(corner(&rig, 2), (303.0, 270.0));
    hold_keys(&mut rig, Modifiers::empty());
    rig.app.grid = 25.0;
    rig.frame();
    drag(&mut rig, at(353.0, 300.0), at(233.0, 301.0));
    assert_eq!(corner(&rig, 2), (175.0, 275.0));
}

#[test]
fn a_line_shows_what_pulls() {
    let others = [place(300.0, 100.0, 100.0, 60.0)];
    let magnets = Magnets {
        others: &others,
        grid: 0.0,
        reach: 6.0,
        off: false,
    };
    let guides = magnets.guides(place(300.0, 200.0, 40.0, 10.0));
    assert_eq!(guides.len(), 1);
    assert!(guides[0].is_upright);
    assert_eq!(
        (guides[0].at, guides[0].from, guides[0].to),
        (300.0, 100.0, 210.0)
    );
    assert!(magnets.guides(place(310.0, 200.0, 30.0, 10.0)).is_empty());
}

#[test]
fn the_program_says_what_is_allowed() {
    let mut app = app();
    app.wall = Some(50.0);
    let mut rig = rig(app);
    let from = at(150.0, 130.0);
    pull(&mut rig, from, at(60.0, 130.0));
    assert_eq!(rig.interaction(), Interaction::NotAllowed);
    rig.let_go(Button::Left);
    assert!(rig.app.changes.is_empty());
    assert_eq!(corner(&rig, 0), (100.0, 100.0));
}

#[test]
fn the_wheel_moves_the_board_and_comes_closer() {
    let mut rig = rig(app());
    rig.wheel(at(300.0, 200.0), -1.0);
    assert_eq!(seen(rig.app.view), (at(300.0, 260.0), 1.0));
    rig.wheel(at(300.0, 200.0), 1.0);
    hold_keys(&mut rig, Modifiers::SHIFT);
    rig.wheel(at(300.0, 200.0), -1.0);
    assert_eq!(seen(rig.app.view), (at(360.0, 200.0), 1.0));
    rig.wheel(at(300.0, 200.0), 1.0);
    // What is below the pointer stays there.
    hold_keys(&mut rig, Modifiers::COMMAND);
    rig.wheel(at(100.0, 100.0), 1.0);
    let (middle, zoom) = seen(rig.app.view);
    assert!((zoom - 1.25).abs() < 1e-4);
    assert!(middle.distance(at(260.0, 180.0)) < 0.01, "{middle:?}");
    rig.wheel(at(100.0, 100.0), 50.0);
    assert_eq!(seen(rig.app.view).1, 4.0);
    rig.wheel(at(100.0, 100.0), -50.0);
    assert_eq!(seen(rig.app.view).1, 0.1);
    assert_eq!(rig.restless(), None);
}

#[test]
fn the_middle_button_moves_the_board() {
    let mut rig = rig(app());
    rig.hold(at(150.0, 130.0), Button::Middle);
    rig.point(at(190.0, 100.0));
    assert_eq!(seen(rig.app.view).0, at(260.0, 230.0));
    rig.let_go(Button::Middle);
    assert!(rig.app.chosen.is_empty());
}

#[test]
fn nobody_gets_lost() {
    let mut rig = rig(app());
    for _ in 0..200 {
        rig.wheel(at(300.0, 200.0), -1.0);
    }
    // 48 points of the lowest item are still to be seen.
    assert_eq!(seen(rig.app.view).0.y, 310.0 + 200.0 - 48.0);
    let views = rig.app.views;
    rig.wheel(at(300.0, 200.0), -1.0);
    assert_eq!(rig.app.views, views, "nothing new to tell");
}

#[test]
fn a_wish_is_answered_once() {
    let mut app = app();
    app.view = View::Fit(place(0.0, 0.0, 1056.0, 100.0));
    let mut rig = rig(app);
    rig.frame();
    assert_eq!(
        rig.app.view,
        View::At {
            middle: at(528.0, 50.0),
            zoom: 0.5
        }
    );
    assert_eq!(rig.app.views, 1);
    assert_eq!(rig.restless(), None);
    // Something small is not blown up, and what goes too far is put right.
    rig.app.view = View::Fit(place(100.0, 100.0, 10.0, 10.0));
    rig.frame();
    assert_eq!(seen(rig.app.view), (at(105.0, 105.0), 1.0));
    rig.app.view = rig.app.view.at_zoom(77.0);
    rig.frame();
    assert_eq!(seen(rig.app.view).1, 4.0);
    assert_eq!(rig.app.views, 3);
    let all = rig.app.items.iter().map(|(place, _)| *place);
    assert_eq!(around(all), Some(place(100.0, 100.0, 300.0, 210.0)));
}

#[test]
fn what_is_shown_as_a_whole_stays_so_in_another_window() {
    let mut app = app();
    app.view = View::Fit(place(0.0, 0.0, 1056.0, 100.0));
    let mut rig = rig(app);
    rig.frame();
    rig.resize((336.0, 400.0));
    rig.frame();
    assert_eq!(seen(rig.app.view), (at(528.0, 50.0), 0.25));
    // Not any more when somebody went elsewhere.
    rig.wheel(at(100.0, 100.0), -1.0);
    rig.resize((600.0, 400.0));
    rig.frame();
    assert_eq!(seen(rig.app.view).1, 0.25);
    assert_eq!(rig.restless(), None);
}

#[test]
fn a_name_never_breaks_inside_a_word() {
    let mut app = app();
    app.items[0].0 = place(100.0, 100.0, 60.0, 90.0);
    app.items[2] = (place(100.0, 220.0, 80.0, 120.0), Shape::Diamond);
    let mut rig = rig(app);
    assert_eq!(rig.misfits(&Theme::Light), Vec::<String>::new());
}

#[test]
fn a_double_click_opens_and_a_right_click_asks() {
    let mut rig = rig(app());
    rig.click(at(150.0, 130.0));
    rig.click(at(150.0, 130.0));
    rig.click(at(500.0, 350.0));
    rig.click(at(500.0, 350.0));
    assert_eq!(rig.app.opened, [Some(0), None]);
    rig.hold(at(350.0, 130.0), Button::Right);
    rig.let_go(Button::Right);
    assert_eq!(rig.app.menus, [(Some(1), at(350.0, 130.0))]);
    assert_eq!(rig.app.chosen, [1]);
}

#[test]
fn at_the_side_the_board_goes_on() {
    let mut rig = rig(app());
    pull(&mut rig, at(350.0, 130.0), at(598.0, 200.0));
    let (before, _) = seen(rig.app.view);
    for _ in 0..10 {
        crate::clock::pass(Duration::from_millis(20));
        rig.now += Duration::from_millis(20);
        rig.frame();
    }
    let (after, _) = seen(rig.app.view);
    assert!(after.x > before.x + 20.0, "{before:?} {after:?}");
    rig.let_go(Button::Left);
    // The item is still below the pointer.
    let plan = Plan {
        size: Size::new(600.0, 400.0),
        middle: seen(rig.app.view).0,
        zoom: 1.0,
    };
    let there = plan.point(at(corner(&rig, 1).0 + 50.0, 0.0)).x;
    assert!((there - 598.0).abs() < 1.0, "{there}");
}

fn finger(rig: &mut Tested, id: u64, to: Point, down: Option<bool>) {
    let (id, position) = (Finger(id), to);
    rig.send(Input::Touch(match down {
        Some(true) => touch::Event::FingerPressed { id, position },
        Some(false) => touch::Event::FingerLifted { id, position },
        None => touch::Event::FingerMoved { id, position },
    }));
}

#[test]
fn a_finger_moves_the_board_and_what_is_chosen() {
    let mut rig = rig(app());
    finger(&mut rig, 1, at(150.0, 130.0), Some(true));
    finger(&mut rig, 1, at(180.0, 130.0), None);
    finger(&mut rig, 1, at(180.0, 130.0), Some(false));
    assert_eq!(seen(rig.app.view).0, at(270.0, 200.0));
    assert!(rig.app.chosen.is_empty() && rig.app.changes.is_empty());
    // A tap chooses, and then it goes along.
    finger(&mut rig, 1, at(180.0, 130.0), Some(true));
    finger(&mut rig, 1, at(180.0, 130.0), Some(false));
    assert_eq!(rig.app.chosen, [0]);
    crate::clock::pass(Duration::from_secs(1));
    finger(&mut rig, 1, at(180.0, 130.0), Some(true));
    finger(&mut rig, 1, at(220.0, 153.0), None);
    finger(&mut rig, 1, at(220.0, 153.0), Some(false));
    assert_eq!(corner(&rig, 0), (140.0, 123.0));
}

#[test]
fn two_fingers_come_closer() {
    let mut rig = rig(app());
    finger(&mut rig, 1, at(250.0, 200.0), Some(true));
    finger(&mut rig, 2, at(350.0, 200.0), Some(true));
    finger(&mut rig, 1, at(200.0, 200.0), None);
    finger(&mut rig, 2, at(400.0, 200.0), None);
    let (middle, zoom) = seen(rig.app.view);
    assert!((zoom - 2.0).abs() < 1e-3, "{zoom}");
    assert!(middle.distance(at(300.0, 200.0)) < 0.1, "{middle:?}");
    finger(&mut rig, 1, at(200.0, 200.0), Some(false));
    finger(&mut rig, 2, at(500.0, 200.0), None);
    finger(&mut rig, 2, at(500.0, 200.0), Some(false));
    assert_eq!(
        seen(rig.app.view),
        (middle, zoom),
        "one finger is left over"
    );
}

fn told(rig: &mut Tested) -> Option<String> {
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let mut nodes = nodes.into_iter().filter(|node| node.focused);
    nodes.next().map(|node| node.info.label)
}

#[test]
fn everything_goes_with_the_keys() {
    let mut rig = rig(app());
    rig.named(Named::Tab);
    assert_eq!(told(&mut rig).as_deref(), Some("Well"));
    rig.named(Named::ArrowRight);
    assert_eq!(
        rig.app.chosen,
        [0],
        "the first one only shows where the keys are"
    );
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.chosen, [1]);
    rig.named(Named::ArrowLeft);
    rig.press(Key::Named(Named::ArrowDown), Modifiers::SHIFT);
    assert_eq!(rig.app.chosen, [0, 2]);
    assert_eq!(told(&mut rig).as_deref(), Some("Compost"));
    rig.press(Key::Named(Named::ArrowRight), Modifiers::ALT);
    assert_eq!(
        (corner(&rig, 0), corner(&rig, 2)),
        ((110.0, 100.0), (110.0, 250.0))
    );
    let larger = Modifiers::ALT | Modifiers::SHIFT;
    rig.press(Key::Named(Named::ArrowDown), larger);
    assert_eq!(rig.app.items[2].0, place(110.0, 250.0, 100.0, 70.0));
    rig.named(Named::Space);
    assert_eq!(rig.app.chosen, [0]);
    rig.named(Named::Enter);
    assert_eq!(rig.app.opened, [Some(2)]);
    rig.press(Key::Named(Named::F10), Modifiers::SHIFT);
    assert_eq!(rig.app.menus, [(Some(2), at(110.0, 320.0))]);
    rig.press(Key::Character("a".into()), Modifiers::COMMAND);
    assert_eq!(rig.app.chosen, [0, 1, 2]);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::COMMAND);
    assert_eq!(seen(rig.app.view).0.x, 390.0);
    for (letter, zoom) in [("+", 1.25), ("0", 1.0), ("-", 0.8), ("1", 1.0), ("2", 1.0)] {
        rig.press(Key::Character(letter.into()), Modifiers::empty());
        assert!((seen(rig.app.view).1 - zoom).abs() < 1e-4, "{letter}");
    }
    assert_eq!(seen(rig.app.view).0, at(255.0, 210.0), "all of them");
    // Escape means nothing here, so a dialog around it closes.
    let messages = rig.app.changes.len();
    rig.named(Named::Escape);
    assert_eq!(rig.app.changes.len(), messages);
}

#[test]
fn an_arrow_brings_the_item_into_sight() {
    let mut app = app();
    app.items
        .push((place(2000.0, 130.0, 100.0, 60.0), Shape::Box));
    let mut rig = rig(app);
    rig.click(at(350.0, 130.0));
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.chosen, [3]);
    let (middle, _) = seen(rig.app.view);
    assert_eq!(middle.x + 300.0, 2100.0 + 36.0);
}

#[test]
fn the_overview_leads_there() {
    let mut app = app();
    app.overview = true;
    app.items
        .push((place(3000.0, 2000.0, 100.0, 60.0), Shape::Box));
    let mut rig = rig(app);
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let map = nodes.iter().find(|node| node.info.label == "Overview");
    let map = map.expect("the overview").bounds;
    assert_eq!(map.x + map.width, 588.0);
    let low = map.position() + Vector::new(map.width - 8.0, map.height - 6.0);
    let before = picture(&mut rig);
    rig.hold(low, Button::Left);
    let (middle, _) = seen(rig.app.view);
    assert!(middle.x > 2500.0 && middle.y > 1700.0, "{middle:?}");
    rig.point(map.center());
    let (back, _) = seen(rig.app.view);
    assert!(back.x < 2000.0, "{back:?}");
    rig.named(Named::Escape);
    assert_eq!(seen(rig.app.view).0, at(300.0, 200.0));
    assert_eq!(picture(&mut rig), before);
    assert!(rig.app.chosen.is_empty());
    // With all in sight it would only be in the way.
    rig.app.items.pop();
    rig.frame();
    let nodes = rig.result(access::tree()).unwrap_or_default();
    assert!(nodes.iter().all(|node| node.info.label != "Overview"));
}

#[test]
fn an_overview_of_many_items_looks_alike() {
    // Thousands of rows that are drawn one by one cost more than all the rest.
    let area = place(10.0, 20.0, 100.0, 60.0);
    // fixed-colour: only to tell them apart
    let [red, blue] =
        [[1.0, 0.0], [0.0, 1.0]].map(|[red, blue]| iced_core::Color::from_rgb(red, 0.0, blue));
    let spots = (0..5000).map(|_| (area, red)).chain([
        (place(20.0, 30.0, 4.0, 2.0), blue),
        (place(-50.0, -50.0, 1e9, 1.0), blue),
        (place(500.0, 500.0, 2.0, 2.0), blue),
    ]);
    let merged = super::paint::merged(area, spots);
    assert_eq!(merged.len(), 32);
    assert_eq!(merged[5], (place(10.0, 30.0, 10.0, 2.0), red));
    assert_eq!(merged[6], (place(20.0, 30.0, 4.0, 2.0), blue));
}

#[test]
fn a_name_above_lies_over_a_name_below() {
    // Two items at one place: only the upper one is seen, with its name.
    let look = |both: bool| {
        let mut app = app();
        app.items.truncate(2);
        app.items[1].0 = app.items[0].0.expand(8.0);
        if !both {
            app.items[0].0 = place(-5000.0, 0.0, 1.0, 1.0);
        }
        picture(&mut rig(app))
    };
    assert_eq!(look(true), look(false));
}

#[test]
fn odd_numbers_break_nothing() {
    let odd = [f32::NAN, f32::INFINITY, -5.0, 0.0, 1e8, 1e-8];
    let mut app = app();
    app.overview = true;
    for one in odd {
        for other in odd {
            app.items
                .push((place(one, other, one, other), Shape::Round));
            app.items
                .push((place(0.0, one, other, 5.0), Shape::Diamond));
        }
    }
    let mut rig = rig(app);
    let views = [
        View::Fit(place(f32::NAN, 0.0, 0.0, f32::INFINITY)),
        View::START.at_zoom(f32::NAN),
        View::START.at_zoom(0.0),
        View::At {
            middle: at(f32::NAN, f32::NEG_INFINITY),
            zoom: 1e30,
        },
        View::Fit(place(0.0, 0.0, 0.0, 0.0)),
    ];
    for view in views {
        for size in [(600.0, 400.0), (30.0, 10.0), (1.0, 1.0)] {
            rig.app.view = view;
            rig.resize(size);
            rig.frame();
            let _ = picture(&mut rig);
            let (middle, zoom) = seen(rig.app.view);
            assert!(middle.x.is_finite() && middle.y.is_finite() && zoom.is_finite());
            pull(
                &mut rig,
                at(size.0 / 2.0, size.1 / 2.0),
                at(size.0 * 0.9, 3.0),
            );
            let _ = picture(&mut rig);
            rig.named(Named::Escape);
            rig.let_go(Button::Left);
        }
    }
}

#[test]
fn it_is_told_with_its_places() {
    let mut rig = rig(app());
    let nodes = rig.result(access::tree()).unwrap_or_default();
    assert_eq!(nodes[0].info.role, Role::Grid);
    assert_eq!(nodes[0].info.state.value.as_deref(), Some("100 %"));
    let shed = &nodes[2];
    assert_eq!(shed.info.label, "Shed");
    assert_eq!(shed.info.state.value.as_deref(), Some("300, 100, 100 × 60"));
    assert_eq!(shed.info.state.position, Some((2, 3)));
    assert_eq!(shed.bounds, place(300.0, 100.0, 100.0, 60.0));
}

/// A board with a line, an arrow of three points and an empty box over a full one.
fn sketch(app: &App) -> Element<'_, Sent> {
    let lines = app.lines.iter().enumerate();
    let lines = lines.map(|(key, points)| {
        let shape = if key == 0 { Shape::Line } else { Shape::Arrow };
        Item::along(key, "Line", points.clone())
            .shape(shape)
            .line(3.0)
    });
    let boxes = [Fill::Full, Fill::Clear].into_iter().enumerate();
    let boxes = boxes.map(|(nth, fill)| {
        let by = 20.0 * nth as f32;
        let place = place(400.0 - by, 250.0 - by, 60.0 + 2.0 * by, 60.0 + 2.0 * by);
        Item::new(10 + nth, "7", place)
            .fill(fill)
            .line(4.0)
            .shows_name(fill == Fill::Full)
    });
    let mut board: Board<'_, usize, Sent> = board("Sketch", app.view, lines.chain(boxes))
        .chosen(app.chosen.iter().copied())
        .area(place(0.0, 0.0, 600.0, 400.0))
        .rulers(true)
        .tells_size(true)
        .on_event(|event| event);
    if app.pen {
        board = board.pen(|drawn| (!drawn.is_click()).then(|| Item::new(99, "", drawn.place())));
    }
    Window::new(board).into()
}

fn sketched() -> Tested {
    let mut app = app();
    app.items.clear();
    app.lines = vec![
        vec![at(100.0, 100.0), at(200.0, 180.0)],
        vec![at(300.0, 60.0), at(350.0, 160.0), at(450.0, 60.0)],
    ];
    let update = |app: &mut App, event: Sent| {
        match event {
            Event::View(view) => app.view = view,
            Event::Choose(chosen) => app.chosen = chosen,
            Event::Change(change) => {
                for one in change.items.iter().filter(|one| one.item < 10) {
                    app.lines[one.item].clone_from(&one.points);
                }
                app.changes.push(change);
            }
            Event::Draw(drawn) => app.drawn.push(drawn),
            Event::Remove => app.removed += 1,
            _ => {}
        }
        Task::none()
    };
    Rig::new(app, sketch, update, (600.0, 400.0))
}

#[test]
fn a_line_is_pressed_only_where_it_is() {
    let mut rig = sketched();
    rig.click(at(110.0, 170.0));
    assert!(
        rig.app.chosen.is_empty(),
        "within its area, but far from it"
    );
    rig.click(at(150.0, 143.0));
    assert_eq!(rig.app.chosen, [0]);
    rig.click(at(400.0, 112.0));
    assert_eq!(rig.app.chosen, [1]);
    // Through the empty box to the one below, and its edge is its own.
    rig.click(at(430.0, 280.0));
    assert_eq!(rig.app.chosen, [10]);
    rig.click(at(381.0, 280.0));
    assert_eq!(rig.app.chosen, [11]);
    // Now it can be held anywhere.
    crate::clock::pass(Duration::from_secs(1));
    drag(&mut rig, at(430.0, 280.0), at(441.0, 293.0));
    assert_eq!(rig.app.changes[0].items[0].item, 11);
}

#[test]
fn a_line_goes_with_all_its_points() {
    let mut rig = sketched();
    drag(&mut rig, at(400.0, 110.0), at(470.0, 157.0));
    let there = [at(370.0, 107.0), at(420.0, 207.0), at(520.0, 107.0)];
    assert_eq!(rig.app.lines[1], there);
    // A longer one has the grips of a box and is stretched.
    drag(&mut rig, at(520.0, 207.0), at(560.0, 257.0));
    let [first, middle, last] = rig.app.lines[1][..] else {
        panic!("three points");
    };
    assert_eq!((first, last.x, middle.y), (at(370.0, 107.0), 560.0, 257.0));
}

#[test]
fn a_line_is_taken_at_its_ends() {
    let mut rig = sketched();
    rig.click(at(150.0, 140.0));
    drag(&mut rig, at(200.0, 180.0), at(60.0, 47.0));
    assert_eq!(rig.app.lines[0], [at(100.0, 100.0), at(60.0, 47.0)]);
    assert_eq!(rig.app.changes[0].deed, Deed::Size(Grip::To));
    assert_eq!(
        rig.app.changes[0].items[0].place,
        place(60.0, 47.0, 40.0, 53.0)
    );
    // With Shift it is straight.
    hold_keys(&mut rig, Modifiers::SHIFT);
    hold_keys(&mut rig, Modifiers::empty());
    rig.hold(at(100.0, 100.0), Button::Left);
    hold_keys(&mut rig, Modifiers::SHIFT);
    rig.point(at(160.0, 50.0));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.lines[0], [at(160.0, 47.0), at(60.0, 47.0)]);
    hold_keys(&mut rig, Modifiers::empty());
    rig.press(
        Key::Named(Named::ArrowDown),
        Modifiers::ALT | Modifiers::SHIFT,
    );
    assert_eq!(rig.app.lines[0], [at(160.0, 47.0), at(60.0, 57.0)]);
}

#[test]
fn a_pen_draws_and_escape_drops_it() {
    let mut rig = sketched();
    rig.app.pen = true;
    rig.frame();
    let before = picture(&mut rig);
    rig.point(at(150.0, 140.0));
    assert_eq!(rig.interaction(), Interaction::Crosshair);
    pull(&mut rig, at(150.0, 140.0), at(250.0, 200.0));
    assert_ne!(picture(&mut rig), before);
    rig.named(Named::Escape);
    rig.let_go(Button::Left);
    assert!(rig.app.drawn.is_empty());
    drag(&mut rig, at(150.0, 140.0), at(250.0, 200.0));
    assert_eq!(rig.app.drawn[0].place(), place(150.0, 140.0, 100.0, 60.0));
    assert!(rig.app.chosen.is_empty() && rig.app.changes.is_empty());
    // A click is nothing here, because the program says so. By the keys it comes to the middle.
    rig.click(at(150.0, 140.0));
    assert_eq!(rig.app.drawn.len(), 1);
    rig.named(Named::Enter);
    assert_eq!(rig.app.drawn[1].place(), place(240.0, 160.0, 120.0, 80.0));
}

#[test]
fn what_is_drawn_can_be_even() {
    let mut drawn = Drawn::new(at(10.0, 10.0), true);
    assert!(drawn.is_click());
    drawn.points.push(at(-20.0, 30.0));
    assert_eq!(drawn.place(), place(-20.0, 10.0, 30.0, 30.0));
    let [_, end] = drawn.ends();
    assert!(end.distance(at(-15.0, 35.0)) < 0.01, "{end:?}");
    drawn.is_even = false;
    assert_eq!(drawn.place(), place(-20.0, 10.0, 30.0, 20.0));
}

#[test]
fn delete_asks_to_remove_what_is_chosen() {
    let mut rig = sketched();
    rig.named(Named::Tab);
    rig.named(Named::Delete);
    assert_eq!(rig.app.removed, 0);
    rig.click(at(150.0, 140.0));
    rig.named(Named::Delete);
    rig.named(Named::Backspace);
    assert_eq!(rig.app.removed, 2);
}

#[test]
fn the_rulers_follow_and_are_no_board() {
    let mut rig = sketched();
    let before = picture(&mut rig);
    rig.point(at(300.0, 200.0));
    assert_ne!(picture(&mut rig), before, "a mark for the pointer");
    drag(&mut rig, at(100.0, 10.0), at(590.0, 390.0));
    assert!(rig.app.chosen.is_empty());
    assert_eq!(rig.restless(), None);
    assert_eq!(rig.misfits(&Theme::Light), Vec::<String>::new());
}

#[test]
#[ignore = "a measurement"]
fn five_thousand_items() {
    let kinds = [
        ("nothing", Shape::Box, 0, 80.0),
        ("boxes", Shape::Box, 5000, 80.0),
        ("circles", Shape::Round, 5000, 80.0),
        ("diamonds", Shape::Diamond, 5000, 80.0),
        ("a heap of boxes", Shape::Box, 5000, 100.0),
    ];
    for (kind, shape, count, wide) in kinds {
        for zoom in [1.0, 0.4, 0.1] {
            let mut app = app();
            app.overview = true;
            let items = (0..count).map(|at| (at % 100, at / 100));
            let items = items.map(|(x, y)| place(x as f32 * 90.0, y as f32 * 70.0, wide, 60.0));
            app.items = items.map(|place| (place, shape)).collect();
            app.view = View::At {
                middle: at(4500.0, 1750.0),
                zoom,
            };
            let mut rig = rig(app);
            rig.resize((1600.0, 900.0));
            let _ = picture(&mut rig);
            let mut time = |what: &str, act: &mut dyn FnMut(&mut Tested)| {
                let from = Instant::now();
                act(&mut rig);
                let acted = from.elapsed();
                let _ = picture(&mut rig);
                let all = from.elapsed();
                println!("{kind} {zoom} {what}: {acted:.1?}, with picture {all:.1?}");
            };
            time("rests", &mut |_| {});
            time("wheel", &mut |rig| rig.wheel(at(700.0, 400.0), 1.0));
            time("drag", &mut |rig| {
                pull(rig, at(800.0, 450.0), at(830.0, 480.0))
            });
        }
    }
}

#[test]
fn odd_lines_break_nothing() {
    let mut rig = sketched();
    let odd = [f32::NAN, f32::INFINITY, 0.0, 1e8, -1e-8];
    rig.app.lines = vec![vec![], vec![at(5.0, 5.0)], vec![at(5.0, 5.0); 4]];
    for one in odd {
        let points = odd.map(|other| at(one, other)).to_vec();
        rig.app.lines.push(points);
        rig.app.lines.push(vec![at(100.0, 100.0), at(one, 200.0)]);
    }
    for chosen in 0..rig.app.lines.len().min(10) {
        rig.app.chosen = vec![chosen];
        rig.frame();
        let _ = picture(&mut rig);
        drag(&mut rig, at(100.0, 100.0), at(300.0, 333.0));
        rig.press(
            Key::Named(Named::ArrowDown),
            Modifiers::ALT | Modifiers::SHIFT,
        );
        let _ = picture(&mut rig);
    }
}

#[test]
fn the_comma_of_the_keypad_removes_nothing() {
    let mut rig = sketched();
    rig.named(Named::Tab);
    rig.click(at(150.0, 140.0));
    for event in crate::focus::keypad::num_lock(Named::Delete, ",") {
        rig.send(event);
    }
    assert_eq!(rig.app.removed, 0);
}

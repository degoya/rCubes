use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::touch::{Event as Touch, Finger};
use iced_core::widget::operation::focusable::focus;
use iced_core::{Event, Length, Point, Rectangle, Theme, mouse, window};
use iced_runtime::Task;
use iced_widget::{button, column, scrollable, space, text_input};
use rcubes_test::{Element, Rig};

use super::Grid;
use crate::access::{self, Node, Role};
use crate::dock::{Areas, Edge, GridEvent, Part, To};
use crate::focus::{Stop, Window};
use crate::tabs::Tab;

const MOVE: Modifiers = Modifiers::COMMAND.union(Modifiers::SHIFT);
/// What moves a page: through the grid, and in its row of tabs.
const KEYS: [(Named, Modifiers); 6] = [
    (Named::ArrowLeft, MOVE),
    (Named::ArrowRight, MOVE),
    (Named::ArrowUp, MOVE),
    (Named::ArrowDown, MOVE),
    (Named::ArrowLeft, Modifiers::COMMAND),
    (Named::ArrowRight, Modifiers::COMMAND),
];
/// Two areas of 396 beside each other, with a gap of 8.
const SIZE: (f32, f32) = (800.0, 408.0);

// fixed-colour: to find it in the picture
const MARKED: iced_core::Color = iced_core::Color::from_rgb(1.0, 0.0, 1.0);

struct App {
    areas: Areas<&'static str>,
    text: String,
    tabbed: bool,
    bare: bool,
    /// The place where a dragged page would go has a colour that nothing else has.
    marked: bool,
    pressed: Vec<&'static str>,
    log: Vec<GridEvent<&'static str>>,
    stored: usize,
}

#[derive(Debug, Clone)]
enum Message {
    Grid(GridEvent<&'static str>),
    Text(String),
    Press(&'static str),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Grid(event) => {
            app.stored += usize::from(app.areas.follow(&event));
            app.log.push(event);
        }
        Message::Text(text) => app.text = text,
        Message::Press(page) => app.pressed.push(page),
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let page = |page: &&'static str| {
        let page = *page;
        let words = format!("In {page}");
        let press = Some(Message::Press(page));
        let inside = button(iced_widget::text(words.clone())).on_press_maybe(press.clone());
        // no-label: only to see where the focus is
        let field = text_input("", &app.text).on_input(Message::Text);
        scrollable(column![
            Stop::button(inside, words, press),
            field.id(page),
            space().width(Length::Fill).height(900),
            iced_widget::text(format!("End of {page}")),
        ])
        .into()
    };
    let tab = |page: &&'static str| match *page {
        "Fixed" => Tab::new(*page, *page).fixed(),
        page => Tab::new(page, page),
    };
    let grid = Grid::new("Areas", &app.areas, tab, page, Message::Grid)
        .close("Close")
        .enlarge("Enlarge");
    let grid = if app.tabbed { grid.tabbed() } else { grid };
    let grid = if app.marked {
        // The line between two tabs has the colour of the border.
        let edge = iced_core::Border::default().color(MARKED);
        let style = iced_widget::container::Style::default().background(MARKED);
        let style = move |_: &Theme| style.border(edge);
        grid.look(crate::look::Grid::default().goal(style))
    } else {
        grid
    };
    Window::new(if app.bare { grid.bare() } else { grid }).into()
}

type Tested = Rig<App, Message>;

fn rig(areas: Areas<&'static str>, tabbed: bool) -> Tested {
    let app = App {
        areas,
        text: String::new(),
        tabbed,
        bare: false,
        marked: false,
        pressed: Vec::new(),
        log: Vec::new(),
        stored: 0,
    };
    Rig::new(app, view, update, SIZE)
}

/// One and Two beside each other.
fn two() -> Areas<&'static str> {
    let mut areas = Areas::new("One");
    areas.put("Two", &To::Beside("One", Edge::Right));
    areas
}

/// One and Three as tabs, Two beside them.
fn three() -> Areas<&'static str> {
    let mut areas = two();
    areas.put("Three", &To::Tab("One", 1));
    areas
}

fn drawn(app: &App) -> String {
    fn draw(part: &Part<&str>) -> String {
        match part {
            Part::Area { pages, .. } => pages.join("+"),
            Part::Split { stacked, parts, .. } => {
                let way = if *stacked { "/" } else { "|" };
                format!("({}{way}{})", draw(&parts[0]), draw(&parts[1]))
            }
        }
    }
    app.areas.part().map_or_else(String::new, draw)
}

fn nodes(rig: &mut Tested) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn told(rig: &mut Tested, role: Role) -> Vec<(String, Rectangle)> {
    let nodes = nodes(rig).into_iter();
    let nodes = nodes.filter(|node| node.info.role == role);
    nodes.map(|node| (node.info.label, node.bounds)).collect()
}

fn area(rig: &mut Tested, title: &str) -> Rectangle {
    let mut areas = told(rig, Role::Region).into_iter();
    let area = areas.find(|(label, _)| label == title);
    area.expect("an area").1
}

/// Where something of an area lies, as shares of its size.
fn at(area: Rectangle, x: f32, y: f32) -> Point {
    Point::new(area.x + area.width * x, area.y + area.height * y)
}

fn focused(rig: &mut Tested) -> Option<String> {
    let mut nodes = nodes(rig).into_iter();
    nodes.find(|node| node.focused).map(|node| node.info.label)
}

fn drag(rig: &mut Tested, title: &str, to: Point) {
    let from = rig.find(title);
    rig.hold(from, Button::Left);
    rig.point(Point::new(from.x + 10.0, from.y));
    rig.point(to);
}

#[test]
fn areas_borders_and_pages_have_their_places() {
    let mut rig = rig(three(), true);
    let areas = told(&mut rig, Role::Region);
    let names: Vec<_> = areas.iter().map(|(label, _)| label.as_str()).collect();
    assert_eq!(names, ["Three", "Two"]);
    assert_eq!(
        areas[0].1,
        Rectangle::new(Point::ORIGIN, (396.0, 408.0).into())
    );
    assert_eq!(areas[1].1.x, 404.0);
    let borders = told(&mut rig, Role::Splitter);
    assert_eq!(borders.len(), 1);
    assert_eq!(borders[0].0, "Three – Two");
    let tabs: Vec<_> = told(&mut rig, Role::Tab)
        .into_iter()
        .map(|tab| tab.0)
        .collect();
    assert_eq!(tabs, ["One", "Three", "Two"]);
    // What is behind another tab is not there.
    assert!(rig.texts().iter().all(|(words, _)| words != "In One"));
    assert_eq!(rig.restless(), None);
}

#[test]
fn a_border_is_dragged_and_stored_once() {
    let mut rig = rig(two(), false);
    rig.hold(Point::new(400.0, 300.0), Button::Left);
    rig.point(Point::new(450.0, 300.0));
    rig.point(Point::new(500.0, 300.0));
    assert_eq!(rig.app.stored, 0);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.stored, 1);
    assert_eq!(area(&mut rig, "One").width.round(), 496.0);
    // Not further than the least size of the other.
    rig.hold(Point::new(500.0, 300.0), Button::Left);
    rig.point(Point::new(790.0, 300.0));
    rig.let_go(Button::Left);
    assert_eq!(area(&mut rig, "Two").width.round(), 160.0);
}

#[test]
fn a_small_window_changes_nothing_that_is_stored() {
    let mut rig = rig(two(), false);
    let stored = rig.app.areas.clone();
    rig.resize((200.0, 100.0));
    assert_eq!(area(&mut rig, "One").width, 96.0);
    rig.resize((0.0, 0.0));
    rig.resize(SIZE);
    assert_eq!(rig.app.areas, stored);
    assert_eq!(area(&mut rig, "One").width, 396.0);
}

#[test]
fn the_keys_move_the_borders() {
    let mut rig = rig(two(), false);
    // The tabs, the button of the area, two controls in the page, then the border.
    for _ in 0..5 {
        rig.named(Named::Tab);
    }
    assert_eq!(focused(&mut rig).as_deref(), Some("One – Two"));
    rig.named(Named::ArrowRight);
    let Some(Part::Split { share, .. }) = rig.app.areas.part() else {
        panic!("a border");
    };
    assert_eq!(*share, 0.51);
    rig.named(Named::Delete);
    assert_eq!(area(&mut rig, "One").width, 396.0);
}

#[test]
fn a_page_at_the_edge_of_an_area_divides_it() {
    for (x, y, wanted) in [
        (0.1, 0.5, "(One|(Three|Two))"),
        (0.85, 0.5, "(One|(Two|Three))"),
        (0.5, 0.2, "(One|(Three/Two))"),
        (0.5, 0.9, "(One|(Two/Three))"),
        (0.5, 0.5, "(One|Two+Three)"),
    ] {
        let mut rig = rig(three(), true);
        let two = area(&mut rig, "Two");
        drag(&mut rig, "Three", at(two, x, y));
        assert_eq!(rig.interaction(), mouse::Interaction::Grabbing);
        rig.let_go(Button::Left);
        assert_eq!(drawn(&rig.app), wanted);
        assert_eq!(rig.app.areas.active(), Some(&"Three"));
        assert_eq!(rig.app.stored, 1, "{wanted}");
        assert_eq!(rig.restless(), None);
    }
}

#[test]
fn a_page_at_the_edge_of_the_grid_gets_all_of_it() {
    let mut rig = rig(three(), true);
    drag(&mut rig, "Three", Point::new(300.0, 404.0));
    rig.let_go(Button::Left);
    assert_eq!(drawn(&rig.app), "((One|Two)/Three)");
    assert_eq!(area(&mut rig, "Three").width, 800.0);
}

#[test]
fn a_page_goes_between_the_tabs_of_another_area() {
    let mut rig = rig(three(), true);
    let before = rig.find("One");
    drag(&mut rig, "Two", Point::new(before.x + 40.0, before.y));
    rig.let_go(Button::Left);
    assert_eq!(drawn(&rig.app), "One+Two+Three");
    assert_eq!(area(&mut rig, "Two").width, 800.0);
}

#[test]
fn a_page_leaves_its_own_area() {
    let mut rig = rig(three(), true);
    let own = area(&mut rig, "Three");
    // Its own middle is no place.
    drag(&mut rig, "Three", at(own, 0.5, 0.5));
    rig.let_go(Button::Left);
    assert_eq!(drawn(&rig.app), "(One+Three|Two)");
    drag(&mut rig, "Three", at(own, 0.5, 0.85));
    rig.let_go(Button::Left);
    assert_eq!(drawn(&rig.app), "((One/Three)|Two)");
}

#[test]
fn without_tabs_two_areas_change_places() {
    let mut rig = rig(two(), false);
    let two = area(&mut rig, "Two");
    drag(&mut rig, "One", at(two, 0.5, 0.5));
    rig.let_go(Button::Left);
    assert_eq!(drawn(&rig.app), "(Two|One)");
}

#[test]
fn escape_and_what_is_no_place_leave_all_as_it_was() {
    let mut rig = rig(three(), true);
    let before = rig.app.areas.clone();
    let two = area(&mut rig, "Two");
    drag(&mut rig, "Three", at(two, 0.5, 0.5));
    rig.named(Named::Escape);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.areas.part(), before.part());
    drag(&mut rig, "Three", Point::new(-50.0, 200.0));
    rig.let_go(Button::Left);
    drag(&mut rig, "Three", at(two, 0.5, 0.5));
    rig.send(Event::Window(window::Event::Unfocused));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.areas.part(), before.part());
    assert!(
        !rig.app
            .log
            .iter()
            .any(|event| matches!(event, GridEvent::Moved(..)))
    );
}

#[test]
fn a_small_area_is_not_divided() {
    let mut rig = rig(three(), true);
    rig.resize((600.0, 200.0));
    let two = area(&mut rig, "Two");
    drag(&mut rig, "Three", at(two, 0.5, 0.9));
    rig.let_go(Button::Left);
    assert_eq!(drawn(&rig.app), "(One|Two+Three)");
}

#[test]
fn a_finger_drags_a_page() {
    let mut rig = rig(three(), true);
    let two = area(&mut rig, "Two");
    let (id, from) = (Finger(3), rig.find("Three"));
    let near = Point::new(from.x + 20.0, from.y);
    let to = at(two, 0.5, 0.9);
    rig.send(Event::Touch(Touch::FingerPressed { id, position: from }));
    rig.send(Event::Touch(Touch::FingerMoved { id, position: near }));
    rig.send(Event::Touch(Touch::FingerMoved { id, position: to }));
    rig.send(Event::Touch(Touch::FingerLifted { id, position: to }));
    assert_eq!(drawn(&rig.app), "(One|(Two/Three))");
}

#[test]
fn what_shows_while_dragging_is_what_comes() {
    let mut rig = rig(three(), true);
    let plain = rig.picture(&Theme::Light, 1.0).1;
    let two = area(&mut rig, "Two");
    drag(&mut rig, "Three", at(two, 0.5, 0.9));
    let (size, picture) = rig.picture(&Theme::Light, 1.0);
    // Below the middle of the area it is painted over, above it not.
    let dot = |picture: &[u8], x: u32, y: u32| {
        let at = ((y * size.width + x) * 4) as usize;
        [picture[at], picture[at + 1], picture[at + 2]]
    };
    assert_ne!(dot(&picture, 700, 300), dot(&plain, 700, 300));
    assert_eq!(dot(&picture, 700, 150), dot(&plain, 700, 150));
    rig.let_go(Button::Left);
    let three = area(&mut rig, "Three");
    assert_eq!((three.x, three.y), (404.0, 208.0));
}

/// The marked place in the picture.
fn goal(rig: &mut Tested) -> Option<Rectangle> {
    let (size, picture) = rig.picture(&Theme::Light, 1.0);
    let dots = picture.as_chunks::<4>().0.iter().enumerate();
    let dots = dots.filter(|(_, dot)| dot[..3] == [255, 0, 255]);
    let ends = dots.fold(None, |ends, (at, _)| {
        let (x, y) = (at as u32 % size.width, at as u32 / size.width);
        let (left, top, right, bottom) = ends.unwrap_or((x, y, x, y));
        Some((left.min(x), top.min(y), right.max(x), bottom.max(y)))
    });
    ends.map(|(left, top, right, bottom)| Rectangle {
        x: left as f32,
        y: top as f32,
        width: (right + 1 - left) as f32,
        height: (bottom + 1 - top) as f32,
    })
}

/// The division without the order of the tabs in an area.
fn unordered(drawn: &str) -> String {
    let parts = drawn.split_inclusive(['(', ')', '|', '/']);
    let sorted = parts.map(|part| {
        let end = part.trim_end_matches(['(', ')', '|', '/']).len();
        let mut pages: Vec<_> = part[..end].split('+').collect();
        pages.sort_unstable();
        format!("{}{}", pages.join("+"), &part[end..])
    });
    sorted.collect()
}

/// Any division, any page, any place: the tinted place is where the page is after letting go.
#[test]
fn what_shows_is_what_comes_in_every_division() {
    let mut seed = 0x2545_f491_u32;
    let mut some = move |below: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed % below
    };
    const PAGES: [&str; 5] = ["One", "Two", "Three", "Four", "Five"];
    let mut moved = 0;
    for _ in 0..40 {
        let mut areas = Areas::new("One");
        for at in 1..=(1 + some(4) as usize) {
            let other = PAGES[some(at as u32) as usize];
            let edge = [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom][some(4) as usize];
            let to = match some(5) {
                0 => To::Tab(other, 9),
                1 => To::Outer(edge),
                _ => To::Beside(other, edge),
            };
            areas.put(PAGES[at], &to);
        }
        let mut rig = rig(areas, true);
        rig.app.marked = true;
        rig.resize((900.0, 700.0));
        let tabs = told(&mut rig, Role::Tab);
        let (title, from) = tabs[some(tabs.len() as u32) as usize].clone();
        let before = drawn(&rig.app);
        rig.hold(from.center(), Button::Left);
        let to = Point::new(some(900) as f32, some(700) as f32);
        rig.point(from.center() + iced_core::Vector::new(8.0, 0.0));
        rig.point(to);
        let shown = rig.app.areas.clone();
        let goal = goal(&mut rig);
        rig.let_go(Button::Left);
        let after = drawn(&rig.app);
        let case = format!("{title} of {before} to {to:?}: {after}");
        assert_eq!(shown.pages().len(), rig.app.areas.pages().len(), "{case}");
        let Some(goal) = goal else {
            // In its own row of tabs these show the place themselves.
            assert_eq!(unordered(&before), unordered(&after), "{case}");
            continue;
        };
        moved += 1;
        let regions = told(&mut rig, Role::Region);
        let own = regions.iter().find(|(label, _)| *label == title);
        let own = own.unwrap_or_else(|| panic!("{case}")).1;
        if goal.width < 20.0 {
            // Between two tabs: a line there, in the row of the area it goes to.
            let tabs = told(&mut rig, Role::Tab);
            let tab = tabs.iter().find(|(label, _)| *label == title);
            let tab = tab.unwrap_or_else(|| panic!("{case}")).1;
            assert!(
                tab.y <= goal.center_y() && goal.center_y() <= tab.y + tab.height,
                "{case}"
            );
            continue;
        }
        // Each edge is rounded to a whole dot.
        let near = |a: f32, b: f32| (a - b).abs() <= 2.0;
        assert!(
            near(goal.x, own.x)
                && near(goal.y, own.y)
                && near(goal.width, own.width)
                && near(goal.height, own.height),
            "{case}: {goal:?} {own:?}"
        );
    }
    assert!(moved > 15, "{moved}");
}

#[test]
fn a_finger_moves_a_border_and_two_presses_make_both_parts_equal() {
    let mut rig = rig(two(), false);
    let (id, from) = (Finger(1), Point::new(400.0, 300.0));
    let to = Point::new(500.0, 300.0);
    rig.send(Event::Touch(Touch::FingerPressed { id, position: from }));
    rig.send(Event::Touch(Touch::FingerMoved { id, position: to }));
    rig.send(Event::Touch(Touch::FingerLifted { id, position: to }));
    assert_eq!(area(&mut rig, "One").width.round(), 496.0);
    assert_eq!(rig.app.stored, 1);
    // A double click counts by the real clock, so a busy computer gets another try.
    for _ in 0..20 {
        rig.click(to);
        rig.click(to);
        if area(&mut rig, "One").width.round() == 396.0 {
            return;
        }
    }
    panic!("they stay unequal");
}

#[test]
fn the_keys_take_a_page_through_the_grid() {
    let mut rig = rig(three(), true);
    rig.named(Named::Tab);
    let mut go = |key, wanted: &str| {
        rig.press(Key::Named(key), MOVE);
        assert_eq!(drawn(&rig.app), wanted);
        // The keyboard goes with it.
        assert_eq!(focused(&mut rig).as_deref(), Some("Three"), "{wanted}");
    };
    go(Named::ArrowRight, "((One|Three)|Two)");
    go(Named::ArrowRight, "(One|Two+Three)");
    go(Named::ArrowDown, "(One|(Two/Three))");
    go(Named::ArrowDown, "((One|Two)/Three)");
    // There is nothing below.
    go(Named::ArrowDown, "((One|Two)/Three)");
    go(Named::ArrowUp, "(One+Three|Two)");
    go(Named::ArrowLeft, "((Three|One)|Two)");
}

/// Three pages can lie in 78 ways: all in one area, two and one, or each in its own. From any of
/// them the keyboard leads to every other one.
#[test]
fn the_keyboard_reaches_every_division() {
    let start = {
        let mut areas = Areas::new("One");
        areas.put("Two", &To::Tab("One", 1));
        areas.put("Three", &To::Tab("One", 2));
        areas
    };
    let mut known = std::collections::HashSet::new();
    let mut open = vec![start];
    let mut ways: Vec<(String, String)> = Vec::new();
    while let Some(areas) = open.pop() {
        let mut from = String::new();
        for page in ["One", "Two", "Three"] {
            for (key, held) in KEYS {
                let mut areas = areas.clone();
                areas.choose(&page);
                let mut rig = rig(areas, true);
                rig.resize((1600.0, 1200.0));
                from = drawn(&rig.app);
                while focused(&mut rig).as_deref() != Some(page) {
                    rig.named(Named::Tab);
                }
                rig.press(Key::Named(key), held);
                ways.push((from.clone(), drawn(&rig.app)));
                let to = ways[ways.len() - 1].1.clone();
                if to != from && !known.contains(&to) {
                    known.insert(to);
                    open.push(rig.app.areas.clone());
                }
            }
        }
        known.insert(from);
    }
    assert_eq!(known.len(), 78);
    // And back: every division leads to the first one.
    let mut back = std::collections::HashSet::from(["One+Two+Three".to_owned()]);
    loop {
        let before = back.len();
        for (from, to) in &ways {
            if back.contains(to) {
                back.insert(from.clone());
            }
        }
        if back.len() == before {
            break;
        }
    }
    assert_eq!(back.len(), 78);
}

#[test]
fn without_tabs_the_keys_change_places() {
    let mut rig = rig(two(), false);
    rig.named(Named::Tab);
    for (key, wanted) in [
        (Named::ArrowRight, "(Two|One)"),
        (Named::ArrowRight, "(Two|One)"),
        (Named::ArrowUp, "(One/Two)"),
        (Named::ArrowLeft, "(One|Two)"),
    ] {
        rig.press(Key::Named(key), MOVE);
        assert_eq!(drawn(&rig.app), wanted);
        assert_eq!(focused(&mut rig).as_deref(), Some("One"));
    }
}

#[test]
fn a_page_keeps_what_is_in_it() {
    let mut rig = rig(three(), true);
    let three = area(&mut rig, "Three");
    let scrolled = |rig: &mut Tested| {
        let top = area(rig, "Three").y;
        rig.find("In Three").y - top
    };
    let first = scrolled(&mut rig);
    rig.wheel(at(three, 0.5, 0.5), -0.2);
    let was = scrolled(&mut rig);
    assert!(was < first, "{was}");
    // Into an area of its own, behind another tab and back.
    let two = area(&mut rig, "Two");
    drag(&mut rig, "Three", at(two, 0.5, 0.5));
    rig.let_go(Button::Left);
    assert_eq!(scrolled(&mut rig), was);
    let tab = rig.find("Two");
    rig.click(tab);
    let tab = rig.find("Three");
    rig.click(tab);
    assert_eq!(scrolled(&mut rig), was);
}

#[test]
fn a_covered_page_loses_the_keyboard_for_good() {
    let mut rig = rig(three(), true);
    rig.operate(&mut focus::<()>("Three".into()));
    rig.write("a");
    assert_eq!(rig.app.text, "a");
    rig.app.areas.choose(&"One");
    rig.frame();
    rig.write("b");
    rig.app.areas.choose(&"Three");
    rig.frame();
    rig.write("c");
    assert_eq!(rig.app.text, "a");
}

#[test]
fn one_area_gets_the_whole_grid_and_gives_it_back() {
    let mut rig = rig(three(), true);
    rig.named(Named::Tab);
    rig.press(Key::Named(Named::Enter), MOVE);
    assert_eq!(told(&mut rig, Role::Region).len(), 1);
    assert_eq!(area(&mut rig, "Three").width, 800.0);
    assert!(told(&mut rig, Role::Splitter).is_empty());
    assert!(rig.texts().iter().all(|(words, _)| words != "In Two"));
    // Nothing that is not in sight hears of the pointer or gets the focus.
    rig.click(Point::new(420.0, 60.0));
    assert!(rig.app.pressed.is_empty());
    let mut seen = Vec::new();
    for _ in 0..8 {
        rig.named(Named::Tab);
        seen.extend(focused(&mut rig));
    }
    assert!(seen.iter().all(|label| !label.contains("Two")), "{seen:?}");
    // Its other tabs show there, too.
    let one = rig.find("One");
    rig.click(one);
    assert_eq!(area(&mut rig, "One").width, 800.0);
    let button = told(&mut rig, Role::Button);
    let button = button.iter().find(|(label, _)| label == "Enlarge, One");
    rig.click(button.expect("the button").1.center());
    assert_eq!(told(&mut rig, Role::Region).len(), 2);
    assert_eq!(rig.app.stored, 1);
}

#[test]
fn a_page_is_closed_and_its_neighbour_gets_the_room() {
    let mut rig = rig(three(), true);
    rig.named(Named::Tab);
    rig.named(Named::Delete);
    assert_eq!(drawn(&rig.app), "(One|Two)");
    assert_eq!(focused(&mut rig).as_deref(), Some("One"));
    rig.named(Named::Delete);
    assert_eq!(drawn(&rig.app), "Two");
    assert_eq!(area(&mut rig, "Two").width, 800.0);
    rig.click(at(Rectangle::with_size(SIZE.into()), 0.5, 0.5));
    let tab = rig.find("Two");
    rig.hold(tab, Button::Middle);
    rig.let_go(Button::Middle);
    assert!(rig.app.areas.is_empty());
    assert_eq!(rig.restless(), None);
}

#[test]
fn the_program_hears_where_somebody_works() {
    let mut rig = rig(three(), true);
    assert_eq!(rig.app.areas.active(), Some(&"Three"));
    let two = area(&mut rig, "Two");
    rig.click(at(two, 0.5, 0.6));
    assert_eq!(rig.app.areas.active(), Some(&"Two"));
    rig.operate(&mut focus::<()>("Three".into()));
    rig.frame();
    assert_eq!(rig.app.areas.active(), Some(&"Three"));
}

#[test]
fn bare_areas_have_only_borders() {
    let mut rig = rig(two(), false);
    rig.app.bare = true;
    rig.frame();
    assert!(told(&mut rig, Role::Tab).is_empty());
    assert_eq!(told(&mut rig, Role::Splitter).len(), 1);
    assert_eq!(told(&mut rig, Role::Region).len(), 2);
    assert!(rig.find("In One").y < 40.0);
}

#[test]
fn a_dragged_page_says_what_it_is_and_where_it_goes() {
    let mut rig = rig(three(), true);
    let (one, other) = (area(&mut rig, "Three"), area(&mut rig, "Two"));
    drag(&mut rig, "Three", at(other, 0.5, 0.5));
    assert_eq!(crate::carry::told(&mut rig).as_deref(), Some("Three, Two"));
    assert_eq!(rig.interaction(), mouse::Interaction::Grabbing);
    rig.point(at(one, 0.5, 0.5));
    assert_eq!(crate::carry::told(&mut rig).as_deref(), Some("Three"));
    assert_eq!(rig.interaction(), mouse::Interaction::NotAllowed);
}

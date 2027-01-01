use std::time::Instant;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse;
use iced_runtime::Task;
use iced_widget::{Container, column, container, space};
use rcubes_test::{Element, Rig};

use super::{Branch, BranchField, Branches, Event, Outcome};
use crate::access::{self, Node, Role};
use crate::focus::{Stop, Window};

type All = Branches<u32>;

/// 1 House (11 Kitchen (111 Pantry), 12 Cellar), 2 Garden (21 Shed), 3 Kitchen plans, 4 Archive, which
/// loads later.
fn house() -> All {
    let branch = |key, name: &str, depth| Branch::new(key, name, depth);
    Branches::new([
        branch(1, "House", 0),
        branch(11, "Kitchen", 1),
        branch(111, "Pantry", 2).keywords("food"),
        branch(12, "Cellar", 1),
        branch(2, "Garden", 0).only_opens(),
        branch(21, "Shed", 1),
        branch(3, "Kitchen plans", 0),
        branch(4, "Archive", 0).later(),
    ])
}

fn shown(all: &All) -> Vec<u32> {
    (0..all.shows()).map(|at| *all.row(at).0).collect()
}

/// Does all this, of which nothing comes, and says where the keyboard is.
fn does(all: &mut All, events: impl IntoIterator<Item = Event<u32>>) -> Option<u32> {
    for event in events {
        assert_eq!(all.update(event.clone()), None, "{event:?}");
    }
    all.on().copied()
}

fn typed(all: &mut All, text: &str) -> Option<u32> {
    does(all, [Event::Typed(text.to_owned())])
}

#[test]
fn the_arrows_open_go_in_and_out_and_close() {
    let mut all = house();
    assert_eq!(does(&mut all, [Event::Open]), None);
    assert_eq!(shown(&all), [1, 2, 3, 4]);
    assert_eq!(all.update(Event::Take), None, "nothing is chosen at first");
    assert_eq!(does(&mut all, [Event::Step(1), Event::In]), Some(1));
    assert_eq!(shown(&all), [1, 11, 12, 2, 3, 4]);
    assert_eq!(does(&mut all, [Event::In, Event::In, Event::In]), Some(111));
    assert_eq!(does(&mut all, [Event::In, Event::Out]), Some(11));
    assert_eq!(does(&mut all, [Event::Out, Event::Out]), Some(1));
    assert_eq!(shown(&all), [1, 11, 12, 2, 3, 4]);
    assert_eq!(does(&mut all, [Event::Out, Event::Out]), Some(1));
    assert_eq!(shown(&all), [1, 2, 3, 4]);
    assert_eq!(does(&mut all, [Event::Last, Event::Step(5)]), Some(4));
    assert_eq!(does(&mut all, [Event::First, Event::Step(-5)]), Some(1));
    // Closing a row takes the keyboard out of it.
    does(&mut all, [Event::Turn(1, true), Event::Turn(11, true)]);
    does(&mut all, [Event::Step(1)]);
    assert_eq!(all.on(), Some(&111));
    assert_eq!(does(&mut all, [Event::Turn(1, false)]), Some(1));
    // Without a place it begins at the end that the arrow comes from.
    let mut all = house();
    assert_eq!(does(&mut all, [Event::Step(-1)]), Some(4));
}

#[test]
fn what_is_found_shows_with_all_that_it_stands_in() {
    let mut all = house();
    for (text, wanted, on) in [
        ("pantry", vec![1, 11, 111], Some(111)),
        ("FOOD", vec![1, 11, 111], Some(111)),
        // The words may stand in different ones, but one in its own.
        ("house kit", vec![1, 11], Some(11)),
        ("cellar house", vec![1, 12], Some(12)),
        ("kitchen", vec![1, 11, 3], Some(11)),
        ("house", vec![1], Some(1)),
        ("nothing", vec![], None),
    ] {
        assert_eq!(typed(&mut all, text), on, "{text}");
        assert_eq!(shown(&all), wanted, "{text}");
    }
    typed(&mut all, "kitchen");
    let found: Vec<_> = (0..3).map(|at| all.row(at).2).collect();
    assert_eq!(found, [false, true, true], "the house only leads there");
    assert!((0..3).all(|at| all.level(at).open.is_none()));
    // Whoever empties the search sees where it stands.
    typed(&mut all, "pantry");
    assert_eq!(typed(&mut all, ""), Some(111));
    assert_eq!(shown(&all), [1, 11, 111, 12, 2, 3, 4]);
}

#[test]
fn one_is_taken_and_closes_the_field() {
    let mut all = house();
    does(&mut all, [Event::Open]);
    typed(&mut all, "cellar");
    assert_eq!(all.update(Event::Take), Some(Outcome::Took(12)));
    assert_eq!(
        (all.is_open(), all.picked().collect::<Vec<_>>()),
        (false, vec![&12])
    );
    assert_eq!(all.way(&12), ["House", "Cellar"]);
    assert!(all.way(&99).is_empty());
    // It opens where the chosen one stands, and without what was typed.
    assert_eq!(does(&mut all, [Event::Open]), Some(12));
    assert_eq!((all.typed(), shown(&all)), ("", vec![1, 11, 12, 2, 3, 4]));
    assert_eq!(all.update(Event::Pick(3)), Some(Outcome::Took(3)));
    assert_eq!(all.picked().collect::<Vec<_>>(), [&3]);
}

#[test]
fn several_are_switched_each_for_itself() {
    let mut all = house().several().chosen([3, 99]);
    does(&mut all, [Event::Open]);
    assert_eq!(all.update(Event::Pick(1)), Some(Outcome::Ticked(1, true)));
    assert!(all.is_open());
    assert_eq!(all.names(), ["House", "Kitchen plans"]);
    assert_eq!(all.update(Event::Take), Some(Outcome::Ticked(1, false)));
    assert_eq!(
        all.picked().collect::<Vec<_>>(),
        [&3, &99],
        "it knows also what is not there"
    );
}

#[test]
fn one_that_only_opens_is_never_chosen() {
    let mut all = house();
    assert_eq!(does(&mut all, [Event::Pick(2)]), Some(2));
    assert_eq!(shown(&all), [1, 2, 21, 3, 4]);
    assert_eq!(does(&mut all, [Event::Take]), Some(2));
    assert_eq!(shown(&all), [1, 2, 3, 4]);
    // One that was found shows what is in it.
    typed(&mut all, "garden");
    assert_eq!(does(&mut all, [Event::Take]), Some(2));
    assert_eq!((all.typed(), shown(&all)), ("", vec![1, 2, 21, 3, 4]));
    assert_eq!(all.picked().len(), 0);
}

#[test]
fn what_is_in_one_comes_later() {
    let mut all = house();
    assert_eq!(does(&mut all, [Event::Last]), Some(4));
    assert_eq!(all.update(Event::In), Some(Outcome::Wants(4)));
    assert!(all.is_waiting(&4));
    // It asks once, and the keyboard cannot go into it yet.
    assert_eq!(does(&mut all, [Event::In, Event::Out, Event::In]), Some(4));
    // It did not work: closed, and it asks again.
    all.fail(&4);
    assert_eq!(all.level(3).open, Some(false));
    assert_eq!(all.update(Event::Turn(4, true)), Some(Outcome::Wants(4)));
    all.fill(
        &4,
        [
            Branch::new(41, "Old", 0),
            Branch::new(411, "Older", 1).later(),
            Branch::new(42, "New", 0),
        ],
    );
    assert!(!all.is_waiting(&4));
    assert_eq!(shown(&all), [1, 2, 3, 4, 41, 42]);
    assert_eq!(all.way(&411), ["Archive", "Old", "Older"]);
    assert_eq!(does(&mut all, [Event::In]), Some(41));
    // Again, with nothing: no arrow is left.
    all.fill(&4, []);
    assert_eq!((shown(&all), all.level(3).open), (vec![1, 2, 3, 4], None));
    assert_eq!(all.on(), None, "its row is gone");
    all.fill(&99, [Branch::new(5, "Lost", 0)]);
    all.fail(&99);
    assert_eq!(shown(&all), [1, 2, 3, 4]);
}

#[test]
fn others_keep_what_is_open_and_wrong_ones_do_no_harm() {
    let mut all = house();
    does(
        &mut all,
        [Event::Turn(1, true), Event::First, Event::Step(1)],
    );
    all.set([
        Branch::new(0, "New", 0),
        Branch::new(1, "House", 0),
        Branch::new(11, "Kitchen", 1),
        // Too deep, and one that is there already.
        Branch::new(7, "Deep", 9),
        Branch::new(1, "House", 0),
    ]);
    assert_eq!((shown(&all), all.on()), (vec![0, 1, 11], Some(&11)));
    assert_eq!(all.way(&7), ["House", "Kitchen", "Deep"]);
    let mut none = Branches::<u32>::new([]);
    let all = [
        Event::Open,
        Event::Step(1),
        Event::First,
        Event::Last,
        Event::In,
    ];
    assert_eq!(does(&mut none, all), None);
    assert_eq!(
        does(
            &mut none,
            [
                Event::Out,
                Event::Take,
                Event::Pick(3),
                Event::Turn(3, true)
            ]
        ),
        None
    );
}

struct App {
    all: All,
    heard: Vec<Outcome<u32>>,
    enabled: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Tree(Event<u32>),
    Before,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    if let Message::Tree(event) = message {
        app.heard.extend(app.all.update(event));
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let field = BranchField::new("Folder", "Clear", &app.all, Message::Tree)
        .placeholder("None")
        .empty("Nothing found")
        .loading("loading")
        .enabled(app.enabled);
    let before = Stop::button(
        space().width(20).height(20),
        "Before",
        Some(Message::Before),
    );
    let field = container(field).width(200);
    Window::new(column![before, field].spacing(10)).into()
}

fn rig(all: All, size: (f32, f32)) -> Rig<App, Message> {
    rcubes_test::load_font(crate::icon::FONT);
    let app = App {
        all,
        heard: Vec::new(),
        enabled: true,
    };
    Rig::new(app, view, update, size)
}

fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn focused(rig: &mut Rig<App, Message>) -> Vec<(Role, String)> {
    let nodes = nodes(rig).into_iter();
    nodes
        .filter(|node| node.focused)
        .map(|node| (node.info.role, node.info.label))
        .collect()
}

fn select(rig: &mut Rig<App, Message>) -> Node {
    let mut nodes = nodes(rig).into_iter();
    nodes
        .find(|node| node.info.role == Role::Select)
        .expect("the field")
}

fn to_field(rig: &mut Rig<App, Message>) {
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(focused(rig), [(Role::Select, "Folder".to_owned())]);
}

#[test]
fn the_keyboard_opens_finds_takes_and_comes_back() {
    let mut rig = rig(house().chosen([12]), (300.0, 400.0));
    let field = select(&mut rig);
    assert_eq!(field.info.state.value.as_deref(), Some("House / Cellar"));
    assert_eq!(field.info.state.expanded, Some(false));
    to_field(&mut rig);
    rig.named(Named::Enter);
    assert!(rig.app.all.is_open());
    // The row is told, with its level and that it is chosen.
    assert_eq!(focused(&mut rig), [(Role::Row, "Cellar".to_owned())]);
    let row = nodes(&mut rig)
        .into_iter()
        .find(|node| node.focused)
        .unwrap();
    assert_eq!(
        (row.info.state.level, row.info.state.checked),
        (Some(2), Some(true))
    );
    rig.write("pan");
    assert_eq!(focused(&mut rig), [(Role::Row, "Pantry".to_owned())]);
    // The arrows to the side are for the text now.
    rig.named(Named::ArrowLeft);
    rig.write("x");
    assert_eq!(rig.app.all.typed(), "paxn");
    assert_eq!(focused(&mut rig), [(Role::Field, "Folder".to_owned())]);
    rig.named(Named::Escape);
    assert_eq!((rig.app.all.typed(), rig.app.all.is_open()), ("", true));
    rig.named(Named::End);
    rig.named(Named::ArrowUp);
    rig.named(Named::Enter);
    assert_eq!(rig.app.heard, [Outcome::Took(3)]);
    assert_eq!(focused(&mut rig), [(Role::Select, "Folder".to_owned())]);
    for (key, modifiers) in [
        (Named::F4, Modifiers::empty()),
        (Named::ArrowDown, Modifiers::ALT),
    ] {
        rig.press(Key::Named(key), modifiers);
        assert!(rig.app.all.is_open(), "{key:?}");
        rig.named(Named::Escape);
        assert!(!rig.app.all.is_open(), "{key:?}");
    }
    assert_eq!(rig.app.heard.len(), 1);
}

#[test]
fn the_pointer_opens_turns_and_takes() {
    let mut rig = rig(house(), (600.0, 400.0));
    let place = select(&mut rig).bounds;
    // Into its corner.
    rig.click(place.position() + iced_core::Vector::new(1.0, 1.0));
    assert!(rig.app.all.is_open());
    let row = |rig: &mut Rig<App, Message>, name: &str| {
        let nodes = nodes(rig);
        let is_it = |node: &&Node| node.info.role == Role::Row && node.info.label == name;
        nodes
            .iter()
            .find(is_it)
            .unwrap_or_else(|| panic!("{name}"))
            .bounds
    };
    let house = row(&mut rig, "House");
    assert!(
        (200.0..=240.0).contains(&house.width),
        "not all of the window: {house:?}"
    );
    rig.click(iced_core::Point::new(house.x + 8.0, house.center_y()));
    assert_eq!(shown(&rig.app.all), [1, 11, 12, 2, 3, 4]);
    assert!(rig.app.heard.is_empty());
    let archive = row(&mut rig, "Archive");
    rig.click(iced_core::Point::new(archive.x + 8.0, archive.center_y()));
    assert_eq!(rig.app.heard, [Outcome::Wants(4)]);
    assert_eq!(row(&mut rig, "Archive, loading").height, archive.height);
    assert_eq!(
        focused(&mut rig),
        [(Role::Row, "Archive, loading".to_owned())]
    );
    let cellar = row(&mut rig, "Cellar").center();
    rig.hold(cellar, mouse::Button::Right);
    rig.let_go(mouse::Button::Right);
    rig.hold(cellar, mouse::Button::Left);
    assert_eq!(rig.app.heard.len(), 1, "only when it comes up again");
    rig.let_go(mouse::Button::Left);
    assert_eq!(rig.app.heard.last(), Some(&Outcome::Took(12)));
    assert!(!rig.app.all.is_open());
    // A click beside it closes it and does nothing else.
    rig.click(place.center());
    assert!(rig.app.all.is_open());
    rig.click(place.center());
    assert!(!rig.app.all.is_open());
}

#[test]
fn without_branches_or_disabled_it_does_nothing() {
    let mut none = rig(Branches::new([]), (300.0, 400.0));
    let mut off = rig(house(), (300.0, 400.0));
    off.app.enabled = false;
    off.frame();
    for rig in [&mut none, &mut off] {
        let field = select(rig);
        assert!(field.info.state.disabled);
        rig.click(field.bounds.center());
        assert!(!rig.app.all.is_open());
        rig.named(Named::Tab);
        rig.named(Named::Tab);
        assert_eq!(focused(rig), [(Role::Button, "Before".to_owned())]);
    }
}

#[test]
fn of_many_only_those_in_sight_are_built() {
    let all = (0..100_000).map(|at| Branch::new(at, format!("Folder {at}"), (at % 10) as usize));
    let mut all = Branches::new(all);
    let start = Instant::now();
    all.update(Event::Typed("folder 9999".to_owned()));
    eprintln!("a search in 100,000: {:?}", start.elapsed());
    all.update(Event::Typed(String::new()));
    all.update(Event::Open);
    let mut rig = rig(all, (300.0, 500.0));
    rig.write("folder");
    let rows = nodes(&mut rig)
        .iter()
        .filter(|node| node.info.role == Role::Row)
        .count();
    assert!((5..25).contains(&rows), "{rows}");
    rig.named(Named::PageDown);
    let on = rig.app.all.on().copied().unwrap_or_default();
    assert!((5..12).contains(&on), "{on}");
    let window = iced_core::Rectangle::with_size(iced_core::Size::new(300.0, 500.0));
    for _ in 0..5 {
        rig.named(Named::PageDown);
    }
    let row = nodes(&mut rig)
        .into_iter()
        .find(|node| node.focused)
        .expect("in sight");
    assert!(
        iced_core::Rectangle::is_within(&row.bounds, &window),
        "{row:?}"
    );
}

#[test]
fn each_text_can_be_read_in_every_window() {
    fn view(all: &All) -> Element<'_, Event<u32>> {
        let field = BranchField::new("Folder", "Clear", all, |event| event);
        let field = field
            .search("Search")
            .empty("Nothing found")
            .loading("loading");
        Window::new(Container::new(field).padding(10)).into()
    }
    let update = |all: &mut All, event| {
        all.update(event);
        Task::none()
    };
    for colors in crate::theme::Colors::ALL {
        let theme = colors.theme("any");
        for size in [(400.0, 400.0), (150.0, 160.0)] {
            for text in ["", "pantry", "no such one"] {
                let mut all = house().chosen([111]);
                all.update(Event::Open);
                all.update(Event::Turn(4, true));
                if !text.is_empty() {
                    all.update(Event::Typed(text.to_owned()));
                }
                let mut rig = Rig::new(all, view, update, size);
                assert_eq!(rig.misfits(&theme), Vec::<String>::new(), "{size:?} {text}");
            }
        }
    }
}

#[test]
fn what_the_program_finds_later_can_be_taken() {
    let mut all = house();
    does(&mut all, [Event::Open]);
    assert_eq!(typed(&mut all, "attic"), None);
    all.set([Branch::new(1, "House", 0), Branch::new(13, "Attic", 1)]);
    assert_eq!(all.on(), Some(&13));
    assert_eq!(all.update(Event::Take), Some(Outcome::Took(13)));
}

#[test]
fn what_came_with_the_whole_tree_is_no_longer_waited_for() {
    let mut all = house();
    assert_eq!(all.update(Event::Turn(4, true)), Some(Outcome::Wants(4)));
    // Another branch has changed, and the archive is still on its way.
    all.set([Branch::new(4, "Archive", 0).later()]);
    assert!(all.is_waiting(&4));
    all.set([Branch::new(4, "Archive", 0), Branch::new(41, "Old", 1)]);
    assert!(!all.is_waiting(&4));
    assert_eq!(shown(&all), [4, 41]);
}

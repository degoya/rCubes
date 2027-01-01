//! Menus whose keyboard the program has: that of a place, and that of the last button.

use iced_core::keyboard::key::Named;
use iced_core::{Point, mouse};
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::super::{More, Place, rail};
use crate::access::{Node, Role};
use crate::float::{Entry, Item};
use crate::focus::Window;
use crate::icon::Icon;

const NAMES: [&str; 6] = ["Mail", "Calendar", "Tasks", "Notes", "People", "Settings"];

#[derive(Default)]
struct App {
    lit: Option<usize>,
    /// The program says nothing of the keyboard.
    silent: bool,
    more: bool,
    menu: bool,
    way: Vec<usize>,
    heard: Vec<Message>,
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Go(usize),
    More(More),
    Menu(bool),
    Way(Vec<usize>),
    Say(&'static str),
}

fn view(app: &App) -> Element<'_, Message> {
    let place = |(at, name): (usize, &str)| {
        let press = (name != "Notes").then_some(Message::Go(at));
        let place = Place::new(Icon::Folder, name, press);
        let place = if app.silent {
            place
        } else {
            place.lit(app.lit == Some(at))
        };
        if at > 0 {
            return place;
        }
        let items = || -> Vec<Item<Message>> {
            vec![
                Item::Heading("Mail".to_owned()),
                Entry::new("Read", Some(Message::Say("read"))).into(),
                Entry::new("Empty", Some(Message::Say("empty"))).into(),
            ]
        };
        let (open, close) = (Message::Menu(true), Message::Menu(false));
        let place = place.menu("About mail", app.menu.then(items), open, close);
        let way = app.way.iter().copied();
        place
            .menu_lit(way)
            .menu_on_lit(|way| Message::Way(way.to_vec()))
    };
    let mut places: Vec<_> = NAMES.into_iter().enumerate().map(place).collect();
    let last = places.pop();
    let rail = rail("Places", "More places", places).apart(last);
    Window::new(rail.leads_more(app.more, Message::More)).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match &message {
        Message::More(More::Open(open)) => app.more = *open,
        Message::More(More::Lit(place)) => app.lit = *place,
        Message::Menu(open) => app.menu = *open,
        Message::Way(way) => app.way.clone_from(way),
        _ => {}
    }
    app.heard.push(message);
    Task::none()
}

fn rig(height: f32, silent: bool) -> Rig<App, Message> {
    rcubes_test::load_font(crate::icon::FONT);
    let app = App {
        silent,
        ..App::default()
    };
    let mut rig = Rig::new(app, view, update, (400.0, height));
    rig.frame();
    rig
}

fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(crate::access::tree()).expect("at once")
}

fn focused(rig: &mut Rig<App, Message>) -> Vec<(Role, String)> {
    let nodes = nodes(rig).into_iter().filter(|node| node.focused);
    nodes
        .map(|node| (node.info.role, node.info.label))
        .collect()
}

fn at(rig: &mut Rig<App, Message>, label: &str) -> Point {
    let found = nodes(rig).into_iter().find(|node| node.info.label == label);
    found
        .unwrap_or_else(|| panic!("no {label}"))
        .bounds
        .center()
}

fn heard(rig: &mut Rig<App, Message>) -> Vec<Message> {
    std::mem::take(&mut rig.app.heard)
}

fn hides(places: &[usize]) -> Message {
    Message::More(More::Hides(places.to_vec()))
}

fn is_open(rig: &mut Rig<App, Message>) -> bool {
    nodes(rig).iter().any(|node| node.info.role == Role::Menu)
}

#[test]
fn the_program_hears_what_is_behind_the_last_button() {
    let mut rig = rig(600.0, false);
    // The program may remember what an earlier rail has said.
    assert_eq!(heard(&mut rig), [hides(&[])], "all have room");
    rig.resize((400.0, 170.0));
    rig.frame();
    let [Message::More(More::Hides(some))] = &heard(&mut rig)[..] else {
        panic!("once");
    };
    assert_eq!(some.last(), Some(&4), "those apart stay");
    assert!(some.len() > 1 && some.len() < 5, "{some:?}");
    rig.frame();
    assert!(heard(&mut rig).is_empty());
    rig.resize((400.0, 600.0));
    rig.frame();
    assert_eq!(heard(&mut rig), [hides(&[])]);
}

#[test]
fn the_program_opens_it_and_lights_a_place_in_it() {
    let mut rig = rig(170.0, false);
    heard(&mut rig);
    rig.app.lit = Some(4);
    rig.frame();
    assert_eq!(
        focused(&mut rig),
        [(Role::Button, "More places".to_owned())]
    );
    rig.app.more = true;
    rig.frame();
    assert!(is_open(&mut rig));
    assert_eq!(focused(&mut rig), [(Role::MenuItem, "People".to_owned())]);
    for key in [Named::ArrowUp, Named::Enter, Named::Escape] {
        rig.named(key);
    }
    assert!(heard(&mut rig).is_empty(), "the keys are up to the program");
    rig.app.more = false;
    rig.frame();
    assert!(!is_open(&mut rig));
}

#[test]
fn the_pointer_opens_it_goes_through_it_and_chooses() {
    let mut rig = rig(170.0, false);
    heard(&mut rig);
    let more = at(&mut rig, "More places");
    rig.click(more);
    assert_eq!(heard(&mut rig), [Message::More(More::Open(true))]);
    assert!(is_open(&mut rig));
    let people = at(&mut rig, "Tasks");
    rig.point(people);
    assert_eq!(heard(&mut rig), [Message::More(More::Lit(Some(2)))]);
    rig.click(people);
    let said = heard(&mut rig);
    assert!(said.contains(&Message::Go(2)), "{said:?}");
    assert!(said.contains(&Message::More(More::Open(false))), "{said:?}");
    assert!(!is_open(&mut rig));
}

/// A program that opens it and refuses nothing hears once that there is nothing to show.
#[test]
fn it_closes_when_all_have_room_again() {
    let mut rig = rig(170.0, false);
    rig.app.more = true;
    rig.frame();
    assert!(is_open(&mut rig));
    heard(&mut rig);
    rig.resize((400.0, 600.0));
    rig.frame();
    assert_eq!(
        heard(&mut rig),
        [hides(&[]), Message::More(More::Open(false))]
    );
    assert!(!rig.app.more);
}

/// The program only wants to know what is in there.
#[test]
fn without_a_light_the_menu_keeps_its_keyboard() {
    let mut rig = rig(170.0, true);
    let more = at(&mut rig, "More places");
    rig.click(more);
    assert!(is_open(&mut rig));
    rig.named(Named::ArrowDown);
    assert!(
        focused(&mut rig)
            .iter()
            .any(|(role, _)| *role == Role::MenuItem)
    );
    rig.named(Named::Escape);
    assert!(!is_open(&mut rig));
    assert!(!rig.app.more);
}

#[test]
fn the_program_lights_an_entry_in_the_menu_of_a_place() {
    let mut rig = rig(600.0, false);
    heard(&mut rig);
    let mail = at(&mut rig, "Mail");
    rig.hold(mail, mouse::Button::Right);
    rig.let_go(mouse::Button::Right);
    assert_eq!(heard(&mut rig), [Message::Menu(true)]);
    assert!(focused(&mut rig).is_empty());
    rig.app.way = vec![2];
    rig.frame();
    assert_eq!(focused(&mut rig), [(Role::MenuItem, "Empty".to_owned())]);
    rig.named(Named::Enter);
    rig.named(Named::Escape);
    assert!(heard(&mut rig).is_empty());
    let read = at(&mut rig, "Read");
    rig.point(read);
    assert_eq!(heard(&mut rig), [Message::Way(vec![1])]);
    rig.click(read);
    assert!(heard(&mut rig).contains(&Message::Say("read")));
    assert!(!rig.app.menu);
}

//! Cards, frames and lines.

use iced_widget::column;

use super::*;
use crate::layout::{Divider, card, fields};

#[derive(Default)]
struct State {
    low: bool,
    narrow: bool,
}

const LONG: &str = "All that Mia from the house beside the lake needs for a journey";

fn view(state: &State) -> Element<'_, u8> {
    let content = column![
        fields("Address", field("Name", "Mia").on_input(|_| 1)),
        space().height(200),
        fields("News", button("Subscribe", Some(2))),
    ];
    let card = card(content)
        .title(if state.narrow { LONG } else { "Customer" })
        .head(button("Edit", Some(3)))
        .actions(Buttons::new().accept("Save", Some(4)));
    let card = if state.low {
        card.scrolls().height(Length::Fill)
    } else {
        card
    };
    Window::new(container(card)).into()
}

fn rig(state: State, size: (f32, f32)) -> Rig<State, u8> {
    Rig::new(state, view, |_, _| Task::none(), size)
}

fn nodes(rig: &mut Rig<State, u8>) -> Vec<Node> {
    rig.result(access::tree()).expect("a tree")
}

fn names(rig: &mut Rig<State, u8>, role: Role) -> Vec<String> {
    let nodes = nodes(rig).into_iter();
    let nodes = nodes.filter(|node| node.info.role == role);
    nodes.map(|node| node.info.label).collect()
}

#[test]
fn a_card_and_a_frame_have_their_names_and_tab_goes_from_top_to_bottom() {
    let mut rig = rig(State::default(), (320.0, 600.0));
    let regions = ["Customer", "Address", "News"];
    assert_eq!(names(&mut rig, Role::Region), regions);
    assert_eq!(names(&mut rig, Role::Heading), regions);
    let mut way = Vec::new();
    for _ in 0..4 {
        rig.named(Named::Tab);
        let focused = nodes(&mut rig).into_iter().filter(|node| node.focused);
        way.extend(focused.map(|node| node.info.label));
    }
    assert_eq!(way, ["Edit", "Name", "Subscribe", "Save"]);
}

#[test]
fn where_it_is_low_the_content_scrolls_and_the_rest_stays() {
    let low = State {
        low: true,
        ..State::default()
    };
    let mut rig = rig(low, (320.0, 260.0));
    let place = |rig: &mut Rig<State, u8>, name: &str| {
        let mut nodes = nodes(rig).into_iter();
        let node = nodes.find(|node| node.info.label == name).expect("a part");
        node.bounds.y
    };
    let around = |rig: &mut Rig<State, u8>| ["Edit", "Save"].map(|name| place(rig, name));
    let before = (around(&mut rig), place(&mut rig, "Name"));
    assert!(before.0[1] < 260.0, "the button is in sight: {before:?}");
    rig.wheel(Point::new(100.0, 130.0), -5.0);
    let after = (around(&mut rig), place(&mut rig, "Name"));
    assert_eq!(after.0, before.0);
    assert!(after.1 < before.1, "{before:?} {after:?}");
}

#[test]
fn a_long_title_leaves_room_for_what_stands_beside_it() {
    let narrow = State {
        narrow: true,
        ..State::default()
    };
    let mut rig = rig(narrow, (200.0, 600.0));
    let edit = nodes(&mut rig).into_iter();
    let mut edit = edit.filter(|node| node.info.label == "Edit");
    let edit = edit.next().expect("a button").bounds;
    assert!(edit.x + edit.width <= 200.0 - 12.0, "{edit:?}");
    assert!(edit.width >= 24.0 && edit.height >= 24.0, "{edit:?}");
    let theme = crate::theme::Colors::DARK.theme("dark");
    assert_eq!(rig.misfits(&theme), [""; 0]);
}

/// How many dots of the line are drawn on a way through a picture of 200 by 100.
fn drawn(line: fn() -> Divider, way: impl Iterator<Item = (usize, usize)>) -> Vec<usize> {
    fn view(line: &fn() -> Divider) -> Element<'_, ()> {
        container(Element::from(line())).into()
    }
    let mut rig = Rig::new(line, view, |_, ()| Task::none(), (200.0, 100.0));
    let (size, dots) = rig.picture(&crate::theme::Colors::LIGHT.theme("light"), 1.0);
    let width = size.width as usize;
    let dot = |x: usize, y: usize| &dots[(y * width + x) * 4..][..4];
    let ground = dot(199, 99).to_vec();
    let marked = way.enumerate().filter(|(_, (x, y))| dot(*x, *y) != ground);
    marked.map(|(at, _)| at).collect()
}

#[test]
fn a_line_goes_from_one_side_to_the_other_and_leaves_its_word_free() {
    let whole: Vec<_> = (0..200).collect();
    assert_eq!(drawn(Divider::new, (0..200).map(|x| (x, 0))), whole);
    let high: Vec<_> = (0..100).collect();
    assert_eq!(drawn(Divider::upright, (0..100).map(|y| (0, y))), high);

    // The line of a word stands in the middle of its height, which is the first dot down at the side.
    let line = |divider: fn() -> Divider, x: usize| {
        let down = drawn(divider, (0..40).map(|y| (x, y)));
        *down.first().expect("a line")
    };
    let middle: fn() -> Divider = || Divider::new().words("or");
    let start: fn() -> Divider = || Divider::new().words("or").at_start();
    let (left, right) = (line(middle, 2), line(middle, 197));
    assert_eq!(left, right);
    let y = line(start, 197);
    let along = drawn(start, (0..200).map(|x| (x, y)));
    assert!(along.contains(&199) && !along.contains(&16), "{along:?}");
    let both = drawn(middle, (0..200).map(|x| (x, left)));
    let sides = (
        both.iter().filter(|x| **x < 80).count(),
        both.iter().filter(|x| **x >= 120).count(),
    );
    assert_eq!(sides, (80, 80), "it is alike at both sides");
}

use iced_core::Vector;
use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_runtime::Task;
use iced_widget::{button, column};
use rcubes_test::{Element, Rig};

use super::Filters;
use crate::access::{self, Node, Role};
use crate::chips::Chip;
use crate::focus::{Stop, Window};

#[derive(Debug, Clone)]
enum Message {
    Remove(usize),
    Open(usize),
    Clear,
    Other,
}

struct App {
    filters: Vec<String>,
    opened: Vec<usize>,
}

fn view(app: &App) -> Element<'_, Message> {
    let plain = |label: &'static str| {
        let shown = button(label).on_press(Message::Other);
        Stop::button(shown, label, Some(Message::Other))
    };
    let filters: Vec<_> = app.filters.iter().map(Chip::new).collect();
    let bar = Filters::new("Filters", filters, "Remove", Message::Remove)
        .on_open(Message::Open)
        .clear("Clear all", Message::Clear);
    let page = column![plain("First"), bar, plain("Last")];
    Window::new(page.spacing(10).padding(10)).into()
}

fn with(width: f32) -> Rig<App, Message> {
    rcubes_test::load_font(crate::icon::FONT);
    let filters = ["From: Ada", "This week", "With a picture", "Unread"];
    let app = App {
        filters: filters.map(str::to_owned).to_vec(),
        opened: Vec::new(),
    };
    let update = |app: &mut App, message: Message| {
        match message {
            Message::Remove(at) => {
                app.filters.remove(at);
            }
            Message::Open(at) => app.opened.push(at),
            Message::Clear => app.filters.clear(),
            Message::Other => {}
        }
        Task::none()
    };
    Rig::new(app, view, update, (width, 300.0))
}

fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn focused(rig: &mut Rig<App, Message>) -> String {
    let mut nodes = nodes(rig);
    nodes.retain(|node| node.focused);
    assert!(nodes.len() <= 1, "at one place only: {nodes:?}");
    nodes.pop().map(|node| node.info.label).unwrap_or_default()
}

fn node(rig: &mut Rig<App, Message>, label: &str) -> Node {
    let mut nodes = nodes(rig);
    nodes.retain(|node| node.info.label == label);
    nodes.pop().unwrap_or_else(|| panic!("no {label}"))
}

#[test]
fn the_bar_is_one_stop_and_the_arrows_go_through_it() {
    let mut rig = with(800.0);
    rig.named(Named::Tab);
    for (key, to) in [
        (Named::Tab, "From: Ada"),
        (Named::ArrowLeft, "From: Ada"),
        (Named::ArrowRight, "This week"),
        (Named::End, "Unread"),
        (Named::ArrowRight, "Unread"),
        (Named::Home, "From: Ada"),
        (Named::ArrowRight, "This week"),
        (Named::Tab, "Clear all"),
        (Named::Tab, "Last"),
    ] {
        rig.named(key);
        assert_eq!(focused(&mut rig), to, "{key:?}");
    }
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    assert_eq!(focused(&mut rig), "This week", "where it was");
    rig.named(Named::Enter);
    assert_eq!(rig.app.opened, [1]);
    assert_eq!(focused(&mut rig), "This week");
}

#[test]
fn a_filter_goes_and_the_keyboard_stays_beside_it() {
    let mut rig = with(800.0);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    rig.named(Named::Delete);
    assert_eq!(focused(&mut rig), "With a picture");
    rig.named(Named::End);
    rig.named(Named::Backspace);
    assert_eq!(focused(&mut rig), "With a picture");
    rig.named(Named::Delete);
    rig.named(Named::Delete);
    assert!(rig.app.filters.is_empty());
    assert_eq!(focused(&mut rig), "Filters", "it is not lost");
    let bar = nodes(&mut rig);
    assert!(bar.iter().all(|node| node.info.label != "Clear all"));
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Last", "and goes on from there");
    // The button that takes all away goes with them.
    let mut rig = with(800.0);
    for _ in 0..3 {
        rig.named(Named::Tab);
    }
    assert_eq!(focused(&mut rig), "Clear all");
    rig.named(Named::Enter);
    assert!(rig.app.filters.is_empty());
    assert_eq!(focused(&mut rig), "Filters");
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Last");
}

#[test]
fn one_press_takes_one_or_all() {
    let mut rig = with(800.0);
    let week = nodes(&mut rig);
    let week = week.iter().find(|node| {
        node.info.role == Role::Button && node.info.description.as_deref() == Some("This week")
    });
    let week = week.expect("a cross").bounds;
    assert!(week.width >= 24.0 && week.height >= 24.0);
    rig.click(week.center());
    assert_eq!(rig.app.filters.len(), 3);
    let clear = node(&mut rig, "Clear all").bounds;
    assert!(clear.height >= 24.0);
    rig.click(clear.center());
    assert!(rig.app.filters.is_empty());
    // It takes no room then.
    let (first, last) = (
        node(&mut rig, "First").bounds,
        node(&mut rig, "Last").bounds,
    );
    assert!(last.y - first.y - first.height <= 20.5);
}

#[test]
fn in_a_narrow_window_it_goes_on_below() {
    let mut rig = with(180.0);
    for node in nodes(&mut rig) {
        let place = node.bounds;
        assert!(place.x + place.width <= 180.0, "{node:?}");
    }
    let (first, last) = (node(&mut rig, "From: Ada"), node(&mut rig, "Unread"));
    assert!(last.bounds.y > first.bounds.y);
    assert_eq!(last.info.state.position, Some((4, 4)));
    let at = last.bounds.position() + Vector::new(10.0, 12.0);
    rig.click(at);
    assert_eq!(focused(&mut rig), "Unread");
}

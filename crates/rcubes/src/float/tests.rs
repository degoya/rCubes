use std::time::Duration;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::widget::Id;
use iced_core::window::{self, RedrawRequest};
use iced_core::{Event, Length, Point, Rectangle, Size, Theme, touch};
use iced_runtime::Task;
use iced_widget::{button, container, row, scrollable, space, stack, text, text_input};
use rcubes_test::{Element, Rig};

use super::{Entry, Item, Menu, Popover, Select, Tooltip};
use crate::access::{self, Node, Role};
use crate::focus::{Stop, Window, within};
use crate::text::shortened;

mod combos;
mod menus;
mod popovers;
mod selects;
mod tooltips;

fn load_icons() {
    rcubes_test::load_font(crate::icon::FONT);
}

fn nodes<App, Message: Send + 'static>(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn node<App, Message: Send + 'static>(rig: &mut Rig<App, Message>, label: &str) -> Node {
    let nodes = nodes(rig);
    let found = nodes.iter().find(|node| node.info.label == label);
    found
        .unwrap_or_else(|| panic!("no {label}: {nodes:?}"))
        .clone()
}

/// The label of what has the keyboard, the last one of several: a menu and the control below it.
fn focused<App, Message: Send + 'static>(rig: &mut Rig<App, Message>) -> String {
    let mut nodes = nodes(rig);
    nodes.retain(|node| node.focused);
    nodes.pop().map(|node| node.info.label).unwrap_or_default()
}

fn of_role<App, Message: Send + 'static>(rig: &mut Rig<App, Message>, role: Role) -> Vec<Node> {
    let mut nodes = nodes(rig);
    nodes.retain(|node| node.info.role == role);
    nodes
}

/// Lets time go by without an event and draws once.
fn wait<App, Message: Send + 'static>(rig: &mut Rig<App, Message>, millis: u64) -> RedrawRequest {
    rig.now += Duration::from_millis(millis);
    rig.frame()
}

fn typed(rig: &mut Rig<impl Sized, impl Send + 'static>, letter: &str, modifiers: Modifiers) {
    rig.press(Key::Character(letter.into()), modifiers);
}

fn plain<'a, Message: Clone + 'a>(label: &'a str, message: Message) -> Stop<'a, Message> {
    let shown = button(label).on_press(message.clone());
    Stop::button(shown, label, Some(message))
}

/// Puts a finger down.
fn touch(rig: &mut Rig<impl Sized, impl Send + 'static>, position: Point) {
    let id = touch::Finger(1);
    rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
}

fn slide(rig: &mut Rig<impl Sized, impl Send + 'static>, position: Point) {
    let id = touch::Finger(1);
    rig.send(Event::Touch(touch::Event::FingerMoved { id, position }));
}

fn lift(rig: &mut Rig<impl Sized, impl Send + 'static>, position: Point) {
    let id = touch::Finger(1);
    rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
}

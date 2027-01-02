use std::time::Duration;

use iced_core::keyboard::key::{NativeCode, Physical};
use iced_core::keyboard::{self, Key, Location, Modifiers, key::Named};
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

mod ats;
mod combos;
mod entries;
mod foots;
mod groups;
mod led;
mod lit;
mod mentions;
mod menus;
mod popovers;
mod seeks;
mod selects;
mod severals;
mod suggests;
mod tooltips;
mod ways;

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

thread_local!(static UNUSED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

/// Holds the key that has just closed something, and says how often it reached something else.
fn held<App, Message: Send + 'static>(rig: Rig<App, Message>, key: impl Into<Key>) -> usize {
    hold(rig, key.into(), &[])
}

/// The same with events between the first time and the next ones.
fn hold<App, Message: Send + 'static>(
    rig: Rig<App, Message>,
    key: Key,
    between: &[Event],
) -> usize {
    let down = |repeat| {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key.clone(),
            physical_key: Physical::Unidentified(NativeCode::Unidentified),
            location: Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat,
        })
    };
    let mut rig = rig.unused(|event| {
        if let Event::Keyboard(keyboard::Event::KeyPressed { .. }) = event {
            UNUSED.set(UNUSED.get() + 1);
        }
        None
    });
    UNUSED.set(0);
    rig.send(down(false));
    for event in between {
        rig.send(event.clone());
    }
    for _ in 0..3 {
        rig.send(down(true));
    }
    UNUSED.get()
}

/// Behind it may be a field or a program that closes a window with the same key.
#[test]
fn a_key_that_closed_a_list_does_nothing_more_while_it_is_held() {
    for key in [Named::Escape, Named::Enter] {
        assert_eq!(held(selects::opened(), key), 0, "select {key:?}");
        assert_eq!(held(combos::opened(), key), 0, "combo {key:?}");
        assert_eq!(held(menus::open(), key), 0, "menu {key:?}");
    }
    let mut combo = combos::opened();
    combo.app.silent = true;
    combo.write("xyz");
    assert_eq!(held(combo, Named::Escape), 0, "nothing found");
    // The letter of an entry, which would be written into a field that has the focus now.
    let menu = menus::open();
    assert_eq!(held(menu, Key::Character("d".into())), 0, "letter");
}

#[test]
fn a_key_that_closed_a_popover_does_nothing_more_while_it_is_held() {
    assert_eq!(held(popovers::open(), Named::Escape), 0);
    // The program closes it because of a key that something inside took.
    assert_eq!(held(popovers::closing(), Named::Enter), 0);
    // While it is open what nothing in it needs goes on to the program.
    assert_eq!(held(popovers::open(), Named::F7), 4);
}

/// The end of a key does not arrive while another window has the keyboard.
#[test]
fn a_key_counts_again_when_the_window_lost_the_keyboard() {
    let away = [Event::Window(window::Event::Unfocused)];
    let escape = Key::Named(Named::Escape);
    assert_eq!(hold(popovers::open(), escape.clone(), &away), 3);
    assert_eq!(hold(selects::opened(), escape, &away), 3);
}

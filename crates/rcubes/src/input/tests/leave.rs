use iced_widget::column;

use super::super::edit_menu::english;
use super::edits::right;
use super::*;
use crate::list::{Chosen, Keys, List};

#[derive(Default)]
struct Typing {
    heard: Vec<&'static str>,
    /// Escape is not asked for.
    bare: bool,
    /// Disabled, with a look: without one it loses the focus with its dotted edge.
    locked: Option<bool>,
    /// The window has a menu for its fields.
    menu: bool,
    chosen: Chosen<usize>,
}

fn view(app: &Typing) -> Element<'_, &'static str> {
    let mut width = field("Width", "12")
        .id("width")
        .on_submit("submit")
        .on_leave("leave");
    if app.locked.is_some() {
        width = width.look(crate::look::Field::new(iced_widget::text_input::default));
    }
    if app.locked != Some(true) {
        width = width.on_input(|_| "input");
    }
    if !app.bare {
        width = width.on_cancel("cancel");
    }
    let other = field("Height", "").on_input(|_| "other");
    let line = |at: usize| iced_widget::text(format!("row {at}")).into();
    let name = |at: usize| format!("row {at}");
    let rows =
        List::new("Rows", Keys::new(3, |at| at), &app.chosen, name, line).on_event(|_| "list");
    let next = button(Marked::parse("&Next"), Some("next"));
    let mut window = Window::new(column![width, next, other, rows].spacing(20));
    if app.menu {
        window = window.field_menu(&english());
    }
    window.into()
}

fn typing(bare: bool) -> Rig<Typing, &'static str> {
    let update = |app: &mut Typing, message| {
        app.heard.push(message);
        Task::none()
    };
    let app = Typing {
        bare,
        ..Typing::default()
    };
    let mut rig = Rig::new(app, view, update, (300.0, 400.0));
    let _: Option<()> = rig.result(focus(Id::new("width")));
    rig
}

fn at(rig: &mut Rig<Typing, &'static str>, label: &str) -> Point {
    let mut nodes = nodes(rig).into_iter();
    let node = nodes.find(|node| node.info.label == label);
    node.expect(label).bounds.center()
}

#[test]
fn enter_and_tab_leave_it_and_nothing_else_hears_of_them() {
    for key in [Named::Enter, Named::Tab] {
        let mut rig = typing(false);
        rig.named(key);
        assert_eq!(rig.app.heard, ["leave"], "{key:?}");
        assert!(
            nodes(&mut rig)[0].focused,
            "until the program takes it away"
        );
    }
}

#[test]
fn a_click_elsewhere_leaves_it_once() {
    let mut rig = typing(false);
    let own = at(&mut rig, "Width");
    rig.click(own);
    rig.write("3");
    assert_eq!(rig.app.heard, ["input"]);
    let next = at(&mut rig, "Next");
    rig.click(next);
    rig.click(next);
    assert_eq!(rig.app.heard, ["input", "leave", "next", "next"]);
    // Without the focus the keys are for others.
    rig.named(Named::Enter);
    rig.named(Named::Escape);
    assert_eq!(rig.app.heard.len(), 4);
}

#[test]
fn a_right_click_elsewhere_leaves_it_once() {
    // Another field takes the keyboard only for its menu, a list always.
    for (label, menu, heard) in [
        ("Height", true, &["leave"][..]),
        ("Height", false, &[]),
        ("Rows", true, &["leave"]),
        ("Rows", false, &["leave"]),
        ("Width", true, &[]),
    ] {
        let mut rig = typing(false);
        rig.app.menu = menu;
        rig.frame();
        let there = at(&mut rig, label);
        right(&mut rig, there);
        rig.frame();
        assert_eq!(rig.app.heard, heard, "{label} {menu}");
        let has = nodes(&mut rig)[0].focused;
        assert_eq!(has, !heard.contains(&"leave"), "{label} {menu}");
        rig.named(Named::Escape);
        rig.app.heard.clear();
        right(&mut rig, there);
        assert!(!rig.app.heard.contains(&"leave"), "{label} {menu}");
    }
}

#[test]
fn a_letter_that_leads_elsewhere_leaves_it_once() {
    let mut rig = typing(false);
    rig.press(Key::Character("n".into()), HELD);
    rig.frame();
    assert_eq!(rig.app.heard, ["leave", "next"]);
    rig.press(Key::Character("n".into()), HELD);
    assert_eq!(rig.app.heard, ["leave", "next", "next"]);
}

#[test]
fn a_program_that_leads_elsewhere_itself_hears_nothing() {
    let mut rig = typing(false);
    let _: Option<()> = rig.result(focus(Id::new("nowhere")));
    rig.frame();
    let next = at(&mut rig, "Next");
    rig.point(next);
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
}

#[test]
fn escape_cancels_or_else_leaves() {
    let mut rig = typing(false);
    rig.named(Named::Escape);
    assert_eq!(rig.app.heard, ["cancel"]);
    let mut rig = typing(true);
    rig.named(Named::Escape);
    assert_eq!(rig.app.heard, ["leave"], "iced takes the focus away");
}

#[test]
fn a_window_without_the_focus_leaves_nothing() {
    let mut rig = typing(false);
    rig.send(iced_core::Event::Window(
        iced_core::window::Event::Unfocused,
    ));
    rig.frame();
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
}

#[test]
fn a_disabled_one_says_nothing_although_it_had_the_focus() {
    let mut rig = typing(false);
    rig.app.locked = Some(false);
    rig.frame();
    let _: Option<()> = rig.result(focus(Id::new("width")));
    rig.app.locked = Some(true);
    rig.frame();
    rig.named(Named::Enter);
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);

    // It is still the same field when it can be used again.
    rig.app.locked = Some(false);
    rig.frame();
    rig.named(Named::Enter);
    assert_eq!(rig.app.heard, ["leave"]);

    rig.app.heard.clear();
    rig.app.locked = Some(true);
    rig.frame();
    rig.named(Named::Escape);
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
    // iced's own field gives the focus away with Escape.
    let _: Option<()> = rig.result(focus(Id::new("width")));
    let next = at(&mut rig, "Next");
    rig.click(next);
    assert_eq!(rig.app.heard, ["next"]);
}

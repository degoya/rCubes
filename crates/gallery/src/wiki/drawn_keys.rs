use iced::widget::column;
use rcubes::Element;
use rcubes::float::Tooltip;
use rcubes::input;
use rcubes::shortcut::{Chord, Keys, NextKeys};
use rcubes::theme::space;

#[derive(Debug, Clone)]
enum Message {
    Save,
}

fn view(is_after_ctrl_k: bool) -> Element<'static, Message> {
    let save = input::button("Save", Some(Message::Save));
    let page = column![
        Keys::new("Press `Ctrl+S` to save, and `Ctrl+K, S` to save all."),
        Tooltip::new(save, "Saves the letter `Ctrl+S`").drawn_keys(),
    ];
    // Round the content of the window.
    NextKeys::new(
        page.spacing(space::MEDIUM),
        "After Ctrl+K",
        is_after_ctrl_k.then(next),
    )
    .into()
}

/// What is possible after the first keys, and what it does.
fn next() -> Vec<(String, String)> {
    let all = [("S", "Save all"), ("W", "Close all"), ("Ctrl+T", "Choose a theme")];
    all.map(|(keys, does)| (keys.to_owned(), does.to_owned())).into()
}

/// A shortcut that the program keeps, in words that suit the system.
fn hint(chord: &Chord) -> Keys {
    Keys::new(format!("Press `{}` to save.", chord.shown(|_key| None)))
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use iced::{Length, Task};
use rcubes_test::Rig;

use super::{Shoot, framed, shows};

fn open(is_after_ctrl_k: bool, size: (f32, f32)) -> Rig<bool, Message> {
    let view = |after: &bool| {
        let page = iced::widget::container(view(*after)).height(Length::Fill);
        framed(page)
    };
    Rig::new(is_after_ctrl_k, view, |_, _| Task::none(), size)
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("drawn-keys", || {
        let mut rig = open(false, (420.0, 130.0));
        rig.named(Named::Tab);
        rig.frame();
        rig.now += std::time::Duration::from_millis(500);
        rig.frame();
        rig
    });
    shoot.take("next-keys", || open(true, (420.0, 250.0)));
}

#[test]
fn the_list_goes_with_the_next_key() {
    let mut rig = open(true, (420.0, 250.0));
    assert!(shows(&mut rig, "Close all"));
    rig.press(Key::Character("w".into()), Modifiers::empty());
    assert!(!shows(&mut rig, "Close all"));
}

#[test]
fn a_mac_has_its_signs() {
    let chord: Chord = "Ctrl+S".parse().expect("a chord");
    let view = |chord: &Chord| framed::<Message>(hint(chord));
    let mut rig = Rig::new(chord, view, |_, _| Task::none(), (300.0, 60.0));
    let mac = cfg!(target_os = "macos");
    let words = if mac { "Press ⌘S to save." } else { "Press Ctrl+S to save." };
    assert!(shows(&mut rig, words));
}

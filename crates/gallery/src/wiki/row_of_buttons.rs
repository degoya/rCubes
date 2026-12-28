use rcubes::Element;
use rcubes::layout::Buttons;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Help,
    Apply,
    Cancel,
    Save,
}

fn view(changed: &bool) -> Element<'_, Message> {
    // In any order: the row knows where each one stands.
    Buttons::new()
        .apart("Help", Some(Message::Help))
        // Without a message it is disabled.
        .apply("Apply", changed.then_some(Message::Apply))
        .cancel("Cancel", Message::Cancel)
        .accept("Save", Some(Message::Save))
        .into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(changed: bool, size: (f32, f32)) -> Rig<(bool, Vec<Message>), Message> {
    Rig::new(
        (changed, Vec::new()),
        |(changed, _)| framed(view(changed)),
        |(_, sent), message| {
            sent.push(message);
            Task::none()
        },
        size,
    )
}

const WIDE: (f32, f32) = (440.0, 60.0);
const NARROW: (f32, f32) = (264.0, 96.0);

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("row-of-buttons", || open(true, WIDE));
    shoot.take("row-of-buttons-narrow", || open(true, NARROW));
}

#[test]
fn the_arrows_go_from_button_to_button() {
    let mut rig = open(true, WIDE);
    rig.named(Named::Tab);
    for _ in 0..4 {
        rig.named(Named::Enter);
        rig.named(Named::ArrowRight);
    }
    rig.named(Named::Space);
    use Message::{Apply, Cancel, Help, Save};
    assert_eq!(rig.app.1, [Save, Cancel, Apply, Help, Save]);
}

#[test]
fn a_disabled_one_is_passed_over() {
    let mut rig = open(false, WIDE);
    rig.named(Named::Tab);
    rig.named(Named::ArrowLeft);
    rig.named(Named::ArrowLeft);
    rig.named(Named::Enter);
    assert_eq!(rig.app.1, [Message::Cancel]);
}

#[test]
fn in_two_lines_an_arrow_goes_down() {
    let mut rig = open(true, NARROW);
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(rig.app.1, [Message::Help]);
}

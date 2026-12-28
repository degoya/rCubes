use iced::Center;
use iced::widget::{column, row};
use rcubes::Element;
use rcubes::focus::Marked;
use rcubes::notice::{badge, collapsible, empty};
use rcubes::theme::{Density, space};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Fold,
    Write,
}

fn view(open: &bool) -> Element<'_, Message> {
    let folder = |name, unread| {
        row![name, badge(unread, 99, "unread")]
            .spacing(space::SMALL)
            .align_y(Center)
    };
    // The content is given only while it is open.
    let folders = open.then(|| {
        column![folder("Inbox", 3), folder("Lists", 1240), folder("Sent", 0)]
            .spacing(space::TINY)
            .into()
    });
    let write = (Marked::parse("&Write a letter"), Message::Write);
    column![
        collapsible("Folders", folders, Density::Normal, Message::Fold),
        empty("No letter is chosen.", Some(write), Density::Normal),
    ]
    .into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn shown(open: bool) -> Rig<(bool, Vec<Message>), Message> {
    Rig::new(
        (open, Vec::new()),
        |(open, _)| framed(view(open)),
        |(open, sent), message| {
            if message == Message::Fold {
                *open = !*open;
            }
            sent.push(message);
            Task::none()
        },
        (300.0, if open { 250.0 } else { 170.0 }),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("empty-view-count-and-fold", || shown(true));
    shoot.take("empty-view-count-and-fold-closed", || shown(false));
}

#[test]
fn the_keyboard_folds_and_presses_the_button() {
    let mut rig = shown(false);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(rig.app.0);
    rig.find("Inbox");
    rig.named(Named::Space);
    assert!(!rig.app.0);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(rig.app.1.last(), Some(&Message::Write));
}

#[test]
fn a_count_stops_at_its_limit_and_nothing_stands_for_0() {
    let mut rig = shown(true);
    rig.find("3");
    rig.find("99+");
    assert!(!rig.texts().iter().any(|(text, _)| text == "0"));
}

use rcubes::Element;
use rcubes::input::{self, Kind};
use rcubes::notice;
use rcubes::status::{Sign, state, status_bar};
use rcubes::theme::Density;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    ShowTasks,
}

fn stands(connected: bool) -> Sign {
    if connected {
        state(notice::Kind::Success, "Connected, 1204 files in 31 folders")
    } else {
        state(notice::Kind::Danger, "Not connected")
    }
}

fn view(connected: &bool) -> Element<'_, Message> {
    let tasks = input::button("2 tasks", Some(Message::ShowTasks))
        .kind(Kind::Quiet)
        .density(Density::Compact);
    status_bar("Status", stands(*connected)).part(tasks).into()
}

/// One state, alone, with a dot in place of the icon.
fn alone(connected: bool) -> Element<'static, Message> {
    stands(connected).dot().into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use iced::widget::{column, row};
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(width: f32, height: f32) -> Rig<Vec<Message>, Message> {
    Rig::new(
        Vec::new(),
        |_| framed(view(&true)),
        |sent, message| {
            sent.push(message);
            Task::none()
        },
        (width, height),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("status-bar", || open(440.0, 64.0));
    shoot.take("status-bar-narrow", || open(200.0, 90.0));
    shoot.take("state", || {
        let view = |(): &()| {
            let icons = column![Element::from(stands(true)), stands(false)].spacing(4);
            let dots = column![alone(true), alone(false)].spacing(4);
            framed(row![icons, dots].spacing(24))
        };
        Rig::new((), view, |(), _| Task::none(), (560.0, 80.0))
    });
}

#[test]
fn its_parts_can_be_pressed() {
    let mut rig = open(440.0, 64.0);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    let at = rig.find("2 tasks");
    rig.click(at);
    assert_eq!(rig.app, [Message::ShowTasks, Message::ShowTasks]);
}

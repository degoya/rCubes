use iced::widget::text;
use rcubes::Element;
use rcubes::disc::{Turn, disc};

struct Record {
    /// In degrees. While it plays, the program makes it more for each picture.
    angle: f64,
    held: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Turn(Turn),
}

fn view(record: &Record) -> Element<'_, Message> {
    disc("Record", record.angle)
        .words(format!("{:.0} degrees", record.angle.rem_euclid(360.0)))
        .mark(Some(60.0))
        .middle(text("33"))
        .on_turn(Message::Turn)
        .into()
}

fn update(record: &mut Record, message: Message) {
    let Message::Turn(turn) = message;
    match turn {
        // It does not turn on its own as long as it is held.
        Turn::Start { .. } => record.held = true,
        Turn::End { .. } => record.held = false,
        Turn::By { degrees, .. } | Turn::Step(degrees) => record.angle += degrees,
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use iced::mouse::Button;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<Record, Message> {
    let record = Record {
        angle: 25.0,
        held: false,
    };
    let update = |record: &mut Record, message| {
        update(record, message);
        Task::none()
    };
    Rig::new(record, |app| framed(view(app)), update, (240.0, 240.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("disc", open);
    shoot.take("disc-held", || {
        let mut rig = open();
        rig.hold(iced::Point::new(176.0, 116.0), Button::Left);
        rig
    });
}

#[test]
fn it_is_held_and_turned() {
    let mut rig = open();
    rig.hold(iced::Point::new(176.0, 116.0), Button::Left);
    assert!(rig.app.held);
    rig.point(iced::Point::new(116.0, 176.0));
    assert_eq!(rig.app.angle.round(), 115.0);
    rig.let_go(Button::Left);
    assert!(!rig.app.held);
    rig.named(Named::Tab);
    rig.named(Named::ArrowLeft);
    assert_eq!(rig.app.angle.round(), 110.0);
}

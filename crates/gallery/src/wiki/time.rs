use iced::widget::row;
use rcubes::Element;
use rcubes::theme::space;
use rcubes::time::{self, Time, Times};

struct Meeting {
    /// What stands in the fields, also half typed.
    start: String,
    end: String,
}

#[derive(Debug, Clone)]
enum Message {
    Start(String),
    End(String),
}

/// As the language of the program writes a time.
fn times() -> Times {
    Times::new("HH:mm", ["AM", "PM"])
}

fn view(meeting: &Meeting) -> Element<'_, Message> {
    let read = |text| times().read(text);
    let (start, end) = (read(&meeting.start), read(&meeting.end));
    let wrong = |time: Option<Time>| time.is_none().then_some("Please a time such as 9:30.");
    let early = (end < start).then_some("Not before the start.");
    let first = time::field("Start", &meeting.start, times(), time::offers())
        .error(wrong(start))
        .width(140)
        .on_input(Message::Start);
    // The end is offered from the start on.
    let offers = time::offers().least(start.unwrap_or(Time::MIN));
    let last = time::field("End", &meeting.end, times(), offers)
        .error(wrong(end).or(early))
        .width(140)
        .on_input(Message::End);
    row![first, last].spacing(space::LARGE).into()
}

fn update(meeting: &mut Meeting, message: Message) {
    match message {
        Message::Start(text) => meeting.start = text,
        Message::End(text) => meeting.end = text,
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(start: &str, end: &str, height: f32) -> Rig<Meeting, Message> {
    let meeting = Meeting {
        start: start.to_owned(),
        end: end.to_owned(),
    };
    Rig::new(
        meeting,
        |meeting| framed(view(meeting)),
        |meeting, message| {
            update(meeting, message);
            Task::none()
        },
        (340.0, height),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("time", || open("09:15", "9", 130.0));
    shoot.take("time-open", || {
        let mut rig = open("20:15", "21:45", 310.0);
        rig.named(Named::Tab);
        rig.named(Named::Tab);
        rig.named(Named::F4);
        rig
    });
}

#[test]
fn a_time_is_typed_or_chosen() {
    let mut rig = open("", "", 300.0);
    rig.named(Named::Tab);
    rig.write("915");
    rig.named(Named::Tab);
    rig.named(Named::F4);
    for key in [Named::ArrowDown, Named::ArrowDown, Named::Enter] {
        rig.named(key);
    }
    assert_eq!((&*rig.app.start, &*rig.app.end), ("915", "09:45"));
}

use iced::widget::column;
use rcubes::Element;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::theme::space;

#[derive(Debug, Default)]
struct Calendar {
    notes: bool,
    bold: bool,
    wide: bool,
    period: Period,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Period {
    Day,
    #[default]
    Week,
    Month,
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Notes(bool),
    Bold(bool),
    Wide(bool),
    Show(Period),
}

fn view(calendar: &Calendar) -> Element<'_, Message> {
    // Each message says what is wanted, and the next view shows it.
    let notes = input::button("Notes", Some(Message::Notes(!calendar.notes)))
        .icon(Icon::Edit)
        .on(calendar.notes);
    let bold = input::button("Bold", Some(Message::Bold(!calendar.bold))).on(calendar.bold);
    let wide = input::button("Wide", Some(Message::Wide(!calendar.wide))).on(calendar.wide);
    let periods = [
        (Period::Day, "Day"),
        (Period::Week, "Week"),
        (Period::Month, "Month"),
    ];
    column![
        notes,
        input::button_group("Titles", [bold, wide]),
        input::segments("Period", periods, Some(calendar.period)).on_choose(Message::Show),
    ]
    .spacing(space::MEDIUM)
    .into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn update(calendar: &mut Calendar, message: Message) -> Task<Message> {
    match message {
        Message::Notes(on) => calendar.notes = on,
        Message::Bold(on) => calendar.bold = on,
        Message::Wide(on) => calendar.wide = on,
        Message::Show(period) => calendar.period = period,
    }
    Task::none()
}

fn open() -> Rig<Calendar, Message> {
    let calendar = Calendar {
        notes: true,
        wide: true,
        ..Calendar::default()
    };
    Rig::new(
        calendar,
        |calendar| framed(view(calendar)),
        update,
        (260.0, 140.0),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("toggle-group-segments", || {
        let mut rig = open();
        for _ in 0..4 {
            rig.named(Named::Tab);
        }
        rig
    });
}

#[test]
fn the_keys_switch_and_choose() {
    let mut rig = open();
    rig.named(Named::Tab);
    rig.named(Named::Space);
    assert!(!rig.app.notes);
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    rig.named(Named::Enter);
    assert!(!rig.app.wide && !rig.app.bold);
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.period, Period::Month);
}

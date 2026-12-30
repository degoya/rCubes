use rcubes::Element;
use rcubes::float::Entry;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::toolbar::{Tool, toolbar};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    New,
    Save,
    SaveAll,
    ByName,
    ByDate,
    SmallRows,
    Help,
}

fn view(small: &bool) -> Element<'_, Message> {
    let save = input::icon_button(Icon::Save, "Save", Some(Message::Save));
    let all = Entry::new("Save all", Some(Message::SaveAll));
    let sort = input::button("Sort", None).icon(Icon::Sort);
    let orders = vec![
        Entry::new("By name", Some(Message::ByName)).into(),
        Entry::new("By date", Some(Message::ByDate)).into(),
    ];
    let help = input::icon_button(Icon::Help, "Help", Some(Message::Help));
    toolbar(
        "Tools",
        "More tools",
        [
            Tool::new(input::button("New", Some(Message::New)).icon(Icon::Add)).keys("Ctrl+N"),
            Tool::split(save, "Other ways to save", vec![all.into()]),
            Tool::line(),
            Tool::menu(sort, orders),
            Tool::new(input::button("Small rows", Some(Message::SmallRows)).on(*small)),
        ],
    )
    .apart([Tool::new(help).keys("F1")])
    .into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(size: (f32, f32)) -> Rig<(bool, Vec<Message>), Message> {
    Rig::new(
        (true, Vec::new()),
        |(small, _)| framed(view(small)),
        |(small, sent), message| {
            *small ^= message == Message::SmallRows;
            sent.push(message);
            Task::none()
        },
        size,
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("toolbar", || open((480.0, 60.0)));
    shoot.take("toolbar-narrow", || {
        let mut rig = open((230.0, 160.0));
        rig.named(Named::Tab);
        rig.named(Named::End);
        rig.named(Named::ArrowLeft);
        rig.named(Named::Enter);
        rig
    });
}

#[test]
fn what_has_no_room_is_in_the_menu() {
    let mut rig = open((230.0, 160.0));
    rig.named(Named::Tab);
    rig.named(Named::End);
    rig.named(Named::ArrowLeft);
    rig.named(Named::Enter);
    let at = rig.find("Small rows");
    rig.click(at);
    assert_eq!(rig.app, (false, vec![Message::SmallRows]));
}

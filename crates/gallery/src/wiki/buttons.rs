use iced::widget::row;
use rcubes::Element;
use rcubes::icon::Icon;
use rcubes::input::{self, Kind};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Save,
    Copy,
    Help,
    Delete,
    Refresh,
    Earlier,
    Later,
}

fn view(changed: &bool) -> Element<'_, Message> {
    row![
        // Without a message it is disabled.
        input::button("Save", changed.then_some(Message::Save))
            .kind(Kind::Main)
            .icon(Icon::Save),
        input::button("Copy", Some(Message::Copy)),
        input::button("Explain", Some(Message::Help)).kind(Kind::Quiet),
        input::button("Delete", Some(Message::Delete)).kind(Kind::Danger),
        input::icon_button(Icon::Refresh, "Refresh", Some(Message::Refresh)),
    ]
    .spacing(space::SMALL)
    .into()
}

/// The month that shows, between the ways to the others.
fn months((month, has_more): &(&'static str, bool)) -> Element<'static, Message> {
    let ways = [Some(Message::Earlier), has_more.then_some(Message::Later)];
    input::back_forward(["Previous month", "Next month"], ways)
        .between(*month)
        .into()
}

#[derive(Debug, Clone, PartialEq)]
struct Talk(bool);

/// Talks as long as somebody holds the button.
fn talk<'a>() -> Element<'a, Talk> {
    input::hold(input::button("Talk", Some(())), Talk)
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(changed: bool) -> Rig<(bool, Vec<Message>), Message> {
    Rig::new(
        (changed, Vec::new()),
        |(changed, _)| framed(view(changed)),
        |(_, sent), message| {
            sent.push(message);
            Task::none()
        },
        (440.0, 60.0),
    )
}

fn turns(has_more: bool) -> Rig<((&'static str, bool), Vec<Message>), Message> {
    Rig::new(
        (("March", has_more), Vec::new()),
        |(shown, _)| framed(months(shown)),
        |(_, sent), message| {
            sent.push(message);
            Task::none()
        },
        (170.0, 60.0),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("buttons", || {
        let mut rig = open(true);
        rig.named(Named::Tab);
        rig
    });
    shoot.take("buttons-disabled", || open(false));
    shoot.take("back-forward", || turns(false));
}

#[test]
fn space_and_enter_press_it_and_a_disabled_one_is_passed_over() {
    let mut rig = open(true);
    rig.named(Named::Tab);
    rig.named(Named::Space);
    assert_eq!(rig.app.1, [Message::Save]);
    let mut rig = open(false);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(rig.app.1, [Message::Copy]);
}

#[test]
fn the_arrows_go_from_back_to_forward() {
    let mut rig = turns(true);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig.named(Named::ArrowRight);
    rig.named(Named::Enter);
    assert_eq!(rig.app.1, [Message::Earlier, Message::Later]);
}

#[test]
fn it_talks_while_the_button_is_down() {
    let update = |said: &mut Vec<Talk>, talk| {
        said.push(talk);
        Task::none()
    };
    let mut rig = Rig::new(Vec::new(), |_| framed(talk()), update, (100.0, 60.0));
    let at = rig.find("Talk");
    rig.hold(at, iced::mouse::Button::Left);
    assert_eq!(rig.app, [Talk(true)]);
    rig.let_go(iced::mouse::Button::Left);
    assert_eq!(rig.app, [Talk(true), Talk(false)]);
}

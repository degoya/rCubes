use rcubes::Element;
use rcubes::float::{Entry, Item, Menu};
use rcubes::icon::Icon;
use rcubes::input::{self, Kind};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Send,
    SendLater,
    Draft,
    Open,
    Close,
}

fn ways() -> Vec<Item<Message>> {
    vec![
        Entry::new("Send &later", Some(Message::SendLater)).into(),
        Entry::new("Keep as a &draft", Some(Message::Draft)).into(),
    ]
}

fn view(is_open: &bool) -> Element<'_, Message> {
    let send = input::button("Send", Some(Message::Send))
        .kind(Kind::Main)
        .icon(Icon::Send);
    // The words name the arrow and its menu.
    let words = "Other ways to send";
    let send = input::split_button(send, words, Some(Message::Open)).open(*is_open);
    Menu::new(send, words, is_open.then(ways), Message::Close).into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(is_open: bool) -> Rig<(bool, Vec<Message>), Message> {
    Rig::new(
        (is_open, Vec::new()),
        |(is_open, _)| framed(view(is_open)),
        |(is_open, sent), message| {
            match message {
                Message::Open => *is_open = true,
                Message::Close => *is_open = false,
                other => sent.push(other),
            }
            Task::none()
        },
        (240.0, 120.0),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("split-button", || {
        let mut rig = open(false);
        rig.named(Named::Tab);
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        rig
    });
}

#[test]
fn one_part_acts_and_the_other_opens() {
    let mut rig = open(false);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(rig.app.1, [Message::Send]);
    rig.press(Key::Named(Named::ArrowDown), Modifiers::ALT);
    assert!(rig.app.0);
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(rig.app, (false, vec![Message::Send, Message::Draft]));
}

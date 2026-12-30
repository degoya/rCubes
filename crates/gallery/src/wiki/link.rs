use iced::widget::column;
use rcubes::Element;
use rcubes::input::{self, link};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    /// The program looks at the address and opens it.
    Address(&'static str),
    Help,
}

fn view((): &()) -> Element<'_, Message> {
    let terms = link("terms of use", Some(Message::Address("https://example.org")));
    column![
        // The pieces follow each other as they are, with their own spaces.
        input::linked_text(["Before you go on, please read the ".into(), terms.into(), ".".into()]),
        link("Open the help", Some(Message::Help)),
    ]
    .spacing(space::SMALL)
    .into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<((), Vec<Message>), Message> {
    Rig::new(
        ((), Vec::new()),
        |((), _)| framed(view(&())),
        |(_, sent), message| {
            sent.push(message);
            Task::none()
        },
        (260.0, 110.0),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("link", || {
        let mut rig = open();
        rig.named(Named::Tab);
        rig
    });
}

#[test]
fn tab_reaches_each_link_and_enter_presses_it() {
    let mut rig = open();
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(rig.app.1, [Message::Address("https://example.org"), Message::Help]);
}

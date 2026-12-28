use iced::Center;
use iced::widget::{column, row, toggler};
use rcubes::Element;
use rcubes::access::Role;
use rcubes::focus::{Label, Stop, assign};
use rcubes::input::{self, Kind, field};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Name(String),
    News(bool),
    Save,
}

fn view(news: &bool) -> Element<'_, Message> {
    // Each text gets a letter of its own, in any language. "&Save" asks for the s.
    let words = assign(&["Name", "News", "&Save"]);
    // A control of iced alone is out of reach. The stop gives it the ring, the keys and a name.
    let news = Stop::toggle(
        row![
            // no-keyboard: the stop goes round it and its words
            toggler(*news).on_toggle(Message::News),
            Label::new(words[1].clone()),
        ]
        .spacing(space::SMALL)
        .align_y(Center),
        words[1].text.clone(),
        Some(Message::News(!news)),
    )
    .role(Role::Switch)
    .checked(*news)
    .letter(words[1].letter);
    column![
        field(words[0].clone(), "Mia Example").on_input(Message::Name),
        news,
        input::button(words[2].clone(), Some(Message::Save)).kind(Kind::Main),
    ]
    .spacing(space::MEDIUM)
    .into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::{self, Key, key::Named};
use rcubes::access;
use rcubes_test::Rig;

use super::{LETTER, Shoot, framed};

fn open() -> Rig<(bool, bool), Message> {
    Rig::new(
        (false, false),
        |(news, _)| framed(view(news)),
        |(news, saved), message| {
            match message {
                Message::News(on) => *news = on,
                Message::Save => *saved = true,
                Message::Name(_) => {}
            }
            Task::none()
        },
        (260.0, 164.0),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("keyboard", || {
        let mut rig = open();
        rig.named(Named::Tab);
        rig.named(Named::Tab);
        rig.send(iced::Event::Keyboard(keyboard::Event::ModifiersChanged(
            LETTER,
        )));
        rig
    });
}

#[test]
fn the_letters_and_the_space_bar_reach_everything() {
    let mut rig = open();
    rig.press(Key::Character("e".into()), LETTER);
    let nodes = rig.result(access::tree()).expect("the controls");
    let news = &nodes[1];
    assert!(news.focused || rig.app.0, "{news:?}");
    assert_eq!(news.info.role, Role::Switch);
    rig.press(Key::Character("s".into()), LETTER);
    assert!(rig.app.1);
}

#[test]
fn space_switches_the_control_of_iced() {
    let mut rig = open();
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::Space);
    assert!(rig.app.0);
}

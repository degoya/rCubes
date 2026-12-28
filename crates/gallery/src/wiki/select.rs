use iced::widget::column;
use rcubes::Element;
use rcubes::float::Select;
use rcubes::focus::{Label, Marked};
use rcubes::theme::space;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Size {
    Small,
    Medium,
    Large,
}

impl std::fmt::Display for Size {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(match self {
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        })
    }
}

#[derive(Debug, Clone)]
enum Message {
    Size(Size),
}

fn view(size: &Option<Size>) -> Element<'_, Message> {
    let label = Marked::parse("&Size of the pictures");
    let sizes = [Size::Small, Size::Medium, Size::Large];
    let select = Select::new(label.clone(), sizes, *size, Message::Size)
        .placeholder("Choose a size")
        .width(220);
    // The select does not show its label, so it stands above.
    column![Label::new(label), select]
        .spacing(space::TINY)
        .into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use rcubes_test::Rig;

use super::{LETTER, Shoot, framed};

fn open(size: Option<Size>, height: f32) -> Rig<Option<Size>, Message> {
    let update = |size: &mut Option<Size>, Message::Size(new)| {
        *size = Some(new);
        Task::none()
    };
    Rig::new(size, |size| framed(view(size)), update, (252.0, height))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("select", || {
        let mut rig = open(Some(Size::Medium), 188.0);
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        rig
    });
    shoot.take("select-placeholder", || open(None, 88.0));
}

#[test]
fn the_arrows_change_it_and_in_the_list_enter_does() {
    let mut rig = open(Some(Size::Medium), 188.0);
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app, Some(Size::Large));
    rig.named(Named::Enter);
    rig.named(Named::Home);
    assert_eq!(rig.app, Some(Size::Large), "only looking");
    rig.named(Named::Enter);
    assert_eq!(rig.app, Some(Size::Small));
}

#[test]
fn its_letter_reaches_it() {
    let mut rig = open(None, 188.0);
    let letter = |letter: &str| Key::Character(letter.into());
    rig.press(letter("s"), LETTER);
    rig.named(Named::F4);
    rig.press(letter("l"), Modifiers::empty());
    rig.named(Named::Enter);
    assert_eq!(rig.app, Some(Size::Large));
}

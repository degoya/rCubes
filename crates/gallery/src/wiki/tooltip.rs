use iced::widget::{container, row};
use rcubes::Element;
use rcubes::float::Tooltip;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::text::{Cut, shortened};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Save,
}

fn view(file: &str) -> Element<'_, Message> {
    let save = input::icon_button(Icon::Save, "Save", Some(Message::Save));
    let name = container(shortened(file).cut(Cut::Middle)).max_width(170);
    row![
        Tooltip::new(save, "Save. The old file stays as a copy for thirty days."),
        // Says nothing as long as the whole name has room.
        Tooltip::whole(name),
    ]
    .spacing(space::SMALL)
    .align_y(iced::Center)
    .into()
}

// Below: only for the picture and the test.

use std::time::Duration;

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

const FILE: &str = "Minutes of the meeting on Monday.docx";
const HINT: &str = "Save. The old file stays as a copy for thirty days.";

/// The name of the file and what was sent.
type App = (&'static str, Vec<Message>);

fn open(file: &'static str, size: (f32, f32)) -> Rig<App, Message> {
    let update = |app: &mut App, message| {
        app.1.push(message);
        Task::none()
    };
    Rig::new((file, Vec::new()), |app| framed(view(app.0)), update, size)
}

/// Lets the pointer or the focus rest where it is.
fn rest(rig: &mut Rig<App, Message>) {
    rig.frame();
    rig.now += Duration::from_millis(500);
    rig.frame();
}

fn is_shown(rig: &mut Rig<App, Message>, words: &str) -> bool {
    rig.texts().iter().any(|(text, _)| text == words)
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("tooltip", || {
        let mut rig = open(FILE, (360.0, 90.0));
        rig.named(Named::Tab);
        rest(&mut rig);
        rig
    });
    shoot.take("tooltip-whole", || {
        let mut rig = open(FILE, (360.0, 84.0));
        let name = rig.find(FILE);
        rig.point(name);
        rest(&mut rig);
        rig
    });
}

#[test]
fn it_shows_for_the_keyboard_and_a_key_takes_it_away() {
    let mut rig = open(FILE, (360.0, 90.0));
    rig.named(Named::Tab);
    assert!(!is_shown(&mut rig, HINT));
    rest(&mut rig);
    assert!(is_shown(&mut rig, HINT));
    rig.named(Named::Enter);
    assert!(!is_shown(&mut rig, HINT));
    assert_eq!(rig.app.1, [Message::Save]);
}

#[test]
fn only_a_shortened_name_has_one() {
    // The name itself is a text, and the tooltip another one.
    for (file, texts) in [(FILE, 2), ("Notes.txt", 1)] {
        let mut rig = open(file, (360.0, 90.0));
        let name = rig.find(file);
        rig.point(name);
        rest(&mut rig);
        let found = rig.texts().into_iter().filter(|(text, _)| text == file);
        assert_eq!(found.count(), texts, "{file}");
    }
}

use rcubes::Element;
use rcubes::focus::Marked;
use rcubes::notice::{Amount, Progress};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Cancel,
    Close,
}

enum Copy {
    Counting,
    Running(u8),
    Ended,
}

fn view(copy: &Copy) -> Element<'_, Message> {
    let cancel = (Marked::parse("&Cancel"), Message::Cancel);
    let close = (Marked::parse("&Close"), Message::Close);
    let (amount, words, (name, message)) = match copy {
        Copy::Counting => (Amount::Unknown, "Counting the files".into(), cancel),
        Copy::Running(files) => (
            Amount::Part(f32::from(*files) / 120.0),
            format!("{files} of 120 files, 2 minutes left"),
            cancel,
        ),
        Copy::Ended => (Amount::Done, "All 120 files are copied".into(), close),
    };
    Progress::new("Copying pictures", amount)
        .words(words)
        .button(name, message)
        .into()
}

// Below: only for the picture and the test.

use std::time::Duration;

use iced::Task;
use iced::keyboard::key::Named;
use iced::window::RedrawRequest;
use rcubes_test::Rig;

use super::{Shoot, framed};

struct App {
    copy: Copy,
    sent: Vec<Message>,
}

fn open(copy: Copy) -> Rig<App, Message> {
    let mut rig = Rig::new(
        App {
            copy,
            sent: Vec::new(),
        },
        |app| framed(view(&app.copy)),
        |app, message| {
            app.sent.push(message);
            Task::none()
        },
        (400.0, 92.0),
    );
    // So that the part that moves is not at its beginning.
    rig.now += Duration::from_millis(750);
    rig.frame();
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("progress", || open(Copy::Running(45)));
    shoot.take("progress-unknown", || open(Copy::Counting));
    let still = |(): &()| {
        let bar = Progress::<()>::new("Copying pictures", Amount::Unknown);
        framed(bar.words("Counting the files").still(true))
    };
    shoot.take("progress-still", || {
        Rig::new((), still, |(), ()| Task::none(), (400.0, 92.0))
    });
    shoot.take("progress-done", || open(Copy::Ended));
}

#[test]
fn its_button_is_reached_with_the_keyboard() {
    for (copy, sent) in [
        (Copy::Running(45), Message::Cancel),
        (Copy::Ended, Message::Close),
    ] {
        let mut rig = open(copy);
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        assert_eq!(rig.app.sent, [sent]);
    }
}

#[test]
fn only_an_unknown_amount_moves() {
    assert_ne!(open(Copy::Counting).frame(), RedrawRequest::Wait);
    assert_eq!(open(Copy::Running(45)).frame(), RedrawRequest::Wait);
    assert_eq!(open(Copy::Ended).frame(), RedrawRequest::Wait);
}

use iced::widget::{column, container};
use rcubes::Element;
use rcubes::input::{self, Check};
use rcubes::theme::space;

struct Backup {
    pictures: bool,
    letters: bool,
    rhythm: Option<Rhythm>,
    at_night: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Rhythm {
    Daily,
    Weekly,
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    All(bool),
    Pictures(bool),
    Letters(bool),
    Rhythm(Rhythm),
    AtNight(bool),
}

fn view(backup: &Backup) -> Element<'_, Message> {
    let (pictures, letters) = (backup.pictures, backup.letters);
    let all = match (pictures, letters) {
        (true, true) => Check::On,
        (false, false) => Check::Off,
        _ => Check::Mixed,
    };
    let parts = column![
        input::checkbox("Pictures", pictures, Some(Message::Pictures(!pictures))),
        input::checkbox("Letters", letters, Some(Message::Letters(!letters))),
    ];
    let rhythms = [
        (Rhythm::Daily, "Every day"),
        (Rhythm::Weekly, "Every week"),
    ];
    let at_night = Message::AtNight(!backup.at_night);
    column![
        input::checkbox("Everything", all, Some(Message::All(all != Check::On))),
        container(parts).padding([0.0, space::HUGE]),
        input::radio("How often", rhythms, backup.rhythm).on_choose(Message::Rhythm),
        input::switch("Only at night", backup.at_night, Some(at_night)),
    ]
    .spacing(space::SMALL)
    .into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn update(backup: &mut Backup, message: Message) -> Task<Message> {
    match message {
        Message::All(on) => (backup.pictures, backup.letters) = (on, on),
        Message::Pictures(on) => backup.pictures = on,
        Message::Letters(on) => backup.letters = on,
        Message::Rhythm(rhythm) => backup.rhythm = Some(rhythm),
        Message::AtNight(on) => backup.at_night = on,
    }
    Task::none()
}

fn open(rhythm: Option<Rhythm>) -> Rig<Backup, Message> {
    let backup = Backup {
        pictures: true,
        letters: false,
        rhythm,
        at_night: true,
    };
    Rig::new(backup, |backup| framed(view(backup)), update, (200.0, 250.0))
}

/// The same without messages.
fn disabled((): &()) -> Element<'_, Message> {
    let rhythms = [(0, "Every day"), (1, "Every week")];
    let disabled = column![
        input::checkbox("Everything", Check::Mixed, None),
        input::checkbox("Pictures", true, None),
        input::checkbox("Letters", false, None),
        input::radio("How often", rhythms, Some(0)),
        input::switch("Only at night", true, None),
        input::switch("Also on battery", false, None),
    ];
    framed(disabled.spacing(space::SMALL))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("checkbox-radio-switch", || {
        let mut rig = open(Some(Rhythm::Daily));
        for _ in 0..4 {
            rig.named(Named::Tab);
        }
        rig
    });
    shoot.take("checkbox-radio-switch-disabled", || {
        Rig::new((), disabled, |(), _| Task::none(), (200.0, 294.0))
    });
}

#[test]
fn space_switches_and_a_mixed_one_becomes_on() {
    let mut rig = open(None);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(!rig.app.letters, "Enter does nothing here");
    rig.named(Named::Space);
    assert!(rig.app.pictures && rig.app.letters);
    rig.named(Named::Space);
    assert!(!rig.app.pictures && !rig.app.letters);
    let words = rig.find("Only at night");
    rig.click(words);
    assert!(!rig.app.at_night);
}

#[test]
fn the_arrows_choose_and_stop_at_the_ends() {
    let mut rig = open(None);
    for _ in 0..4 {
        rig.named(Named::Tab);
    }
    rig.named(Named::Space);
    assert_eq!(rig.app.rhythm, Some(Rhythm::Daily));
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.rhythm, Some(Rhythm::Daily));
    for _ in 0..2 {
        rig.named(Named::ArrowRight);
        assert_eq!(rig.app.rhythm, Some(Rhythm::Weekly));
    }
    // The group is one stop.
    rig.named(Named::Tab);
    rig.named(Named::Space);
    assert!(!rig.app.at_night);
}

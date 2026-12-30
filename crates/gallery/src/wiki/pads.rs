use rcubes::Element;
use rcubes::pads::{empty, pad, pads};
use rcubes::theme::Rgb;

#[derive(Default)]
struct Sounds {
    /// The name of each, or none.
    names: [Option<&'static str>; 8],
    /// Which one plays as long as it is held.
    plays: Option<usize>,
}

#[derive(Debug, Clone)]
enum Message {
    Hold(usize, bool),
    Clear(usize),
}

fn view(sounds: &Sounds) -> Element<'_, Message> {
    let keys = sounds.names.iter().enumerate().map(|(nth, name)| {
        let number = (nth + 1).to_string();
        match name {
            Some(name) => pad(number, *name)
                .color(COLORS[nth % COLORS.len()])
                .on(sounds.plays == Some(nth)),
            None => empty(number, "Empty"),
        }
    });
    pads("Sounds", 4, keys)
        .on_hold(Message::Hold)
        .on_other(Message::Clear)
        .into()
}

fn update(sounds: &mut Sounds, message: Message) {
    match message {
        Message::Hold(nth, true) if sounds.names[nth].is_none() => {
            sounds.names[nth] = Some("New");
        }
        Message::Hold(nth, down) => sounds.plays = down.then_some(nth),
        Message::Clear(nth) => sounds.names[nth] = None,
    }
}

const COLORS: [Rgb; 3] = [
    Rgb([200, 90, 20]),  // fixed-colour: the user chose it for this sound
    Rgb([20, 140, 110]), // fixed-colour: the user chose it for this sound
    Rgb([120, 80, 200]), // fixed-colour: the user chose it for this sound
];

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use iced::mouse::Button;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<Sounds, Message> {
    let mut sounds = Sounds::default();
    for (nth, name) in [(0, "Rain"), (1, "Bell"), (2, "Applause"), (5, "Door")] {
        sounds.names[nth] = Some(name);
    }
    let update = |sounds: &mut Sounds, message| {
        update(sounds, message);
        Task::none()
    };
    Rig::new(sounds, |app| framed(view(app)), update, (520.0, 160.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("pads", || {
        let mut rig = open();
        let bell = rig.find("Bell");
        rig.hold(bell, Button::Left);
        rig
    });
}

#[test]
fn they_play_are_filled_and_cleared() {
    let mut rig = open();
    let rain = rig.find("Rain");
    rig.hold(rain, Button::Left);
    assert_eq!(rig.app.plays, Some(0));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.plays, None);
    rig.hold(rain, Button::Right);
    assert_eq!(rig.app.names[0], None);
    rig.named(Named::Tab);
    rig.named(Named::End);
    rig.named(Named::Space);
    assert_eq!(rig.app.names[7], Some("New"));
}

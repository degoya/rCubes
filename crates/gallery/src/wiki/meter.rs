use iced::widget::row;
use rcubes::Element;
use rcubes::input;
use rcubes::meter::{Level, meter};
use rcubes::theme::space;

struct Channel {
    gain: f64,
    /// Left and right, as the sound gives them.
    levels: [Level; 2],
}

#[derive(Debug, Clone)]
enum Message {
    Gain(f64),
    LampsOut,
}

const MARKS: [(f64, &str); 5] = [
    (6.0, "+6"),
    (-48.0, "\u{2212}48"),
    (0.0, "0"),
    (-12.0, "\u{2212}12"),
    (-24.0, "\u{2212}24"),
];

fn view(channel: &Channel) -> Element<'_, Message> {
    let loudest = channel.levels[0].now.max(channel.levels[1].now);
    let gain = input::slider("Gain", channel.gain, -48.0..=6.0, "")
        .on_change(Message::Gain)
        .usual(0.0)
        .upright(200)
        .bare();
    // The same range and the same height, so the marks are for both.
    let levels = meter("Level", channel.levels)
        .words(format!("{loudest:.0} dB"))
        .marks(MARKS)
        .on_reset(Message::LampsOut)
        .upright(200);
    row![gain, levels].spacing(space::SMALL).into()
}

fn update(channel: &mut Channel, message: Message) {
    match message {
        Message::Gain(gain) => channel.gain = gain,
        Message::LampsOut => {
            for level in &mut channel.levels {
                level.over = false;
            }
        }
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<Channel, Message> {
    let level = |now, peak, over| Level { now, peak, over };
    let channel = Channel {
        gain: -9.0,
        levels: [level(-7.0, -3.0, false), level(2.0, 4.0, true)],
    };
    let update = |channel: &mut Channel, message| {
        update(channel, message);
        Task::none()
    };
    Rig::new(channel, |channel| framed(view(channel)), update, (130.0, 224.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("meter", open);
}

#[test]
fn the_lamp_stays_until_somebody_puts_it_out() {
    let mut rig = open();
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(rig.app.levels.iter().all(|level| !level.over));
}

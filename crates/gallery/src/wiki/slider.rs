use rcubes::Element;
use rcubes::input;

struct Sound {
    volume: f64,
    saved: f64,
    muted: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Volume(f64),
    Done,
}

fn view(sound: &Sound) -> Element<'_, Message> {
    let words = format!("{}\u{a0}%", sound.volume);
    let volume = input::slider("Volume", sound.volume, 0.0..=100.0, words)
        .step(5.0)
        .fine(1.0)
        .usual(80.0)
        .on_end(Message::Done);
    if sound.muted {
        // Without on_change it is disabled.
        volume.into()
    } else {
        volume.on_change(Message::Volume).into()
    }
}

fn update(sound: &mut Sound, message: Message) {
    match message {
        // Also in the middle of a drag.
        Message::Volume(volume) => sound.volume = volume,
        // Once after it: here a program writes its settings.
        Message::Done => sound.saved = sound.volume,
    }
}

/// Upright, with a middle and marks.
fn balance<'a>(gain: f64) -> Element<'a, Message> {
    let marks = [
        (12.0, "+12"),
        (-12.0, "\u{2212}12"),
        (0.0, "0"),
        (6.0, ""),
        (-6.0, ""),
    ];
    input::slider("Gain", gain, -12.0..=12.0, format!("{gain:+.1}\u{a0}dB"))
        .step(0.1)
        .usual(0.0)
        .zero(0.0)
        .marks(marks)
        .upright(180)
        .thick(44.0)
        .on_change(Message::Volume)
        .into()
}

// Below: only for the picture and the test.

use std::time::Duration;

use iced::keyboard::{Key, Modifiers, key::Named};
use iced::{Point, Task};
use rcubes::access;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(muted: bool) -> Rig<Sound, Message> {
    let sound = Sound {
        volume: 40.0,
        saved: 40.0,
        muted,
    };
    let update = |sound: &mut Sound, message| {
        update(sound, message);
        Task::none()
    };
    Rig::new(sound, |sound| framed(view(sound)), update, (320.0, 88.0))
}

fn upright() -> Rig<Sound, Message> {
    let sound = Sound {
        volume: 4.0,
        saved: 4.0,
        muted: false,
    };
    let update = |sound: &mut Sound, message| {
        update(sound, message);
        Task::none()
    };
    let view = |sound: &Sound| {
        let both = iced::widget::row![balance(sound.volume), balance(-9.0)];
        framed(both.spacing(24))
    };
    Rig::new(sound, view, update, (200.0, 270.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("slider", || {
        let mut rig = open(false);
        rig.named(Named::Tab);
        rig
    });
    shoot.take("slider-disabled", || open(true));
    shoot.take("slider-upright", upright);
}

#[test]
fn many_changes_have_one_end() {
    let mut rig = open(false);
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::SHIFT);
    assert_eq!((rig.app.volume, rig.app.saved), (46.0, 40.0));
    rig.frame();
    rig.now += Duration::from_secs(1);
    rig.frame();
    assert_eq!(rig.app.saved, 46.0);
    rig.named(Named::Delete);
    assert_eq!(rig.app.volume, 80.0);
}

#[test]
fn a_click_on_the_line_leads_there_and_a_disabled_one_stays() {
    for (muted, wanted) in [(false, 100.0), (true, 40.0)] {
        let mut rig = open(muted);
        let line = rig.result(access::tree()).expect("the slider")[0].bounds;
        rig.click(Point::new(line.x + line.width - 2.0, line.center_y()));
        assert_eq!((rig.app.volume, rig.app.saved), (wanted, wanted));
        // A click gives it no focus.
        rig.named(Named::Home);
        assert_eq!(rig.app.volume, wanted);
    }
}

#[test]
fn an_upright_one_goes_up() {
    let mut rig = upright();
    let line = rig.result(access::tree()).expect("the slider")[0].bounds;
    rig.click(Point::new(line.center_x(), line.y + 2.0));
    assert_eq!(rig.app.volume, 12.0);
    rig.click(line.center());
    assert_eq!(rig.app.volume, 0.0);
}

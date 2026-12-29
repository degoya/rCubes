use rcubes::Element;
use rcubes::input::{self, Numbers, Separators};

struct Echo {
    mix: f64,
    balance: f64,
    saved: (f64, f64),
    off: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Mix(f64),
    Balance(f64),
    Done,
}

fn view(echo: &Echo) -> Element<'_, Message> {
    let numbers = Numbers::new(Separators::ENGLISH).units(&["%"]);
    let percent = |value| format!("{}\u{a0}%", numbers.write(value));
    let mut mix = input::knob("Mix", echo.mix, 0.0..=100.0, percent(echo.mix))
        .usual(35.0)
        .typed("Mix in percent", numbers)
        .on_end(Message::Done);
    // The arc begins in the middle, and the value cannot be typed.
    let words = percent(echo.balance);
    let mut balance = input::knob("Balance", echo.balance, -100.0..=100.0, words)
        .step(5.0)
        .fine(1.0)
        .usual(0.0)
        .zero(0.0)
        .on_end(Message::Done);
    if !echo.off {
        // Without it they are disabled.
        mix = mix.on_change(Message::Mix);
        balance = balance.on_change(Message::Balance);
    }
    // Beside each other where each has 100 points of room.
    input::knobs([mix.into(), balance.into()], 100.0)
}

fn update(echo: &mut Echo, message: Message) {
    match message {
        // Also in the middle of a drag.
        Message::Mix(mix) => echo.mix = mix,
        Message::Balance(balance) => echo.balance = balance,
        // Once after it: here a program writes its settings.
        Message::Done => echo.saved = (echo.mix, echo.balance),
    }
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use iced::mouse::Button;
use iced::{Task, Vector};
use rcubes::access::{self, Role};
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(off: bool) -> Rig<Echo, Message> {
    let echo = Echo {
        mix: 35.0,
        balance: -40.0,
        saved: (35.0, -40.0),
        off,
    };
    let update = |echo: &mut Echo, message| {
        update(echo, message);
        Task::none()
    };
    Rig::new(echo, |echo| framed(view(echo)), update, (280.0, 150.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("knob", || {
        let mut rig = open(false);
        rig.named(Named::Tab);
        rig
    });
    shoot.take("knob-disabled", || open(true));
}

#[test]
fn a_drag_has_one_end() {
    let mut rig = open(false);
    let knob = rig.result(access::tree()).expect("knobs")[0].bounds;
    rig.hold(knob.center(), Button::Left);
    rig.point(knob.center() + Vector::new(30.0, -20.0));
    rig.point(knob.center() + Vector::new(60.0, -40.0));
    assert_eq!((rig.app.mix, rig.app.saved), (55.0, (35.0, -40.0)));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.saved, (55.0, -40.0));
}

#[test]
fn a_number_is_typed_and_a_disabled_one_stays() {
    for (off, wanted) in [(false, 12.5), (true, 35.0)] {
        let mut rig = open(off);
        let nodes = rig.result(access::tree()).expect("knobs");
        let field = nodes.iter().find(|node| node.info.role == Role::Field);
        rig.click(field.expect("a field").bounds.center());
        rig.write("12.5");
        rig.named(Named::Enter);
        assert_eq!((rig.app.mix, rig.app.saved.0), (wanted, wanted));
    }
}

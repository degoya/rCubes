use iced::widget::column;
use rcubes::Element;
use rcubes::input;
use rcubes::theme::space;

struct Filter {
    price: [f64; 2],
    /// From the first to the second, back and forth.
    glow: [f64; 2],
    /// Where the glow is now.
    now: f64,
    saved: [f64; 2],
}

#[derive(Debug, Clone)]
enum Message {
    Price([f64; 2]),
    Glow([f64; 2]),
    Done,
}

fn view(filter: &Filter) -> Element<'_, Message> {
    let names = ["Lowest price", "Highest price"];
    let euros = |value: f64| format!("€{value}");
    let price = input::range("Price", names, filter.price, 0.0..=100.0, euros)
        .step(5.0)
        .fine(1.0)
        .usual([0.0, 100.0])
        .on_change(Message::Price)
        .on_end(Message::Done);
    // The ends have a direction, so the second one is a ring.
    let names = ["Glow at the start", "Glow at the end"];
    let percent = |value: f64| format!("{value}\u{a0}%");
    let [from, to] = filter.glow;
    let glow = input::range("Glow", names, filter.glow, 0.0..=100.0, percent)
        .crossing()
        .now(Some(filter.now))
        .shows(format!("{from} → {to}\u{a0}%"))
        .on_change(Message::Glow);
    column![price, glow].spacing(space::LARGE).into()
}

fn update(filter: &mut Filter, message: Message) {
    match message {
        // Also in the middle of a drag.
        Message::Price(price) => filter.price = price,
        Message::Glow(glow) => filter.glow = glow,
        // Once after it: here a program writes its settings.
        Message::Done => filter.saved = filter.price,
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::{Key, Modifiers, key::Named};
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<Filter, Message> {
    let filter = Filter {
        price: [20.0, 65.0],
        glow: [80.0, 30.0],
        now: 60.0,
        saved: [20.0, 65.0],
    };
    let update = |filter: &mut Filter, message| {
        update(filter, message);
        Task::none()
    };
    Rig::new(filter, |filter| framed(view(filter)), update, (320.0, 156.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("range", || {
        let mut rig = open();
        rig.named(Named::Tab);
        rig.named(Named::Tab);
        rig
    });
}

#[test]
fn one_end_moves_or_both() {
    let mut rig = open();
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.price, [25.0, 65.0]);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::COMMAND);
    assert_eq!(rig.app.price, [30.0, 70.0]);
    // Another control: the change is done.
    rig.named(Named::Tab);
    assert_eq!(rig.app.saved, [30.0, 70.0]);
}

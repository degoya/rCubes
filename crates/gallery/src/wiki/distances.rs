use iced::widget::{Row, column, text};
use rcubes::Element;
use rcubes::input::{self, Kind, field};
use rcubes::theme::{Density, space};

/// The same group in all three densities. A program takes one of them for a whole window.
fn view<'a>() -> Element<'a, ()> {
    let groups = Density::ALL.map(|density| {
        column![
            text(format!("{density:?}")),
            field("Name", "Mia Example")
                .density(density)
                .on_input(|_| ()),
            input::button("Save", Some(())).kind(Kind::Main).density(density),
        ]
        .spacing(space::MEDIUM)
        .width(136)
        .into()
    });
    Row::with_children(groups).spacing(space::HUGE).into()
}

// Below: only for the picture and the test.

use iced::Task;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<(), ()> {
    Rig::new(
        (),
        |(): &()| framed(view()),
        |(), ()| Task::none(),
        (488.0, 172.0),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("distances", open);
}

#[test]
fn the_heights_are_those_of_the_page() {
    let heights = Density::ALL.map(Density::control);
    assert!(
        heights
            .iter()
            .zip([24.0_f32, 28.0, 32.0])
            .all(|(one, other)| (one - other).abs() < 0.01)
    );
}

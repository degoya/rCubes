use iced::Theme;
use iced::widget::{column, row, text};
use rcubes::Element;
use rcubes::input::{self, Kind, field, switch};
use rcubes::text::{muted, note};
use rcubes::theme::{Colors, space};

/// Ten colours of your own, in the order of `Role::ALL`.
const FOREST: Colors = Colors::new([
    0xf4_f7f2, 0xe4_ebe0, 0x1a_2419, 0x4c_5a49, 0xc5_d0c0, 0x2e_6b34, 0xcf_e6cb, 0x1d_6b33,
    0x74_5000, 0xa8_2a20,
]);

/// For `.theme(…)` of the application.
fn theme(dark: &bool) -> Theme {
    if *dark {
        Colors::DARK.theme("Dark")
    } else {
        FOREST.theme("Forest")
    }
}

fn view(dark: &bool) -> Element<'_, bool> {
    column![
        text("The same blocks in other colours"),
        // A role of the theme for a text of your own.
        note("Every colour comes from the theme.", 16).style(muted),
        field("Name", "Mia Example").on_input(|_| false),
        switch("Dark", *dark, Some(!dark)),
        row![
            input::button("Save", Some(*dark)).kind(Kind::Main),
            input::button("Copy", Some(*dark)),
            input::button("Delete", Some(*dark)).kind(Kind::Danger),
        ]
        .spacing(space::SMALL),
    ]
    .spacing(space::MEDIUM)
    .into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes::theme::{Role, TEXT};
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<bool, bool> {
    Rig::new(
        false,
        |dark| framed(view(dark)),
        |dark, now| {
            *dark = now;
            Task::none()
        },
        (300.0, 232.0),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("colours", open);
    shoot.one("colours-forest".into(), &theme(&false), open());
}

#[test]
fn the_own_colours_can_be_read_and_a_weak_one_is_named() {
    assert_eq!(FOREST.weak(), []);
    let mut pale = FOREST;
    pale.set(Role::TextMuted, FOREST.get(Role::Border));
    let weak = pale.weak();
    assert!(weak.iter().all(|weak| weak.role == Role::TextMuted));
    let better = weak[0].better;
    assert!(better.contrast(FOREST.get(Role::Background)) >= TEXT);
}

#[test]
fn the_switch_changes_the_theme() {
    let mut rig = open();
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::Space);
    assert_eq!(Colors::of(&theme(&rig.app)), Colors::DARK);
}

use iced::widget::{column, container, text};
use rcubes::Element;
use rcubes::text::{Cut, heading, muted, note, reveal, reveal_lines, shortened, title};
use rcubes::theme::space;

/// The size of the text in the settings of the program. This is the one of iced.
const BODY: f32 = 16.0;

fn sizes<'a>() -> Element<'a, ()> {
    column![
        title("Settings", BODY),
        heading("Folders", BODY),
        text("New files go into this folder."),
        note("The folder has to exist.", BODY).style(muted),
    ]
    .spacing(space::SMALL)
    .into()
}

fn cuts<'a>() -> Element<'a, ()> {
    let file = "Minutes of the meeting on Monday.docx";
    let words = "The report of the third quarter lies in the folder of the department.";
    let parts = column![
        shortened(words),
        shortened(file).cut(Cut::Middle),
        shortened(words).cut(Cut::Start),
        shortened(words).cut(Cut::Lines(2)),
    ];
    container(parts.spacing(space::SMALL)).width(200).into()
}

fn names<'a>() -> Element<'a, ()> {
    // It hides a mark that turns the direction of what follows.
    let name = "photo\u{202e}gpj.exe";
    let message = "Two lines,\nand a blank without a width:\u{200b}";
    column![
        text(reveal(name)),
        text(reveal_lines(message)),
        // This one does it by itself.
        shortened(name).cut(Cut::Middle),
    ]
    .spacing(space::SMALL)
    .into()
}

// Below: only for the picture and the test.

use iced::Task;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(view: fn(&()) -> Element<'_, ()>, size: (f32, f32)) -> Rig<(), ()> {
    Rig::new((), view, |(), ()| Task::none(), size)
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("text", || open(|()| framed(sizes()), (260.0, 160.0)));
    shoot.take("text-shortened", || {
        open(|()| framed(cuts()), (232.0, 164.0))
    });
    shoot.take("text-hidden", || open(|()| framed(names()), (304.0, 130.0)));
}

#[test]
fn a_name_shows_what_it_hides() {
    let mut rig = open(|()| framed(names()), (304.0, 130.0));
    let texts: Vec<_> = rig.texts().into_iter().map(|(text, _)| text).collect();
    let name = "photo\\u{202e}gpj.exe";
    let message = "Two lines,\nand a blank without a width:\\u{200b}";
    assert_eq!(texts, [name, message, name]);
}

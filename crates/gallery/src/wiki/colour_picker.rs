//! fixed-colour: these are the colours that somebody chooses from

use iced::widget::{container, scrollable};
use rcubes::Element;
use rcubes::float::Popover;
use rcubes::input::{self, ColorPicker, ColorWords, PickedColor};
use rcubes::theme::{Rgb, space};

struct Pen {
    color: PickedColor,
    used: Vec<Rgb>,
    open: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Pick(PickedColor),
    Open,
    Close,
}

fn picker(pen: &Pen) -> ColorPicker<'_, Message> {
    let words = ColorWords {
        shade: "Saturation and brightness".to_owned(),
        hue: "Hue".to_owned(),
        hex: "Hex value".into(),
        wrong: "Please a colour such as #1db954.".to_owned(),
    };
    let ours = [
        (Rgb([179, 38, 30]), "Red"),
        (Rgb([27, 112, 56]), "Green"),
        (Rgb([31, 95, 191]), "Blue"),
    ];
    let used = pen.used.iter().map(|color| (*color, color.to_string()));
    input::color_picker(words, &pen.color)
        .swatches("Suggestions", ours)
        .swatches("Used last", used)
        .on_change(Message::Pick)
}

fn behind_a_button(pen: &Pen) -> Element<'_, Message> {
    let (name, color) = ("Colour of the pen", pen.color.rgb());
    let button = input::color_button(name, color, color.to_string(), Some(Message::Open));
    let panel = pen.open.then(|| {
        // Room for the ring round the focus.
        scrollable(container(picker(pen)).padding(space::TINY)).into()
    });
    Popover::new(button, name, panel, Message::Close).into()
}

fn update(pen: &mut Pen, message: Message) {
    match message {
        Message::Pick(color) => pen.color = color,
        Message::Open => pen.open = true,
        Message::Close => {
            pen.open = false;
            input::remember_color(&mut pen.used, pen.color.rgb());
        }
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(view: fn(&Pen) -> Element<'_, Message>, size: (f32, f32)) -> Rig<Pen, Message> {
    let pen = Pen {
        color: Rgb([31, 95, 191]).into(),
        used: vec![Rgb([29, 185, 84]), Rgb([230, 200, 170])],
        open: false,
    };
    let update = |pen: &mut Pen, message| {
        update(pen, message);
        Task::none()
    };
    Rig::new(pen, view, update, size)
}

fn in_page(pen: &Pen) -> Element<'_, Message> {
    framed(picker(pen))
}

fn popover(pen: &Pen) -> Element<'_, Message> {
    framed(behind_a_button(pen))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("colour-picker", || open(in_page, (280.0, 404.0)));
    shoot.take("colour-picker-open", || {
        let mut rig = open(popover, (310.0, 460.0));
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        rig
    });
}

#[test]
fn a_typed_colour_is_taken_and_remembered() {
    let mut rig = open(popover, (310.0, 460.0));
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(rig.app.open);
    // Past the area and the hue.
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    for _ in 0..7 {
        rig.named(Named::Backspace);
    }
    rig.write("1db");
    rig.named(Named::Escape);
    assert!(!rig.app.open);
    let picked = Rgb([17, 221, 187]);
    assert_eq!(rig.app.color.rgb(), picked);
    assert_eq!((rig.app.used[0], rig.app.used.len()), (picked, 3));
}

#[test]
fn the_keys_change_brightness_and_hue() {
    let mut rig = open(in_page, (280.0, 404.0));
    rig.named(Named::Tab);
    rig.named(Named::End);
    for _ in 0..3 {
        rig.named(Named::PageUp);
    }
    rig.named(Named::Tab);
    rig.named(Named::Home);
    assert_eq!(rig.app.color.rgb(), Rgb([255, 0, 0]));
}

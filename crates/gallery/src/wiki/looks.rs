use iced::widget::{button, column, row};
use iced::{Border, Theme};
use rcubes::Element;
use rcubes::float::Tooltip;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::look;
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Play,
    Name(String),
    Loud(bool),
}

/// The buttons of this program are round.
fn round(theme: &Theme, status: button::Status) -> button::Style {
    let usual = button::primary(theme, status);
    button::Style {
        border: Border::default().rounded(16),
        ..usual
    }
}

/// One function for each kind of control, used wherever the program has one.
fn play_button() -> look::Button {
    look::Button::new(round)
        .padding([7, 18])
        .text(14)
        .icon(18, 8.0)
}

fn field() -> look::Field {
    look::Field::new(iced::widget::text_input::default)
        .padding([6, 10])
        .text(14)
        .label(12)
}

fn hint() -> look::Tooltip {
    look::Tooltip::new(|theme: &Theme| {
        let palette = theme.palette();
        iced::widget::container::Style::default()
            .background(palette.text)
            .color(palette.background)
            .border(Border::default().rounded(6))
    })
    .padding([5, 9])
    .text(13)
}

fn view(name: &str, loud: bool) -> Element<'_, Message> {
    let play = input::button("Play", Some(Message::Play)).icon(Icon::Play);
    let loud = input::switch("Loud", loud, Some(Message::Loud(!loud)));
    column![
        input::field("Name of the song", name)
            .on_input(Message::Name)
            .look(field()),
        row![
            Tooltip::new(play.look(play_button()), "From the beginning").look(hint()),
            loud.look(look::Tick::switch(iced::widget::toggler::default).text(14)),
        ]
        .spacing(space::LARGE)
        .align_y(iced::Center),
    ]
    .spacing(space::MEDIUM)
    .into()
}

/// For a program that finds the next control itself. The button takes no focus and no key.
fn without_keys() -> look::Button {
    play_button().focus(look::Focus::Program)
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

/// The name, whether it is loud, how often it was played.
type App = (String, bool, usize);

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Play => app.2 += 1,
        Message::Name(name) => app.0 = name,
        Message::Loud(loud) => app.1 = loud,
    }
    Task::none()
}

fn open() -> Rig<App, Message> {
    let app = ("Morning".to_owned(), true, 0);
    Rig::new(app, |app| framed(view(&app.0, app.1)), update, (360.0, 160.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("own-look", || {
        let mut rig = open();
        let play = rig.find("Play");
        rig.point(play);
        rig.now += std::time::Duration::from_millis(500);
        rig.frame();
        rig
    });
}

#[test]
fn the_keyboard_works_as_without_a_look() {
    let mut rig = open();
    rig.named(Named::Tab);
    rig.write("!");
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig.named(Named::Tab);
    rig.named(Named::Space);
    assert_eq!(rig.app, ("Morning!".to_owned(), false, 1));
}

#[test]
fn a_program_with_a_keyboard_of_its_own_keeps_it() {
    fn alone(_: &App) -> Element<'_, Message> {
        let play = input::button("Play", Some(Message::Play));
        framed(play.look(without_keys()))
    }
    let app = (String::new(), true, 0);
    let mut rig = Rig::new(app, alone, update, (160.0, 80.0));
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(rig.app.2, 0);
    let play = rig.find("Play");
    rig.click(play);
    assert_eq!(rig.app.2, 1);
}

use iced::widget::{column, row};
use rcubes::Element;
use rcubes::input;
use rcubes::layout::{Buttons, Divider, card, fields};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Name(String),
    Town(String),
    Mails(bool),
    Edit,
    Save,
    Reset,
}

#[derive(Default)]
struct App {
    name: String,
    town: String,
    mails: bool,
}

fn view(app: &App) -> Element<'_, Message> {
    let address = column![
        input::field("Name", &app.name).on_input(Message::Name),
        input::field("Town", &app.town).on_input(Message::Town),
    ];
    let mails = input::checkbox("By mail", app.mails, Some(Message::Mails(!app.mails)));
    let content = column![
        fields("Address", address.spacing(space::SMALL)),
        fields("News", mails),
    ];
    let buttons = Buttons::new()
        .accept("Save", Some(Message::Save))
        .other("Reset", Some(Message::Reset));
    card(content.spacing(space::MEDIUM))
        .title("Customer")
        .head(input::button("Edit", Some(Message::Edit)))
        .actions(buttons)
        .into()
}

fn lines<'a>() -> Element<'a, Message> {
    let open = |words| input::button(words, Some(Message::Edit));
    column![
        open("Open a folder"),
        Divider::new().words("or"),
        open("Begin with an empty one"),
        Divider::new(),
        row![open("Help"), Divider::upright(), open("News")]
            .spacing(space::SMALL)
            .height(28),
        Divider::new().words("Last week").at_start(),
        open("Letters"),
    ]
    .spacing(space::MEDIUM)
    .into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Name(name) => app.name = name,
        Message::Town(town) => app.town = town,
        Message::Mails(on) => app.mails = on,
        Message::Edit | Message::Save | Message::Reset => {}
    }
    Task::none()
}

fn open(size: (f32, f32)) -> Rig<App, Message> {
    let app = App {
        name: "Erika Example".into(),
        town: "Sampletown".into(),
        mails: true,
    };
    Rig::new(app, |app| framed(view(app)), update, size)
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("card", || open((360.0, 420.0)));
    shoot.take("divider", || {
        let app = App::default();
        Rig::new(app, |_| framed(lines()), update, (260.0, 276.0))
    });
}

#[test]
fn the_keyboard_goes_through_the_card_in_its_order() {
    let mut rig = open((360.0, 420.0));
    // The button in the head, then the first field.
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.write("!");
    assert_eq!(rig.app.name, "Erika Example!");
}

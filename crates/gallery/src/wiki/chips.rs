use iced::Task;
use rcubes::Element;
use rcubes::chips::{Chip, Chips, Event};

#[derive(Default)]
struct App {
    guests: Vec<String>,
    typed: String,
}

#[derive(Debug, Clone)]
enum Message {
    Guests(Event),
}

fn view(app: &App) -> Element<'_, Message> {
    let guests = app.guests.iter().map(|guest| match app.is_known(guest) {
        true => Chip::new(guest),
        false => Chip::new(guest).wrong("unknown"),
    });
    let chips: Vec<_> = guests.collect();
    Chips::new("Guests", chips, &app.typed, Message::Guests)
        .cross("Remove")
        .help("Enter or a comma ends a name.")
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    let Message::Guests(event) = message;
    // Does everything the event says. A program that keeps more than words takes it apart itself.
    event.apply(&mut app.guests, &mut app.typed);
    Task::none()
}

impl App {
    fn is_known(&self, guest: &str) -> bool {
        ["Ada", "Ben", "Cleo"].contains(&guest)
    }
}

// Below: only for the pictures and the test.

use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<App, Message> {
    let app = App {
        guests: ["Ada", "Ben", "Dora"].map(str::to_owned).to_vec(),
        ..App::default()
    };
    let mut rig = Rig::new(app, |app| framed(view(app)), update, (420.0, 104.0));
    rig.named(Named::Tab);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("chips", || {
        let mut rig = open();
        rig.write("Cl");
        rig
    });
    shoot.take("chips-keyboard", || {
        let mut rig = open();
        rig.named(Named::ArrowLeft);
        rig.named(Named::ArrowLeft);
        rig
    });
}

#[test]
fn names_come_with_a_comma_and_go_with_a_key() {
    let mut rig = open();
    rig.write("Cleo,");
    assert_eq!(rig.app.guests, ["Ada", "Ben", "Dora", "Cleo"]);
    rig.named(Named::ArrowLeft);
    rig.named(Named::ArrowLeft);
    rig.named(Named::Delete);
    assert_eq!(rig.app.guests, ["Ada", "Ben", "Cleo"]);
}

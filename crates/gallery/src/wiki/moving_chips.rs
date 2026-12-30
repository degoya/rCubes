use iced::Task;
use iced::widget::column;
use rcubes::Element;
use rcubes::chips::{Chip, Chips, Event};
use rcubes::list::Hand;

#[derive(Default)]
struct App {
    /// The guests that must come and those that may, and what is typed for them.
    guests: [Vec<String>; 2],
    typed: [String; 2],
    /// The field and the number of the chip in the hand.
    held: Option<(usize, usize, Hand)>,
}

#[derive(Debug, Clone)]
enum Message {
    Guests(usize, Event),
}

fn view(app: &App) -> Element<'_, Message> {
    let field = |label, at: usize| {
        let chips: Vec<_> = app.guests[at].iter().map(Chip::new).collect();
        Chips::new(label, chips, &app.typed[at], move |event| {
            Message::Guests(at, event)
        })
        .cross("Remove")
        // Both fields get the same hand.
        .moves(app.held.as_ref().map(|(_, _, hand)| hand))
    };
    column![field("Must come", 0), field("May come", 1)]
        .spacing(12)
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    let Message::Guests(at, event) = message;
    match event {
        Event::Take { at: chip, hand } => app.held = Some((at, chip, hand)),
        Event::Put => {
            if let Some((from, chip, _)) = app.held.take() {
                let guest = app.guests[from].remove(chip);
                app.guests[at].push(guest);
            }
        }
        Event::LetGo => app.held = None,
        event => event.apply(&mut app.guests[at], &mut app.typed[at]),
    }
    Task::none()
}

// Below: only for the pictures and the test.

use iced::Point;
use iced::mouse::Button;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<App, Message> {
    let names = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    let app = App {
        guests: [names(&["Ada", "Ben", "Cleo"]), names(&["Dora"])],
        ..App::default()
    };
    Rig::new(app, |app| framed(view(app)), update, (420.0, 164.0))
}

fn behind(chip: Point) -> Point {
    Point::new(chip.x + 120.0, chip.y)
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("moving-chips", || {
        let mut rig = open();
        let (ben, dora) = (rig.find("Ben"), rig.find("Dora"));
        rig.hold(ben, Button::Left);
        rig.point(behind(dora));
        rig
    });
}

#[test]
fn a_guest_goes_to_the_other_field() {
    let mut rig = open();
    let (ben, dora) = (rig.find("Ben"), rig.find("Dora"));
    rig.hold(ben, Button::Left);
    rig.point(behind(dora));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.guests[0], ["Ada", "Cleo"]);
    assert_eq!(rig.app.guests[1], ["Dora", "Ben"]);
}

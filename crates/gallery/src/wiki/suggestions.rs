use iced::Task;
use rcubes::Element;
use rcubes::float::{Suggest, Suggestions};
use rcubes::input;

struct App {
    places: Vec<String>,
    place: String,
}

#[derive(Debug, Clone)]
enum Message {
    Place(String),
}

fn view(app: &App) -> Element<'_, Message> {
    let field = input::field("Place", &app.place)
        .help("Choose a place or type one of your own.")
        .on_input(Message::Place);
    Suggest::new(field, Suggestions::of(&app.places)).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    // The same for a place that was typed and for one that was taken from the list.
    let Message::Place(place) = message;
    app.place = place;
    Task::none()
}

// Below: only for the pictures and the test.

use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<App, Message> {
    let places = ["Library", "Meeting room", "Small meeting room", "Workshop"];
    let app = App {
        places: places.map(str::to_owned).to_vec(),
        place: String::new(),
    };
    let mut rig = Rig::new(app, |app| framed(view(app)), update, (320.0, 176.0));
    rig.named(Named::Tab);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("suggestions", || {
        let mut rig = open();
        rig.write("ro");
        rig.named(Named::ArrowDown);
        rig
    });
}

#[test]
fn only_a_row_that_somebody_went_to_is_taken() {
    let mut rig = open();
    rig.write("meet");
    rig.named(Named::Enter);
    assert_eq!(rig.app.place, "meet");
    rig.write("i");
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(rig.app.place, "Meeting room");
}

use iced::widget::column;
use rcubes::Element;
use rcubes::float::Combo;
use rcubes::focus::{Label, Marked};
use rcubes::theme::space;

#[derive(Debug, Clone)]
enum Message {
    City(String),
}

struct App {
    cities: Vec<String>,
    city: Option<String>,
}

fn view(app: &App) -> Element<'_, Message> {
    let label = Marked::parse("&City");
    let combo = Combo::new(label.clone(), &app.cities, app.city.clone(), Message::City)
        .placeholder("Search for a city")
        .empty("Nothing found")
        .width(220);
    // It does not show its label, so that stands above.
    column![Label::new(label), combo]
        .spacing(space::TINY)
        .into()
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(city: Option<&str>) -> Rig<App, Message> {
    let cities = [
        "Berlin", "Bern", "Bremen", "Lisbon", "London", "Madrid", "Vienna",
    ];
    let app = App {
        cities: cities.map(str::to_owned).to_vec(),
        city: city.map(str::to_owned),
    };
    let update = |app: &mut App, Message::City(city)| {
        app.city = Some(city);
        Task::none()
    };
    let mut rig = Rig::new(app, |app| framed(view(app)), update, (252.0, 188.0));
    rig.named(Named::Tab);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("combo", || {
        let mut rig = open(None);
        rig.write("be");
        rig
    });
}

#[test]
fn typing_the_arrows_and_enter_choose() {
    let mut rig = open(Some("Vienna"));
    rig.write("on");
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(rig.app.city.as_deref(), Some("London"));
}

#[test]
fn escape_leaves_everything_as_it_was() {
    let mut rig = open(Some("Vienna"));
    rig.write("be");
    rig.named(Named::Escape);
    assert_eq!(rig.app.city.as_deref(), Some("Vienna"));
}

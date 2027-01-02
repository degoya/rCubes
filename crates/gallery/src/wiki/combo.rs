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

/// A picture, the group in which it stands, and how large it is.
type Scene = (&'static str, &'static str, &'static str);

const SCENES: [Scene; 5] = [
    ("Evening", "Favourites", "4 MB"),
    ("Morning", "Sky", "3 MB"),
    ("Evening", "Sky", "4 MB"),
    ("Lake", "Water", "2 MB"),
    ("Surf", "Water", "6 MB"),
];

#[derive(Clone)]
struct Picture(Scene);

impl PartialEq for Picture {
    /// It is the same one in both groups.
    fn eq(&self, other: &Self) -> bool {
        self.0.0 == other.0.0
    }
}

impl std::fmt::Display for Picture {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.0.0)
    }
}

fn pictures_of<'a>(chosen: &str) -> Element<'a, &'static str> {
    let all = SCENES.map(Picture).to_vec();
    let chosen = all.iter().find(|one| one.0.0 == chosen).cloned();
    Combo::new("Picture", all, chosen, |one| one.0.0)
        .groups(|one| one.0.1.to_owned())
        .details(|one| one.0.2.to_owned())
        .pictures((48.0, 27.0), |one| Some(small_picture(one.0.0)))
        .empty("Nothing found")
        .into()
}

use iced::Alignment;
use iced::widget::{container, row, text};
use rcubes::icon::{Icon, icon};

fn tile<'a>(chosen: &'static str) -> Element<'a, &'static str> {
    let all = SCENES.map(Picture).to_vec();
    let now = all.iter().find(|one| one.0.0 == chosen).cloned();
    let sign = icon(Icon::Expand, 12);
    let picture = container(small_picture(chosen)).width(48).height(27);
    let face = row![text("1"), picture, text(chosen), sign];
    let face = face.spacing(8).align_y(Alignment::Center);
    Combo::new("Pad 1", all, now, |one| one.0.0)
        .groups(|one| one.0.1.to_owned())
        .pictures((48.0, 27.0), |one| Some(small_picture(one.0.0)))
        .placeholder("Search")
        .empty("Nothing found")
        .width(240)
        .at(container(face).padding(8).style(container::bordered_box))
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

/// Colours in the place of a picture from a file.
fn small_picture<'a>(name: &str) -> Element<'a, std::convert::Infallible> {
    let [red, green, blue] = match name {
        "Evening" => [0xc8, 0x6a, 0x5e],
        "Morning" => [0x8f, 0xbd, 0xe4],
        "Lake" => [0x3d, 0x78, 0x9c],
        _ => [0x4a, 0xa3, 0xa8],
    };
    // fixed-colour: it is a picture
    let color = iced::Color::from_rgb8(red, green, blue);
    iced::widget::container("")
        .width(iced::Fill)
        .height(iced::Fill)
        .style(move |_| iced::widget::container::background(color))
        .into()
}

fn open_tile() -> Rig<&'static str, &'static str> {
    let mut rig = Rig::new(
        "Lake",
        |chosen: &&'static str| framed(tile(chosen)),
        |chosen: &mut &'static str, name| {
            *chosen = name;
            Task::none()
        },
        (270.0, 380.0),
    );
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig.frame();
    rig
}

#[test]
fn a_tile_opens_it_and_shows_what_was_taken() {
    let mut rig = open_tile();
    rig.write("sur");
    rig.named(Named::Enter);
    assert_eq!(rig.app, "Surf");
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("combo-tile", open_tile);
    shoot.take("combo-groups", || {
        let mut rig = Rig::new(
            "Evening",
            |chosen: &&'static str| framed(pictures_of(chosen)),
            |chosen: &mut &'static str, name| {
                *chosen = name;
                Task::none()
            },
            (300.0, 340.0),
        );
        rig.named(Named::Tab);
        rig.named(Named::ArrowDown);
        rig
    });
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

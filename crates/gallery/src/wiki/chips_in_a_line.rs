use iced::Color;
use rcubes::Element;
use rcubes::chips::{self, Chip};

struct App {
    labels: Vec<(String, Color)>,
}

fn view(app: &App) -> Element<'_, ()> {
    let label = |(name, color): &'_ (String, Color)| Chip::new(name.clone()).color(*color);
    let labels: Vec<_> = app.labels.iter().map(label).collect();
    chips::line("Labels", labels, None)
}

// Below: only for the pictures and the test.

use iced::Task;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(width: f32) -> Rig<App, ()> {
    let labels = [
        ("Travel", 0x1F, 0x62, 0xB5),
        ("Invoice", 0x1E, 0x7B, 0x34),
        ("Holiday", 0xB8, 0x52, 0x00),
        ("Family", 0x7A, 0x3F, 0xB0),
        ("Urgent", 0xC4, 0x2B, 0x1C),
    ];
    let label = |(name, red, green, blue): (&str, u8, u8, u8)| {
        // fixed-colour: somebody chooses it for a label
        (name.to_owned(), Color::from_rgb8(red, green, blue))
    };
    let app = App {
        labels: labels.map(label).to_vec(),
    };
    Rig::new(app, |app| framed(view(app)), |_, ()| Task::none(), (width, 60.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("chips-in-a-line", || open(280.0));
}

#[test]
fn what_has_no_room_is_counted() {
    assert!(super::shows(&mut open(280.0), "+3"));
    assert!(super::shows(&mut open(600.0), "Urgent"));
}

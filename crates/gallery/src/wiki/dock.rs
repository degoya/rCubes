use iced::widget::{column, text};
use rcubes::Element;
use rcubes::dock::{Column, Dock, Event};
use rcubes::input;
use rcubes::theme::space;

#[derive(Debug, Clone)]
enum Message {
    Dock(Event),
    Places(bool),
    Width(f32),
    Store,
    Larger,
}

struct Window {
    /// What the user wants. It stays when there is no room.
    places: bool,
    preview: bool,
    width: f32,
    /// What would be in the settings of the program.
    stored: f32,
    /// Whether there is a preview to load.
    loads: bool,
}

impl Window {
    fn view(&self) -> Element<'_, Message> {
        let shown = input::switch("Places", self.places, Some(Message::Places(!self.places)));
        let files = column![shown, "The files"].spacing(space::MEDIUM);
        let places = self.places.then(|| {
            Column::new("Places", text("Home"), self.width)
                .movable("Places and files", 80.0..=200.0, Message::Width)
                .usual(120.0)
                .on_end(Message::Store)
        });
        let preview = self.preview.then(|| {
            let larger = input::button("Larger", Some(Message::Larger));
            let content = column!["A picture", larger].spacing(space::SMALL);
            Column::new("Preview", content, 160.0)
        });
        // The files keep at least 180.
        Dock::new(files, 180.0)
            .left(places)
            .right(preview)
            .on_event(Message::Dock)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Dock(Event::Shown { right, .. }) => self.loads = right,
            Message::Places(places) => self.places = places,
            Message::Width(width) => self.width = width,
            Message::Store => self.stored = self.width,
            Message::Dock(_) | Message::Larger => {}
        }
    }
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use iced::{Point, Task, mouse::Button};
use rcubes_test::Rig;

use super::{Shoot, framed};

type Page = Rig<Window, Message>;

/// Room for all, with 16 at each edge.
const WIDE: f32 = 32.0 + 120.0 + 8.0 + 180.0 + 8.0 + 160.0;

fn open(width: f32) -> Page {
    let window = Window {
        places: true,
        preview: true,
        width: 120.0,
        stored: 120.0,
        loads: false,
    };
    let update = |window: &mut Window, message| {
        window.update(message);
        Task::none()
    };
    Rig::new(window, |window| framed(window.view()), update, (width, 160.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("dock", || open(WIDE + 32.0));
    shoot.take("dock-keyboard", || {
        let mut rig = open(WIDE + 32.0);
        // Back from the first control: the last one is in the right column.
        rig.press(
            iced::keyboard::Key::Named(Named::Tab),
            iced::keyboard::Modifiers::SHIFT,
        );
        rig
    });
    shoot.take("dock-narrow", || open(400.0));
}

#[test]
fn the_preview_gives_way_first_and_comes_back() {
    let mut rig = open(WIDE);
    assert!(rig.app.loads);
    // The left column becomes as narrow as it may be before one goes.
    rig.resize((WIDE - 40.0, 160.0));
    assert!(rig.app.loads);
    rig.resize((WIDE - 41.0, 160.0));
    assert!(!rig.app.loads && rig.app.preview);
    rig.find("Home");
    rig.resize((WIDE, 160.0));
    assert!(rig.app.loads);
}

#[test]
fn the_left_column_is_widened_and_switched_off() {
    let mut rig = open(WIDE + 100.0);
    let grip = Point::new(16.0 + 120.0 + 4.0, 100.0);
    rig.hold(grip, Button::Left);
    rig.point(Point::new(grip.x + 30.0, 100.0));
    assert_eq!((rig.app.width, rig.app.stored), (150.0, 120.0));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.stored, 150.0);
    let switch = rig.texts();
    let switch = switch.iter().rfind(|(words, _)| words == "Places");
    rig.click(switch.expect("the switch").1.center());
    assert!(!rig.app.places);
    assert!(rig.texts().iter().all(|(words, _)| words != "Home"));
}

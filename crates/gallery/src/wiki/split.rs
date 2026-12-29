use iced::Fill;
use iced::widget::{container, text};
use rcubes::Element;
use rcubes::split::{At, Split};

/// The list is 200 wide, and the letter has the rest.
const USUAL: At = At::First(200.0);

#[derive(Debug, Clone)]
enum Message {
    Border(At),
    Store,
}

struct Window {
    border: At,
    /// What would be in the settings of the program.
    stored: At,
}

impl Window {
    fn view(&self) -> Element<'_, Message> {
        let list = container(text("The letters")).center(Fill);
        let letter = container(text("The chosen one")).center(Fill);
        Split::new(
            "Border between letters and text",
            list,
            letter,
            self.border,
            Message::Border,
        )
        .least(120.0, 160.0)
        .usual(USUAL)
        .on_end(Message::Store)
        .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Border(at) => self.border = at,
            Message::Store => self.stored = self.border,
        }
    }
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use iced::{Point, Task, mouse::Button};
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<Window, Message> {
    let window = Window {
        border: USUAL,
        stored: USUAL,
    };
    let update = |window: &mut Window, message| {
        window.update(message);
        Task::none()
    };
    Rig::new(
        window,
        |window| framed(window.view()),
        update,
        (500.0, 160.0),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("split", open);
    shoot.take("split-keyboard", || {
        let mut rig = open();
        rig.named(Named::Tab);
        rig
    });
}

#[test]
fn it_is_dragged_stored_and_brought_back() {
    let mut rig = open();
    // The edge of the picture is 16 wide.
    let grip = Point::new(16.0 + 200.0 + 4.0, 80.0);
    rig.hold(grip, Button::Left);
    rig.point(Point::new(grip.x + 50.0, 80.0));
    assert_eq!((rig.app.border, rig.app.stored), (At::First(250.0), USUAL));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.stored, At::First(250.0));
    rig.named(Named::Tab);
    rig.named(Named::Home);
    assert_eq!(rig.app.border, At::First(120.0));
    rig.named(Named::Delete);
    assert_eq!(rig.app.border, USUAL);
}

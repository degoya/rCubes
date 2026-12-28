use iced::widget::column;
use rcubes::Element;
use rcubes::input::{self, NumberError, Numbers, Separators};
use rcubes::theme::space;

struct Limit {
    /// What stands in the field, also half typed.
    size: String,
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Size(String),
    Save(f64),
}

fn sizes() -> Numbers<'static> {
    Numbers::new(Separators::ENGLISH)
        .between(1.0..=2000.0)
        .step(0.5)
        .units(&["GB"])
}

fn view(limit: &Limit) -> Element<'_, Message> {
    let size = sizes().read(&limit.size);
    let wrong = match size {
        // While somebody types, half a number is no mistake.
        Ok(_) | Err(NumberError::Unfinished) => None,
        Err(NumberError::Unreadable) => Some("Please a number such as 12.5."),
        Err(NumberError::TooSmall) => Some("At least 1 GB."),
        Err(NumberError::TooLarge) => Some("At most 2,000 GB."),
    };
    column![
        input::number("Largest size", &limit.size, sizes())
            .error(wrong)
            .width(200)
            .on_input(Message::Size),
        input::button("Save", size.ok().map(Message::Save)),
    ]
    .spacing(space::MEDIUM)
    .into()
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use iced::{Point, Task};
use rcubes::access::{self, Node};
use rcubes_test::Rig;

use super::{Shoot, framed};

type Page = Rig<(Limit, Option<f64>), Message>;

fn open(size: &str, height: f32) -> Page {
    let limit = Limit {
        size: size.to_owned(),
    };
    Rig::new(
        (limit, None),
        |(limit, _)| framed(view(limit)),
        |(limit, saved), message| {
            match message {
                Message::Size(size) => limit.size = size,
                Message::Save(size) => *saved = Some(size),
            }
            Task::none()
        },
        (232.0, height),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("number-field", || {
        let mut rig = open("1,250.5", 126.0);
        rig.named(Named::Tab);
        rig
    });
    shoot.take("number-field-error", || {
        let mut rig = open("2,500", 150.0);
        rig.named(Named::Tab);
        rig
    });
}

#[test]
fn it_is_typed_or_stepped_and_saved_as_a_number() {
    let mut rig = open("", 150.0);
    rig.named(Named::Tab);
    rig.write("1,250");
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.0.size, "1250.5");
    // The buttons for the steps are passed over.
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(rig.app.1, Some(1250.5));
}

#[test]
fn a_step_leads_from_outside_to_the_limit() {
    let mut rig = open("2500", 150.0);
    rig.named(Named::Tab);
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.0.size, "2500");
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.0.size, "2000");
}

#[test]
fn a_button_for_a_step_leaves_the_focus_where_it_is() {
    let field = |rig: &mut Page| -> Node {
        let all = rig.result(access::tree());
        all.expect("the controls").swap_remove(0)
    };
    for focused in [false, true] {
        let mut rig = open("5", 150.0);
        if focused {
            rig.named(Named::Tab);
        }
        let place = field(&mut rig).bounds;
        let up = Point::new(place.x + place.width - 36.0, place.center_y());
        rig.click(up);
        assert_eq!(rig.app.0.size, "5.5");
        assert_eq!(field(&mut rig).focused, focused);
    }
}

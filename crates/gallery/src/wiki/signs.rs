use iced::widget::{column, container, text};
use rcubes::Element;
use rcubes::float::Popover;
use rcubes::input;
use rcubes::signs::{Event, Picker, Sign, Signs};
use rcubes::theme::space;

#[derive(Default)]
struct App {
    text: String,
    /// There only while somebody chooses.
    picker: Option<Picker>,
    /// What was used, the last one first. Save it with your settings.
    last: Vec<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Open,
    Close,
    Signs(Event),
}

/// Your signs with their names, in your language.
fn all() -> Vec<(String, Vec<Sign>)> {
    let arrows = vec![
        Sign::new("←", "Arrow to the left").keywords("back west"),
        Sign::new("→", "Arrow to the right").keywords("next east"),
        Sign::new("↑", "Arrow up").keywords("north"),
        Sign::new("↓", "Arrow down").keywords("south"),
    ];
    let maths = vec![
        Sign::new("≈", "About the same").keywords("almost equal"),
        Sign::new("≠", "Not the same").keywords("unequal"),
        Sign::new("≤", "At most").keywords("less equal"),
        Sign::new("≥", "At least").keywords("more equal"),
        Sign::new("±", "More or less").keywords("plus minus"),
        Sign::new("∞", "Without end").keywords("infinite"),
        Sign::new("√", "Root"),
        Sign::new("∑", "Sum"),
    ];
    let money = vec![
        Sign::new("€", "Euro"),
        Sign::new("£", "Pound"),
        Sign::new("¥", "Yen"),
        Sign::new("¢", "Cent"),
    ];
    [("Arrows", arrows), ("Mathematics", maths), ("Money", money)]
        .map(|(name, signs)| (name.to_owned(), signs))
        .into()
}

fn view(app: &App) -> Element<'_, Message> {
    let button = input::button("Insert a sign", Some(Message::Open)).stop();
    let panel = app.picker.as_ref().map(|picker| {
        let signs = Signs::new("Signs", "Clear the search", picker, Message::Signs)
            .placeholder("Search")
            .empty("Nothing found");
        // As wide as it is to be, it takes all there is.
        container(signs).width(280).into()
    });
    let button = button.expanded(app.picker.is_some());
    let button = Popover::new(button, "Insert a sign", panel, Message::Close);
    column![text(&app.text), button].spacing(space::SMALL).into()
}

fn update(app: &mut App, message: Message) {
    match message {
        Message::Open => {
            let picker = Picker::new(all()).recent("Used last", &app.last);
            app.picker = Some(picker);
        }
        Message::Close => app.picker = None,
        Message::Signs(event) => {
            let chosen = app.picker.as_mut().and_then(|picker| picker.update(event));
            if let Some(sign) = chosen {
                app.picker = None;
                app.text.push_str(&sign);
                app.last.retain(|other| *other != sign);
                app.last.insert(0, sign);
                app.last.truncate(16);
            }
        }
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(last: &[&str]) -> Rig<App, Message> {
    let app = App {
        text: "20 °C ".to_owned(),
        last: last.iter().map(|sign| (*sign).to_owned()).collect(),
        ..App::default()
    };
    let update = |app: &mut App, message| {
        update(app, message);
        Task::none()
    };
    let mut rig = Rig::new(app, |app| framed(view(app)), update, (340.0, 452.0));
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("signs", || {
        let mut rig = open(&["→", "€"]);
        for key in [Named::ArrowDown, Named::ArrowDown, Named::ArrowRight] {
            rig.named(key);
        }
        rig
    });
    shoot.take("signs-search", || {
        let mut rig = open(&[]);
        rig.write("equal");
        rig
    });
}

#[test]
fn a_sign_is_found_taken_and_stands_first_the_next_time() {
    let mut rig = open(&["€"]);
    rig.write("equal al");
    rig.named(Named::Enter);
    assert_eq!(rig.app.text, "20 °C ≈");
    assert_eq!(rig.app.last, ["≈", "€"]);
    // The keyboard is back on the button.
    rig.named(Named::Enter);
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowRight);
    rig.named(Named::Enter);
    assert_eq!(rig.app.text, "20 °C ≈€");
    assert_eq!(rig.app.last, ["€", "≈"]);
}

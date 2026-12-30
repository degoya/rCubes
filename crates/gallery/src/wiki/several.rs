use iced::Task;
use iced::widget::column;
use rcubes::Element;
use rcubes::float::Several;
use rcubes::focus::{Label, Marked};
use rcubes::theme::space;

const DAYS: [&str; 5] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];

struct App {
    chosen: Vec<&'static str>,
}

#[derive(Debug, Clone)]
enum Message {
    Day(&'static str, bool),
}

fn view(app: &App) -> Element<'_, Message> {
    let label = Marked::parse("&Days");
    let days = Several::new(label.clone(), &DAYS[..], &app.chosen, Message::Day)
        .words(format!("{} of {}", app.chosen.len(), DAYS.len()))
        .empty("Nothing found")
        .width(220);
    // It does not show its label, so that stands above.
    column![Label::new(label), days]
        .spacing(space::TINY)
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Day(day, true) => app.chosen.push(day),
        Message::Day(day, false) => app.chosen.retain(|one| *one != day),
    }
    Task::none()
}

// Below: only for the pictures and the test.

use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<App, Message> {
    let app = App {
        chosen: vec!["Monday", "Friday"],
    };
    let mut rig = Rig::new(app, |app| framed(view(app)), update, (252.0, 240.0));
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("several", open);
}

#[test]
fn the_list_stays_open_for_the_next_one() {
    let mut rig = open();
    rig.write("wed");
    rig.named(Named::Enter);
    assert_eq!(rig.app.chosen, ["Monday", "Friday", "Wednesday"]);
    rig.named(Named::Enter);
    assert_eq!(rig.app.chosen, ["Monday", "Friday"]);
}

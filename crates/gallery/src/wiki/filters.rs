use iced::Task;
use rcubes::Element;
use rcubes::chips::Chip;
use rcubes::filter::Filters;

struct App {
    filters: Vec<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Remove(usize),
    Clear,
}

fn view(app: &App) -> Element<'_, Message> {
    let chips: Vec<_> = app.filters.iter().map(Chip::new).collect();
    Filters::new("Filters", chips, "Remove", Message::Remove)
        .clear("Remove all", Message::Clear)
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Remove(at) => drop(app.filters.remove(at)),
        Message::Clear => app.filters.clear(),
    }
    Task::none()
}

// Below: only for the pictures and the test.

use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<App, Message> {
    let app = App {
        filters: ["Kind: picture", "Since last week"].map(str::to_owned).to_vec(),
    };
    let mut rig = Rig::new(app, |app| framed(view(app)), update, (420.0, 64.0));
    rig.named(Named::Tab);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("filters", open);
}

#[test]
fn each_filter_goes_by_itself_and_all_together() {
    let mut rig = open();
    rig.named(Named::Delete);
    assert_eq!(rig.app.filters, ["Since last week"]);
    let all = rig.find("Remove all");
    rig.click(all);
    assert!(rig.app.filters.is_empty());
}

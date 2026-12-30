use iced::Task;
use iced::widget::{column, text};
use rcubes::Element;
use rcubes::input;
use rcubes::search::Query;
use rcubes::text::muted;
use rcubes::theme::space;

const FRUIT: [&str; 5] = ["Apple", "Cherry", "Grape", "Pear", "Plum"];

#[derive(Default)]
struct Shop {
    search: String,
}

#[derive(Debug, Clone)]
enum Message {
    Search(String),
}

fn view(shop: &Shop) -> Element<'_, Message> {
    let query = Query::new(&shop.search);
    let is_found = |name: &&&str| query.as_ref().is_none_or(|query| query.finds([**name]));
    let found: Vec<_> = FRUIT.iter().filter(is_found).copied().collect();
    column![
        input::search("Search", &shop.search, "Empty the search").on_input(Message::Search),
        text(match found.is_empty() {
            true => "Nothing found.".to_owned(),
            false => found.join(", "),
        })
        .style(muted),
    ]
    .spacing(space::SMALL)
    .into()
}

fn update(shop: &mut Shop, message: Message) -> Task<Message> {
    // The cross and Escape send an empty text.
    let Message::Search(search) = message;
    shop.search = search;
    Task::none()
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(search: &str) -> Rig<Shop, Message> {
    let search = search.to_owned();
    let shop = Shop { search };
    Rig::new(shop, |shop| framed(view(shop)), update, (320.0, 112.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("search-field", || {
        let mut rig = open("");
        rig.named(Named::Tab);
        rig.write("p");
        rig
    });
}

#[test]
fn escape_brings_everything_back() {
    let mut rig = open("");
    rig.named(Named::Tab);
    rig.write("ch");
    rig.find("Cherry");
    rig.named(Named::Escape);
    rig.find("Apple, Cherry, Grape, Pear, Plum");
    rig.write("x");
    rig.find("Nothing found.");
}

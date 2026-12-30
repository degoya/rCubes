use iced::widget::{column, text};
use rcubes::Element;
use rcubes::data::{Data, DataTree, Event, Explorer, Words, Wrong};
use rcubes::input;
use rcubes::text::muted;
use rcubes::theme::space;

struct Answer {
    data: Data,
    explorer: Explorer,
    search: String,
    words: Words,
}

#[derive(Debug, Clone)]
enum Message {
    Tree(Event),
    Search(String),
}

impl Answer {
    fn read(json: &str) -> Result<Self, Wrong> {
        let data = Data::read(json)?;
        Ok(Self {
            explorer: Explorer::new(&data),
            data,
            search: String::new(),
            words: Words {
                label: "Answer".to_owned(),
                root: "All".to_owned(),
                name: "Name".to_owned(),
                value: "Value".to_owned(),
                entries: "{} entries".to_owned(),
                entry: "1 entry".to_owned(),
                typed: "New text".to_owned(),
                taken: "There is one with this name".to_owned(),
                unfit: "A number, true, false or null, please".to_owned(),
                sign: r"Write \\ for \".to_owned(),
            },
        })
    }

    fn view(&self) -> Element<'_, Message> {
        let tree = DataTree::new(&self.data, &self.explorer, &self.words, Message::Tree);
        let path = self.explorer.cursor().and_then(|id| self.data.path(id));
        column![
            input::search("Search", &self.search, "Empty the search").on_input(Message::Search),
            tree.editable(),
            text(path.unwrap_or_default()).style(muted),
        ]
        .spacing(space::SMALL)
        .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Tree(event) => {
                for change in self.explorer.follow(event, &self.data) {
                    self.data.apply(change);
                }
            }
            Message::Search(search) => {
                self.explorer.search(&search);
                self.explorer.next(&self.data, false);
                self.search = search;
            }
        }
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

const GARDEN: &str = r#"{"name": "Garden", "beds": [
    {"plant": "Beans", "count": 24}, {"plant": "Peas", "count": 1.50}
], "watered": true, "note": null}"#;

fn open(search: &str) -> Rig<Answer, Message> {
    let answer = Answer::read(GARDEN).expect("JSON");
    let update = |answer: &mut Answer, message| {
        answer.update(message);
        Task::none()
    };
    let mut rig = Rig::new(answer, |answer| framed(answer.view()), update, (460.0, 400.0));
    rig.named(Named::Tab);
    rig.write(search);
    rig.frame();
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("data", || open("pea"));
}

#[test]
fn a_search_leads_to_what_is_found() {
    let mut rig = open("pea");
    rig.find("$.beds[1].plant");
    rig.find("\"Peas\"");
}

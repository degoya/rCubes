use iced::widget::{row, text};
use iced::Center;
use rcubes::Element;
use rcubes::icon::{Icon, icon};
use rcubes::list::{Arrows, Chosen, Event, Keys, List, Naming, Rename, stem};
use rcubes::theme::space;

struct File {
    id: u32,
    name: String,
}

struct App {
    files: Vec<File>,
    chosen: Chosen<u32>,
    /// The file that gets another name, and what is typed so far.
    typed: Option<(u32, String)>,
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    List(Event<u32>),
    /// F2, a button or a menu.
    Rename,
    Name(Naming),
}

impl App {
    fn keys(&self) -> Keys<'_, u32> {
        Keys::new(self.files.len(), |row| self.files[row].id)
    }

    fn view(&self) -> Element<'_, Message> {
        let line = |at: usize| {
            let name = text(&self.files[at].name);
            let line = row![icon(Icon::File, 16), name];
            line.spacing(space::SMALL).align_y(Center).into()
        };
        let name = |at: usize| self.files[at].name.clone();
        let rename = self.typed.as_ref().map(|(id, typed)| {
            // The icon and the gap behind it stay in sight.
            Rename::new(*id, "New name", typed, Message::Name)
                .after(16.0)
                .marks(stem(typed))
        });
        List::new("Files", self.keys(), &self.chosen, name, line)
            .on_event(Message::List)
            .slow_clicks()
            .rename(rename)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::List(Event::Rename(id)) => self.begin(id),
            Message::List(event) => {
                let mut chosen = self.chosen.clone();
                chosen.follow(&event, Arrows::Choose, &self.keys());
                self.chosen = chosen;
            }
            Message::Rename => {
                if let Some(id) = self.chosen.cursor() {
                    self.begin(*id);
                }
            }
            Message::Name(Naming::Typed(name)) => {
                if let Some((_, typed)) = &mut self.typed {
                    *typed = name;
                }
            }
            Message::Name(Naming::Drop) => self.typed = None,
            // Enter, and here also whoever goes elsewhere.
            Message::Name(_) => self.take(),
        }
    }

    fn begin(&mut self, id: u32) {
        let file = self.files.iter().find(|file| file.id == id);
        self.typed = file.map(|file| (id, file.name.clone()));
    }

    fn take(&mut self) {
        let Some((id, name)) = self.typed.take() else {
            return;
        };
        let file = self.files.iter_mut().find(|file| file.id == id);
        if let Some(file) = file.filter(|_| !name.is_empty()) {
            file.name = name;
        }
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open() -> Rig<App, Message> {
    let names = ["garden.jpg", "letter.odt", "plan.pdf", "seeds.txt"];
    let files = names.iter().zip(1..).map(|(name, id)| File {
        id,
        name: (*name).to_owned(),
    });
    let app = App {
        files: files.collect(),
        chosen: Chosen::one(3),
        typed: None,
    };
    let update = |app: &mut App, message| {
        app.update(message);
        Task::none()
    };
    let mut rig = Rig::new(app, |app| framed(app.view()), update, (280.0, 160.0));
    rig.named(Named::Tab);
    rig.app.update(Message::Rename);
    rig.frame();
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("renaming", open);
}

#[test]
fn what_is_typed_takes_the_place_of_the_name_before_its_ending() {
    let mut rig = open();
    rig.write("map");
    rig.named(Named::Enter);
    assert_eq!(rig.app.files[2].name, "map.pdf");
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.chosen, Chosen::one(2), "the list has the keyboard");
}

use iced::Element;
use rcubes::brief::Brief;
use rcubes::list::{Arrows, Chosen, Event, Keys, Room};
use rcubes::text::shortened;

struct Files {
    names: Vec<String>,
    chosen: Chosen<usize>,
    top: usize,
    room: Option<Room>,
}

#[derive(Debug, Clone)]
enum Message {
    File(Event<usize>),
    Top(usize),
    Room(Room),
}

impl Files {
    fn keys(&self) -> Keys<'_, usize> {
        Keys::new(self.names.len(), |row| row)
    }

    fn view(&self) -> Element<'_, Message> {
        let name = |row: usize| self.names[row].clone();
        let row = |row: usize, _width: f32| shortened(&*self.names[row]).into();
        Brief::new("Files", self.keys(), &self.chosen, name, row)
            .columns(150.0, 4.0)
            .top(self.top, Message::Top)
            .on_room(Message::Room)
            .on_event(Message::File)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::File(event) => {
                let mut chosen = self.chosen.clone();
                chosen.follow(&event, Arrows::Choose, &self.keys());
                self.chosen = chosen;
                // The cursor stays in sight.
                if let (Some(room), Some(row)) = (self.room, self.chosen.cursor()) {
                    self.top = room.top_to_show(*row, self.top, self.names.len());
                }
            }
            Message::Top(row) => self.top = row,
            Message::Room(room) => self.room = Some(room),
        }
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(size: (f32, f32)) -> Rig<Files, Message> {
    let names = (1..=60).map(|number| format!("Report {number:02}.txt"));
    let files = Files {
        names: names.collect(),
        chosen: Chosen::one(1),
        top: 0,
        room: None,
    };
    let update = |files: &mut Files, message| {
        files.update(message);
        Task::none()
    };
    Rig::new(files, |files| framed(files.view()), update, size)
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("brief", || {
        let mut rig = open((520.0, 260.0));
        rig.named(Named::Tab);
        rig
    });
}

#[test]
fn the_cursor_stays_in_sight() {
    let mut rig = open((520.0, 260.0));
    rig.frame();
    rig.named(Named::Tab);
    rig.named(Named::End);
    let room = rig.app.room.expect("a room");
    assert_eq!(rig.app.top, room.last_top(60));
    assert!(rig.app.top > 0 && rig.app.top.is_multiple_of(room.rows));
    rig.named(Named::Home);
    assert_eq!(rig.app.top, 0);
}

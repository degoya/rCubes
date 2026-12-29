use iced::widget::text;
use rcubes::Element;
use rcubes::list::{self, Arrows, Chosen, Keys};
use rcubes::table::{Column, Event, Table, Width};
use rcubes::text::shortened;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Of {
    Title,
    Artist,
    Length,
}

#[derive(Debug, Clone)]
enum Message {
    Row(list::Event<u32>),
    Column(Event<Of>),
}

struct Song {
    id: u32,
    title: &'static str,
    artist: &'static str,
    seconds: u32,
}

struct Songs {
    songs: Vec<Song>,
    chosen: Chosen<u32>,
    sorted: (Of, bool),
    /// Each column with the width that somebody gave it, in their order.
    columns: Vec<(Of, Option<f32>)>,
}

impl Songs {
    fn view(&self) -> Element<'_, Message> {
        let columns = self.columns.iter().map(|(of, width)| match of {
            Of::Title => Column::new(*of, "Title", Width::REST),
            Of::Artist => Column::new(*of, "Artist", Width::fixed(width.unwrap_or(140.0))),
            Of::Length => {
                Column::new(*of, "Length", Width::fixed(width.unwrap_or(72.0))).right()
            }
        });
        let cell = |row: usize, of: &Of| {
            let song = &self.songs[row];
            match of {
                Of::Title => shortened(song.title).into(),
                Of::Artist => shortened(song.artist).into(),
                Of::Length => {
                    text(format!("{}:{:02}", song.seconds / 60, song.seconds % 60)).into()
                }
            }
        };
        let keys = Keys::new(self.songs.len(), |row| self.songs[row].id);
        let name = |row: usize| self.songs[row].title.to_owned();
        Table::new("Songs", keys, &self.chosen, columns.collect(), name, cell)
            .sorted(self.sorted.0, self.sorted.1)
            .on_event(Message::Row)
            .on_columns(Message::Column)
            .into()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Row(event) => {
                let keys = Keys::new(self.songs.len(), |row| self.songs[row].id);
                self.chosen.follow(&event, Arrows::Choose, &keys);
            }
            Message::Column(Event::Sort(of)) => {
                // Once more turns it round.
                self.sorted = (of, self.sorted != (of, true));
                self.sort();
            }
            Message::Column(Event::Width(of, width)) => {
                for column in &mut self.columns {
                    if column.0 == of {
                        column.1 = width;
                    }
                }
            }
            Message::Column(Event::Move { id, before }) => {
                let at = |columns: &[(Of, _)], of| columns.iter().position(|one| one.0 == of);
                let Some(from) = at(&self.columns, id) else {
                    return;
                };
                let column = self.columns.remove(from);
                let to = before.and_then(|before| at(&self.columns, before));
                self.columns.insert(to.unwrap_or(self.columns.len()), column);
            }
            // `Event::Menu` is the place for a menu with a tick for each column.
            Message::Column(_) => {}
        }
    }

    fn sort(&mut self) {
        let (by, ascending) = self.sorted;
        self.songs.sort_by(|one, other| {
            let order = match by {
                Of::Title => one.title.cmp(other.title),
                Of::Artist => one.artist.cmp(other.artist),
                Of::Length => one.seconds.cmp(&other.seconds),
            };
            if ascending { order } else { order.reverse() }
        });
    }
}

// Below: only for the picture and the test.

use iced::keyboard::{Key, Modifiers, key::Named};
use iced::Task;
use rcubes_test::Rig;

use super::{Shoot, framed};

const SONGS: [(&str, &str, u32); 7] = [
    ("Morning at the lake", "The Paper Boats", 214),
    ("Seven bridges", "Anna Falk", 187),
    ("A letter that was never sent and never read", "Low Tide", 305),
    ("Rain on the roof", "The Paper Boats", 243),
    ("Night train", "Oskar and the Owls", 268),
    ("Home before dark", "Anna Falk", 199),
    ("Lanterns", "Low Tide", 231),
];

fn open(width: f32) -> Rig<Songs, Message> {
    let songs = SONGS.iter().zip(1..);
    let songs = songs.map(|((title, artist, seconds), id)| Song {
        id,
        title,
        artist,
        seconds: *seconds,
    });
    let mut app = Songs {
        songs: songs.collect(),
        chosen: Chosen::one(5),
        sorted: (Of::Title, true),
        columns: vec![(Of::Title, None), (Of::Artist, None), (Of::Length, None)],
    };
    app.sort();
    let update = |app: &mut Songs, message| {
        app.update(message);
        Task::none()
    };
    Rig::new(app, |app| framed(app.view()), update, (width, 260.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("table", || open(520.0));
    shoot.take("table-narrow", || open(200.0));
}

#[test]
fn it_is_sorted_and_rearranged_with_the_keyboard() {
    let mut rig = open(520.0);
    rig.named(Named::Tab);
    rig.named(Named::End);
    rig.named(Named::Enter);
    assert_eq!(rig.app.songs[0].seconds, 187);
    assert_eq!(rig.app.chosen, Chosen::one(5), "the same song");
    rig.press(Key::Named(Named::ArrowLeft), Modifiers::COMMAND);
    let order = rig.app.columns.iter().map(|column| column.0);
    assert_eq!(order.collect::<Vec<_>>(), [Of::Title, Of::Length, Of::Artist]);
}

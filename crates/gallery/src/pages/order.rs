//! Rows that change places: two lists of songs that take from each other.

use iced::widget::{column, container, row, text};
use iced::{Element, Fill};
use rcubes::carry::Effect;
use rcubes::list::{Arrows, Chosen, Event, Hand, Keys, List};
use rcubes::text::{note, shortened};
use rcubes::theme::space;

use crate::app::{App, Texts};

const TODAY: Texts = ["Today", "Heute", "Aujourd’hui", "Hoy"];
const LATER: Texts = ["Later", "Später", "Plus tard", "Más tarde"];
const NOTHING: Texts = [
    "Drag songs here.",
    "Songs hierher ziehen.",
    "Glissez des morceaux ici.",
    "Arrastre canciones aquí.",
];
const HELP: Texts = [
    "Drag the songs, or press Alt and an arrow. Ctrl+X and Ctrl+V bring them into the other list.",
    "Songs ziehen, oder Alt und einen Pfeil drücken. Strg+X und Strg+V bringen sie in die andere Liste.",
    "Glissez les morceaux, ou appuyez sur Alt et une flèche. Ctrl+X et Ctrl+V les mettent dans l’autre liste.",
    "Arrastre las canciones, o pulse Alt y una flecha. Ctrl+X y Ctrl+V las llevan a la otra lista.",
];
const SONGS: [&str; 9] = [
    "Harbour lights",
    "Rain on the roof",
    "Slow train",
    "Paper boats",
    "Last summer",
    "Seven bridges",
    "Night market",
    "Old maps",
    "Tin roof",
];

#[derive(Default)]
struct Songs {
    /// By their numbers.
    songs: Vec<usize>,
    chosen: Chosen<usize>,
}

pub struct State {
    lists: [Songs; 2],
    /// What is on its way.
    songs: Vec<usize>,
    hand: Option<Hand>,
}

impl Default for State {
    fn default() -> Self {
        let songs = |songs: std::ops::Range<usize>| Songs {
            songs: songs.collect(),
            ..Songs::default()
        };
        Self {
            lists: [songs(0..6), songs(6..9)],
            songs: Vec::new(),
            hand: None,
        }
    }
}

/// In which of the lists something happened.
#[derive(Debug, Clone)]
pub struct Message(usize, Event<usize>);

impl State {
    pub fn update(&mut self, Message(at, event): Message) {
        let list = &mut self.lists[at];
        list.chosen
            .follow(&event, Arrows::Choose, &Keys::from(&list.songs[..]));
        match event {
            Event::Move { keys, place } => {
                place.bring(&mut list.songs, &keys, |song| *song);
                self.hand = None;
            }
            Event::Take { keys, hand } => {
                let hand = hand.effects([Effect::Move]);
                (self.songs, self.hand) = (keys, Some(hand));
            }
            Event::Put(place) => {
                for list in &mut self.lists {
                    list.songs.retain(|song| !self.songs.contains(song));
                }
                let songs = &mut self.lists[at].songs;
                let to = place.index(songs, |song| *song);
                songs.splice(to..to, self.songs.drain(..));
                self.hand = None;
            }
            Event::LetGo => self.hand = None,
            _ => {}
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let state = &app.pages.order;
    let list = |at: usize, title: Texts| {
        let Songs { songs, chosen } = &state.lists[at];
        let name = |row: usize| SONGS[songs[row]].to_owned();
        let row = move |row: usize| shortened(SONGS[songs[row]]).into();
        let hand = state.hand.as_ref();
        let list = List::new(app.say(title), Keys::from(&songs[..]), chosen, name, row)
            .id(["today", "later"][at])
            .empty(text(app.say(NOTHING)))
            .on_event(move |event| Message(at, event))
            .sortable()
            .gives(hand)
            .takes(hand);
        column![text(app.say(title)), container(list).height(240)]
            .spacing(space::SMALL)
            .width(Fill)
    };
    column![
        row![list(0, TODAY), list(1, LATER)].spacing(space::LARGE),
        note(app.say(HELP), iced::Settings::default().default_text_size),
    ]
    .spacing(space::MEDIUM)
    .width(Fill)
    .into()
}

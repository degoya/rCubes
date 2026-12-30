use iced::Length;
use iced::widget::{container, row, text};
use rcubes::Element;
use rcubes::list::{Arrows, Chosen, Event, Hand, Keys, List, goal};

struct Queue {
    songs: Vec<&'static str>,
    chosen: Chosen<&'static str>,
}

impl Queue {
    fn keys(&self) -> Keys<'_, &'static str> {
        Keys::from(&self.songs[..])
    }

    fn list(&self) -> List<'_, &'static str, Event<&'static str>> {
        let name = |row: usize| self.songs[row].to_owned();
        let row = |row: usize| text(self.songs[row]).into();
        List::new("Queue", self.keys(), &self.chosen, name, row)
            .on_event(|event| event)
            .sortable()
    }

    fn update(&mut self, event: &Event<&'static str>) {
        let mut chosen = self.chosen.clone();
        chosen.follow(event, Arrows::Choose, &self.keys());
        self.chosen = chosen;
        if let Event::Move { keys, place } = event {
            place.bring(&mut self.songs, keys, |song| *song);
        }
    }
}

/// Two lists. A song goes from one into the other.
struct Party {
    lists: [Queue; 2],
    songs: Vec<&'static str>,
    hand: Option<Hand>,
}

impl Party {
    fn view(&self) -> Element<'_, (usize, Event<&'static str>)> {
        let list = |at: usize| {
            let list = self.lists[at].list().id(["first", "second"][at]);
            let hand = self.hand.as_ref();
            Element::from(list.gives(hand).takes(hand)).map(move |event| (at, event))
        };
        row![list(0), list(1)].spacing(16).into()
    }

    fn update(&mut self, at: usize, event: &Event<&'static str>) {
        self.lists[at].update(event);
        match event {
            Event::Take { keys, hand } => {
                self.songs.clone_from(keys);
                self.hand = Some(hand.clone());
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
            Event::Move { .. } | Event::LetGo => self.hand = None,
            _ => {}
        }
    }
}

/// A player beside a queue. It plays the song that is put onto it.
struct Desk {
    queue: Queue,
    plays: &'static str,
    songs: Vec<&'static str>,
    hand: Option<Hand>,
}

#[derive(Debug, Clone)]
enum Told {
    Queue(Event<&'static str>),
    Play,
}

impl Desk {
    fn view(&self) -> Element<'_, Told> {
        let hand = self.hand.as_ref();
        let queue = Element::from(self.queue.list().gives(hand)).map(Told::Queue);
        let player = container(text(self.plays)).padding(24).width(Length::Fill);
        row![queue, goal(player, hand, Told::Play)]
            .spacing(16)
            .into()
    }

    fn update(&mut self, message: Told) {
        match message {
            Told::Play => {
                self.plays = self.songs[0];
                self.hand = None;
            }
            Told::Queue(event) => {
                self.queue.update(&event);
                match event {
                    Event::Take { keys, hand } => (self.songs, self.hand) = (keys, Some(hand)),
                    Event::Move { .. } | Event::LetGo => self.hand = None,
                    _ => {}
                }
            }
        }
    }
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use iced::mouse::Button;
use iced::{Point, Task};
use rcubes_test::Rig;

use super::{Shoot, framed};

fn queue(songs: &[&'static str]) -> Queue {
    Queue {
        songs: songs.to_vec(),
        chosen: Chosen::default(),
    }
}

fn first() -> Queue {
    queue(&[
        "Harbour lights",
        "Rain on the roof",
        "Slow train",
        "Paper boats",
        "Last summer",
        "Seven bridges",
    ])
}

fn one() -> Rig<Queue, Event<&'static str>> {
    Rig::new(
        first(),
        |queue| framed(queue.list()),
        |queue, event| {
            queue.update(&event);
            Task::none()
        },
        (360.0, 200.0),
    )
}

fn two() -> Rig<Party, (usize, Event<&'static str>)> {
    let lists = [first(), queue(&["Night market", "Old maps", "Tin roof"])];
    Rig::new(
        Party {
            lists,
            songs: Vec::new(),
            hand: None,
        },
        |party| framed(party.view()),
        |party, (at, event)| {
            party.update(at, &event);
            Task::none()
        },
        (440.0, 200.0),
    )
}

fn desk() -> Rig<Desk, Told> {
    let desk = Desk {
        queue: first(),
        plays: "Drop a song here",
        songs: Vec::new(),
        hand: None,
    };
    let update = |desk: &mut Desk, message| {
        desk.update(message);
        Task::none()
    };
    Rig::new(desk, |desk| framed(desk.view()), update, (440.0, 200.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("moving", || {
        let mut rig = one();
        let (from, to) = (rig.find("Rain on the roof"), rig.find("Last summer"));
        rig.hold(from, Button::Left);
        rig.point(Point::new(from.x, to.y - 6.0));
        rig
    });
    shoot.take("moving-two", || {
        let mut rig = two();
        let (from, to) = (rig.find("Slow train"), rig.find("Old maps"));
        rig.hold(from, Button::Left);
        rig.point(Point::new(to.x, to.y - 6.0));
        rig
    });
    shoot.take("moving-goal", || {
        let mut rig = desk();
        let (from, to) = (rig.find("Slow train"), rig.find("Drop a song here"));
        rig.hold(from, Button::Left);
        rig.point(to);
        rig
    });
}

#[test]
fn a_song_is_put_onto_the_player() {
    let mut rig = desk();
    let (from, to) = (rig.find("Slow train"), rig.find("Drop a song here"));
    rig.hold(from, Button::Left);
    rig.point(to);
    rig.let_go(Button::Left);
    rig.frame();
    assert_eq!(rig.app.plays, "Slow train");
    assert_eq!((rig.app.queue.songs.len(), rig.app.hand), (6, None));
}

#[test]
fn a_song_goes_to_another_place_and_into_the_other_list() {
    let mut rig = two();
    let (from, to) = (rig.find("Slow train"), rig.find("Old maps"));
    rig.hold(from, Button::Left);
    rig.point(Point::new(to.x, to.y - 6.0));
    rig.let_go(Button::Left);
    assert_eq!(
        rig.app.lists[1].songs,
        ["Night market", "Slow train", "Old maps", "Tin roof"]
    );
    assert_eq!(rig.app.lists[0].songs.len(), 5);
    assert_eq!(rig.app.hand, None);

    let mut rig = one();
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    rig.press(iced::keyboard::Key::Named(Named::ArrowDown), iced::keyboard::Modifiers::ALT);
    assert_eq!(rig.app.songs[..2], ["Rain on the roof", "Harbour lights"]);
}

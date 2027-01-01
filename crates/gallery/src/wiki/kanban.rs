use iced::Task;
use iced::widget::column;
use rcubes::Element;
use rcubes::kanban::{Change, Event, Kanban, Lane, State, Words};
use rcubes::list::Keys;
use rcubes::text::{Size, muted, shortened};

#[derive(Clone)]
struct Work {
    number: u32,
    title: &'static str,
    who: &'static str,
}

struct Column {
    name: &'static str,
    cards: Vec<Work>,
    /// So many cards are meant to be in it.
    limit: Option<usize>,
    open: bool,
}

struct App {
    columns: Vec<Column>,
    state: State<&'static str, u32>,
}

#[derive(Debug, Clone)]
enum Message {
    Board(Event<&'static str, u32>),
}

impl App {
    fn work(&self, number: u32) -> &Work {
        let mut all = self.columns.iter().flat_map(|column| &column.cards);
        all.find(|work| work.number == number).expect("a card")
    }
}

fn view(app: &App) -> Element<'_, Message> {
    let words = Words {
        fold: ["Fold".to_owned(), "Unfold".to_owned()],
        over: "More than planned".to_owned(),
        empty: "Nothing here".to_owned(),
    };
    let lanes = app.columns.iter().map(|one| {
        let cards = Keys::new(one.cards.len(), |row| one.cards[row].number);
        Lane::new(one.name, one.name, cards)
            .limit(one.limit)
            .open(one.open)
    });
    Kanban::new(
        "Work on the house",
        words,
        lanes,
        &app.state,
        |card| app.work(*card).title.to_owned(),
        |card| {
            let work = app.work(*card);
            let who = shortened(work.who).size(Size::Note).style(muted);
            column![shortened(work.title), who].into()
        },
        Message::Board,
    )
    // What is done stays done.
    .may(|card, lane| *lane != "Open" || !is_done(app, *card))
    .into()
}

fn is_done(app: &App, card: u32) -> bool {
    let done = &app.columns[2].cards;
    done.iter().any(|work| work.number == card)
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    let Message::Board(event) = message;
    match app.state.update(event) {
        Some(Change::Move(to)) => {
            let is_done = to.bring(
                &mut app.columns,
                |one| one.name,
                |one| &mut one.cards,
                |work| work.number,
            );
            let cards = app.columns.iter().find(|one| one.name == to.to);
            let cards = cards.map_or(&[][..], |one| &one.cards);
            let at = cards.iter().position(|work| work.number == to.card);
            if let Some(at) = at.filter(|_| is_done) {
                let (title, of) = (cards[at].title, cards.len());
                let words = format!("{title} is now in {}, {} of {of}", to.to, at + 1);
                app.state.tell(words);
            }
        }
        Some(Change::Fold { lane, open }) => {
            for one in &mut app.columns {
                if one.name == lane {
                    one.open = open;
                }
            }
        }
        // `Change::Open` and `Change::Menu`: a window and a menu for the card.
        _ => {}
    }
    Task::none()
}

// Below: only for the picture and the test.

use iced::Point;
use iced::keyboard::{Key, Modifiers, key::Named};
use iced::mouse::Button;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn shown() -> Rig<App, Message> {
    let mut number = 0;
    let mut cards = |works: &[(&'static str, &'static str)]| {
        let works = works.iter().map(|(title, who)| {
            number += 1;
            Work { number, title, who }
        });
        works.collect()
    };
    let column = |name, cards, limit| Column {
        name,
        cards,
        limit,
        open: true,
    };
    let open = cards(&[
        ("Order the tiles", "Bo"),
        ("Measure the kitchen", "Ada"),
        ("Plant the hedge", "Cleo"),
    ]);
    let doing = cards(&[
        ("Paint the door", "Ada"),
        ("Fix the lamp", "Bo"),
        ("Clean the gutter", "Bo"),
    ]);
    let done = cards(&[("Call the plumber", "Cleo")]);
    let app = App {
        columns: vec![
            column("Open", open, None),
            column("In work", doing, Some(2)),
            column("Done", done, None),
        ],
        state: State::default(),
    };
    Rig::new(app, |app| framed(view(app)), update, (780.0, 330.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("kanban", || {
        let mut rig = shown();
        let (from, to) = (rig.find("Measure the kitchen"), rig.find("Call the plumber"));
        rig.hold(from, Button::Left);
        rig.point(Point::new(to.x, to.y + 40.0));
        rig
    });
}

#[test]
fn a_card_is_brought_to_done_and_stays_there() {
    let mut rig = shown();
    let at = rig.find("Paint the door");
    rig.click(at);
    let alt = |rig: &mut Rig<App, Message>, key| rig.press(Key::Named(key), Modifiers::ALT);
    alt(&mut rig, Named::ArrowRight);
    let done = |rig: &Rig<App, Message>| rig.app.columns[2].cards.len();
    assert_eq!(done(&rig), 2);
    alt(&mut rig, Named::ArrowLeft);
    assert_eq!(done(&rig), 1, "back into work");
    alt(&mut rig, Named::ArrowRight);
    rig.app.columns[1].open = false;
    rig.frame();
    let at = rig.find("Paint the door");
    rig.click(at);
    alt(&mut rig, Named::ArrowLeft);
    assert_eq!(done(&rig), 2, "Open does not take it");
}

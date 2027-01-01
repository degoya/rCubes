use std::collections::{BTreeSet, HashMap};

use iced::widget::text;
use rcubes::Element;
use rcubes::icon::Icon;
use rcubes::list::{Arrows, Chosen, Event, Group, Keys, List, Side, Swipe};
use rcubes::theme::row_height;

struct Mail {
    id: u64,
    subject: &'static str,
}

struct Inbox {
    mails: Vec<Mail>,
    chosen: Chosen<u64>,
}

impl Inbox {
    /// A mail keeps its id when others come, so it stays chosen.
    fn keys(&self) -> Keys<'_, u64> {
        Keys::new(self.mails.len(), |row| self.mails[row].id)
    }

    fn view(&self) -> Element<'_, Event<u64>> {
        let subject = |row: usize| self.mails[row].subject;
        let row = move |row| text(subject(row)).into();
        let name = move |row| subject(row).to_owned();
        List::new("Inbox", self.keys(), &self.chosen, name, row)
            .on_event(|event| event)
            .into()
    }

    fn update(&mut self, event: &Event<u64>) {
        let mut chosen = self.chosen.clone();
        chosen.follow(event, Arrows::Choose, &self.keys());
        self.chosen = chosen;
        if let Event::Open(id) = event {
            println!("Mail {id} opens");
        }
    }
}

/// The chosen mails go, and the next one has the cursor.
fn delete(inbox: &mut Inbox) {
    let gone: BTreeSet<u64> = inbox.chosen.among(&inbox.keys()).into_iter().collect();
    let mut chosen = inbox.chosen.clone();
    chosen.without(&gone, &inbox.keys());
    inbox.chosen = chosen;
    inbox.mails.retain(|mail| !gone.contains(&mail.id));
}

/// The first `today` mails below a heading of their own.
fn grouped(inbox: &Inbox, today: usize) -> Element<'_, Event<u64>> {
    let subject = |row: usize| inbox.mails[row].subject;
    let groups = vec![
        Group { start: 0, len: today },
        Group { start: today, len: inbox.mails.len() - today },
    ];
    let name = move |row| subject(row).to_owned();
    let row = move |row| text(subject(row)).into();
    List::new("Inbox", inbox.keys(), &inbox.chosen, name, row)
        .groups(groups, |at| text(["Today", "Earlier"][at]).size(12).into())
        .on_event(|event| event)
        .into()
}

/// The user chooses how much higher than usual the rows are, from 0 to 12.
fn roomy(inbox: &Inbox, more: u8) -> Element<'_, Event<u64>> {
    let subject = |row: usize| inbox.mails[row].subject;
    let name = move |row| subject(row).to_owned();
    let row = move |row| text(subject(row)).size(13).into();
    List::new("Inbox", inbox.keys(), &inbox.chosen, name, row)
        .heights(row_height(13.0) + f32::from(more.min(12)))
        .on_event(|event| event)
        .into()
}

/// To the left a mail goes away, to the right it is kept, with a finger or with the entries of a menu.
fn swiped(inbox: &Inbox) -> Element<'_, Event<u64>> {
    let subject = |row: usize| inbox.mails[row].subject;
    let name = move |row| subject(row).to_owned();
    let row = move |row| text(subject(row)).into();
    List::new("Inbox", inbox.keys(), &inbox.chosen, name, row)
        .swipes(|_, side| match side {
            Side::Left => Some(Swipe::new(Icon::Delete, "Delete").danger()),
            Side::Right => Some(Swipe::new(Icon::Confirm, "Keep")),
        })
        .on_event(|event| event)
        .into()
}

/// The program knows where each mail is, so the list does not have to look through all of them.
fn found<'a>(inbox: &'a Inbox, places: &'a HashMap<u64, usize>) -> Keys<'a, u64> {
    inbox.keys().found_by(|id| places.get(id).copied())
}

// Below: only for the picture and the test.

use iced::keyboard::key::Named;
use iced::touch::{self, Finger};
use iced::{Point, Task};
use rcubes::access::{self, Role};
use rcubes_test::Rig;

use super::{Shoot, framed};

const SUBJECTS: [&str; 9] = [
    "Minutes of the garden club",
    "Your order is on its way",
    "Holiday pictures",
    "Invitation to the summer party",
    "Offer for the new roof",
    "Tickets for Saturday",
    "Recipe for plum cake",
    "New timetable of the bus",
    "Questions about the contract",
];

#[derive(Clone, Copy)]
enum Shows {
    Plain,
    Groups,
    Swiped,
    /// With so much more room.
    Roomy(u8),
}

struct App {
    inbox: Inbox,
    shows: Shows,
    swiped: Option<(u64, Side)>,
}

fn open(shows: Shows) -> Rig<App, Event<u64>> {
    let mails = SUBJECTS.iter().zip(1..).map(|(subject, id)| Mail { id, subject });
    let mut chosen = Chosen::one(2);
    chosen.toggle(4);
    let inbox = Inbox {
        mails: mails.collect(),
        chosen,
    };
    Rig::new(
        App {
            inbox,
            shows,
            swiped: None,
        },
        |app| {
            framed(match app.shows {
                Shows::Plain => app.inbox.view(),
                Shows::Groups => grouped(&app.inbox, 3),
                Shows::Swiped => swiped(&app.inbox),
                Shows::Roomy(more) => roomy(&app.inbox, more),
            })
        },
        |app, event| {
            app.inbox.update(&event);
            if let Event::Swiped { key, side } = event {
                app.swiped = Some((key, side));
            }
            Task::none()
        },
        (
            360.0,
            match shows {
                Shows::Plain | Shows::Swiped => 284.0,
                Shows::Groups => 340.0,
                Shows::Roomy(_) => 176.0,
            },
        ),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("list", || {
        let mut rig = open(Shows::Plain);
        rig.named(Named::Tab);
        rig
    });
    shoot.take("list-groups", || open(Shows::Groups));
    shoot.take("list-swiped", || {
        let mut rig = open(Shows::Swiped);
        let place = rig.find(SUBJECTS[4]).y;
        finger(&mut rig, &[(300.0, place), (160.0, place)]);
        rig
    });
    shoot.take("list-usual", || open(Shows::Roomy(0)));
    shoot.take("list-roomy", || open(Shows::Roomy(12)));
}

/// A finger goes down and through these points.
fn finger(rig: &mut Rig<App, Event<u64>>, points: &[(f32, f32)]) {
    let id = Finger(1);
    for (at, (x, y)) in points.iter().enumerate() {
        let position = Point::new(*x, *y);
        rig.send(iced::Event::Touch(if at == 0 {
            touch::Event::FingerPressed { id, position }
        } else {
            touch::Event::FingerMoved { id, position }
        }));
    }
}

#[test]
fn a_mail_that_is_swiped_is_told_when_the_finger_is_lifted() {
    let mut rig = open(Shows::Swiped);
    let y = rig.find(SUBJECTS[4]).y;
    finger(&mut rig, &[(300.0, y), (100.0, y)]);
    assert_eq!(rig.app.swiped, None);
    let (id, position) = (Finger(1), Point::new(100.0, y));
    rig.send(iced::Event::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(rig.app.swiped, Some((5, Side::Left)));
}

#[test]
fn a_mail_is_found_by_the_map_of_the_program() {
    let rig = open(Shows::Plain);
    let inbox = &rig.app.inbox;
    let places = inbox.mails.iter().zip(0..).map(|(mail, row)| (mail.id, row)).collect();
    assert_eq!(found(inbox, &places).find(&3), Some(2));
    assert_eq!(inbox.chosen.among(&found(inbox, &places)), [2, 4]);
}

#[test]
fn the_next_mail_has_the_cursor_when_the_chosen_ones_go() {
    let mut rig = open(Shows::Plain);
    delete(&mut rig.app.inbox);
    assert_eq!(rig.app.inbox.chosen.cursor(), Some(&5));
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.inbox.chosen, Chosen::one(6));
}

/// 144 high inside of the edge of 16: six rows of 24, or four of 36.
#[test]
fn everything_follows_the_height_of_the_rows() {
    for (more, height) in [(0, 24.0), (12, 36.0), (200, 36.0)] {
        let mut rig = open(Shows::Roomy(more));
        let rows = |rig: &mut Rig<App, Event<u64>>| -> Vec<_> {
            let nodes = rig.result(access::tree()).unwrap_or_default();
            let rows = nodes.into_iter().filter(|node| node.info.role == Role::Row);
            rows.map(|node| (node.info.label, node.bounds)).collect()
        };
        let before = rows(&mut rig);
        for pair in before.windows(2) {
            let (above, below) = (pair[0].1, pair[1].1);
            assert_eq!(above.height, height);
            assert_eq!(above.y + above.height, below.y, "no gap between rows");
        }
        // The text stays in the middle and keeps its size.
        let words = rig.find(SUBJECTS[1]);
        assert!((words.y - before[1].1.center_y()).abs() < 0.6, "{words:?}");

        // The first and the last point of a row belong to it.
        for (y, row) in [(0.5, 3), (height - 0.5, 3), (height + 0.5, 4)] {
            rig.click(Point::new(100.0, 16.0 + 2.0 * height + y));
            assert_eq!(rig.app.inbox.chosen, Chosen::one(row), "{more}: {y}");
        }
        rig.named(Named::Tab);
        rig.named(Named::Home);
        rig.named(Named::PageDown);
        let page = (144.0 / height) as u64;
        let went = *rig.app.inbox.chosen.cursor().expect("a cursor") - 1;
        let is_a_page = went == page || went == page - 1;
        assert!(is_a_page, "{more}: Page Down does not go by a page");
        rig.named(Named::Home);
        rig.wheel(Point::new(100.0, 60.0), -1.0);
        let moved = before[0].1.y - rows(&mut rig)[0].1.y;
        let farthest = 9.0 * height - 144.0;
        assert_eq!(moved, (3.0 * height).min(farthest), "the wheel goes by rows");
    }
}

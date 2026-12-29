use std::collections::BTreeSet;

use iced::widget::text;
use rcubes::Element;
use rcubes::list::{Arrows, Chosen, Event, Group, Keys, List};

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

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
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

struct App {
    inbox: Inbox,
    in_groups: bool,
}

fn open(in_groups: bool) -> Rig<App, Event<u64>> {
    let mails = SUBJECTS.iter().zip(1..).map(|(subject, id)| Mail { id, subject });
    let mut chosen = Chosen::one(2);
    chosen.toggle(4);
    let inbox = Inbox {
        mails: mails.collect(),
        chosen,
    };
    Rig::new(
        App { inbox, in_groups },
        |app| {
            framed(if app.in_groups {
                grouped(&app.inbox, 3)
            } else {
                app.inbox.view()
            })
        },
        |app, event| {
            app.inbox.update(&event);
            Task::none()
        },
        (360.0, if in_groups { 340.0 } else { 284.0 }),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    let focused = |in_groups| {
        let mut rig = open(in_groups);
        rig.named(Named::Tab);
        rig
    };
    shoot.take("list", || focused(false));
    shoot.take("list-groups", || open(true));
}

#[test]
fn the_next_mail_has_the_cursor_when_the_chosen_ones_go() {
    let mut rig = open(false);
    delete(&mut rig.app.inbox);
    assert_eq!(rig.app.inbox.chosen.cursor(), Some(&5));
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.inbox.chosen, Chosen::one(6));
}

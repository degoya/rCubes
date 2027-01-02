use rcubes::Element;
use rcubes::calendar::{self, Chosen, Entry, Event, Group, Held, Moment, View, Words};
use rcubes::date::{Dates, Day, Weekday};
use rcubes::theme::Rgb;
use rcubes::time::{Time, Times};

/// The texts, in the language of the program.
struct English;

impl Words for English {
    fn day(&self, day: Day) -> String {
        format!("{:?}, {}", day.weekday(), self.date(day))
    }

    fn date(&self, day: Day) -> String {
        Dates::new("dd/MM/yyyy").write(day)
    }

    fn first_of_month(&self, day: Day) -> String {
        format!("{}/{}", day.day(), day.month())
    }

    fn weekday(&self, weekday: Weekday) -> String {
        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][weekday as usize].to_owned()
    }

    fn time(&self, time: Time) -> String {
        Times::new("HH:mm", ["", ""]).write(time)
    }

    fn all_day(&self) -> String {
        "all day".to_owned()
    }

    fn more(&self, count: usize) -> String {
        format!("{count} more")
    }

    fn untitled(&self) -> String {
        "(no title)".to_owned()
    }

    fn today(&self) -> String {
        "today".to_owned()
    }

    fn nothing(&self) -> String {
        "no events".to_owned()
    }

    fn held(&self, held: Held) -> String {
        match held {
            Held::Free => "free".to_owned(),
            Held::Tentative => "tentative".to_owned(),
            Held::Busy => String::new(),
            Held::Away => "away".to_owned(),
            Held::Elsewhere => "elsewhere".to_owned(),
        }
    }

    fn asked(&self) -> String {
        "not answered".to_owned()
    }

    fn cancelled(&self) -> String {
        "cancelled".to_owned()
    }
}

struct Plans {
    view: View,
    day: Day,
    /// From the clock of the program.
    now: Moment,
    chosen: Chosen<u32>,
    entries: Vec<Entry<u32>>,
    calendars: Vec<Group>,
    last: u32,
}

#[derive(Debug, Clone)]
enum Message {
    Calendar(Event<u32>),
}

fn view(plans: &Plans) -> Element<'_, Message> {
    calendar::calendar(
        "Plans",
        plans.view,
        plans.day,
        plans.now,
        &plans.entries,
        English,
    )
    .calendars(&plans.calendars)
    .chosen(plans.chosen.clone())
    .on_event(Message::Calendar)
    .into()
}

fn update(plans: &mut Plans, message: Message) {
    let Message::Calendar(event) = message;
    match event {
        Event::Choose(chosen) => plans.chosen = chosen,
        Event::Show { view, day } => (plans.view, plans.day) = (view, day),
        Event::Create { slot, title } => {
            plans.last += 1;
            let mut entry = Entry::new(plans.last, title, slot.from(), slot.to());
            entry.whole = slot.minutes.is_none();
            plans.entries.push(entry);
        }
        Event::Move { key, from, to, .. } => {
            for entry in plans.entries.iter_mut().filter(|entry| entry.key == key) {
                (entry.from, entry.to) = (from, to);
            }
        }
        Event::Delete(keys) => plans.entries.retain(|entry| !keys.contains(&entry.key)),
        // Open a form, a menu or a card, and take another title.
        _ => {}
    }
}

// Below: only for the picture and the test.

use std::sync::LazyLock;

use iced::keyboard::key::Named;
use iced::Task;
use rcubes::calendar::Person;
use rcubes::theme::Density;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn at(day: u32, hour: u32, minute: u32) -> Moment {
    Moment {
        day: Day::new(2027, 3, day).expect("a day"),
        time: Time::new(hour, minute).expect("a time"),
    }
}

type Shown = fn(&Plans) -> Element<'_, Message>;

fn usual(plans: &Plans) -> Element<'_, Message> {
    framed(view(plans))
}

fn compact(plans: &Plans) -> Element<'_, Message> {
    let entries = &plans.entries;
    let days = calendar::calendar("Plans", plans.view, plans.day, plans.now, entries, English);
    framed(
        days.calendars(&plans.calendars)
            .chosen(plans.chosen.clone())
            .density(Density::Compact),
    )
}

fn planned(plans: &Plans) -> Element<'_, Message> {
    let entries = &plans.entries;
    let days = calendar::calendar("Plans", plans.view, plans.day, plans.now, entries, English);
    framed(
        days.calendars(&plans.calendars)
            .people(&PEOPLE)
            .chosen(plans.chosen.clone()),
    )
}

static PEOPLE: LazyLock<Vec<Person>> = LazyLock::new(|| {
    let mut away = Entry::new((), "", at(24, 14, 0), at(24, 16, 30));
    away.held = Held::Away;
    let review = Entry::new((), "Review", at(24, 9, 30), at(24, 11, 30));
    let mut unknown = Person::new("Ben", Vec::new());
    unknown.note = Some("not known".to_owned());
    vec![Person::new("Ada", vec![review, away]), unknown]
});

fn open(view: View, size: (f32, f32), shown: Shown) -> Rig<Plans, Message> {
    let mut entries = vec![
        Entry::days(1, "Fair", at(24, 0, 0).day, at(26, 0, 0).day),
        Entry::new(2, "Planning", at(24, 9, 0), at(24, 11, 0)),
        Entry::new(3, "Call", at(24, 10, 0), at(24, 10, 45)),
        Entry::new(4, "Visit", at(22, 9, 30), at(22, 11, 0)),
        Entry::new(5, "Workshop", at(25, 10, 0), at(25, 12, 30)),
        Entry::new(6, "Lunch", at(23, 12, 0), at(23, 13, 0)),
        Entry::new(7, "Rehearsal", at(26, 10, 30), at(26, 12, 0)),
    ];
    for at in [3, 4, 6] {
        entries[at].calendar = 1;
    }
    entries[2].held = Held::Tentative;
    entries[3].asked = true;
    entries[4].held = Held::Away;
    let plans = Plans {
        view,
        day: at(24, 0, 0).day,
        now: at(24, 10, 20),
        chosen: Chosen::Events(vec![2]),
        entries,
        calendars: vec![
            // fixed-colour: the colour that somebody gave it
            Group::new("Work", Rgb([0x1f, 0x62, 0xb5])),
            // fixed-colour: the colour that somebody gave it
            Group::new("Home", Rgb([0x1e, 0x7b, 0x34])),
        ],
        last: 7,
    };
    Rig::new(
        plans,
        shown,
        |plans, message| {
            update(plans, message);
            Task::none()
        },
        size,
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("calendar", || open(View::Week, (780.0, 420.0), usual));
    shoot.take("calendar-month", || open(View::Month, (780.0, 640.0), usual));
    shoot.take("calendar-list", || open(View::List, (560.0, 400.0), usual));
    shoot.take("calendar-plan", || {
        open(View::Plan, (780.0, 290.0), planned)
    });
    shoot.take("calendar-compact", || {
        open(View::WorkWeek, (620.0, 300.0), compact)
    });
}

#[test]
fn a_title_makes_an_event_and_delete_takes_it_away() {
    let mut rig = open(View::Week, (780.0, 420.0), usual);
    rig.app.chosen = Chosen::Nothing;
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    rig.write("Tea");
    rig.named(Named::Enter);
    let made = rig.app.entries.last().expect("an event");
    assert_eq!((made.title.as_str(), made.from), ("Tea", at(24, 8, 0)));
    let key = made.key;
    rig.app.chosen = Chosen::Events(vec![key]);
    rig.named(Named::Delete);
    assert!(rig.app.entries.iter().all(|entry| entry.key != key));
}

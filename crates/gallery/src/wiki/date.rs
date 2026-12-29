use iced::widget::row;
use rcubes::Element;
use rcubes::date::{self, Dates, Day, WeekRule, Weekday, Words};
use rcubes::theme::space;

/// The names, in the language of the program.
struct English;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

impl Words for English {
    fn month(&self, day: Day) -> String {
        format!("{} {}", MONTHS[day.month() as usize - 1], day.year())
    }

    fn day(&self, day: Day) -> String {
        let month = MONTHS[day.month() as usize - 1];
        format!("{:?}, {} {month} {}", day.weekday(), day.day(), day.year())
    }

    fn weekday(&self, weekday: Weekday) -> String {
        ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"][weekday as usize].to_owned()
    }

    fn previous(&self) -> String {
        "Previous month".to_owned()
    }

    fn next(&self) -> String {
        "Next month".to_owned()
    }

    fn today(&self) -> String {
        "today".to_owned()
    }
}

struct Trip {
    /// What stands in the field, also half typed.
    start: String,
    visit: Option<Day>,
    /// From the clock of the program.
    today: Day,
}

#[derive(Debug, Clone)]
enum Message {
    Start(String),
    Visit(Day),
}

fn view(trip: &Trip) -> Element<'_, Message> {
    let dates = Dates::new("dd/MM/yyyy");
    let start = dates.read(&trip.start, trip.today);
    let wrong = match start {
        None => Some("Please a day such as 24/03/2027."),
        Some(day) if day < trip.today => Some("Not before today."),
        Some(_) => None,
    };
    let month = date::month("Start", None, trip.today, English).least(trip.today);
    let field = date::field("Start", &trip.start, dates, month)
        .error(wrong)
        .width(180)
        .on_input(Message::Start);
    // The same month without a field.
    let visit = date::month("Visit", trip.visit, trip.today, English)
        .weeks(WeekRule::FourDays)
        .closed(|day| day.weekday() == Weekday::Sunday)
        .on_choose(Message::Visit);
    row![field, visit].spacing(space::HUGE).into()
}

fn update(trip: &mut Trip, message: Message) {
    match message {
        Message::Start(text) => trip.start = text,
        Message::Visit(day) => trip.visit = Some(day),
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(start: &str, height: f32) -> Rig<Trip, Message> {
    let trip = Trip {
        start: start.to_owned(),
        visit: Day::new(2027, 3, 18),
        today: Day::new(2027, 3, 9).expect("a day"),
    };
    Rig::new(
        trip,
        |trip| framed(view(trip)),
        |trip, message| {
            update(trip, message);
            Task::none()
        },
        (492.0, height),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("date", || {
        let mut rig = open("24/03/2027", 256.0);
        rig.named(Named::Tab);
        rig.named(Named::Tab);
        rig.named(Named::ArrowRight);
        rig
    });
    shoot.take("date-open", || {
        let mut rig = open("24/03/2027", 330.0);
        rig.named(Named::Tab);
        rig.named(Named::F4);
        rig
    });
}

#[test]
fn a_day_is_typed_or_chosen() {
    let mut rig = open("", 330.0);
    rig.named(Named::Tab);
    rig.write("24/3");
    rig.named(Named::F4);
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(rig.app.start, "31/03/2027");
    rig.named(Named::Tab);
    for key in [Named::ArrowRight, Named::Enter] {
        rig.named(key);
    }
    assert_eq!(rig.app.visit, Day::new(2027, 3, 19));
}

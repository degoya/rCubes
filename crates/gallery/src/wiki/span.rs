use iced::widget::row;
use rcubes::Element;
use rcubes::date::{self, Dates, Day, SpanError, Weekday};
use rcubes::theme::space;

struct Trip {
    /// What stands in both fields, also half typed.
    days: [String; 2],
    stay: [Option<Day>; 2],
    /// From the clock of the program.
    today: Day,
}

#[derive(Debug, Clone)]
enum Message {
    Days([String; 2]),
    Stay([Day; 2]),
}

fn view(trip: &Trip) -> Element<'_, Message> {
    let dates = Dates::new("dd/MM/yyyy");
    let days = trip.days.each_ref().map(String::as_str);
    let wrong = match dates.span(days, trip.today) {
        Err(SpanError::Backwards) => Some("It ends before it begins."),
        Err(_) => Some("Please a day such as 24/03/2027."),
        // An end that is not typed is open.
        Ok([None, _] | [_, None]) => Some("Please both days."),
        Ok(_) => None,
    };
    // Each field has a month of its own.
    let month = || date::month("Trip", None, trip.today, English).least(trip.today);
    let fields = date::span(["From", "To"], days, dates, month)
        .error(wrong)
        .width(300)
        .on_input(Message::Days);
    // The same month without fields.
    let stay = date::month("Stay", None, trip.today, English)
        .closed(|day| day.weekday() == Weekday::Sunday)
        .span(trip.stay, Message::Stay);
    row![fields, stay].spacing(space::HUGE).into()
}

fn update(trip: &mut Trip, message: Message) {
    match message {
        Message::Days(days) => trip.days = days,
        Message::Stay(days) => trip.stay = days.map(Some),
    }
}

// Below: only for the picture and the test.

use iced::Task;
use rcubes::date::Words;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

/// The names, as on the page about one day.
struct English;

impl Words for English {
    fn month(&self, day: Day) -> String {
        let names = ["January", "February", "March", "April", "May"];
        let name = names.get(day.month() as usize - 1).unwrap_or(&"June");
        format!("{name} {}", day.year())
    }

    fn day(&self, day: Day) -> String {
        format!("{:?}, {} {}", day.weekday(), day.day(), self.month(day))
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

fn open(days: [&str; 2]) -> Rig<Trip, Message> {
    let trip = Trip {
        days: days.map(str::to_owned),
        stay: [10, 19].map(|day| Day::new(2027, 3, day)),
        today: Day::new(2027, 3, 9).expect("a day"),
    };
    Rig::new(
        trip,
        |trip| framed(view(trip)),
        |trip, message| {
            update(trip, message);
            Task::none()
        },
        (612.0, 330.0),
    )
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("span", || {
        let mut rig = open(["15/03/2027", "24/03/2027"]);
        rig.named(Named::Tab);
        rig.named(Named::F4);
        rig
    });
}

#[test]
fn a_span_is_typed_or_chosen() {
    let mut rig = open(["", ""]);
    rig.named(Named::Tab);
    rig.write("24/3");
    rig.named(Named::Tab);
    rig.named(Named::F4);
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(rig.app.days, ["24/03/2027", "31/03/2027"]);
    rig.named(Named::Tab);
    for key in [Named::Enter, Named::ArrowRight, Named::Enter] {
        rig.named(key);
    }
    assert_eq!(rig.app.stay, [10, 11].map(|day| Day::new(2027, 3, day)));
}

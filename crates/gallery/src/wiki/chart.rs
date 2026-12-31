use iced::widget::{row, text};
use rcubes::Element;
use rcubes::chart::{Series, Values, bars, lines};
use rcubes::theme::space;

const MONTHS: [&str; 6] = ["January", "February", "March", "April", "May", "June"];

#[derive(Debug, Clone)]
enum Message {
    Toggle(usize),
}

struct Weather {
    rain: Values,
    sun: Values,
    hidden: [bool; 2],
}

impl Weather {
    fn new() -> Self {
        Self {
            // Nobody measured the rain in April. That is a gap and not 0.
            rain: Values::new([62.0, 48.0, 55.0, f64::NAN, 71.0, 80.0]),
            sun: Values::new([41.0, 70.0, 118.0, 160.0, 205.0, 214.0]),
            hidden: [false, false],
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let series = [
            Series::new("Rain", &self.rain).shown(!self.hidden[0]),
            Series::new("Sun", &self.sun).shown(!self.hidden[1]),
        ];
        lines("Rain and sun in the garden", series)
            .names(|month| MONTHS[month % 6].to_owned())
            .on_toggle(Message::Toggle)
            .into()
    }

    fn update(&mut self, message: Message) {
        let Message::Toggle(series) = message;
        self.hidden[series] = !self.hidden[series];
    }

    /// The same numbers as bars.
    fn as_bars(&self) -> Element<'_, Message> {
        let series = [
            Series::new("Rain", &self.rain),
            Series::new("Sun", &self.sun),
        ];
        bars("Rain and sun in the garden", series)
            .names(|month| MONTHS[month % 6].to_owned())
            .into()
    }

    /// A small line in a row, without numbers and legend.
    fn in_a_row(&self) -> Element<'_, Message> {
        let small = lines("Sun", [Series::new("Sun", &self.sun)]).bare();
        row![text("Sun"), small.height(24)]
            .spacing(space::MEDIUM)
            .into()
    }
}

/// Values that come in all the time. After each `values.push(..)` only the end is painted.
fn running(values: &Values) -> Element<'_, Message> {
    lines("Warmth of the soil", [Series::new("Soil", values)])
        .last(120)
        .range(0.0..=30.0)
        .words(|value| format!("{value:.1} °C"))
        .names(|second| format!("{second} s"))
        .into()
}

// Below: only for the picture and the test.

use iced::{Point, Task};
use rcubes_test::Rig;

use super::{Shoot, framed};

type Tested = Rig<Weather, Message>;
type View = fn(&Weather) -> Element<'_, Message>;

fn open(view: View, size: (f32, f32)) -> Tested {
    let update = |weather: &mut Weather, message| {
        weather.update(message);
        Task::none()
    };
    // no-label: a function
    Rig::new(Weather::new(), view, update, size)
}

fn soil() -> Values {
    let warmth = |at: u32| 15.0 + (f64::from(at) / 14.0).sin() * 6.0 + f64::from(at % 5) / 4.0;
    Values::new((0..400).map(warmth)).most(200)
}

pub fn pictures(shoot: &mut Shoot) {
    let size = (560.0, 310.0);
    shoot.all_looks("chart-lines", || open(|weather| framed(weather.view()), size));
    shoot.take("chart-value", || {
        let mut rig = open(|weather| framed(weather.view()), size);
        rig.point(Point::new(250.0, 160.0));
        rig
    });
    shoot.all_looks("chart-bars", || open(|weather| framed(weather.as_bars()), size));
    shoot.take("chart-row", || open(|weather| framed(weather.in_a_row()), (260.0, 56.0)));
    shoot.take("chart-running", || {
        fn view(values: &Values) -> Element<'_, Message> {
            framed(running(values))
        }
        // no-label: a function
        Rig::new(soil(), view, |_, _: Message| Task::none(), (560.0, 280.0))
    });
}

#[test]
fn a_name_hides_its_series_and_shows_it_again() {
    let mut rig = open(|weather| framed(weather.view()), (560.0, 310.0));
    let rain = rig.find("Rain");
    rig.click(rain);
    assert_eq!(rig.app.hidden, [true, false]);
    rig.click(rain);
    assert_eq!(rig.app.hidden, [false, false]);
}

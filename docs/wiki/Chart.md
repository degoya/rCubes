# Chart

Numbers as lines, areas or bars.

| Light | Dark |
| --- | --- |
| ![Two lines with signs over six months, one with a gap, in light colours](pictures/chart-lines-light.png) | ![The same in dark colours](pictures/chart-lines-dark.png) |
| ![The same in high contrast on white](pictures/chart-lines-high-contrast-light.png) | ![The same in high contrast on black](pictures/chart-lines-high-contrast.png) |
| ![A card shows the values of a month, in light colours](pictures/chart-value-light.png) | ![The same in dark colours](pictures/chart-value-dark.png) |
| ![Bars beside each other, one kind with hatching, in light colours](pictures/chart-bars-light.png) | ![The same in dark colours](pictures/chart-bars-dark.png) |
| ![The bars in high contrast on white](pictures/chart-bars-high-contrast-light.png) | ![The same in high contrast on black](pictures/chart-bars-high-contrast.png) |
| ![A small line beside a word, in light colours](pictures/chart-row-light.png) | ![The same in dark colours](pictures/chart-row-dark.png) |
| ![A line that runs, in light colours](pictures/chart-running-light.png) | ![The same in dark colours](pictures/chart-running-dark.png) |

It keeps what it has painted, and only the canvas of iced can do that, so it is a feature:

```toml
rcubes = { version = "0.15", features = ["chart"] }
```

```rust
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
```

Your program keeps the `Values` and adds to them with `push`. A chart that shows them knows by itself whether something is new.

## Values

| Call | What it does |
| --- | --- |
| `Values::new(numbers)` | These numbers. `f64::NAN` is a gap. |
| `.most(count)` | Keeps only the last ones, for values that come in all the time |
| `values.push(number)` | Adds one at the end |
| `values.get(number)`, `values.first()`, `values.end()` | One of them, the number of the first that is still there, how many there ever were |

## Settings

| Call | What it does |
| --- | --- |
| `lines(label, series)`, `areas(…)` | A line for each `Series`, with a tint down to 0 |
| `bars(label, series)`, `stacked(…)` | Bars beside each other, or parts of one bar |
| `Series::new(name, &values)` | One row of numbers. `.color(rgb)` gives it a colour of its own, `.shown(false)` hides it. |
| `.names(\|number\| …)` | What stands below the values, such as a month. The first number is 0. |
| `.words(\|value\| …)` | How a value is written, with its unit and in the way of the language |
| `.range(low..=high)` | From where to where it goes. Without it the chart takes round numbers. |
| `.last(count)` | Shows only the last ones, and they run to the left |
| `.on_toggle(message)` | A press on a name in the legend sends the number of its series |
| `.height(height)` | 240 without this |
| `.bare()` | Only the lines or bars, for a row |
| `.look(look::Chart)` | Your own colours and font, see [Look of your program](Look-of-your-program.md) |

## Mouse and keyboard

| | What happens |
| --- | --- |
| The pointer over the chart, Left, Right | shows a card with the values next to it |
| Page Up, Page Down | go ten values |
| Home, End | go to the first and the last one |
| Escape | takes the card away |
| A click or Space on a name | hides its series or shows it again |

A screen reader gets the label, the names, the least and the greatest value, and the values that are chosen, or the newest ones.

## Take care

- Up to eight series differ in their colour, in the sign on their line and in the hatching of their bars. The ninth looks like the first. More than four are hard to read anyway, so show fewer or make several charts.
- All series share one axis. Two things with different units belong into two charts.
- For a running chart set a `range`. Without it the numbers beside the chart can change with a new value, and then all of it is painted again.
- Bars and areas begin at 0, unless a `range` says something else. Bars that begin elsewhere make a small difference look large.
- With more values than dots a line shows the least and the greatest of each dot, so no peak gets lost. Many areas over each other take a computer without a graphics card the most time.
- For one share of a whole a [progress bar or ring](Progress.md) is better.

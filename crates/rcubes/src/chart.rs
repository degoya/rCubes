//! Numbers as lines, areas and bars.
//!
//! ```
//! use rcubes::Element;
//! use rcubes::chart::{Series, Values, lines};
//!
//! struct Weather {
//!     rain: Values,
//!     sun: Values,
//! }
//!
//! fn view(weather: &Weather) -> Element<'_, ()> {
//!     let months = ["January", "February", "March"];
//!     let series = [
//!         Series::new("Rain", &weather.rain),
//!         Series::new("Sun", &weather.sun),
//!     ];
//!     lines("The weather in spring", series)
//!         .names(move |month| months[month % 3].to_owned())
//!         .into()
//! }
//! ```

mod paint;
mod scale;
#[cfg(test)]
mod tests;
mod values;
mod widget;

use std::ops::RangeInclusive;
use std::rc::Rc;

use iced_core::{Alignment, Font, Length, Pixels, text};
use iced_widget::graphics::geometry;
use iced_widget::{Column, Row};

use crate::Element;
use crate::focus::Stop;
use crate::look::{self, Focus};
use crate::text::Size as TextSize;
use crate::theme::{Rgb, space};
pub use values::Values;

/// One row of numbers with its name.
#[derive(Debug, Clone)]
pub struct Series<'a> {
    name: String,
    values: &'a Values,
    color: Option<Rgb>,
    shown: bool,
}

impl<'a> Series<'a> {
    /// These numbers, which have this name in the legend.
    pub fn new(name: impl Into<String>, values: &'a Values) -> Self {
        Self {
            name: name.into(),
            values,
            color: None,
            shown: true,
        }
    }

    /// A colour of its own, else that of its place among the series. It is moved towards black or white
    /// until it can be seen.
    #[must_use]
    pub fn color(mut self, color: Rgb) -> Self {
        self.color = Some(color);
        self
    }

    /// One that is not shown stays in the legend, and the others keep their colours. For
    /// [`Chart::on_toggle`].
    #[must_use]
    pub fn shown(mut self, shown: bool) -> Self {
        self.shown = shown;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    Lines,
    Areas,
    Bars,
    Stacked,
}

impl Form {
    fn has_bars(self) -> bool {
        matches!(self, Self::Bars | Self::Stacked)
    }
}

type Words<'a, T> = Option<Box<dyn Fn(T) -> String + 'a>>;

/// A chart, made by [`lines`], [`areas`], [`bars`] or [`stacked`].
///
/// The pointer goes from value to value, and with the keyboard on the chart Left, Right, Page Up, Page
/// Down, Home and End do. A card shows what each series has there.
///
/// Up to eight series have a colour, a sign on their line and a hatching in their bars, each its own, so
/// nobody needs the colour to tell them apart. Of more, the ninth looks like the first.
pub struct Chart<'a, Message> {
    label: String,
    form: Form,
    series: Vec<Series<'a>>,
    names: Words<'a, usize>,
    words: Words<'a, f64>,
    range: Option<(f64, f64)>,
    last: Option<usize>,
    bare: bool,
    height: Length,
    on_toggle: Option<Box<dyn Fn(usize) -> Message + 'a>>,
    look: look::Chart,
}

fn chart<'a, Message>(
    label: impl Into<String>,
    form: Form,
    series: impl IntoIterator<Item = Series<'a>>,
) -> Chart<'a, Message> {
    Chart {
        label: label.into(),
        form,
        series: series.into_iter().collect(),
        names: None,
        words: None,
        range: None,
        last: None,
        bare: false,
        height: Length::Fixed(240.0),
        on_toggle: None,
        look: look::Chart::default(),
    }
}

/// A line for each series, for what goes up and down with time. The label says what the chart is about, to
/// whoever cannot see it.
pub fn lines<'a, Message>(
    label: impl Into<String>,
    series: impl IntoIterator<Item = Series<'a>>,
) -> Chart<'a, Message> {
    chart(label, Form::Lines, series)
}

/// Lines with a tint down to 0, for amounts.
pub fn areas<'a, Message>(
    label: impl Into<String>,
    series: impl IntoIterator<Item = Series<'a>>,
) -> Chart<'a, Message> {
    chart(label, Form::Areas, series)
}

/// A bar for each value, those of several series beside each other.
pub fn bars<'a, Message>(
    label: impl Into<String>,
    series: impl IntoIterator<Item = Series<'a>>,
) -> Chart<'a, Message> {
    chart(label, Form::Bars, series)
}

/// Bars whose parts are the series, for what they are together. Parts below 0 go down.
pub fn stacked<'a, Message>(
    label: impl Into<String>,
    series: impl IntoIterator<Item = Series<'a>>,
) -> Chart<'a, Message> {
    chart(label, Form::Stacked, series)
}

impl<'a, Message> Chart<'a, Message> {
    /// What stands below the values, from their number, such as a day. Else the number itself, from 1 on.
    #[must_use]
    pub fn names(mut self, names: impl Fn(usize) -> String + 'a) -> Self {
        self.names = Some(Box::new(names));
        self
    }

    /// How a value is written, with its unit and in the way of the language.
    #[must_use]
    pub fn words(mut self, words: impl Fn(f64) -> String + 'a) -> Self {
        self.words = Some(Box::new(words));
        self
    }

    /// From where to where it goes. Else round numbers round the values, for areas and bars with 0.
    #[must_use]
    pub fn range(mut self, range: RangeInclusive<f64>) -> Self {
        let (low, high) = range.into_inner();
        self.range = (low.is_finite() && high.is_finite() && low < high).then_some((low, high));
        self
    }

    /// Shows only the last ones, for values that come in all the time. They run from the right to the
    /// left. With a [`range`](Self::range) only what is new is painted.
    #[must_use]
    pub fn last(mut self, count: usize) -> Self {
        self.last = Some(count.max(2));
        self
    }

    /// Only the lines or bars, without numbers, legend and keyboard, for a row of a table.
    #[must_use]
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// How high it is, without the legend. 240 without this.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// What a press on a name in the legend sends: the number of the series, to
    /// [show](Series::shown) it or not.
    #[must_use]
    pub fn on_toggle(mut self, on_toggle: impl Fn(usize) -> Message + 'a) -> Self {
        self.on_toggle = Some(Box::new(on_toggle));
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Chart) -> Self {
        self.look = look;
        self
    }
}

impl<'a, Message, R> From<Chart<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    fn from(chart: Chart<'a, Message>) -> Self {
        if chart.bare || chart.series.len() < 2 {
            return Self::new(widget::Plot::new(chart));
        }
        let look = Rc::new(chart.look.clone());
        let names = chart.series.iter().enumerate().map(|(number, series)| {
            let sign = widget::Swatch {
                look: Rc::clone(&look),
                form: chart.form,
                number,
                color: series.color,
                shown: series.shown,
            };
            let size = look.text.unwrap_or(TextSize::Note.of(Pixels(16.0)));
            let name = iced_widget::Text::new(series.name.clone()).size(size);
            let name = Row::new()
                .push(Element::new(sign))
                .push(name.font_maybe(look.font))
                .spacing(space::TINY)
                .align_y(Alignment::Center);
            let Some(on_toggle) = &chart.on_toggle else {
                return Element::from(name);
            };
            let toggle = on_toggle(number);
            let name = iced_widget::MouseArea::new(name).on_press(toggle.clone());
            let name = name.interaction(iced_core::mouse::Interaction::Pointer);
            let stop = Stop::toggle(name, &series.name, Some(toggle)).checked(series.shown);
            let program = matches!(look.focus, Focus::Program);
            if program {
                stop.look(Focus::Program)
            } else {
                stop
            }
            .into()
        });
        let legend = Row::with_children(names).spacing(space::LARGE).wrap();
        let height = chart.height;
        Column::new()
            .push(legend)
            .push(Element::new(widget::Plot::new(chart)))
            .spacing(space::SMALL)
            .height(if height.is_fill() {
                height
            } else {
                Length::Shrink
            })
            .into()
    }
}

//! How loud something is, for each of its channels.

use std::ops::RangeInclusive;

use iced_core::text::Renderer;
use iced_core::widget::Tree;
use iced_core::{
    Color, Font, Layout, Length, Rectangle, Size, Theme, Widget, border, layout, mouse, renderer,
};
use iced_widget::{Column, Row, container};

use crate::Element;
use crate::access;
use crate::focus::Stop;
use crate::input::{Scale, Steps, stands};
use crate::notice::said;
use crate::theme::{Colors, Rgb, Role};

/// The room at each end, as at a slider, so that both have the same marks beside each other.
const END: f32 = crate::input::MARK / 2.0;
/// The lamp in the room at the high end.
const LAMP: f32 = 5.0;
/// Between two channels.
const APART: f32 = 2.0;
/// Between the parts of a channel, so that nobody needs the colours.
const GAP: f32 = 2.0;
/// Between two lamps of a bar in steps.
const LAMP_GAP: f32 = 1.0;
/// How much of its colour a lamp has that is not lit, in percent.
const FAINT: u16 = 25;
const PEAK: f32 = 2.0;
const USUAL: f32 = 8.0;

/// One channel at this moment, in decibels or whatever the program counts in. How fast it falls and
/// how long a peak stays is up to the program.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Level {
    /// Where the bar ends.
    pub now: f32,
    /// Where the line of the last peak is. At the low end there is none.
    pub peak: f32,
    /// The lamp at the high end is on. It stays so until the program puts it out.
    pub over: bool,
}

impl Level {
    /// Nothing to hear.
    pub const SILENT: Self = Self {
        now: f32::NEG_INFINITY,
        peak: f32::NEG_INFINITY,
        over: false,
    };
}

/// Bars for the channels, made by [`meter`].
pub struct Meter<Message> {
    label: String,
    levels: Vec<Level>,
    words: Option<String>,
    steps: Steps,
    limits: [f32; 2],
    marks: Vec<(f64, String)>,
    upright: bool,
    length: Length,
    thick: f32,
    cells: Option<f32>,
    colors: Option<[Rgb; 3]>,
    lamp: bool,
    on_reset: Option<Message>,
}

/// A meter with a bar for each channel, from -48 to +6. From -12 on a bar has another colour, and
/// from 0 on the one for danger, each after a gap.
///
/// It keeps no time and asks for no picture: it changes when the program gives other levels. Nobody
/// sees the label, so what it belongs to stands beside it. It is for a screen reader and for tests.
pub fn meter<Message>(
    label: impl Into<String>,
    levels: impl IntoIterator<Item = Level>,
) -> Meter<Message> {
    Meter {
        label: label.into(),
        levels: levels.into_iter().collect(),
        words: None,
        steps: Steps {
            low: -48.0,
            high: 6.0,
            step: 1.0,
        },
        limits: [-12.0, 0.0],
        marks: Vec::new(),
        upright: false,
        length: Length::Fill,
        thick: USUAL,
        cells: None,
        colors: None,
        lamp: true,
        on_reset: None,
    }
}

impl<Message> Meter<Message> {
    /// What a screen reader says of the levels, such as "−6 dB". Without a call it says only the
    /// label.
    #[must_use]
    pub fn words(mut self, words: impl Into<String>) -> Self {
        self.words = Some(words.into());
        self
    }

    /// The low and the high end. A range without a way shows nothing.
    #[must_use]
    pub fn range(mut self, range: RangeInclusive<f64>) -> Self {
        let (low, high) = range.into_inner();
        self.steps = Steps {
            low,
            high,
            step: 1.0,
        };
        self
    }

    /// Where the bar takes the colour for a warning, and where the one for danger.
    #[must_use]
    pub fn limits(mut self, warning: f32, danger: f32) -> Self {
        self.limits = [warning, danger];
        self
    }

    /// Marks beside the bars, as those of a [`Slider`](crate::input::Slider::marks). With the same
    /// range and length they stand at the same places.
    #[must_use]
    pub fn marks<W: Into<String>>(mut self, marks: impl IntoIterator<Item = (f64, W)>) -> Self {
        let marks = marks
            .into_iter()
            .map(|(value, words)| (value, words.into()));
        self.marks = marks.collect();
        self
    }

    /// The bars stand and are so high, the low end below.
    #[must_use]
    pub fn upright(mut self, height: impl Into<Length>) -> Self {
        (self.upright, self.length) = (true, height.into());
        self
    }

    /// How wide the bars go when they lie, else as wide as the room.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        (self.upright, self.length) = (false, width.into());
        self
    }

    /// How thick each bar is, else 8.
    #[must_use]
    pub fn thick(mut self, thick: f32) -> Self {
        self.thick = thick.max(1.0);
        self
    }

    /// Each bar is a line of lamps so long, with small gaps, instead of one area. Those that are not
    /// lit show faintly in their colour. A lamp is lit as soon as the level reaches into it.
    #[must_use]
    pub fn steps(mut self, points: f32) -> Self {
        self.cells = Some(points.max(1.0));
        self
    }

    /// The colours below the warning, from there on and from the danger on, instead of those of the
    /// theme. Each is moved towards black or white until it can be seen. The lamp has the last one.
    #[must_use]
    pub fn colors(mut self, colors: [Rgb; 3]) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Leaves the lamp at the high end out, for a program that shows elsewhere that it was too loud.
    #[must_use]
    pub fn no_lamp(mut self) -> Self {
        self.lamp = false;
        self
    }

    /// What a click sends while a lamp is on, to put it out. Then the meter also takes the focus,
    /// and Space and Enter do the same.
    #[must_use]
    pub fn on_reset(mut self, on_reset: Message) -> Self {
        self.on_reset = Some(on_reset);
        self
    }
}

impl<'a, Message, R> From<Meter<Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(meter: Meter<Message>) -> Self {
        let Meter {
            label,
            levels,
            words,
            steps,
            limits,
            marks,
            upright,
            length,
            thick,
            cells,
            colors,
            lamp,
            on_reset,
        } = meter;
        let over = levels.iter().any(|level| level.over);
        let bars = Element::new(Bars {
            levels,
            steps,
            limits: limits.map(|limit| steps.part(f64::from(limit)) as f32),
            upright,
            length,
            thick,
            cells,
            colors,
            lamp,
        });
        let bars = match on_reset {
            Some(on_reset) => {
                let on_reset = over.then_some(on_reset);
                // no-keyboard: the stop goes round it
                let bars = iced_widget::button(container(bars))
                    .padding(0)
                    .style(|_: &Theme, _| iced_widget::button::Style::default())
                    .width(if upright { Length::Shrink } else { length })
                    .height(if upright { length } else { Length::Shrink })
                    .on_press_maybe(on_reset.clone());
                let stop = Stop::button(bars, label, on_reset);
                match words {
                    Some(words) => stop.value(words).into(),
                    None => stop.into(),
                }
            }
            None => said(bars, access::Role::Progress, label, None, words),
        };
        let marks = Scale::of(marks, steps, false, upright.then_some(length));
        if upright {
            Row::new().push(bars).push(marks).into()
        } else {
            Column::new().push(bars).push(marks).width(length).into()
        }
    }
}

struct Bars {
    levels: Vec<Level>,
    steps: Steps,
    /// As parts of the way.
    limits: [f32; 2],
    upright: bool,
    length: Length,
    thick: f32,
    cells: Option<f32>,
    colors: Option<[Rgb; 3]>,
    lamp: bool,
}

impl Bars {
    fn size(&self) -> Size<Length> {
        let count = self.levels.len().max(1) as f32;
        let across = Length::Fixed(count * (self.thick + APART) - APART);
        if self.upright {
            Size::new(across, self.length)
        } else {
            Size::new(self.length, across)
        }
    }
}

impl<Message, R: iced_core::Renderer> Widget<Message, Theme, R> for Bars {
    fn size(&self) -> Size<Length> {
        self.size()
    }

    fn layout(&mut self, _: &mut Tree, _: &R, limits: &layout::Limits) -> layout::Node {
        let Size { width, height } = self.size();
        layout::atomic(limits, width, height)
    }

    fn draw(
        &self,
        _: &Tree,
        renderer: &mut R,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let (colors, real) = (Colors::of(theme), layout.bounds());
        let ground = colors.get(Role::Surface);
        let shades = [Role::Success, Role::Warning, Role::Danger].map(|role| colors.get(role));
        let shades = self.colors.unwrap_or(shades);
        let shades = shades.map(|shade| shade.readable(&[ground], crate::theme::EDGE));
        // As if they lay, from here on.
        let bounds = if self.upright {
            Rectangle::with_size(Size::new(real.height, real.width))
        } else {
            real
        };
        let way = (bounds.width - 2.0 * END).max(0.0);
        let mut fill = |from: f32, to: f32, y: f32, edge: Option<Color>, color: Color| {
            if to <= from {
                return;
            }
            let part = Rectangle {
                x: from,
                y,
                width: to - from,
                height: self.thick,
            };
            let quad = renderer::Quad {
                bounds: if self.upright {
                    stands(part, real)
                } else {
                    part
                },
                border: edge.map_or(border::rounded(0), |edge| {
                    border::rounded(0).color(edge).width(1)
                }),
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, color);
        };
        let at = |part: f32| (bounds.x + END + part * way).round();
        let (start, end) = (bounds.x, bounds.x + bounds.width);
        let edge = Color::from(colors.field_border());
        for (number, level) in self.levels.iter().enumerate() {
            let y = bounds.y + number as f32 * (self.thick + APART);
            // The lamps of one in steps say by themselves how far it goes.
            let frame = self.cells.is_none().then_some(edge);
            let last = if self.lamp { end - LAMP - GAP } else { at(1.0) };
            fill(start, last, y, frame, ground.into());
            let [now, peak] =
                [level.now, level.peak].map(|value| self.steps.part(f64::from(value)) as f32);
            let ends = [self.limits[0], self.limits[1], 1.0];
            let mut from = start;
            // So many whole lamps, from the low end on.
            let count = self.cells.map_or(0, |long| {
                ((at(1.0) - start + LAMP_GAP) / (long + LAMP_GAP)) as usize
            });
            let long = self.cells.unwrap_or_default();
            for nth in 0..count {
                let from = start + nth as f32 * (long + LAMP_GAP);
                let shade = if from < at(ends[0]) {
                    shades[0]
                } else if from < at(ends[1]) {
                    shades[1]
                } else {
                    shades[2]
                };
                let lit = now > 0.0 && from < at(now);
                let shade = if lit { shade } else { ground.mix(shade, FAINT) };
                fill(from, from + long, y, None, shade.into());
            }
            let areas = ends.into_iter().zip(shades).enumerate();
            for (nth, (end, shade)) in areas.filter(|_| count == 0) {
                // The gaps stay at their places, however loud it is.
                let last = nth + 1 == ends.len();
                let stop = if last { at(1.0) } else { at(end) - GAP };
                if now > 0.0 {
                    fill(from, stop.min(at(now)), y, None, shade.into());
                }
                from = from.max(at(end));
            }
            if peak > 0.0 {
                let line = at(peak);
                let color = colors.get(Role::Text).into();
                fill(line - PEAK, line, y, None, color);
            }
            let lamp = if level.over { shades[2] } else { ground };
            if self.lamp {
                fill(end - LAMP, end, y, Some(edge), lamp.into());
            }
        }
    }
}

#[cfg(test)]
mod tests;

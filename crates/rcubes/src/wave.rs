//! A sound as a picture: running below a place that stands still, or as a whole.
//!
//! [`running`] shows some seconds of it round the moment that plays, with the beats and with
//! [`Mark`]s. [`whole`] shows all of it, to go to another place. Both take the time from the program
//! with each view and have no clock.

mod peaks;
#[cfg(test)]
mod tests;
mod widget;

use std::ops::RangeInclusive;

use iced_core::text;
use iced_core::{Font, Length};
use iced_widget::graphics::geometry;

use crate::Element;
use crate::theme::Rgb;

pub use peaks::{Peaks, Point};

/// A place in the sound with a flag.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    /// In seconds.
    pub at: f64,
    /// It is moved towards black or white until it can be seen on the ground.
    pub color: Rgb,
    /// One to eight letters. With more of them flags cover each other.
    pub words: String,
}

/// A part of the sound that is played again and again.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    /// In seconds.
    pub from: f64,
    /// In seconds.
    pub to: f64,
    /// One that is off shows only its two ends.
    pub on: bool,
}

/// Where the beats are. Where they stand too close to each other, only some of them show.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Beats<'a> {
    /// The same time from each to the next. The first one begins a bar.
    Even {
        /// In seconds. There are none before it.
        first: f64,
        /// How long one is, in seconds.
        long: f64,
        /// How many make a bar.
        bar: u32,
    },
    /// Each at its own time, in order, and whether it begins a bar.
    Each(&'a [(f64, bool)]),
}

/// What the hand does with a running waveform, as if it held a record.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hold {
    /// It takes hold.
    Start,
    /// It moves the sound so many seconds further, or back when it is below 0.
    By(f64),
    /// It lets go. This also comes when the window is no longer the active one.
    End,
}

type Send<'a, T, Message> = Option<Box<dyn Fn(T) -> Message + 'a>>;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Form {
    /// The seconds in view, and at which part of the width the moment is.
    Running(f64, f32),
    Whole,
}

/// A waveform, made by [`running`] or [`whole`].
pub struct Wave<'a, Message> {
    label: String,
    peaks: &'a Peaks,
    at: f64,
    form: Form,
    words: String,
    beats: Option<Beats<'a>>,
    marks: Vec<Mark>,
    span: Option<Span>,
    plain: bool,
    tint: Option<Rgb>,
    bands: Option<[Rgb; 3]>,
    /// How high each loudness is.
    curve: Option<[u8; 256]>,
    pin: Option<(f64, Rgb)>,
    below: bool,
    height: Length,
    views: RangeInclusive<f64>,
    on_hold: Send<'a, Hold, Message>,
    on_view: Send<'a, f64, Message>,
    on_mark: Send<'a, usize, Message>,
    on_seek: Send<'a, f64, Message>,
}

fn wave<'a, Message>(
    label: impl Into<String>,
    peaks: &'a Peaks,
    at: f64,
    form: Form,
    height: f32,
) -> Wave<'a, Message> {
    Wave {
        label: label.into(),
        peaks,
        at: if at.is_finite() { at } else { 0.0 },
        form,
        words: String::new(),
        beats: None,
        marks: Vec::new(),
        span: None,
        plain: false,
        tint: None,
        bands: None,
        curve: None,
        pin: None,
        below: false,
        height: height.into(),
        views: 2.0..=32.0,
        on_hold: None,
        on_view: None,
        on_mark: None,
        on_seek: None,
    }
}

/// The sound round the second `at`, which is always at the same place, and the sound runs along
/// below it. Eight seconds are in view.
///
/// What is painted stays and is only moved, so it can have another `at` for each picture. It has no
/// keys: give the program buttons or shortcuts for what a hand does here, or a [`whole`] one below.
/// For people who want less motion, a program can give an `at` that leaps.
pub fn running<'a, Message>(
    label: impl Into<String>,
    peaks: &'a Peaks,
    at: f64,
) -> Wave<'a, Message> {
    wave(label, peaks, at, Form::Running(8.0, 0.5), 96.0)
}

/// All of the sound in the width there is, with a line at the second `at`. What was played is paler.
/// It is disabled until [`Wave::on_seek`] gives it a message.
pub fn whole<'a, Message>(
    label: impl Into<String>,
    peaks: &'a Peaks,
    at: f64,
) -> Wave<'a, Message> {
    wave(label, peaks, at, Form::Whole, 32.0)
}

impl<'a, Message> Wave<'a, Message> {
    /// What a screen reader says of the place, such as "1:05 of 4:20".
    #[must_use]
    pub fn words(mut self, words: impl Into<String>) -> Self {
        self.words = words.into();
        self
    }

    /// How high it is, else 96 when it runs and 32 as a whole. With [`Length::Fill`] it takes what
    /// there is.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// How many seconds are in view of a running one.
    #[must_use]
    pub fn view(mut self, seconds: f64) -> Self {
        if let Form::Running(view, _) = &mut self.form
            && seconds.is_finite()
        {
            *view = seconds.max(0.01);
        }
        self
    }

    /// At which part of the width the moment is in a running one, from 0 to 1, else in the middle.
    #[must_use]
    pub fn place(mut self, part: f32) -> Self {
        if let Form::Running(_, place) = &mut self.form {
            *place = part.clamp(0.0, 1.0);
        }
        self
    }

    /// Lines at the beats of a running one.
    #[must_use]
    pub fn beats(mut self, beats: Beats<'a>) -> Self {
        self.beats = Some(beats);
        self
    }

    /// Places with a flag. A whole one shows them without their words.
    #[must_use]
    pub fn marks(mut self, marks: impl IntoIterator<Item = Mark>) -> Self {
        self.marks = marks.into_iter().collect();
        self
    }

    /// A part that is played again and again.
    #[must_use]
    pub fn span(mut self, span: Option<Span>) -> Self {
        self.span = span;
        self
    }

    /// One colour, instead of one each for what is low, middle and high.
    #[must_use]
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    /// The colour of the sound instead of the accent, such as that of what it belongs to. It is
    /// moved towards black or white until it can be seen.
    #[must_use]
    pub fn tint(mut self, tint: Rgb) -> Self {
        self.tint = Some(tint);
        self
    }

    /// The colours of what is low, middle and high, instead of those made from the accent or the
    /// [`tint`](Self::tint). Each is moved towards black or white until it can be seen.
    #[must_use]
    pub fn bands(mut self, bands: [Rgb; 3]) -> Self {
        self.bands = Some(bands);
        self
    }

    /// How high a loudness is drawn, both from 0 to 1, else as it is. With `|loud| loud * loud` what
    /// is quiet gets lower and what is loud stays near the edge. What makes no sound has no height.
    #[must_use]
    pub fn curve(mut self, curve: impl Fn(f32) -> f32) -> Self {
        let high = |loud: usize| (curve(loud as f32 / 255.0).clamp(0.0, 1.0) * 255.0).round() as u8;
        let mut table = std::array::from_fn(high);
        table[0] = 0;
        self.curve = Some(table);
        self
    }

    /// One place with a small triangle at the lower edge, such as the one to go back to.
    #[must_use]
    pub fn pin(mut self, pin: Option<(f64, Rgb)>) -> Self {
        self.pin = pin.filter(|(at, _)| at.is_finite());
        self
    }

    /// The flags of the marks stand at the lower edge instead of the upper one.
    #[must_use]
    pub fn flags_below(mut self) -> Self {
        self.below = true;
        self
    }

    /// What is sent when somebody takes hold of a running one, drags it and lets go.
    #[must_use]
    pub fn on_hold(mut self, on_hold: impl Fn(Hold) -> Message + 'a) -> Self {
        self.on_hold = Some(Box::new(on_hold));
        self
    }

    /// What the wheel sends over a running one: how many seconds are to be in view, within `views`.
    #[must_use]
    pub fn on_view(
        mut self,
        views: RangeInclusive<f64>,
        on_view: impl Fn(f64) -> Message + 'a,
    ) -> Self {
        self.views = views;
        self.on_view = Some(Box::new(on_view));
        self
    }

    /// What a click on a flag of a running one sends, with the number of the mark.
    #[must_use]
    pub fn on_mark(mut self, on_mark: impl Fn(usize) -> Message + 'a) -> Self {
        self.on_mark = Some(Box::new(on_mark));
        self
    }

    /// What a click, a drag and the keys send in a whole one: the second to go to.
    #[must_use]
    pub fn on_seek(mut self, on_seek: impl Fn(f64) -> Message + 'a) -> Self {
        self.on_seek = Some(Box::new(on_seek));
        self
    }
}

impl<'a, Message, R> From<Wave<'a, Message>> for Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    fn from(wave: Wave<'a, Message>) -> Self {
        Self::new(widget::Picture::new(wave))
    }
}

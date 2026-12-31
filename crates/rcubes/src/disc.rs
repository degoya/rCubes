//! A large disc to take hold of and turn, such as a record or the wheel of a machine.

#[cfg(test)]
mod tests;
mod widget;

use iced_core::time::Instant;
use iced_core::{Font, text};
use iced_widget::graphics::geometry;

use crate::Element;
use crate::look;
use crate::theme::Rgb;

/// Where a hand takes hold of a disc.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Zone {
    /// All of it inside the rim.
    Face,
    /// The outer part.
    Rim,
}

/// What somebody does with a disc. Angles are in degrees, those to the right are above 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Turn {
    /// A hand takes hold.
    Start {
        /// Where. It stays the same until the end, wherever the hand goes.
        zone: Zone,
        /// When.
        time: Instant,
    },
    /// It turned so far since the last time.
    By {
        /// Never more than half a turn at once.
        degrees: f64,
        /// When, to work out how fast it is.
        time: Instant,
    },
    /// It lets go. This also comes when the window is no longer the active one.
    End {
        /// When.
        time: Instant,
    },
    /// A step of the wheel or a key, without a start and an end.
    Step(f64),
}

/// A disc, made by [`disc`].
pub struct Disc<'a, Message, R = iced_widget::Renderer> {
    label: String,
    words: String,
    angle: f64,
    size: f32,
    step: f64,
    mark: Option<f64>,
    tint: Option<Rgb>,
    look: Option<look::Disc>,
    middle: Option<Element<'a, Message, R>>,
    on_turn: Option<Box<dyn Fn(Turn) -> Message + 'a>>,
}

/// A disc that stands at `angle`, in degrees to the right from the top. It has no clock and does not
/// turn on its own: the program gives it another angle with each view. It is disabled until
/// [`Disc::on_turn`] gives it a message.
///
/// A drag round its middle turns it. The wheel does so over the rim, and the arrows.
///
/// It needs the feature `disc`.
pub fn disc<'a, Message, R>(label: impl Into<String>, angle: f64) -> Disc<'a, Message, R> {
    Disc {
        label: label.into(),
        words: String::new(),
        angle: if angle.is_finite() { angle } else { 0.0 },
        size: 200.0,
        step: 5.0,
        mark: None,
        tint: None,
        look: None,
        middle: None,
        on_turn: None,
    }
}

impl<'a, Message, R> Disc<'a, Message, R> {
    /// What a screen reader says of the place, such as "Second 31".
    #[must_use]
    pub fn words(mut self, words: impl Into<String>) -> Self {
        self.words = words.into();
        self
    }

    /// How wide and high it is, else 200.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(1.0);
        self
    }

    /// How many degrees a step of the wheel and the arrows is, else 5.
    #[must_use]
    pub fn step(mut self, degrees: f64) -> Self {
        if degrees > 0.0 && degrees.is_finite() {
            self.step = degrees;
        }
        self
    }

    /// A mark on the rim, in degrees from the top. It stands still. Add the angle to it for one that
    /// turns with the disc.
    #[must_use]
    pub fn mark(mut self, degrees: Option<f64>) -> Self {
        self.mark = degrees.filter(|degrees| degrees.is_finite());
        self
    }

    /// The colour of the pointer instead of the accent, such as that of what it belongs to. It is
    /// moved towards black or white until it can be seen.
    #[must_use]
    pub fn tint(mut self, tint: Rgb) -> Self {
        self.tint = Some(tint);
        self
    }

    /// Draws it as the program does, such as with grooves and a light on it.
    #[must_use]
    pub fn look(mut self, look: look::Disc) -> Self {
        self.look = Some(look);
        self
    }

    /// What stands in the middle and does not turn. It has a square of about a third of the width,
    /// and gets each press before the disc.
    #[must_use]
    pub fn middle(mut self, middle: impl Into<Element<'a, Message, R>>) -> Self {
        self.middle = Some(middle.into());
        self
    }

    /// What is sent with everything that a hand, the wheel and the keys do.
    #[must_use]
    pub fn on_turn(mut self, on_turn: impl Fn(Turn) -> Message + 'a) -> Self {
        self.on_turn = Some(Box::new(on_turn));
        self
    }
}

impl<'a, Message, R> From<Disc<'a, Message, R>> for Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'a,
{
    fn from(disc: Disc<'a, Message, R>) -> Self {
        Self::new(widget::Plate::new(disc))
    }
}

//! The look of a slider.

use iced_core::{Length, Theme};
use iced_widget::slider::{Status, Style};

use super::{Focus, Paint};

/// How a program draws its sliders, for [`input::Slider::look`](crate::input::Slider::look).
///
/// It is the slider of iced, and only that: the label and the words are for `access` alone, the
/// program shows them where it wants. So it also does what the one of iced does. A click while
/// Ctrl is held brings the usual value, on a Mac the command key, and no double click does. The
/// wheel moves it only with Ctrl, else the page scrolls. [`on_end`](crate::input::Slider::on_end)
/// comes whenever the hand lets go after a click or a drag, also when nothing changed. It does not
/// come after wheel or keys, nor after the click that brings the usual value.
///
/// With a [`Focus::Ring`] it has all the keys of the usual slider, and they move only the one with
/// the focus. With [`Focus::Program`] it has those of iced: the arrows up and down move the one
/// under the pointer.
///
/// iced has no status for a disabled one. It is painted as [`Status::Active`] and does nothing.
#[derive(Debug, Clone)]
pub struct Slider {
    pub(crate) paint: Paint<Status, Style>,
    pub(crate) thick: f32,
    pub(crate) upright: Option<Length>,
    pub(crate) focus: Focus,
}

impl Slider {
    /// Painted like this, as thick as iced's own slider.
    pub fn new(style: impl Fn(&Theme, Status) -> Style + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            thick: 16.0,
            upright: None,
            focus: Focus::default(),
        }
    }

    /// Across its line: the height, or the width of an upright one.
    #[must_use]
    pub fn thick(mut self, dots: f32) -> Self {
        self.thick = dots;
        self
    }

    /// Upright and so high, with the highest value on top. The width of the slider counts no more.
    #[must_use]
    pub fn upright(mut self, height: impl Into<Length>) -> Self {
        self.upright = Some(height.into());
        self
    }

    /// What it has to do with the keyboard. With a ring, the keys move it while it has the focus.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}

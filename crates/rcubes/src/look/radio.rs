//! The look of a group of radio buttons.

use iced_core::{Font, Pixels, Theme};
use iced_widget::radio;

use super::{Focus, Paint};

/// How a program draws its radio buttons, for [`input::Radio::look`](crate::input::Radio::look).
///
/// They are those of iced, so they act when the button goes down, not when it comes up. iced has no
/// disabled ones: a group without a message looks as that of `rcubes`.
#[derive(Debug, Clone)]
pub struct Radio {
    pub(crate) paint: Paint<radio::Status, radio::Style>,
    pub(crate) size: f32,
    pub(crate) gap: f32,
    pub(crate) spacing: f32,
    pub(crate) snug: bool,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) focus: Focus,
}

impl Radio {
    /// Painted like this.
    pub fn new(style: impl Fn(&Theme, radio::Status) -> radio::Style + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            size: 16.0,
            gap: 8.0,
            spacing: 0.0,
            snug: false,
            text: None,
            font: None,
            focus: Focus::default(),
        }
    }

    /// How wide a circle is, else 16.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Between a circle and its words, else 8.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Between one option and the next, else none.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// An option is only as wide as its circle and its words, else those below each other take the
    /// whole width, and a click right of the words chooses, too.
    #[must_use]
    pub fn snug(mut self) -> Self {
        self.snug = true;
        self
    }

    /// The size of the words, else that of the program.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// The font of the words, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// What it has to do with the keyboard.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}

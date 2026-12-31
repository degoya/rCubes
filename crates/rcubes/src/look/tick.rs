//! The look of a checkbox and of a switch.

use iced_core::text::Wrapping;
use iced_core::{Font, Pixels, Theme};
use iced_widget::{checkbox, toggler};

use super::{Focus, Paint};
use crate::icon::Glyph;

/// How a program draws its checkboxes and its switches, for
/// [`input::Tick::look`](crate::input::Tick::look).
///
/// It is the checkbox or the switch of iced, so it acts when the button goes down, not when it
/// comes up. A box that is [partly on](crate::input::Check::Mixed) is painted as one that is on, with a
/// dash instead of the tick.
#[derive(Debug, Clone)]
pub struct Tick {
    pub(crate) checkbox: Paint<checkbox::Status, checkbox::Style>,
    pub(crate) switch: Paint<toggler::Status, toggler::Style>,
    pub(crate) size: f32,
    pub(crate) gap: f32,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) letters: bool,
    pub(crate) breaks: Wrapping,
    pub(crate) partly: Option<Glyph>,
    pub(crate) tells_all: bool,
    pub(crate) focus: Focus,
}

impl Tick {
    fn new() -> Self {
        Self {
            checkbox: Paint::new(checkbox::primary),
            switch: Paint::new(toggler::default),
            size: 16.0,
            gap: 8.0,
            text: None,
            font: None,
            letters: false,
            breaks: Wrapping::WordOrGlyph,
            partly: None,
            tells_all: false,
            focus: Focus::default(),
        }
    }

    /// Checkboxes painted like this. A switch is as iced has it.
    pub fn checkbox(style: impl Fn(&Theme, checkbox::Status) -> checkbox::Style + 'static) -> Self {
        Self {
            checkbox: Paint::new(style),
            ..Self::new()
        }
    }

    /// Switches painted like this. A checkbox is as iced has it.
    pub fn switch(style: impl Fn(&Theme, toggler::Status) -> toggler::Style + 'static) -> Self {
        Self {
            switch: Paint::new(style),
            ..Self::new()
        }
    }

    /// The height of the box or the switch.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Between it and its words.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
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

    /// The words go on in another line only between two of them, as with iced, and a word is never
    /// broken. One that is too long for its room stands out of it.
    #[must_use]
    pub fn whole_words(mut self) -> Self {
        self.breaks = Wrapping::Word;
        self
    }

    /// The words stay on one line, and what has no room is cut off. A screen reader still says all
    /// of them.
    #[must_use]
    pub fn one_line(mut self) -> Self {
        self.breaks = Wrapping::None;
        self
    }

    /// The letter for Alt is always underlined, not only while Alt is held.
    #[must_use]
    pub fn letters(mut self) -> Self {
        self.letters = true;
        self
    }

    /// The sign in a box that is partly on, else a dash of the font of the words.
    #[must_use]
    pub fn partly(mut self, sign: impl Into<Glyph>) -> Self {
        self.partly = Some(sign.into());
        self
    }

    /// An operation hears of the words with the place of the whole control, as from a checkbox of iced, and
    /// not only with that of the words. For a program whose tests look for a control by its words.
    #[must_use]
    pub fn tells_all(mut self) -> Self {
        self.tells_all = true;
        self
    }

    /// What it has to do with the keyboard.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}

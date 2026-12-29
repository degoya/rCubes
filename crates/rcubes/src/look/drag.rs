//! The look of rows that are dragged.

use iced_core::{Color, Font, Pixels, Theme};
use iced_widget::container;

use super::Paint;
use crate::float::paint::usual_card;
use crate::theme::{Colors, RADIUS, Role, space};

/// The colours of a drag.
#[derive(Debug, Clone, Copy)]
pub struct DragStyle {
    /// Lies over the rows in the hand, which are pale below it.
    pub cover: Color,
    /// The line where they would go.
    pub line: Color,
    /// The words at the pointer.
    pub words: container::Style,
}

/// How a program draws what is dragged, for [`List::drag`](super::List::drag).
#[derive(Debug, Clone)]
pub struct Drag {
    pub(crate) paint: Paint<(), DragStyle>,
    pub(crate) corners: f32,
    pub(crate) line: (f32, f32),
    pub(crate) words: (f32, f32),
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) letter: Option<f32>,
    pub(crate) alone: bool,
    pub(crate) below: f32,
}

impl Default for Drag {
    /// That of `rcubes`.
    fn default() -> Self {
        Self::new(|theme| {
            let color = |role| Color::from(Colors::of(theme).get(role));
            let mut words = usual_card(theme, RADIUS);
            words.border = words.border.color(color(Role::Accent));
            DragStyle {
                cover: color(Role::Background).scale_alpha(0.65),
                line: color(Role::Accent),
                words,
            }
        })
    }
}

impl Drag {
    /// Painted like this.
    pub fn new(style: impl Fn(&Theme) -> DragStyle + 'static) -> Self {
        Self {
            paint: Paint::new(move |theme, ()| style(theme)),
            corners: RADIUS,
            line: (3.0, 10.0),
            words: (32.0, space::SMALL),
            text: None,
            font: None,
            letter: None,
            alone: false,
            below: 0.0,
        }
    }

    /// How round the cover of a row is.
    #[must_use]
    pub fn corners(mut self, radius: f32) -> Self {
        self.corners = radius;
        self
    }

    /// How thick the line is, and the knob at its beginning.
    #[must_use]
    pub fn line(mut self, thick: f32, knob: f32) -> Self {
        self.line = (thick, knob);
        self
    }

    /// How high the card with the words is, and the room at their left and right.
    #[must_use]
    pub fn words(mut self, height: f32, sides: f32) -> Self {
        self.words = (height, sides);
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

    /// The card is as wide as if each letter took so much, else as wide as its words are.
    #[must_use]
    pub fn letter(mut self, width: f32) -> Self {
        self.letter = Some(width);
        self
    }

    /// Only the row that is dragged goes along, or that of the cursor with the keyboard, also when
    /// others are chosen.
    #[must_use]
    pub fn alone(mut self) -> Self {
        self.alone = true;
        self
    }

    /// So far below the list a drop still counts, as one behind the last row.
    #[must_use]
    pub fn below(mut self, dots: f32) -> Self {
        self.below = dots;
        self
    }
}

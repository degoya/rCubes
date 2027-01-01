//! The look of a choice of signs.

use iced_core::{Border, Color, Font, Pixels, Theme, mouse};

use super::list::usual_row;
use super::{Field, List, Paint, RowStatus, RowStyle, Tiles};
use crate::theme::{Colors, Density, RADIUS, Role, space};

/// How a program draws its choice of signs, for [`Signs::look`](crate::signs::Signs::look).
#[derive(Debug, Clone)]
pub struct Signs {
    pub(crate) field: Field,
    pub(crate) list: List,
    pub(crate) tiles: Tiles,
    pub(crate) sign: (Pixels, Option<Font>),
    pub(crate) height: f32,
    pub(crate) spacing: f32,
    pub(crate) quiet: Paint<(), Color>,
}

/// A sign has no room for the line that a chosen row has at its left, so it gets an edge.
fn usual_sign(theme: &Theme, status: RowStatus) -> RowStyle {
    let style = usual_row(theme, status);
    let width = if status.focused { 2.0 } else { 1.0 };
    let color: Color = Colors::of(theme).get(Role::Text).into();
    let border = Border::default().rounded(RADIUS);
    RowStyle {
        border: if status.cursor {
            border.width(width).color(color)
        } else {
            border
        },
        pill: None,
        ..style
    }
}

impl Signs {
    /// That of `rcubes`.
    pub(crate) fn usual(density: Density) -> Self {
        let list = List::new(usual_sign)
            .row(density.row(), 0.0)
            .heading(density.row())
            .pointer(mouse::Interaction::Pointer);
        Self {
            field: Field::inside(Some(density.control())),
            list,
            tiles: Tiles::new(36.0, 0.0).gap(2.0),
            sign: (Pixels(20.0), None),
            height: 280.0,
            spacing: space::SMALL,
            quiet: Paint::new(|theme, ()| Colors::of(theme).get(Role::TextMuted).into()),
        }
    }

    /// The field and the signs painted like this. [`List::heading`] of the look of the list is the height of
    /// a heading, and what it says about the keyboard has no meaning here.
    pub fn new(field: Field, signs: List) -> Self {
        Self {
            field: field.place(super::Place::Hidden),
            list: signs,
            ..Self::usual(Density::default())
        }
    }

    /// The least width of the square of a sign, and the room between two of them. The squares share what is
    /// left of the width.
    #[must_use]
    pub fn square(mut self, least: f32, gap: f32) -> Self {
        self.tiles = Tiles::new(least, 0.0).gap(gap);
        self
    }

    /// The size of the signs, and their font, else that of the program. A font for symbols or emojis goes
    /// here.
    #[must_use]
    pub fn sign(mut self, size: impl Into<Pixels>, font: impl Into<Option<Font>>) -> Self {
        self.sign = (size.into(), font.into());
        self
    }

    /// How high the part with the signs is. In a low window it is less.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Between the field, the signs and the name below them.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// The colour of the headings, of the name below and of the words that nothing was found.
    #[must_use]
    pub fn quiet(mut self, color: impl Fn(&Theme) -> Color + 'static) -> Self {
        self.quiet = Paint::new(move |theme, ()| color(theme));
        self
    }
}

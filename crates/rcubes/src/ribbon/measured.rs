//! What a ribbon comes to in a width, without drawing it.

use iced_core::{Font, Pixels, text::Renderer};

use super::Ribbon;
use super::band::{Band, Kept};
use super::face::Sizes;

/// What [`Ribbon::measured`] found.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Measured {
    /// How high the ribbon is.
    pub height: f32,
    /// The names of the commands that have no room, in the order of the list.
    pub left_out: Vec<String>,
}

impl<'a, T, Message, R> Ribbon<'a, T, Message, R>
where
    T: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// What it comes to in this width, with the size and the font that the renderer has for all text.
    pub fn measured(self, width: f32, size: impl Into<Pixels>, font: Font) -> Measured {
        let mut band = Band::new(self);
        let sizes = Sizes::of(&band.look, size.into());
        let made = band.make(&mut Kept::default(), sizes, font, width);
        let out = band.out.iter();
        Measured {
            height: made.height,
            left_out: out.map(|at| band.commands[*at].name.to_string()).collect(),
        }
    }
}

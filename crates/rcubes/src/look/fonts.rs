//! The look of a choice of fonts.

use iced_core::{Color, Pixels, Theme};

use super::{Combo, Paint, Select};

/// How a program draws its choice of fonts, for
/// [`pick::FontPicker::look`](crate::pick::FontPicker::look). A [`Combo`] alone is one, too. The
/// label is not drawn, it is for `access` alone.
#[derive(Debug, Clone)]
pub struct Fonts {
    pub(crate) list: Listed,
    pub(crate) name: Option<f32>,
    pub(crate) gap: f32,
    pub(crate) note: Option<(Pixels, Paint<(), Color>)>,
    pub(crate) plain: bool,
}

#[derive(Debug, Clone)]
pub(crate) enum Listed {
    Searched(Box<Combo>),
    Whole(Select),
}

impl From<Combo> for Fonts {
    fn from(combo: Combo) -> Self {
        Self::of(Listed::Searched(Box::new(combo)))
    }
}

/// Without a search. The names are in the font of the program then, because the list is that of iced.
impl From<Select> for Fonts {
    fn from(select: Select) -> Self {
        Self::of(Listed::Whole(select))
    }
}

impl Fonts {
    fn of(list: Listed) -> Self {
        Self {
            list,
            name: None,
            gap: crate::theme::space::SMALL,
            note: None,
            plain: false,
        }
    }

    /// The name is always so wide, else it takes the room there is.
    #[must_use]
    pub fn name(mut self, width: f32) -> Self {
        self.name = Some(width);
        self
    }

    /// Between the name, the note and the sample.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// The size and the colour of the note.
    #[must_use]
    pub fn note(
        mut self,
        size: impl Into<Pixels>,
        color: impl Fn(&Theme) -> Color + 'static,
    ) -> Self {
        let paint = Paint::new(move |theme: &Theme, ()| color(theme));
        self.note = Some((size.into(), paint));
        self
    }

    /// The sample is drawn like the `text` of iced: without a frame, as high as its words, whatever
    /// their size.
    #[must_use]
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }
}

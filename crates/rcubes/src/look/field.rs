//! The look of a text field.

use iced_core::{Font, Length, Padding, Pixels, Theme};
use iced_widget::text_input::{Status, Style};

use super::{Focus, Paint};
use crate::input::usual_field;
use crate::theme::space;

/// Where the label of a field stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// Above it, this far away.
    Above(f32),
    /// Before it, in a column of this width and this far away.
    Beside(Length, f32),
    /// Nowhere. `access` still tells it.
    Hidden,
}

/// How a program draws its text fields, for [`input::Field::look`](crate::input::Field::look) and
/// [`input::TextArea::look`](crate::input::TextArea::look).
///
/// The height comes from the text and the padding. The buttons in a field and the lines below it
/// stay as `rcubes` draws them.
#[derive(Debug, Clone)]
pub struct Field {
    pub(crate) paint: Paint<Status, Style>,
    pub(crate) padding: Padding,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) place: Place,
    pub(crate) label: Option<Pixels>,
    pub(crate) label_font: Option<Font>,
    pub(crate) letters: bool,
    pub(crate) centred: bool,
    pub(crate) focus: Focus,
    pub(crate) line: Option<f32>,
    pub(crate) icon: (Pixels, f32),
    pub(crate) bar: bool,
    pub(crate) apart: f32,
}

impl Field {
    /// That of `rcubes` without a label above, for a field that stands in something else.
    /// Without a height it is as high as its text and its padding.
    pub(crate) fn inside(height: Option<f32>) -> Self {
        let field = Self::new(usual_field)
            .padding([2.0, space::SMALL])
            .place(Place::Hidden);
        match height {
            Some(height) => field.line((height - 4.0).max(0.0)),
            None => field,
        }
    }

    /// That of `rcubes`, low and without its label above, for a field in a bar. The label is still told to
    /// whoever cannot see the field.
    pub fn in_bar() -> Self {
        Self::inside(None)
    }

    /// Painted like this, with the padding of iced's own field.
    pub fn new(style: impl Fn(&Theme, Status) -> Style + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            padding: iced_widget::text_input::DEFAULT_PADDING,
            text: None,
            font: None,
            place: Place::Above(4.0),
            label: None,
            label_font: None,
            letters: false,
            centred: false,
            focus: Focus::default(),
            line: None,
            icon: (Pixels(16.0), space::SMALL),
            bar: true,
            apart: space::SMALL,
        }
    }

    /// Between the edge and the text.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// The size of the text, else that of the program.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// How high its line is, whatever the size of the text.
    #[must_use]
    pub fn line(mut self, height: f32) -> Self {
        self.line = Some(height);
        self
    }

    /// The font of the text, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// Where the label stands.
    #[must_use]
    pub fn place(mut self, place: Place) -> Self {
        self.place = place;
        self
    }

    /// The size of the label, else that of the program.
    #[must_use]
    pub fn label(mut self, size: impl Into<Pixels>) -> Self {
        self.label = Some(size.into());
        self
    }

    /// The font of the label, else that of the program.
    #[must_use]
    pub fn label_font(mut self, font: Font) -> Self {
        self.label_font = Some(font);
        self
    }

    /// Between the field and what stands behind it: a unit, or the button of a path.
    #[must_use]
    pub fn apart(mut self, gap: f32) -> Self {
        self.apart = gap;
        self
    }

    /// The letter for Alt is always underlined, not only while Alt is held.
    #[must_use]
    pub fn letters(mut self) -> Self {
        self.letters = true;
        self
    }

    /// The text stands in the middle of the field, if that has one line.
    #[must_use]
    pub fn centred(mut self) -> Self {
        self.centred = true;
        self
    }

    /// How large the picture before the text is, and how far away from it.
    #[must_use]
    pub fn icon(mut self, size: impl Into<Pixels>, gap: f32) -> Self {
        self.icon = (size.into(), gap);
        self
    }

    /// A [`text_area`](crate::input::text_area) with more lines than fit shows no scroll bar.
    #[must_use]
    pub fn without_bar(mut self) -> Self {
        self.bar = false;
        self
    }

    /// Whether its letter leads there and it takes the arrows. iced's field has the focus and Tab
    /// anyway.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}

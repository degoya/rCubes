//! The look of a select.

use iced_core::{Font, Padding, Pixels, Theme};
use iced_widget::{overlay::menu, pick_list};

use super::{Focus, Paint};
use crate::icon::Glyph;

/// How a program draws its selects, for [`float::Select::look`](crate::float::Select::look).
///
/// It is the pick list of iced with its own list, so a click opens it and no key does. The arrows
/// change the value as they do without a look.
#[derive(Debug, Clone)]
pub struct Select {
    pub(crate) face: Paint<pick_list::Status, pick_list::Style>,
    pub(crate) list: Paint<(), menu::Style>,
    pub(crate) padding: Padding,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) handle: Option<(Glyph, Pixels)>,
    pub(crate) focus: Focus,
}

impl Select {
    /// The field and its list painted like this, with the padding of iced's own.
    pub fn new(
        face: impl Fn(&Theme, pick_list::Status) -> pick_list::Style + 'static,
        list: impl Fn(&Theme) -> menu::Style + 'static,
    ) -> Self {
        Self {
            face: Paint::new(face),
            list: Paint::new(move |theme, ()| list(theme)),
            padding: iced_widget::button::DEFAULT_PADDING,
            text: None,
            font: None,
            handle: None,
            focus: Focus::default(),
        }
    }

    /// Between the edge and the value.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// The size of the values, else that of the program.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// The font of the values, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// This icon in this size instead of the arrow.
    #[must_use]
    pub fn handle(mut self, icon: impl Into<Glyph>, size: impl Into<Pixels>) -> Self {
        self.handle = Some((icon.into(), size.into()));
        self
    }

    /// What it has to do with the keyboard.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}

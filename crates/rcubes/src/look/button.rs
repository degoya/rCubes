//! The look of a button.

use iced_core::{Color, Font, Padding, Pixels, Theme};
use iced_widget::button::{Status, Style};

use super::{Focus, Paint};
use crate::icon::Glyph;
use crate::theme::space;

/// How a program draws one kind of its buttons, for
/// [`input::Button::look`](crate::input::Button::look).
///
/// The height comes from the words and the padding. A disabled button has only what the style gives
/// it, without the dotted edge.
#[derive(Debug, Clone)]
pub struct Button {
    pub(crate) paint: Paint<Status, Style>,
    pub(crate) padding: Padding,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) icon: Pixels,
    pub(crate) gap: f32,
    pub(crate) icon_color: Option<Paint<bool, Color>>,
    pub(crate) whole_icon: bool,
    /// In a box, or every button would be larger for it.
    pub(crate) arrow: Option<Box<(Glyph, Pixels)>>,
    pub(crate) left: bool,
    pub(crate) wrap: bool,
    pub(crate) letters: bool,
    pub(crate) focus: Focus,
}

impl Button {
    /// Painted like this, with the padding of iced's own button.
    pub fn new(style: impl Fn(&Theme, Status) -> Style + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            padding: iced_widget::button::DEFAULT_PADDING,
            text: None,
            font: None,
            icon: Pixels(16.0),
            gap: space::TINY,
            icon_color: None,
            whole_icon: false,
            arrow: None,
            left: false,
            wrap: false,
            letters: false,
            focus: Focus::default(),
        }
    }

    /// Between the edge and what is in it.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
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

    /// The size of the icon and its distance to the words. The icon is as high as a line of the
    /// words, so a button with one is no higher than a button without.
    #[must_use]
    pub fn icon(mut self, size: impl Into<Pixels>, gap: f32) -> Self {
        (self.icon, self.gap) = (size.into(), gap);
        self
    }

    /// The icon in a colour of its own, else in that of the words. The function hears whether the
    /// button can be used.
    #[must_use]
    pub fn icon_color(mut self, color: impl Fn(&Theme, bool) -> Color + 'static) -> Self {
        self.icon_color = Some(Paint::new(color));
        self
    }

    /// The icon is as high as its size, not as a line of the words. It stands in the middle beside
    /// them, and one that is higher than the line makes the button higher.
    #[must_use]
    pub fn whole_icon(mut self) -> Self {
        self.whole_icon = true;
        self
    }

    /// The sign behind the words of a button that opens a menu in a
    /// [toolbar](crate::toolbar::Tool::menu), and its size.
    #[must_use]
    pub fn arrow(mut self, sign: impl Into<Glyph>, size: impl Into<Pixels>) -> Self {
        self.arrow = Some(Box::new((sign.into(), size.into())));
        self
    }

    /// In a button that is wider than what is in it, that stands at the left, not in the middle.
    #[must_use]
    pub fn left(mut self) -> Self {
        self.left = true;
        self
    }

    /// Words without room take more lines, in the middle or at the [left](Self::left).
    /// Else they stay on one.
    #[must_use]
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    /// The letter for Alt is always underlined, not only while Alt is held.
    #[must_use]
    pub fn letters(mut self) -> Self {
        self.letters = true;
        self
    }

    /// What it has to do with the keyboard.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}

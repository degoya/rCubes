//! The look of a dialog.

use iced_core::{Color, Font, Padding, Pixels, Theme};
use iced_widget::container::Style;

use super::{Button, Focus, Paint};
use crate::theme::space;

/// How a program draws its dialogs, for [`layout::Dialog::look`](crate::layout::Dialog::look).
#[derive(Debug, Clone)]
pub struct Dialog {
    pub(crate) card: Paint<(), Style>,
    pub(crate) behind: Paint<(), Style>,
    pub(crate) padding: Padding,
    pub(crate) spacing: (f32, f32),
    pub(crate) margin: f32,
    pub(crate) title: (Option<Pixels>, Option<Font>),
    pub(crate) close: Option<Button>,
    pub(crate) buttons: Option<Box<[Button; 3]>>,
    pub(crate) program: bool,
}

impl Default for Dialog {
    /// That of `rcubes`: a surface with an edge and a shadow over the dimmed page.
    fn default() -> Self {
        Self::new(crate::layout::card_style)
    }
}

impl Dialog {
    /// With a card painted like this.
    pub fn new(card: impl Fn(&Theme) -> Style + 'static) -> Self {
        Self {
            card: Paint::new(move |theme, ()| card(theme)),
            behind: Paint::new(|_, ()| {
                // fixed-colour: it dims whatever lies below, in every look
                Color::BLACK.scale_alpha(0.5).into()
            }),
            padding: space::LARGE.into(),
            spacing: (space::MEDIUM, space::MEDIUM),
            margin: space::HUGE,
            title: (None, None),
            close: None,
            buttons: None,
            program: false,
        }
    }

    /// What lies between the page and the card, else the page is half as bright.
    #[must_use]
    pub fn behind(mut self, style: impl Fn(&Theme) -> Style + 'static) -> Self {
        self.behind = Paint::new(move |theme, ()| style(theme));
        self
    }

    /// Between the edge of the card and what is inside.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Below the head and above the buttons.
    #[must_use]
    pub fn spacing(mut self, head: f32, buttons: f32) -> Self {
        self.spacing = (head, buttons);
        self
    }

    /// How near the card comes to the edge of the window.
    #[must_use]
    pub fn margin(mut self, margin: f32) -> Self {
        self.margin = margin;
        self
    }

    /// The size and the font of the title.
    #[must_use]
    pub fn title(mut self, size: impl Into<Pixels>, font: Font) -> Self {
        self.title = (Some(size.into()), Some(font));
        self
    }

    /// The cross in the corner.
    #[must_use]
    pub fn close(mut self, close: Button) -> Self {
        self.close = Some(close);
        self
    }

    /// Its [buttons](crate::layout::Buttons): what the dialog is for, the same where something is
    /// lost, and all others.
    #[must_use]
    pub fn buttons(mut self, accept: Button, danger: Button, other: Button) -> Self {
        self.buttons = Some(Box::new([accept, danger, other]));
        self
    }

    /// With [`Focus::Program`] the dialog only draws. Every key goes to what is in it and then to the
    /// program, also Escape, Tab, Enter and the letters, it sets no focus and brings none back, and it
    /// takes clicks from the first moment on. A ring says nothing here, because a dialog has none.
    /// Its buttons and its cross take the keyboard as their own looks say.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.program = matches!(focus, Focus::Program);
        self
    }
}

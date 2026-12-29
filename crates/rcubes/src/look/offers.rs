//! The look of the times below a field.

use super::{Button, Menu, Tooltip};
use crate::icon::{Glyph, Icon};
use crate::theme::Density;

/// The button of a field that does not lie in the field.
#[derive(Debug, Clone)]
pub(crate) struct Beside {
    pub button: Button,
    /// While it is open.
    pub open: Button,
    pub gap: f32,
}

/// How a field opens something.
#[derive(Debug, Clone)]
pub(crate) struct Opener {
    pub sign: Glyph,
    pub beside: Option<Beside>,
    pub hints: Option<Tooltip>,
    pub marks: bool,
}

/// How a program draws the times below a field and the button that opens them, for
/// [`Offers::look`](crate::time::Offers::look).
#[derive(Debug, Clone)]
pub struct Offers {
    pub(crate) opener: Opener,
    pub(crate) menu: Menu,
    /// So many entries are to be seen, before it scrolls.
    pub(crate) most: Option<f32>,
}

impl Offers {
    /// That of `rcubes`.
    pub(crate) fn usual(density: Density) -> Self {
        Self {
            // The half one shows that there is more.
            most: Some(12.5),
            ..Self::new(Menu::usual(density))
        }
    }

    /// The times stand in this menu. It is as high as the window lets it, unless the menu has a
    /// height of its own, [`Menu::highest`]. With [`Menu::letters`] a digit is underlined in the
    /// first of the times, and takes the time at once. Else a digit goes to the next time that
    /// begins with it.
    pub fn new(menu: Menu) -> Self {
        Self {
            opener: Opener {
                sign: Icon::Expand.into(),
                beside: None,
                hints: Some(Tooltip::default()),
                marks: false,
            },
            menu,
            most: None,
        }
    }

    /// When the times close, the whole text of the field is marked, so that typing replaces it. Else
    /// the caret is at its end.
    #[must_use]
    pub fn marks_text(mut self) -> Self {
        self.opener.marks = true;
        self
    }

    /// The hint of the button looks like this, or does not show.
    #[must_use]
    pub fn hints(mut self, hints: Option<Tooltip>) -> Self {
        self.opener.hints = hints;
        self
    }

    /// The icon of the button.
    #[must_use]
    pub fn sign(mut self, icon: impl Into<Glyph>) -> Self {
        self.opener.sign = icon.into();
        self
    }

    /// The button stands behind the field and not inside of it, so far away. `open` is how it looks
    /// while the times are open, as large as before.
    #[must_use]
    pub fn beside(mut self, button: Button, open: Button, gap: f32) -> Self {
        self.opener.beside = Some(Beside { button, open, gap });
        self
    }
}

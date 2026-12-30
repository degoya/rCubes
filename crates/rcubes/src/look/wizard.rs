//! The look of a wizard.

use iced_core::{Color, Font, Pixels, Theme};

use super::{Button, Paint};
use crate::theme::{Colors, Role, space};

/// How a program draws its wizards, for [`layout::Wizard::look`](crate::layout::Wizard::look).
#[derive(Debug, Clone)]
pub struct Wizard {
    pub(crate) button: Button,
    pub(crate) finish: Button,
    pub(crate) heading: (Option<Pixels>, Option<Font>),
    pub(crate) reason: (Option<Pixels>, Paint<(), Color>),
    pub(crate) gap: f32,
    pub(crate) cancel_first: bool,
    pub(crate) steps_unseen: bool,
    pub(crate) next_stays: bool,
}

impl Wizard {
    /// With these buttons. `finish` is only the last one, all others are a `button`.
    pub fn new(button: Button, finish: Button) -> Self {
        Self {
            button,
            finish,
            heading: (None, None),
            reason: (
                None,
                Paint::new(|theme, ()| Colors::of(theme).get(Role::Danger).into()),
            ),
            gap: space::MEDIUM,
            cancel_first: false,
            steps_unseen: false,
            next_stays: false,
        }
    }

    /// The size and the font of the heading of a page.
    #[must_use]
    pub fn heading(mut self, size: impl Into<Pixels>, font: Font) -> Self {
        self.heading = (Some(size.into()), Some(font));
        self
    }

    /// The size and the colour of what is missing. It has no icon then.
    #[must_use]
    pub fn reason(
        mut self,
        size: impl Into<Pixels>,
        color: impl Fn(&Theme) -> Color + 'static,
    ) -> Self {
        self.reason = (Some(size.into()), Paint::new(move |theme, ()| color(theme)));
        self
    }

    /// The room above the buttons.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Cancel stands alone at the left.
    #[must_use]
    pub fn cancel_first(mut self) -> Self {
        self.cancel_first = true;
        self
    }

    /// The steps do not show, because the pages say in words which one it is. A screen reader still
    /// gets where it is.
    #[must_use]
    pub fn steps_unseen(mut self) -> Self {
        self.steps_unseen = true;
        self
    }

    /// Next and Finish can be pressed also while something is missing. The program says so only then.
    #[must_use]
    pub fn next_stays(mut self) -> Self {
        self.next_stays = true;
        self
    }
}

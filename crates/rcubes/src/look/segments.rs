//! The look of several buttons in one frame.

use iced_core::Theme;
use iced_widget::container;

use super::{Button, Paint};

/// How a program draws its choices beside each other and its groups of buttons, for
/// [`Segments::look`](crate::input::Segments::look) and
/// [`ButtonGroup::look`](crate::input::ButtonGroup::look).
///
/// The style of the frame lies below the buttons and takes no room. Of the two buttons, the first says
/// what the keyboard shows for the whole choice.
#[derive(Debug, Clone)]
pub struct Segments {
    pub(crate) one: Button,
    pub(crate) chosen: Button,
    pub(crate) frame: Paint<(), container::Style>,
}

impl Segments {
    /// One of them, the one that is chosen or on, and the frame round all.
    pub fn new(
        one: Button,
        chosen: Button,
        frame: impl Fn(&Theme) -> container::Style + 'static,
    ) -> Self {
        Self {
            one,
            chosen,
            frame: Paint::new(move |theme, ()| frame(theme)),
        }
    }
}

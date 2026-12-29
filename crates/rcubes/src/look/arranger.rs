//! The look of the page on which people arrange a ribbon.

use iced_core::{Font, Pixels, Theme};
use iced_widget::container;

use super::{Button, Combo, Field, List, Paint, Tick};

/// How a program draws the parts of an [`Arranger`](crate::ribbon::arranger::Arranger), for its
/// [`look`](crate::ribbon::arranger::Arranger::look). Each part that is not given is as `rcubes` draws it.
#[derive(Debug, Clone, Default)]
pub struct Arranger {
    pub(crate) button: Option<Button>,
    pub(crate) main: Option<Button>,
    pub(crate) danger: Option<Button>,
    pub(crate) field: Option<Field>,
    pub(crate) combo: Option<Combo>,
    pub(crate) tick: Option<Tick>,
    pub(crate) list: Option<List>,
    pub(crate) highest: Option<f32>,
    pub(crate) frame: Option<Paint<(), container::Style>>,
    pub(crate) picture: Option<Paint<(), container::Style>>,
    pub(crate) heading: Option<(Pixels, Font)>,
    pub(crate) text: Option<(Pixels, Pixels)>,
    pub(crate) indent: Option<f32>,
    pub(crate) note_gap: Option<f32>,
}

impl Arranger {
    /// The buttons: the usual ones, the one that saves a name, and the one that takes something away.
    #[must_use]
    pub fn buttons(mut self, usual: Button, main: Button, danger: Button) -> Self {
        (self.button, self.main, self.danger) = (Some(usual), Some(main), Some(danger));
        self
    }

    /// The field for a name.
    #[must_use]
    pub fn field(mut self, look: Field) -> Self {
        self.field = Some(look);
        self
    }

    /// The choice of a command to add.
    #[must_use]
    pub fn combo(mut self, look: Combo) -> Self {
        self.combo = Some(look);
        self
    }

    /// The box that shows the quick access bar.
    #[must_use]
    pub fn tick(mut self, look: Tick) -> Self {
        self.tick = Some(look);
        self
    }

    /// The three lists, and the frame round each.
    #[must_use]
    pub fn list(
        mut self,
        look: List,
        frame: impl Fn(&Theme) -> container::Style + 'static,
    ) -> Self {
        self.list = Some(look);
        self.frame = Some(Paint::new(move |theme: &Theme, ()| frame(theme)));
        self
    }

    /// A list is at most this high, then it scrolls. Else it is ten and a half rows.
    #[must_use]
    pub fn highest(mut self, height: f32) -> Self {
        self.highest = Some(height);
        self
    }

    /// What lies behind the picture of the ribbon.
    #[must_use]
    pub fn picture(mut self, style: impl Fn(&Theme) -> container::Style + 'static) -> Self {
        self.picture = Some(Paint::new(move |theme: &Theme, ()| style(theme)));
        self
    }

    /// The headings.
    #[must_use]
    pub fn heading(mut self, size: impl Into<Pixels>, font: Font) -> Self {
        self.heading = Some((size.into(), font));
        self
    }

    /// The size of the names and the labels, and that of what is written small.
    #[must_use]
    pub fn text(mut self, names: impl Into<Pixels>, notes: impl Into<Pixels>) -> Self {
        self.text = Some((names.into(), notes.into()));
        self
    }

    /// How far the groups stand in from their tab.
    #[must_use]
    pub fn indent(mut self, width: f32) -> Self {
        self.indent = Some(width);
        self
    }

    /// The room between the heading of the ribbon and the words below it.
    #[must_use]
    pub fn note_gap(mut self, height: f32) -> Self {
        self.note_gap = Some(height);
        self
    }
}

//! Small panels that float over the content of a window, for tools or facts beside the work.
//!
//! ```
//! use iced_core::Point;
//! use iced_widget::text;
//! use rcubes::Element;
//! use rcubes::panels::{Panel, PanelEvent, Panels, Place, Places, Words};
//!
//! struct Window {
//!     places: Places<&'static str>,
//! }
//!
//! impl Window {
//!     fn new() -> Self {
//!         let mut places = Places::new();
//!         places.open(Place::new("Colours", Point::new(24.0, 24.0)));
//!         Self { places }
//!     }
//!
//!     fn view(&self) -> Element<'_, PanelEvent<&'static str>> {
//!         let words = Words {
//!             grip: "The arrows move it".into(),
//!             fold: "Fold".into(),
//!             unfold: "Unfold".into(),
//!             close: "Close".into(),
//!         };
//!         let panel = |key: &&'static str| Panel::new(*key, text("Red, green, blue"));
//!         Panels::new(text("The work"), &self.places, words, panel, |event| event).into()
//!     }
//!
//!     fn update(&mut self, event: PanelEvent<&'static str>) {
//!         if self.places.follow(&event) {
//!             // Store `self.places.all()`.
//!         }
//!     }
//! }
//! ```

mod places;
#[cfg(test)]
mod tests;
mod widget;

use iced_core::text::Renderer;
use iced_core::{Font, Size};

use crate::Element;
use crate::icon::Glyph;
use crate::look;
pub use places::{PanelEvent, Place, Places};

/// What the head of a panel says to whoever hears it, and the hints of its buttons, in the language
/// of the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// What the keys do on a head, such as "The arrows move it, with Shift they change its size".
    pub grip: String,
    /// Such as "Fold".
    pub fold: String,
    /// Such as "Unfold", for one that is folded.
    pub unfold: String,
    /// Such as "Close".
    pub close: String,
}

/// What one panel shows, for [`Panels`].
pub struct Panel<'a, Message, R = iced_widget::Renderer> {
    title: String,
    icon: Option<Glyph>,
    content: Element<'a, Message, R>,
    least: Option<Size>,
    folds: bool,
    closes: bool,
}

impl<'a, Message, R> Panel<'a, Message, R> {
    /// The title stands in the head and names the panel for whoever cannot see it.
    pub fn new(title: impl Into<String>, content: impl Into<Element<'a, Message, R>>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            content: content.into(),
            least: None,
            folds: true,
            closes: true,
        }
    }

    /// A sign before the title.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Glyph>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Somebody can change its size at the right, at the bottom and at the corner between them, down to
    /// this one. Without it the size stays.
    #[must_use]
    pub fn sizable(mut self, width: f32, height: f32) -> Self {
        self.least = Some(Size::new(width.max(0.0), height.max(0.0)));
        self
    }

    /// It cannot be folded.
    #[must_use]
    pub fn unfolded(mut self) -> Self {
        self.folds = false;
        self
    }

    /// It has no button to close it.
    #[must_use]
    pub fn fixed(mut self) -> Self {
        self.closes = false;
        self
    }
}

type Make<'a, Key, Message, R> = Box<dyn Fn(&Key) -> Panel<'a, Message, R> + 'a>;

/// Panels over the content, which can be used as if they were not there, beside them. Each has a head
/// with its title, by which it is moved, and which folds it with a double click. The one that was used
/// last lies above the others.
///
/// The program keeps the [`Places`] and lets them [follow](Places::follow) each [`PanelEvent`]. Where a
/// window is too small, the panels move in for as long as it is, and the `Places` do not change.
///
/// Tab goes through the content and then through the panels in the order in which they were opened.
/// Escape leads from a panel back to the content and closes nothing. While a panel is dragged, it puts
/// that back.
pub struct Panels<'a, Key, Message, R = iced_widget::Renderer> {
    content: Element<'a, Message, R>,
    places: Places<Key>,
    words: Words,
    panel: Make<'a, Key, Message, R>,
    on_event: Box<dyn Fn(PanelEvent<Key>) -> Message + 'a>,
    snap: f32,
    look: Option<look::Panels>,
}

impl<'a, Key: Clone, Message, R> Panels<'a, Key, Message, R> {
    /// `panel` gives what each of the open panels shows.
    pub fn new(
        content: impl Into<Element<'a, Message, R>>,
        places: &Places<Key>,
        words: Words,
        panel: impl Fn(&Key) -> Panel<'a, Message, R> + 'a,
        on_event: impl Fn(PanelEvent<Key>) -> Message + 'a,
    ) -> Self {
        Self {
            content: content.into(),
            places: places.clone(),
            words,
            panel: Box::new(panel),
            on_event: Box::new(on_event),
            snap: 0.0,
            look: None,
        }
    }

    /// A panel that is dragged this close to an edge of the content goes to the edge.
    #[must_use]
    pub fn snap(mut self, reach: f32) -> Self {
        self.snap = reach.max(0.0);
        self
    }

    /// Draws the panels as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Panels) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Key, Message, R> From<Panels<'a, Key, Message, R>> for Element<'a, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(panels: Panels<'a, Key, Message, R>) -> Self {
        Self::new(widget::Laid::new(panels))
    }
}

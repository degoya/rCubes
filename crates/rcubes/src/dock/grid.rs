//! A window that somebody divides into areas.

mod plan;
#[cfg(test)]
mod tests;
mod widget;

use iced_core::{Size, text::Renderer};

use super::{Areas, GridEvent};
use crate::Element;
use crate::look;
use crate::tabs::Tab;
use crate::theme::Density;

type Make<'a, Key, Out> = Box<dyn Fn(&Key) -> Out + 'a>;

/// Areas beside and above each other, with borders that move. Each has tabs with its pages, of which
/// one shows.
///
/// The program keeps the [`Areas`] and lets them [follow](Areas::follow) each [`GridEvent`]. A page
/// keeps what it is scrolled to and what is half done in it, wherever it goes and while another tab
/// covers it. A window that is too small makes the areas narrower for as long as it is small, and the
/// `Areas` do not change.
///
/// A tab is dragged to the edge of an area to divide that, and along the edge of the grid to lie there.
/// In the middle of another area both change places, or with [`tabbed`](Self::tabbed) the page becomes
/// a tab there. Escape ends a drag as if it had not been.
///
/// ```
/// use iced_widget::text;
/// use rcubes::Element;
/// use rcubes::dock::{Areas, Edge, Grid, GridEvent, To};
/// use rcubes::tabs::Tab;
///
/// struct Window {
///     areas: Areas<&'static str>,
/// }
///
/// impl Window {
///     fn new() -> Self {
///         let mut areas = Areas::new("Notes");
///         areas.put("Files", &To::Beside("Notes", Edge::Left));
///         Self { areas }
///     }
///
///     fn view(&self) -> Element<'_, GridEvent<&'static str>> {
///         let tab = |page: &&'static str| Tab::new(*page, *page);
///         Grid::new("Areas", &self.areas, tab, |page| text(*page).into(), |event| event).into()
///     }
///
///     fn update(&mut self, event: GridEvent<&'static str>) {
///         if self.areas.follow(&event) {
///             // Store `self.areas.part()`.
///         }
///     }
/// }
/// ```
pub struct Grid<'a, Key, Message, R = iced_widget::Renderer> {
    label: String,
    areas: Areas<Key>,
    tab: Make<'a, Key, Tab<'a, Key, Message, R>>,
    page: Make<'a, Key, Element<'a, Message, R>>,
    on_event: Box<dyn Fn(GridEvent<Key>) -> Message + 'a>,
    tabbed: bool,
    bare: bool,
    close: Option<String>,
    enlarge: Option<String>,
    more: Option<String>,
    least: Size,
    density: Density,
    look: look::Grid,
}

impl<'a, Key: Clone, Message, R> Grid<'a, Key, Message, R> {
    /// The label says what the tabs of all areas are for. `tab` gives the title of a page, and `page`
    /// what shows in it. Only pages in sight are asked for that.
    pub fn new(
        label: impl Into<String>,
        areas: &Areas<Key>,
        tab: impl Fn(&Key) -> Tab<'a, Key, Message, R> + 'a,
        page: impl Fn(&Key) -> Element<'a, Message, R> + 'a,
        on_event: impl Fn(GridEvent<Key>) -> Message + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            areas: areas.clone(),
            tab: Box::new(tab),
            page: Box::new(page),
            on_event: Box::new(on_event),
            tabbed: false,
            bare: false,
            close: None,
            enlarge: None,
            more: None,
            least: Size::new(160.0, 120.0),
            density: Density::default(),
            look: look::Grid::default(),
        }
    }

    /// A page that is let go in the middle of another area becomes a tab there. Without this the two
    /// areas change places, for a window whose areas have one page each.
    #[must_use]
    pub fn tabbed(mut self) -> Self {
        self.tabbed = true;
        self
    }

    /// Without tabs, for pages that have a head of their own. Only the borders are left to somebody
    /// then. The program does the rest with its [`Areas`].
    #[must_use]
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// Pages can be closed. The words explain the cross. A [fixed](Tab::fixed) tab has none.
    #[must_use]
    pub fn close(mut self, words: impl Into<String>) -> Self {
        self.close = Some(words.into());
        self
    }

    /// Each area has a button that gives it the whole grid for a while, and these are its words.
    #[must_use]
    pub fn enlarge(mut self, words: impl Into<String>) -> Self {
        self.enlarge = Some(words.into());
        self
    }

    /// Tabs without room go into a list behind them, whose button these words explain. Else they go
    /// on in a second line.
    #[must_use]
    pub fn more(mut self, words: impl Into<String>) -> Self {
        self.more = Some(words.into());
        self
    }

    /// How small an area may become, 160 by 120 without this. One without room for two of them is not
    /// divided by a drag.
    #[must_use]
    pub fn least(mut self, width: f32, height: f32) -> Self {
        self.least = Size::new(width.max(0.0), height.max(0.0));
        self
    }

    /// How high the tabs are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Draws the areas as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Grid) -> Self {
        self.look = look;
        self
    }
}

impl<'a, Key, Message, R> From<Grid<'a, Key, Message, R>> for Element<'a, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = iced_core::Font> + 'a,
{
    fn from(grid: Grid<'a, Key, Message, R>) -> Self {
        Self::new(widget::Laid::new(grid))
    }
}

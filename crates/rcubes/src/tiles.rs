//! Pictures beside and below each other, as many in a line as there is room for.
//!
//! What is chosen, the keys, the wheel and the finger are those of a [`List`], and only the lines in
//! sight are built.

use std::rc::Rc;

use iced_core::widget::Id;
use iced_core::{Font, Length, Size, Theme, text};
use iced_widget::responsive;

use crate::Element;
use crate::list::{Chosen, Event, Group, Keys, List, Restyle, Sight, Tiled};
use crate::look::{self, RowStatus, RowStyle};

type Name<'a> = Rc<dyn Fn(usize) -> String + 'a>;
type Build<'a, Of, Message, R> = Rc<dyn Fn(Of) -> Element<'a, Message, R> + 'a>;
type Tell<'a, Of, Message> = Rc<dyn Fn(Of) -> Message + 'a>;

/// Tiles of any content, of which several can be chosen. See the [module](self).
///
/// It fills the room it gets and scrolls by itself. The arrows lead in all four directions; from above a
/// shorter last line Down leads to its last tile.
pub struct Tiles<'a, Key, Message, Renderer = iced_widget::Renderer> {
    label: String,
    keys: Keys<'a, Key>,
    chosen: &'a Chosen<Key>,
    name: Name<'a>,
    tile: Build<'a, (usize, f32), Message, Renderer>,
    empty: Option<Build<'a, (), Message, Renderer>>,
    on_event: Option<Tell<'a, Event<Key>, Message>>,
    on_sight: Option<Tell<'a, Sight, Message>>,
    several: bool,
    id: Option<Id>,
    look: look::List,
    shape: look::Tiles,
    style: Option<Restyle<'a>>,
}

impl<'a, Key, Message, Renderer> Tiles<'a, Key, Message, Renderer> {
    /// The label says what the tiles are, and `name` gives the words of one. `tile` builds its content
    /// from its number and the width that it has, which is also the height of a square picture.
    pub fn new(
        label: impl Into<String>,
        keys: Keys<'a, Key>,
        chosen: &'a Chosen<Key>,
        name: impl Fn(usize) -> String + 'a,
        tile: impl Fn(usize, f32) -> Element<'a, Message, Renderer> + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            keys,
            chosen,
            name: Rc::new(name),
            tile: Rc::new(move |(at, width)| tile(at, width)),
            empty: None,
            on_event: None,
            on_sight: None,
            several: true,
            id: None,
            look: look::List::usual(crate::theme::Density::default()),
            shape: look::Tiles::default(),
            style: None,
        }
    }

    /// What is sent when somebody does something. Without it the tiles only show and scroll.
    #[must_use]
    pub fn on_event(mut self, on_event: impl Fn(Event<Key>) -> Message + 'a) -> Self {
        self.on_event = Some(Rc::new(on_event));
        self
    }

    /// As [`List::on_sight`], to load the pictures that are needed.
    #[must_use]
    pub fn on_sight(mut self, on_sight: impl Fn(Sight) -> Message + 'a) -> Self {
        self.on_sight = Some(Rc::new(on_sight));
        self
    }

    /// What stands there while there are no tiles.
    #[must_use]
    pub fn empty(mut self, content: impl Fn() -> Element<'a, Message, Renderer> + 'a) -> Self {
        self.empty = Some(Rc::new(move |()| content()));
        self
    }

    /// Only one tile can be chosen.
    #[must_use]
    pub fn single(mut self) -> Self {
        self.several = false;
        self
    }

    /// As [`List::id`].
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Looks and behaves as the program says. The height of a row has no meaning here.
    #[must_use]
    pub fn look(mut self, look: look::List) -> Self {
        self.look = look;
        self
    }

    /// How large the tiles are.
    #[must_use]
    pub fn shape(mut self, shape: look::Tiles) -> Self {
        self.shape = shape;
        self
    }

    /// As [`List::row_style`], for single tiles.
    #[must_use]
    pub fn tile_style(
        mut self,
        style: impl Fn(usize, RowStatus, RowStyle) -> RowStyle + 'a,
    ) -> Self {
        self.style = Some(Rc::new(style));
        self
    }

    fn view(&self, size: Size) -> List<'a, Key, Message, Renderer>
    where
        Message: 'a,
        Renderer: 'a,
    {
        let mut look = self.look.clone();
        look.whole_rows = false;
        let taken = 2.0 * look.padding.1 + look.bar.room();
        let (columns, width) = self.shape.fit((size.width - taken).max(1.0));
        let line = width + self.shape.more + self.shape.gap;
        // Three lines at once would be more than a page.
        look.notch.get_or_insert(line / 2.0);
        let inside = (width - 2.0 * look.sides).max(0.0);
        let (name, tile) = (Rc::clone(&self.name), Rc::clone(&self.tile));
        let mut list = List::new(
            self.label.clone(),
            self.keys.clone(),
            self.chosen,
            move |at| name(at),
            move |at| tile((at, inside)),
        );
        let lines = Group {
            start: 0,
            len: self.keys.len().div_ceil(columns),
        };
        list = list.look(look).heights(line);
        list.groups = vec![lines].into();
        list.tiles = Some(Tiled {
            columns,
            width,
            gap: self.shape.gap,
            lead: self.shape.lead,
        });
        list.steady = true;
        list.several = self.several;
        list.row_style = self.style.clone();
        if let Some(id) = &self.id {
            list = list.id(id.clone());
        }
        if let Some(on_event) = self.on_event.clone() {
            list = list.on_event(move |event| on_event(event));
        }
        if let Some(on_sight) = self.on_sight.clone() {
            list = list.on_sight(move |sight| on_sight(sight));
        }
        if let Some(empty) = self.empty.as_ref().filter(|_| self.keys.is_empty()) {
            list = list.empty(empty(()));
        }
        list
    }
}

impl<'a, Key, Message, R> From<Tiles<'a, Key, Message, R>> for Element<'a, Message, R>
where
    Key: Ord + Clone + 'static,
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(tiles: Tiles<'a, Key, Message, R>) -> Self {
        // How many stand beside each other follows from the room, known only when it is laid out.
        responsive::<Message, Theme, R>(move |size| tiles.view(size).into())
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

#[cfg(test)]
mod tests;

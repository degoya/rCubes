//! Pictures beside and below each other, as many in a line as there is room for.
//!
//! What is chosen, the keys, the wheel and the finger are those of a [`List`], and only the lines in
//! sight are built.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::widget::Id;
use iced_core::{Font, Length, Size, Theme, text};
use iced_widget::responsive;

use crate::Element;
use crate::list::{
    Chosen, Event, Group, Keys, Lines, List, Restyle, Room, Scrolled, Sight, Tiled, Top, Ways,
};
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
    on_event: Option<Tell<'a, Event<Key>, Option<Message>>>,
    groups: Rc<[Group]>,
    heading: Option<Build<'a, usize, Message, Renderer>>,
    on_sight: Option<Tell<'a, Sight, Message>>,
    on_scroll: Option<Tell<'a, Scrolled, Message>>,
    by_dots: bool,
    start: Option<f32>,
    several: bool,
    id: Option<Id>,
    look: look::List,
    shape: look::Tiles,
    style: Option<Restyle<'a>>,
    ways: Ways<'a, Message>,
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
        let all = Group {
            start: 0,
            len: keys.len(),
        };
        Self {
            label: label.into(),
            keys,
            groups: vec![all].into(),
            heading: None,
            chosen,
            name: Rc::new(name),
            tile: Rc::new(move |(at, width)| tile(at, width)),
            empty: None,
            on_event: None,
            on_sight: None,
            on_scroll: None,
            by_dots: false,
            start: None,
            several: true,
            id: None,
            look: look::List::usual(crate::theme::Density::default()),
            shape: look::Tiles::default(),
            style: None,
            ways: Ways::default(),
        }
    }

    /// What is sent when somebody does something. Without it the tiles only show and scroll.
    #[must_use]
    pub fn on_event(mut self, on_event: impl Fn(Event<Key>) -> Message + 'a) -> Self {
        self.on_event = Some(Rc::new(move |event| Some(on_event(event))));
        self
    }

    /// As [`List::on_event_maybe`]: an event may also give no message.
    #[must_use]
    pub fn on_event_maybe(mut self, on_event: impl Fn(Event<Key>) -> Option<Message> + 'a) -> Self {
        self.on_event = Some(Rc::new(on_event));
        self
    }

    /// As [`List::opens_with_keys`].
    #[must_use]
    pub fn opens_with_keys(mut self) -> Self {
        self.ways.opens_with = true;
        self
    }

    /// While this is set the tile of the cursor is the one with the keyboard, because a field above leads
    /// through them.
    pub(crate) fn led(mut self, led: Rc<Cell<bool>>) -> Self {
        self.ways.led = Some(led);
        self
    }

    /// The tiles stand in these groups, each below a heading and on lines of its own, as
    /// [`List::groups`]. The arrows go from one group into the next. A heading is as high as the look of
    /// the list says, and [`look::Tiles::lead`] has no meaning then.
    #[must_use]
    pub fn groups(
        mut self,
        groups: impl Into<Rc<[Group]>>,
        heading: impl Fn(usize) -> Element<'a, Message, Renderer> + 'a,
    ) -> Self {
        self.groups = groups.into();
        self.heading = Some(Rc::new(heading));
        self
    }

    /// As [`List::on_sight`], to load the pictures that are needed.
    #[must_use]
    pub fn on_sight(mut self, on_sight: impl Fn(Sight) -> Message + 'a) -> Self {
        self.on_sight = Some(Rc::new(on_sight));
        self
    }

    /// As [`List::on_scroll`]: how far the tiles are scrolled, and how high they are.
    #[must_use]
    pub fn on_scroll(mut self, on_scroll: impl Fn(Scrolled) -> Message + 'a) -> Self {
        self.on_scroll = Some(Rc::new(on_scroll));
        self
    }

    /// Begins so many dots down when the tiles come into the view, such as where
    /// [`on_scroll`](Self::on_scroll) saw them last. Later it says nothing, and a cursor out of sight
    /// moves nothing at the beginning.
    #[must_use]
    pub fn starts_at(mut self, dots: f32) -> Self {
        self.start = Some(dots);
        self
    }

    /// Scrolls as a scrollable of iced does. What stands at the top is not held there when tiles come or
    /// go, or when the width gives a line other ones: the place in dots stays, and it is there again after
    /// there was too little for it. An operation hears how far the tiles are moved, and of them where they
    /// would stand without that.
    #[must_use]
    pub fn like_scrollable(mut self) -> Self {
        self.by_dots = true;
        self
    }

    /// The first tile belongs to the program, as with [`List::top`]: always the first of a line.
    /// A notch of the wheel goes three lines then, unless the look says something else.
    #[must_use]
    pub fn top(mut self, tile: usize, on_top: impl Fn(usize) -> Message + 'a) -> Self {
        self.ways.top = Some(Top::new(tile, on_top));
        self
    }

    /// As [`List::on_room`].
    #[must_use]
    pub fn on_room(mut self, on_room: impl Fn(Room) -> Message + 'a) -> Self {
        self.ways.on_room = Some(Rc::new(on_room));
        self
    }

    /// As [`List::chosen_by`].
    #[must_use]
    pub fn chosen_by(mut self, is_chosen: impl Fn(usize) -> bool + 'a) -> Self {
        self.ways.is_chosen = Some(Rc::new(is_chosen));
        self
    }

    /// As [`List::keeps_choice`].
    #[must_use]
    pub fn keeps_choice(mut self) -> Self {
        self.ways.keeps_choice = true;
        self
    }

    /// As [`List::tells_beside`].
    #[must_use]
    pub fn tells_beside(mut self) -> Self {
        self.ways.tells_beside = true;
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
        let (columns, width) = fit(&look, &self.shape, size.width);
        let line = width + self.shape.more + self.shape.gap;
        if self.ways.top.is_none() {
            // Three lines at once would be more than a page.
            look.notch.get_or_insert(line / 2.0);
        }
        let inside = (width - 2.0 * look.sides).max(0.0);
        let (name, tile) = (Rc::clone(&self.name), Rc::clone(&self.tile));
        let mut list = List::new(
            self.label.clone(),
            self.keys.clone(),
            self.chosen,
            move |at| name(at),
            move |at| tile((at, inside)),
        );
        list = list.look(look).heights(line);
        // Without a group there is no heading, and what stands there without tiles has the room.
        let heading = self.heading.clone();
        if let Some(heading) = heading.filter(|_| !self.groups.is_empty()) {
            list = list.groups(Vec::new(), move |group| heading(group));
        }
        list.groups = Lines::of(&self.groups, columns).into();
        list.tiled = Some(Rc::clone(&self.groups));
        list.tiles = Some(Tiled {
            columns,
            width,
            gap: self.shape.gap,
            lead: self.shape.lead,
            across: false,
        });
        list.steady = true;
        list.ways = self.ways.clone();
        (list.by_dots, list.start) = (self.by_dots, self.start);
        list.several = self.several;
        list.row_style = self.style.clone();
        if let Some(id) = &self.id {
            list = list.id(id.clone());
        }
        if let Some(on_event) = self.on_event.clone() {
            list = list.on_event_maybe(move |event| on_event(event));
        }
        if let Some(on_sight) = self.on_sight.clone() {
            list = list.on_sight(move |sight| on_sight(sight));
        }
        if let Some(on_scroll) = self.on_scroll.clone() {
            list = list.on_scroll(move |to| on_scroll(to));
        }
        if let Some(empty) = self.empty.as_ref().filter(|_| self.keys.is_empty()) {
            list = list.empty(empty(()));
        }
        list
    }
}

/// How many tiles stand beside each other in this width, and how wide each is.
pub(crate) fn fit(look: &look::List, shape: &look::Tiles, width: f32) -> (usize, f32) {
    let taken = 2.0 * look.padding.1 + look.bar.room();
    shape.fit((width - taken).max(1.0))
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

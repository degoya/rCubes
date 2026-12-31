//! Rows that go down and on in the next column, as many columns as there is room for.
//!
//! What is chosen, the keys and the finger are those of a [`List`], and only the rows in sight are built.
//! It goes on by whole columns, and neither a row nor a column is cut off.

use std::rc::Rc;

use iced_core::widget::Id;
use iced_core::{Font, Length, Size, Theme, text};
use iced_widget::responsive;

use crate::Element;
use crate::list::{Chosen, Event, Group, Keys, List, Restyle, Room, Sight, Tiled, Top, Ways};
use crate::look::{self, RowStatus, RowStyle};
use crate::theme::Density;

type Name<'a> = Rc<dyn Fn(usize) -> String + 'a>;
type Build<'a, Of, Message, R> = Rc<dyn Fn(Of) -> Element<'a, Message, R> + 'a>;
type Tell<'a, Of, Message> = Rc<dyn Fn(Of) -> Message + 'a>;

/// Short rows in columns. See the [module](self).
///
/// It fills the room it gets and scrolls by itself. The scroll bar stands at the right and goes on by
/// columns, and so does a notch of the wheel. Right and Left lead to the columns beside, Down goes on at
/// the top of the next one.
pub struct Brief<'a, Key, Message, Renderer = iced_widget::Renderer> {
    label: String,
    keys: Keys<'a, Key>,
    chosen: &'a Chosen<Key>,
    name: Name<'a>,
    row: Build<'a, (usize, f32), Message, Renderer>,
    empty: Option<Build<'a, (), Message, Renderer>>,
    on_event: Option<Tell<'a, Event<Key>, Message>>,
    on_sight: Option<Tell<'a, Sight, Message>>,
    several: bool,
    least: f32,
    gap: f32,
    id: Option<Id>,
    look: look::List,
    style: Option<Restyle<'a>>,
    ways: Ways<'a, Message>,
}

impl<'a, Key, Message, Renderer> Brief<'a, Key, Message, Renderer> {
    /// The label says what the rows are, and `name` gives the words of one. `row` builds its content from
    /// its number and the width that it has.
    pub fn new(
        label: impl Into<String>,
        keys: Keys<'a, Key>,
        chosen: &'a Chosen<Key>,
        name: impl Fn(usize) -> String + 'a,
        row: impl Fn(usize, f32) -> Element<'a, Message, Renderer> + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            keys,
            chosen,
            name: Rc::new(name),
            row: Rc::new(move |(at, width)| row(at, width)),
            empty: None,
            on_event: None,
            on_sight: None,
            several: true,
            least: 200.0,
            gap: 4.0,
            id: None,
            look: look::List::usual(Density::default()),
            style: None,
            ways: Ways::default(),
        }
    }

    /// There are as many columns as the width holds of this one, at least one, and all share the whole
    /// width with this gap between them, which is never more than half of a column. Else 200 and 4.
    #[must_use]
    pub fn columns(mut self, least: f32, gap: f32) -> Self {
        self.least = least.max(1.0);
        self.gap = gap.max(0.0).min(self.least / 2.0);
        self
    }

    /// What is sent when somebody does something. Without it the rows only show and scroll.
    #[must_use]
    pub fn on_event(mut self, on_event: impl Fn(Event<Key>) -> Message + 'a) -> Self {
        self.on_event = Some(Rc::new(on_event));
        self
    }

    /// As [`List::on_sight`].
    #[must_use]
    pub fn on_sight(mut self, on_sight: impl Fn(Sight) -> Message + 'a) -> Self {
        self.on_sight = Some(Rc::new(on_sight));
        self
    }

    /// The first row belongs to the program, as with [`List::top`]: always the first of a column.
    #[must_use]
    pub fn top(mut self, row: usize, on_top: impl Fn(usize) -> Message + 'a) -> Self {
        self.ways.top = Some(Top::new(row, on_top));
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

    /// What stands there while there are no rows.
    #[must_use]
    pub fn empty(mut self, content: impl Fn() -> Element<'a, Message, Renderer> + 'a) -> Self {
        self.empty = Some(Rc::new(move |()| content()));
        self
    }

    /// Only one row can be chosen.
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

    /// Looks and behaves as the program says. The room round the rows has no meaning here.
    #[must_use]
    pub fn look(mut self, look: look::List) -> Self {
        self.look = look;
        self
    }

    /// As [`List::row_style`].
    #[must_use]
    pub fn row_style(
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
        let (above, beside) = look.padding;
        let width = (size.width - 2.0 * beside - look.bar.room()).max(1.0);
        let height = look.row.max(1.0);
        let rows = ((size.height - 2.0 * above) / height + 0.01) as usize;
        let rows = rows.max(1);
        let columns = ((width / self.least) as usize).max(1);
        let line = (width + self.gap) / columns as f32;
        // The last column has no gap behind it.
        look.around = (0.0, -f64::from(self.gap));
        look.notch = Some(line);
        let inside = (line - self.gap - 2.0 * look.sides).max(0.0);
        let (name, row) = (Rc::clone(&self.name), Rc::clone(&self.row));
        let mut list = List::new(
            self.label.clone(),
            self.keys.clone(),
            self.chosen,
            move |at| name(at),
            move |at| row((at, inside)),
        );
        let lines = Group {
            start: 0,
            len: self.keys.len().div_ceil(rows),
        };
        list = list.look(look).heights(line);
        list.groups = vec![lines].into();
        list.tiles = Some(Tiled {
            columns: rows,
            width: height,
            gap: self.gap,
            lead: 0.0,
            across: true,
        });
        list.steady = true;
        list.several = self.several;
        list.row_style = self.style.clone();
        list.ways = self.ways.clone();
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

impl<'a, Key, Message, R> From<Brief<'a, Key, Message, R>> for Element<'a, Message, R>
where
    Key: Ord + Clone + 'static,
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(brief: Brief<'a, Key, Message, R>) -> Self {
        // How many columns there are follows from the room, known only when it is laid out.
        responsive::<Message, Theme, R>(move |size| brief.view(size).into())
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

#[cfg(test)]
mod tests;

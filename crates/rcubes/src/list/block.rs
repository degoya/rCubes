//! A list as a program puts it together.

use std::borrow::Cow;
use std::ops::Range;
use std::rc::Rc;

use iced_core::widget::Id;
use iced_core::{Element as Any, Length, Padding, Theme};

use super::lines::Lines;
use super::plan::Plan;
use super::rename::Renamed;
use super::{
    Across, CellMode, Chosen, Drafted, Event, Group, Hand, Heights, Keys, Moves, Place, Room,
    Scrolled, Side, Sight, Swipe, Top, Ways,
};
use crate::Element;
use crate::focus::key;
use crate::look::{self, RowStatus, RowStyle};
use crate::theme::Density;
use crate::tree::Level;

/// What a single row has besides its look.
pub(crate) type Restyle<'a> = Rc<dyn Fn(usize, RowStatus, RowStyle) -> RowStyle + 'a>;
/// The number of a row or of a group, and what it looks like.
pub(crate) type Build<'a, Message, R> = Box<dyn Fn(usize) -> Any<'a, Message, Theme, R> + 'a>;

/// What an event becomes, if anything.
pub(crate) type Tell<'a, Key, Message> = Box<dyn Fn(Event<Key>) -> Option<Message> + 'a>;

/// A key with Alt is to move what is chosen: whether up, and whether as far as it goes. For a list in which
/// that is not one row further.
pub(crate) type OnStep<'a, Message> = Box<dyn Fn(bool, bool) -> Message + 'a>;

/// Several rows stand beside each other, as [tiles](crate::tiles). The plan has their lines then.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tiled {
    pub columns: usize,
    pub width: f32,
    pub gap: f32,
    /// The room above the first line.
    pub lead: f32,
    /// The lines stand beside each other, each from top to bottom, and it scrolls to the side. `width` is
    /// how high a row is then.
    pub across: bool,
}

/// The style of the row of this number.
type Paint<'a> = Rc<dyn Fn(usize, &Theme, RowStatus) -> RowStyle + 'a>;

/// The rows are pressed and not chosen, as the [sections](crate::sections) of a side bar.
pub(crate) struct Pressed<'a> {
    /// What takes the place of the choice.
    pub current: Rc<dyn Fn(usize) -> bool + 'a>,
    /// A row that acts when it is let go, that can be held to pick it up, and that another one like it can
    /// be let go on.
    pub handle: Rc<dyn Fn(usize) -> bool + 'a>,
    pub paint: Paint<'a>,
}

/// The rows stand in each other: where, and how it looks.
pub(super) type Levels<'a> = (look::Tree, Rc<dyn Fn(usize) -> Level + 'a>);

/// Rows of any content, of which several can be chosen. See the [module](super).
///
/// It fills the room it gets and scrolls by itself: do not put it into a scrollable. Tab leads to the
/// list and then to the controls in the row of the cursor.
pub struct List<'a, Key, Message, Renderer = iced_widget::Renderer> {
    pub(super) label: String,
    pub(super) who: u64,
    pub(super) id: Option<Id>,
    pub(super) keys: Keys<'a, Key>,
    pub(super) chosen: &'a Chosen<Key>,
    pub(super) name: Box<dyn Fn(usize) -> String + 'a>,
    pub(crate) row: Build<'a, Message, Renderer>,
    pub(crate) groups: Cow<'a, [Group]>,
    pub(super) heading: Option<Build<'a, Message, Renderer>>,
    pub(crate) heights: Option<Heights<'a>>,
    pub(super) empty: Option<Element<'a, Message, Renderer>>,
    pub(super) foot: Option<Element<'a, Message, Renderer>>,
    /// How high that is, once it is laid out.
    pub(super) foot_height: f32,
    pub(super) row_edge: Option<Rc<dyn Fn(usize) -> Padding + 'a>>,
    pub(crate) on_event: Option<Tell<'a, Key, Message>>,
    pub(super) on_sight: Option<Box<dyn Fn(Sight) -> Message + 'a>>,
    pub(super) on_scroll: Option<Box<dyn Fn(Scrolled) -> Message + 'a>>,
    pub(crate) tree: Option<Levels<'a>>,
    pub(crate) tiles: Option<Tiled>,
    /// The tiles of each group. The groups of the list itself have their lines.
    pub(crate) tiled: Option<Rc<[Group]>>,
    pub(crate) pressed: Option<Pressed<'a>>,
    /// What is in a row or a heading keeps so far away from the scroll bar while there is one.
    pub(crate) clear: Option<f32>,
    pub(crate) several: bool,
    /// The bar has its room also while there is nothing to scroll, so that a head stands right.
    pub(crate) steady: bool,
    /// It does not go where the cursor goes.
    pub(super) stays: bool,
    /// It scrolls as what is in a scrollable of iced, see [`Tiles::like_scrollable`](crate::tiles::Tiles::like_scrollable).
    pub(crate) by_dots: bool,
    /// Where it begins.
    pub(crate) start: Option<f32>,
    /// [`Event::LetGo`] is told by a list that only sorts, too.
    pub(super) tells_let_go: bool,
    pub(super) size: (Length, Length),
    pub(super) look: look::List,
    pub(crate) row_style: Option<Restyle<'a>>,
    pub(crate) moves: Moves<'a, Key>,
    pub(crate) on_step: Option<OnStep<'a, Message>>,
    pub(crate) cells: Option<CellMode<'a, Key, Message>>,
    pub(crate) renamed: Option<Renamed<'a, Key, Message, Renderer>>,
    /// A row that does not exist yet, whose name is being typed.
    pub(crate) draft: Option<Drafted<'a, Message, Renderer>>,
    pub(crate) slow_clicks: bool,
    /// Space is no click but [`Event::Toggle`], for rows that have a box.
    pub(crate) space_toggles: bool,
    /// It follows the cursor also when the list gets lower.
    pub(super) keeps_in_sight: bool,
    /// See [`List::shows`].
    pub(super) shows: Option<u64>,
    pub(crate) ways: Ways<'a, Message>,
    /// The columns of a table, of which some scroll to the side.
    pub(crate) across: Option<Rc<Across>>,
    /// The head of that table, whose line stands beside the columns that stay.
    pub(crate) beside: Option<look::Head>,
    /// What stands in the view now, in the order of the state's slots.
    pub(super) built: Vec<Element<'a, Message, Renderer>>,
}

impl<'a, Key, Message, Renderer> List<'a, Key, Message, Renderer> {
    /// The label says what the list holds. `name` gives the words of a row, for the letters that lead
    /// to it and for whoever cannot see it; `row` builds its content.
    pub fn new(
        label: impl Into<String>,
        keys: Keys<'a, Key>,
        chosen: &'a Chosen<Key>,
        name: impl Fn(usize) -> String + 'a,
        row: impl Fn(usize) -> Element<'a, Message, Renderer> + 'a,
    ) -> Self {
        let label = label.into();
        let all = Group {
            start: 0,
            len: keys.len(),
        };
        Self {
            who: key(&label),
            label,
            id: None,
            keys,
            chosen,
            name: Box::new(name),
            row: Box::new(row),
            groups: Cow::Owned(vec![all]),
            heading: None,
            heights: None,
            empty: None,
            foot: None,
            foot_height: 0.0,
            row_edge: None,
            on_event: None,
            on_sight: None,
            on_scroll: None,
            tree: None,
            tiles: None,
            tiled: None,
            pressed: None,
            clear: None,
            several: true,
            steady: false,
            stays: false,
            by_dots: false,
            start: None,
            tells_let_go: false,
            size: (Length::Fill, Length::Fill),
            look: look::List::usual(Density::default()),
            row_style: None,
            moves: Moves::default(),
            on_step: None,
            cells: None,
            renamed: None,
            draft: None,
            slow_clicks: false,
            space_toggles: false,
            keeps_in_sight: false,
            shows: None,
            ways: Ways::default(),
            across: None,
            beside: None,
            built: Vec::new(),
        }
    }

    /// What is sent when somebody does something. Without it the list only shows and scrolls.
    #[must_use]
    pub fn on_event(mut self, on_event: impl Fn(Event<Key>) -> Message + 'a) -> Self {
        self.on_event = Some(Box::new(move |event| Some(on_event(event))));
        self
    }

    /// As [`on_event`](Self::on_event), for a program that is not told of everything: an event without a message
    /// does nothing.
    #[must_use]
    pub fn on_event_maybe(mut self, on_event: impl Fn(Event<Key>) -> Option<Message> + 'a) -> Self {
        self.on_event = Some(Box::new(on_event));
        self
    }

    /// Tells how far the list is scrolled, first when it is there and whenever that is another place
    /// or height.
    #[must_use]
    pub fn on_scroll(mut self, on_scroll: impl Fn(Scrolled) -> Message + 'a) -> Self {
        self.on_scroll = Some(Box::new(on_scroll));
        self
    }

    /// Tells which rows are built, whenever these are others: to load the pictures that they show.
    #[must_use]
    pub fn on_sight(mut self, on_sight: impl Fn(Sight) -> Message + 'a) -> Self {
        self.on_sight = Some(Box::new(on_sight));
        self
    }

    /// The list stays where it is when the cursor of [`Chosen`](super::Chosen) goes out of sight. Else
    /// it follows. Bring a row into sight yourself then, with an operation of iced that scrolls.
    #[must_use]
    pub fn stays(mut self) -> Self {
        self.stays = true;
        self
    }

    /// The program keeps which row stands first and gives it here. The list then scrolls only by whole
    /// rows, and only tells which one is to be the first: after the wheel, the scroll bar and a finger, and
    /// when there is no longer enough below that one. It stands where the next view says. A row that is cut
    /// off stays in sight below, and at the end the last one is whole.
    ///
    /// With tiles it shows the line that the given one is in, and does not ask for its first one only
    /// because the width is another. Where the field of [`rename`](Self::rename) is out of sight, it asks for
    /// a row that shows it.
    ///
    /// It does not go where the cursor goes either: [`Room::top_to_show`] says what to give then. The wheel
    /// with Ctrl is left to the program. Nothing here looks at more rows than are in sight.
    #[must_use]
    pub fn top(mut self, row: usize, on_top: impl Fn(usize) -> Message + 'a) -> Self {
        self.ways.top = Some(Top::new(row, on_top));
        self
    }

    /// Tells how many whole rows there is room for and how wide they are, first when the list is there
    /// and whenever that is something else.
    #[must_use]
    pub fn on_room(mut self, on_room: impl Fn(Room) -> Message + 'a) -> Self {
        self.ways.on_room = Some(Rc::new(on_room));
        self
    }

    /// Whether the row of this number is chosen, asked only for rows in sight, instead of what is marked in
    /// [`Chosen`]. That still has the cursor. For a program that keeps the marks in its own way, with
    /// a million rows. What is dragged or moved by the list is still what [`Chosen`] has, and
    /// so is what [`slow_clicks`](Self::slow_clicks) look at.
    #[must_use]
    pub fn chosen_by(mut self, is_chosen: impl Fn(usize) -> bool + 'a) -> Self {
        self.ways.is_chosen = Some(Rc::new(is_chosen));
        self
    }

    /// A right click chooses nothing. It sends only [`Event::Menu`], and the program decides.
    #[must_use]
    pub fn keeps_choice(mut self) -> Self {
        self.ways.keeps_choice = true;
        self
    }

    /// A click beside the rows is told, as [`Event::Beside`].
    #[must_use]
    pub fn tells_beside(mut self) -> Self {
        self.ways.tells_beside = true;
        self
    }

    /// A double click and Enter while Ctrl or Shift is held open a row, too, and say so:
    /// [`Event::OpenWith`]. As ever the second click is told first, as [`Event::Click`]. Without it a list opens
    /// nothing then, or with [`look::List::opens_held`] does not say what is held.
    #[must_use]
    pub fn opens_with_keys(mut self) -> Self {
        self.ways.opens_with = true;
        self
    }

    /// The rows can be swiped to the left and to the right with a finger. `swipe` says what that does to a row,
    /// or `None` for a side that does nothing. While the finger goes there, a strip grows from the edge of the row
    /// and shows it. [`Event::Swiped`] is sent only when the finger is lifted far enough away; back again, up or
    /// down on the way, or with a second finger nothing happens.
    ///
    /// Nobody can swipe with a mouse or the keyboard. Offer the same in the menu of the row, which the right
    /// button and the menu key bring, or with a key of its own.
    #[must_use]
    pub fn swipes(mut self, swipe: impl Fn(usize, Side) -> Option<Swipe> + 'a) -> Self {
        self.ways.swipes = Some(Rc::new(swipe));
        self
    }

    /// A cursor that is in sight stays so when the list gets another height.
    #[must_use]
    pub fn keeps_in_sight(mut self) -> Self {
        self.keeps_in_sight = true;
        self
    }

    /// The rows stand in these groups, each below a heading. The groups follow each other and hold
    /// all rows; one without rows is folded.
    #[must_use]
    pub fn groups(
        mut self,
        groups: impl Into<Cow<'a, [Group]>>,
        heading: impl Fn(usize) -> Element<'a, Message, Renderer> + 'a,
    ) -> Self {
        self.groups = groups.into();
        self.heading = Some(Box::new(heading));
        self
    }

    /// How high the rows are, else as the density or the look has them.
    #[must_use]
    pub fn heights(mut self, heights: impl Into<Heights<'a>>) -> Self {
        self.heights = Some(heights.into());
        self
    }

    /// What stands there while there are no rows: that nothing was found, or that it is loading.
    #[must_use]
    pub fn empty(mut self, content: impl Into<Element<'a, Message, Renderer>>) -> Self {
        self.empty = Some(content.into());
        self
    }

    /// What stands below the rows and scrolls with them, as high as it is: a field for a new row, or a
    /// hint. It keeps its state while it is out of sight. What is dropped there goes behind the last row.
    ///
    /// Without rows it stands at the top, and [`empty`](Self::empty) is not shown.
    #[must_use]
    pub fn foot(mut self, content: impl Into<Element<'a, Message, Renderer>>) -> Self {
        self.foot = Some(content.into());
        self
    }

    /// How far a click stays away from the edges of single rows, by their numbers, instead of
    /// [`look::List::edge`].
    #[must_use]
    pub fn row_edge(mut self, edge: impl Fn(usize) -> Padding + 'a) -> Self {
        self.row_edge = Some(Rc::new(edge));
        self
    }

    /// A row that was dragged and goes nowhere is told as [`Event::LetGo`]: it was let go beside the list
    /// or where it stood, or Escape put it back. A list that [gives](Self::gives) tells that anyway.
    #[must_use]
    pub fn tells_let_go(mut self) -> Self {
        self.tells_let_go = true;
        self
    }

    /// The rows can be dragged to another place, with the pointer or with a finger that stays on one
    /// first, and moved with Alt and the arrows. All chosen ones go together. The program does it when
    /// it hears of [`Event::Move`]. Not for rows that are sorted by something else.
    #[must_use]
    pub fn sortable(mut self) -> Self {
        self.moves.sorts = true;
        self
    }

    /// The rows can go to other lists, which [take](Self::takes) them. The program keeps the [`Hand`]
    /// of [`Event::Take`] and gives it to all of them until it is empty again. Lists with the same label
    /// need an [id](Self::id) of their own.
    #[must_use]
    pub fn gives(mut self, hand: Option<&'a Hand>) -> Self {
        self.moves.gives = Some(hand);
        self
    }

    /// What is in the hand can be put between the rows, which is [`Event::Put`].
    #[must_use]
    pub fn takes(mut self, hand: Option<&'a Hand>) -> Self {
        self.moves.takes = hand;
        self
    }

    /// The words at the pointer while rows are dragged, from the rows and the place where they would
    /// go. For what comes from elsewhere there are no rows. Without it they are the number that the
    /// row gets, and its name.
    #[must_use]
    pub fn drag_words(mut self, words: impl Fn(&[Key], &Place<Key>) -> String + 'a) -> Self {
        self.moves.words = Some(Rc::new(words));
        self
    }

    /// Whenever the number is another one, the cursor comes into sight, also when it is where it was.
    #[must_use]
    pub(crate) fn shows(mut self, number: Option<u64>) -> Self {
        self.shows = number;
        self
    }

    /// Only one row can be chosen.
    #[must_use]
    pub fn single(mut self) -> Self {
        self.several = false;
        self
    }

    /// Names the list whatever its label says. Another list at this place begins at its top.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        let id = id.into();
        self.who = key(&id);
        self.id = Some(id);
        self
    }

    /// How wide it is, else all there is.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.size.0 = width.into();
        self
    }

    /// How high it is, else all there is. With `Shrink` as high as its rows, as far as there is room.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.size.1 = height.into();
        self
    }

    /// How high the rows are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        (self.look.row, self.look.heading) = (density.row(), density.row());
        self
    }

    /// Looks and behaves as the program says.
    #[must_use]
    pub fn look(mut self, look: look::List) -> Self {
        self.look = look;
        self
    }

    /// Changes the style of single rows, by their numbers: a flagged one on red.
    #[must_use]
    pub fn row_style(
        mut self,
        style: impl Fn(usize, RowStatus, RowStyle) -> RowStyle + 'a,
    ) -> Self {
        self.row_style = Some(Rc::new(style));
        self
    }

    pub(super) fn plan(&self) -> Plan<'_> {
        Plan {
            groups: &self.groups,
            heading: match self.heading {
                Some(_) => f64::from(self.look.heading),
                None => self.tiles.map_or(0.0, |tiles| f64::from(tiles.lead)),
            },
            rows: match &self.heights {
                Some(heights) => heights.clone(),
                None => self.look.row.into(),
            },
            foot: f64::from(self.foot_height),
            around: if self.look.whole_rows {
                (0.0, 0.0)
            } else {
                self.look.around
            },
        }
    }

    /// Whether a row is a handle, see [`Pressed`].
    pub(super) fn is_handle(&self, row: usize) -> bool {
        let pressed = self.pressed.as_ref();
        pressed.is_some_and(|pressed| (pressed.handle)(row))
    }

    /// The line that a row stands in, which is the row itself unless they are tiles.
    pub(super) fn line_of(&self, row: usize) -> usize {
        if let Some(lines) = self.lines() {
            return lines.place(row).0;
        }
        row / self.tiles.map_or(1, |tiles| tiles.columns)
    }

    /// Where tiles stand that are in groups.
    pub(super) fn lines(&self) -> Option<Lines<'_>> {
        Some(Lines {
            tiles: self.tiled.as_ref()?,
            lines: &self.groups,
            columns: self.tiles?.columns,
        })
    }

    /// The rows in a line.
    pub(super) fn rows_of(&self, line: usize) -> Range<usize> {
        if let Some(lines) = self.lines() {
            return lines.tiles_of(line);
        }
        let columns = self.tiles.map_or(1, |tiles| tiles.columns);
        line * columns..((line + 1) * columns).min(self.keys.len())
    }

    /// What is in the room of its line that a row does not take: how far it begins from the left, how
    /// wide it is if that is less than all, and what is free below it.
    pub(super) fn spot(&self, row: usize) -> (f32, Option<f32>, f32) {
        self.tiles.map_or((0.0, None, 0.0), |tiles| {
            let gap = if tiles.across { 0.0 } else { tiles.gap };
            let column = self
                .lines()
                .map_or(row % tiles.columns, |lines| lines.place(row).1);
            let left = column as f32 * (tiles.width + gap);
            (left, Some(tiles.width), tiles.gap)
        })
    }

    /// Where the ground of a row begins, from its left edge.
    pub(super) fn ground(&self, row: usize) -> f32 {
        match &self.tree {
            Some((shape, level)) if shape.inset => {
                let column = shape.column.map_or(0.0, |(left, _)| left);
                self.look.sides + column + shape.places(level(row).depth).1
            }
            _ => self.look.begins,
        }
    }
}

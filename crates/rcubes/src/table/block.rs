//! A table as a program puts it together.

use std::borrow::Cow;
use std::rc::Rc;

use iced_core::alignment::{Horizontal, Vertical};
use iced_core::widget::Id;
use iced_core::{Font, Length, Point, Theme, text};
use iced_widget::{Column as Below, Row, container, responsive};

use super::cells::{Cells, Stands};
use super::fit::{Width, Wish, fit, needed};
use super::head::{Head, Title};
use super::wide::{LEAST, Lane, Wide, who};
use crate::Element;
use crate::icon::Glyph;
use crate::list::{
    self, Across, Chosen, Group, Hand, Heights, Keys, List, Moves, Place, Rename, Restyle, Room,
    Scrolled, Side, Sight, Swipe, Top, Ways,
};
use crate::look::{self, RowStatus, RowStyle};
use crate::theme::Density;
use crate::tree::{self, Level};

/// A column: what it is called, how wide it is and what can be done with it.
#[derive(Debug, Clone, PartialEq)]
pub struct Column<Id> {
    pub(super) id: Id,
    pub(super) title: String,
    pub(super) width: Width,
    pub(super) align: Horizontal,
    pub(super) sorts: bool,
    pub(super) leaves: Option<i32>,
    pub(super) sign: Option<(Glyph, f32)>,
    pub(super) drags: bool,
    pub(super) tip: Option<String>,
}

impl<Id> Column<Id> {
    /// The id is what the program knows the column by.
    pub fn new(id: Id, title: impl Into<String>, width: Width) -> Self {
        let leaves = match width {
            Width::Fixed { .. } => Some(0),
            Width::Rest { .. } => None,
        };
        Self {
            id,
            title: title.into(),
            width,
            align: Horizontal::Left,
            sorts: true,
            leaves,
            sign: None,
            drags: true,
            tip: None,
        }
    }

    /// Its title and its cells stand at the right, as numbers do.
    #[must_use]
    pub fn right(mut self) -> Self {
        self.align = Horizontal::Right;
        self
    }

    /// The table cannot be sorted by it.
    #[must_use]
    pub fn unsorted(mut self) -> Self {
        self.sorts = false;
        self
    }

    /// Nobody can drag its width or change it with a key. It still gives way in a narrow window.
    #[must_use]
    pub fn fixed_width(mut self) -> Self {
        self.drags = false;
        self
    }

    /// Words over the title while the pointer rests there: why the column is empty.
    #[must_use]
    pub fn tip(mut self, words: impl Into<String>) -> Self {
        self.tip = Some(words.into());
        self
    }

    /// Where the window is too narrow for all columns, the one with the lowest number goes first, of
    /// equal ones the last. A fixed one has 0. `None` always stays, as one that takes the rest.
    #[must_use]
    pub fn leaves(mut self, order: impl Into<Option<i32>>) -> Self {
        self.leaves = order.into();
        self
    }

    /// A sign so large in place of the title, which is then its hint. For a narrow column.
    #[must_use]
    pub fn sign(mut self, sign: impl Into<Glyph>, size: f32) -> Self {
        self.sign = Some((sign.into(), size));
        self
    }
}

/// What somebody wants of the columns.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Event<Id> {
    /// Sort by this one. When the table is sorted by it already, the other way round.
    Sort(Id),
    /// It gets this width, while it is dragged again and again. `None` is its usual one.
    Width(Id, Option<f32>),
    /// Its width was dragged and is let go now: the time to keep it. Only with
    /// [`Table::tells_more`].
    Held(Id),
    /// It goes to the place before the other one, or to the end.
    Move {
        /// The column.
        id: Id,
        /// The one after it then.
        before: Option<Id>,
    },
    /// A right click on a title or the menu key. The place for a menu with all columns, to show and to
    /// hide them.
    Menu {
        /// The column.
        id: Id,
        /// Where the menu belongs, in the window.
        at: Point,
    },
    /// A right click in the head where no title is. Only with [`Table::tells_more`].
    Beside {
        /// Where the menu belongs, in the window.
        at: Point,
    },
}

type Name<'a> = Rc<dyn Fn(usize) -> String + 'a>;
type Cell<'a, Id, Message, R> = Rc<dyn Fn(usize, &Id) -> Element<'a, Message, R> + 'a>;
type Tell<'a, Event, Message> = Rc<dyn Fn(Event) -> Message + 'a>;
type Part<'a, Of, Message, R> = Rc<dyn Fn(Of) -> Element<'a, Message, R> + 'a>;

/// The room before and behind the cells, and what puts them into it.
type Around<'a, Message, R> = (
    f32,
    f32,
    Rc<dyn Fn(usize, Element<'a, Message, R>) -> Element<'a, Message, R> + 'a>,
);
type Widths<'a, Of> = Rc<dyn Fn(f32) -> Vec<(Of, f32)> + 'a>;
/// Gives the rows the field for a name. It gets the number of the column, where that begins in a row, and how
/// wide it is, if the table shows it.
type Renames<'a, Key, Message, R> = Rc<
    dyn Fn(
            List<'a, Key, Message, R>,
            Option<(usize, f32, f32)>,
            &Named<Key>,
        ) -> List<'a, Key, Message, R>
        + 'a,
>;
/// How far behind the arrow of a tree the first cell of a row begins.
pub(super) type Named<'a, Key> = dyn Fn(&Key) -> Option<f32> + 'a;
type Groups<'a, Message, R> = (Cow<'a, [Group]>, Part<'a, usize, Message, R>);

/// Rows with columns below a head. See the [module](super).
///
/// All that a [`List`] does with its rows, it does, too.
pub struct Table<'a, Key, Of, Message, Renderer = iced_widget::Renderer> {
    label: String,
    id: Option<Id>,
    keys: Keys<'a, Key>,
    chosen: &'a Chosen<Key>,
    columns: Vec<Column<Of>>,
    name: Name<'a>,
    cell: Cell<'a, Of, Message, Renderer>,
    sorted: Option<(Of, bool)>,
    on_event: Option<Tell<'a, list::Event<Key>, Option<Message>>>,
    on_sight: Option<Tell<'a, Sight, Message>>,
    on_columns: Option<Tell<'a, Event<Of>, Message>>,
    on_scroll: Option<Tell<'a, Scrolled, Message>>,
    stays: bool,
    tells_more: bool,
    fixed_order: bool,
    ways: Ways<'a, Message>,
    groups: Option<Groups<'a, Message, Renderer>>,
    heights: Option<Heights<'a>>,
    empty: Option<Part<'a, (), Message, Renderer>>,
    several: bool,
    look: look::List,
    head: look::Head,
    row_style: Option<Restyle<'a>>,
    moves: Moves<'a, Key>,
    around: Option<Around<'a, Message, Renderer>>,
    widths: Option<Widths<'a, Of>>,
    rename: Option<(Of, Renames<'a, Key, Message, Renderer>, Key)>,
    slow_clicks: bool,
    cells: Option<Cells<'a, Key, Of, Message, Renderer>>,
    level: Option<Rc<dyn Fn(usize) -> Level + 'a>>,
    sign: Option<Part<'a, usize, Message, Renderer>>,
    shape: look::Tree,
    /// So many columns stay while the others scroll.
    wide: Option<usize>,
}

impl<'a, Key, Of, Message, Renderer> Table<'a, Key, Of, Message, Renderer>
where
    Key: Ord + Clone + 'static,
    Of: Clone + PartialEq + 'static,
    Message: 'a,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    /// The label says what the table holds. `name` gives the words of a row, for the letters that lead
    /// to it and for whoever cannot see it; `cell` builds what a row has in a column.
    pub fn new(
        label: impl Into<String>,
        keys: Keys<'a, Key>,
        chosen: &'a Chosen<Key>,
        columns: Vec<Column<Of>>,
        name: impl Fn(usize) -> String + 'a,
        cell: impl Fn(usize, &Of) -> Element<'a, Message, Renderer> + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            id: None,
            keys,
            chosen,
            columns,
            name: Rc::new(name),
            cell: Rc::new(cell),
            sorted: None,
            on_event: None,
            on_sight: None,
            on_columns: None,
            on_scroll: None,
            stays: false,
            tells_more: false,
            fixed_order: false,
            ways: Ways::default(),
            groups: None,
            heights: None,
            empty: None,
            several: true,
            look: look::List::usual(Density::default()),
            head: look::Head::usual(Density::default()),
            row_style: None,
            moves: Moves::default(),
            around: None,
            widths: None,
            rename: None,
            slow_clicks: false,
            cells: None,
            level: None,
            sign: None,
            shape: look::Tree::default(),
            wide: None,
        }
    }

    /// The column that the rows are sorted by, and whether from small to large.
    #[must_use]
    pub fn sorted(mut self, by: Of, ascending: bool) -> Self {
        self.sorted = Some((by, ascending));
        self
    }

    /// What is sent when somebody does something with the rows, as with [`List::on_event`].
    #[must_use]
    pub fn on_event(mut self, on_event: impl Fn(list::Event<Key>) -> Message + 'a) -> Self {
        self.on_event = Some(Rc::new(move |event| Some(on_event(event))));
        self
    }

    /// As [`List::on_event_maybe`]: an event may also give no message.
    #[must_use]
    pub fn on_event_maybe(
        mut self,
        on_event: impl Fn(list::Event<Key>) -> Option<Message> + 'a,
    ) -> Self {
        self.on_event = Some(Rc::new(on_event));
        self
    }

    /// As [`List::opens_with_keys`]. Not when single [cells](Self::cells) are chosen.
    #[must_use]
    pub fn opens_with_keys(mut self) -> Self {
        self.ways.opens_with = true;
        self
    }

    /// As [`List::swipes`].
    #[must_use]
    pub fn swipes(mut self, swipe: impl Fn(usize, Side) -> Option<Swipe> + 'a) -> Self {
        self.ways.swipes = Some(Rc::new(swipe));
        self
    }

    /// Tells which rows are built, as with [`List::on_sight`]: to load the pictures that they show.
    ///
    /// It speaks up when other keys are in sight. Where the keys are only the numbers of the rows, they
    /// are the same after sorting, though other things stand there: then the program asks again itself.
    #[must_use]
    pub fn on_sight(mut self, on_sight: impl Fn(Sight) -> Message + 'a) -> Self {
        self.on_sight = Some(Rc::new(on_sight));
        self
    }

    /// The first row belongs to the program, as with [`List::top`].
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

    /// As [`List::on_scroll`].
    #[must_use]
    pub fn on_scroll(mut self, on_scroll: impl Fn(Scrolled) -> Message + 'a) -> Self {
        self.on_scroll = Some(Rc::new(on_scroll));
        self
    }

    /// As [`List::stays`].
    #[must_use]
    pub fn stays(mut self) -> Self {
        self.stays = true;
        self
    }

    /// The columns keep their order: a title that is dragged goes nowhere, and one that is let go where it
    /// was pressed sorts, however far the pointer went meanwhile.
    #[must_use]
    pub fn fixed_order(mut self) -> Self {
        self.fixed_order = true;
        self
    }

    /// The head tells also when a width is let go, [`Event::Held`], and of a right click beside the
    /// titles, [`Event::Beside`].
    #[must_use]
    pub fn tells_more(mut self) -> Self {
        self.tells_more = true;
        self
    }

    /// What is sent when somebody does something with the columns. Without it the head only shows.
    #[must_use]
    pub fn on_columns(mut self, on_columns: impl Fn(Event<Of>) -> Message + 'a) -> Self {
        self.on_columns = Some(Rc::new(on_columns));
        self
    }

    /// The rows stand in groups, as with [`List::groups`].
    #[must_use]
    pub fn groups(
        mut self,
        groups: impl Into<Cow<'a, [Group]>>,
        heading: impl Fn(usize) -> Element<'a, Message, Renderer> + 'a,
    ) -> Self {
        self.groups = Some((groups.into(), Rc::new(heading)));
        self
    }

    /// How high the rows are, else as the density or the look has them.
    #[must_use]
    pub fn heights(mut self, heights: impl Into<Heights<'a>>) -> Self {
        self.heights = Some(heights.into());
        self
    }

    /// What stands there while there are no rows.
    #[must_use]
    pub fn empty(mut self, content: impl Fn() -> Element<'a, Message, Renderer> + 'a) -> Self {
        self.empty = Some(Rc::new(move |()| content()));
        self
    }

    /// The rows can go to another place, as with [`List::sortable`].
    #[must_use]
    pub fn sortable(mut self) -> Self {
        self.moves.sorts = true;
        self
    }

    /// The rows can go to other lists, as with [`List::gives`].
    #[must_use]
    pub fn gives(mut self, hand: Option<&'a Hand>) -> Self {
        self.moves.gives = Some(hand);
        self
    }

    /// What is in the hand can be put between the rows, as with [`List::takes`].
    #[must_use]
    pub fn takes(mut self, hand: Option<&'a Hand>) -> Self {
        self.moves.takes = hand;
        self
    }

    /// The words at the pointer while rows are dragged, as with [`List::drag_words`].
    #[must_use]
    pub fn drag_words(mut self, words: impl Fn(&[Key], &Place<Key>) -> String + 'a) -> Self {
        self.moves.words = Some(Rc::new(words));
        self
    }

    /// Only one row can be chosen.
    #[must_use]
    pub fn single(mut self) -> Self {
        self.several = false;
        self
    }

    /// Names the rows whatever the label says, as with [`List::id`].
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How high the rows and the head are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        (self.look.row, self.look.heading) = (density.row(), density.row());
        self.head.height = density.row();
        self
    }

    /// The rows look and behave as the program says.
    #[must_use]
    pub fn look(mut self, look: look::List) -> Self {
        self.look = look;
        self
    }

    /// The head looks as the program says.
    #[must_use]
    pub fn head(mut self, look: look::Head) -> Self {
        self.head = look;
        self
    }

    /// As [`List::row_style`].
    #[must_use]
    pub fn row_style(
        mut self,
        style: impl Fn(usize, RowStatus, RowStyle) -> RowStyle + 'a,
    ) -> Self {
        self.row_style = Some(Rc::new(style));
        self
    }

    /// Puts the cells of a row into something: a mark before them, a line of text below them, buttons
    /// over them. `before` and `behind` say how much of the width that takes, so that the head stands
    /// above the cells.
    #[must_use]
    pub fn around(
        mut self,
        (before, behind): (f32, f32),
        row: impl Fn(usize, Element<'a, Message, Renderer>) -> Element<'a, Message, Renderer> + 'a,
    ) -> Self {
        self.around = Some((before, behind, Rc::new(row)));
        self
    }

    /// Another rule for the widths than that of [`Width`]: from the room for all columns with their
    /// gaps, which ones are shown, in which order, and how wide. The [`Width`] of a column still says
    /// from where and how far it is dragged.
    #[must_use]
    pub fn widths(mut self, widths: impl Fn(f32) -> Vec<(Of, f32)> + 'a) -> Self {
        self.widths = Some(Rc::new(widths));
        self
    }

    /// A field in this column of one row, to give the row another name, as with [`List::rename`]. When the
    /// column has no room in the table, the field takes the whole row.
    #[must_use]
    pub fn rename(mut self, column: Of, rename: Option<Rename<'a, Key, Message>>) -> Self
    where
        Message: Clone,
    {
        self.rename = rename.map(|rename| {
            let key = rename.key().clone();
            let renames =
                move |list: List<'a, Key, Message, Renderer>, place, named: &Named<Key>| {
                    list.rename(Some(match place {
                        Some((0, left, width)) => {
                            let sign = named(rename.key()).unwrap_or(0.0);
                            rename.clone().inside(left + sign, width - sign)
                        }
                        Some((_, left, width)) => rename.clone().inside(left, width),
                        None => rename.clone(),
                    }))
                };
            let renames: Renames<'a, Key, Message, Renderer> = Rc::new(renames);
            (column, renames, key)
        });
        self
    }

    /// Two slow clicks on a row send [`list::Event::Rename`], as with [`List::slow_clicks`].
    #[must_use]
    pub fn slow_clicks(mut self) -> Self {
        self.slow_clicks = true;
        self
    }

    /// The cells are chosen one by one, and not whole rows, and can be edited. The table takes
    /// [`CellChoice::rows`](super::CellChoice::rows) for what is chosen, and of the [`list::Event`]s it sends only
    /// `Menu` and `Fold`. Rows are not dragged then, since the pointer chooses several cells.
    #[must_use]
    pub fn cells(mut self, cells: Cells<'a, Key, Of, Message, Renderer>) -> Self {
        self.cells = Some(cells);
        self
    }

    /// The rows stand in each other, as in a [`Tree`](tree::Tree), and the first column that is shown has
    /// the arrows. The program gives the rows that are to be seen, which
    /// [`open_rows`](tree::open_rows) finds, and opens and closes them when it hears of
    /// [`list::Event::Turn`].
    ///
    /// When whole rows are chosen, Right and Left open and close them. When cells are, they do that in the
    /// first column, and lead from cell to cell elsewhere.
    #[must_use]
    pub fn tree(mut self, level: impl Fn(usize) -> Level + 'a) -> Self {
        self.level = Some(Rc::new(level));
        self
    }

    /// Another sign than the arrow, as with [`Tree::sign`](tree::Tree::sign).
    #[must_use]
    pub fn sign(mut self, sign: impl Fn(usize) -> Element<'a, Message, Renderer> + 'a) -> Self {
        self.sign = Some(Rc::new(sign));
        self
    }

    /// Where the signs stand in their column, as with [`Tree::shape`](tree::Tree::shape).
    #[must_use]
    pub fn shape(mut self, shape: look::Tree) -> Self {
        self.shape = shape;
        self
    }

    /// No column gives way or is left out in a narrow table. Where they have no room beside each other, so many
    /// of the first ones stay, and the others scroll to the side: with a bar below the rows, the wheel with
    /// Shift or a touchpad, a finger, and with Left and Right, with Ctrl as far as they go. In a
    /// [tree](Self::tree) these open and close the rows, so there it is Shift with them, and at least the first
    /// column stays.
    ///
    /// The title and the [cell](Self::cells) that the keyboard is on, and the field of an edit, come into sight
    /// by themselves. Where the table has room for all columns nothing scrolls, and it stands there as ever. In
    /// one that is hardly wider than the columns that are to stay, fewer of them do.
    ///
    /// A finger that goes sideways moves the columns then, and [swipes](Self::swipes) nothing.
    #[must_use]
    pub fn wide(mut self, stays: usize) -> Self {
        self.wide = Some(stays);
        self
    }

    /// The columns that have room in a table so wide, with their widths.
    fn shown(&self, width: f32) -> Vec<(Column<Of>, f32)> {
        let sorted = self.sorted.as_ref().map(|(by, _)| by);
        let wishes = self.columns.iter().map(|column| Wish {
            width: column.width,
            // Else nobody could see any more why the rows stand as they do.
            leaves: match column.leaves {
                _ if self.wide.is_some() => None,
                Some(_) if sorted == Some(&column.id) => Some(i32::MAX),
                leaves => leaves,
            },
        });
        let wishes: Vec<_> = wishes.collect();
        let room = self.room(width);
        if let Some(widths) = &self.widths {
            let own = widths(room.max(0.0)).into_iter();
            let own = own.filter_map(|(id, width)| {
                let column = self.columns.iter().find(|column| column.id == id)?;
                Some((column.clone(), width))
            });
            return own.collect();
        }
        let room = if self.wide.is_some() {
            room.max(needed(&wishes, self.head.gap))
        } else {
            room
        };
        let shown = fit(&wishes, room, self.head.gap).into_iter();
        let shown = shown.map(|(at, width)| (self.columns[at].clone(), width));
        shown.collect()
    }

    /// The room for the columns in a table so wide.
    fn room(&self, width: f32) -> f32 {
        let look = &self.look;
        let mut taken = 2.0 * (look.padding.1 + look.sides) + look.bar.room();
        if let Some((before, behind, _)) = &self.around {
            taken += before + behind;
        }
        width - taken
    }

    /// Which columns stay and how far the others go, in a table so wide. The first column of a tree gets
    /// narrower where it leaves no room for others.
    fn across(&self, shown: &mut [(Column<Of>, f32)], width: f32) -> Option<Rc<Across>> {
        let (mut stays, gap, room) = (self.wide?.min(shown.len()), self.head.gap, self.room(width));
        let before = self.around.as_ref().map_or(0.0, |(before, ..)| *before);
        let is_tree = self.level.is_some();
        stays = stays.max(usize::from(is_tree && !shown.is_empty()));
        let wide = |shown: &[(Column<Of>, f32)]| -> f32 {
            shown.iter().map(|(_, width)| width + gap).sum()
        };
        if wide(shown) - gap > room + 0.5 {
            while stays > usize::from(is_tree) && room - wide(&shown[..stays]) < LEAST {
                stays -= 1;
            }
            // The others may need less than that.
            let others = wide(shown.get(1..).unwrap_or_default()).min(gap + LEAST);
            if let Some((_, first)) = shown.first_mut().filter(|_| is_tree && stays == 1) {
                *first = first.min((room - others).max(24.0));
            }
        }
        let mut from = before;
        let places = shown.iter().map(|(_, width)| {
            let left = from;
            from += width + gap;
            (left, *width)
        });
        let places = places.collect();
        Some(Rc::new(Across::new(places, stays, gap, before + room)))
    }

    /// The cell that has to be in sight.
    fn shows(&self, columns: &[(Of, Horizontal, f32)]) -> Option<(Key, Of, usize)> {
        let cell = self.cells.as_ref().and_then(Cells::shows);
        let named = || {
            let (of, _, key) = self.rename.as_ref()?;
            Some((key.clone(), of.clone()))
        };
        let (key, of) = cell.or_else(named)?;
        let at = columns.iter().position(|(id, ..)| *id == of)?;
        Some((key, of, at))
    }

    /// Whether somebody types in a cell.
    fn is_edited(&self) -> bool {
        self.cells.as_ref().is_some_and(Cells::is_edited)
    }

    fn view(&self, width: f32) -> Element<'a, Message, Renderer> {
        let mut shown = self.shown(width);
        let across = self.across(&mut shown, width);
        let titles = shown.iter().map(|(column, width)| Title {
            sorted: (self.sorted.as_ref())
                .filter(|(by, _)| *by == column.id)
                .map(|(_, ascending)| *ascending),
            column: column.clone(),
            width: *width,
        });
        let before = self.around.as_ref().map_or(0.0, |(before, ..)| *before);
        let left = self.look.padding.1 + self.look.sides + before;
        let titles = titles.collect();
        let mut from = before;
        let stands = shown.iter().map(|(column, width)| {
            let left = from;
            from += width + self.head.gap;
            (column.id.clone(), column.title.clone(), left, *width)
        });
        let stands: Stands<Of> = stands.collect();
        let mut head = Head::new(titles, left, self.head.clone(), self.on_columns.clone());
        (head.tells_more, head.fixed_order) = (self.tells_more, self.fixed_order);
        (head.across, head.across_left) = (across.clone(), left - before);

        let (cell, gap) = (Rc::clone(&self.cell), self.head.gap);
        let around = self.around.clone();
        let columns: Vec<_> = shown
            .into_iter()
            .map(|(column, width)| (column.id, column.align, width))
            .collect();
        let tree = self
            .level
            .clone()
            .zip(columns.first())
            .map(|(level, first)| {
                let mut shape = self.shape;
                shape.column = Some((before, first.2));
                (shape, level)
            });
        // Where a field in the first column begins, behind the arrow.
        let named = {
            let (tree, keys) = (tree.clone(), self.keys.clone());
            move |key: &Key| {
                let (shape, level) = tree.as_ref()?;
                let (_, width) = shape.column?;
                Some(shape.name(level(keys.find(key)?).depth, width))
            }
        };
        let shows = self.shows(&columns);
        let rename = self.rename.as_ref().map(|(of, rename, _)| {
            let at = columns.iter().position(|(id, ..)| id == of);
            let place = at.map(|at| {
                let left = columns[..at].iter().map(|(.., width)| width + gap);
                (at, before + left.sum::<f32>(), columns[at].2)
            });
            (Rc::clone(rename), place)
        });
        let (nested, sign) = (tree.clone(), self.sign.clone());
        let lane = across.clone().map(|across| {
            let widths: Rc<[f32]> = columns.iter().map(|(.., width)| *width).collect();
            (across, widths)
        });
        let row = move |at: usize| -> Element<'a, Message, Renderer> {
            let mut nested = nested.as_ref();
            let cells = columns.iter().map(|(id, align, width)| {
                let mut content = cell(at, id);
                if let Some((shape, level)) = nested.take() {
                    let sign = sign.as_ref().map(|sign| sign(at));
                    content = tree::behind(*shape, level(at), sign, content).into();
                }
                container(content)
                    .width(*width)
                    .height(Length::Fill)
                    .align_x(*align)
                    .align_y(Vertical::Center)
                    // Whatever is in it, it never runs below the next column.
                    .clip(true)
                    .into()
            });
            let cells: Vec<Element<'a, Message, Renderer>> = cells.collect();
            let cells = match &lane {
                Some((across, widths)) => Lane {
                    cells,
                    widths: Rc::clone(widths),
                    gap,
                    across: Rc::clone(across),
                    before,
                }
                .into(),
                None => Row::with_children(cells).spacing(gap).into(),
            };
            match &around {
                Some((_, _, around)) => around(at, cells),
                None => cells,
            }
        };
        let name = Rc::clone(&self.name);
        let name = move |at: usize| name(at);
        let keys = self.keys.clone();
        let mut list = List::new(self.label.clone(), keys, self.chosen, name, row);
        list = list.look(self.look.clone());
        list.steady = true;
        list.several = self.several;
        list.heights = self.heights.clone();
        list.row_style = self.row_style.clone();
        list.moves = self.moves.clone();
        list.slow_clicks = self.slow_clicks;
        list.ways = self.ways.clone();
        if self.stays {
            list = list.stays();
        }
        if let Some(on_scroll) = self.on_scroll.clone() {
            list = list.on_scroll(move |to| on_scroll(to));
        }
        if let Some((rename, place)) = rename {
            list = rename(list, place, &named);
        }
        if let Some(cells) = self.cells.clone() {
            let (mode, edit) = cells.mode(self.keys.clone(), stands, gap, &named, across.clone());
            list.cells = Some(mode);
            list.renamed = edit;
            list.moves = Moves::default();
        }
        list.tree = tree;
        list.across = across.clone();
        list.beside = across.is_some().then(|| self.head.clone());
        if let Some(id) = &self.id {
            list = list.id(id.clone());
        }
        if let Some(on_event) = self.on_event.clone() {
            list = list.on_event_maybe(move |event| on_event(event));
        }
        if let Some(on_sight) = self.on_sight.clone() {
            list = list.on_sight(move |sight| on_sight(sight));
        }
        if let Some((groups, heading)) = self.groups.clone() {
            list = list.groups(groups, move |at| heading(at));
        }
        if let Some(empty) = self.empty.as_ref().filter(|_| self.keys.is_empty()) {
            list = list.empty(empty(()));
        }
        let parts: [Element<'a, Message, Renderer>; 2] = [head.into(), list.into()];
        let content = Below::with_children(parts).into();
        let Some(across) = across else {
            return content;
        };
        let wide = Wide {
            who: who(self.id.as_ref(), &self.label),
            content,
            across,
            left: left - before,
            typed: shows.is_some() && (self.rename.is_some() || self.is_edited()),
            shows,
            look: self.look.clone(),
            head: self.head.clone(),
        };
        wide.into()
    }
}

impl<'a, Key, Of, Message, R> From<Table<'a, Key, Of, Message, R>> for Element<'a, Message, R>
where
    Key: Ord + Clone + 'static,
    Of: Clone + PartialEq + 'static,
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(table: Table<'a, Key, Of, Message, R>) -> Self {
        // The widths follow from the room, which is known only when it is laid out.
        responsive::<Message, Theme, R>(move |size| table.view(size.width)).into()
    }
}

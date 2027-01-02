//! The columns as a program puts them together.

use std::hash::Hash;
use std::rc::Rc;

use iced_core::keyboard::{Key as Pressed, Modifiers, key::Named};
use iced_core::widget::Id;
use iced_core::{Alignment, Background, Border, Color, Font, Length, Padding, Theme, text};
use iced_widget::scrollable::{Direction, Scrollbar};
use iced_widget::{Column as Below, Row, Text, container, responsive, scrollable, space as gap};

use super::desk::{ByName, Desk};
use super::{Did, Event, Move, State};
use crate::Element;
use crate::access::{self, Info};
use crate::float::Tooltip;
use crate::focus::key;
use crate::guide::{Guide, part};
use crate::icon::{Icon, icon};
use crate::input::icon_button;
use crate::list::{Hand, Heights, Keys, List, Place, goal};
use crate::look::{self, RowStatus, RowStyle};
use crate::notice::told;
use crate::text::{muted, shortened};
use crate::theme::{Colors, Density, RADIUS, RADIUS_LARGE, Role, space};

/// How wide a folded column is.
const FOLDED: f32 = 140.0;
/// Below the columns, for the bar that goes to the side.
const BAR: f32 = 14.0;
/// Between two columns.
const GAP: f32 = space::MEDIUM;

/// The words of a [`Kanban`], in the language of the program.
#[derive(Debug, Clone)]
pub struct Words {
    /// The button that folds a column, and the one that opens it.
    pub fold: [String; 2],
    /// Said of a column with more cards than its limit.
    pub over: String,
    /// In a column without cards.
    pub empty: String,
}

type Build<'a, Message, R> = Rc<dyn Fn() -> Element<'a, Message, R> + 'a>;

/// A column of a [`Kanban`].
pub struct Lane<'a, Column, Card, Message, Renderer = iced_widget::Renderer> {
    key: Column,
    title: String,
    cards: Keys<'a, Card>,
    limit: Option<usize>,
    /// Whether its cards show. Without it the column cannot be folded.
    open: Option<bool>,
    heights: Option<Heights<'a>>,
    beside: Option<Build<'a, Message, Renderer>>,
    foot: Option<Build<'a, Message, Renderer>>,
}

impl<'a, Column, Card, Message, Renderer> Lane<'a, Column, Card, Message, Renderer> {
    /// The program knows it by its key. `cards` are those that are to be seen, in their order.
    pub fn new(key: Column, title: impl Into<String>, cards: Keys<'a, Card>) -> Self {
        Self {
            key,
            title: title.into(),
            cards,
            limit: None,
            open: None,
            heights: None,
            beside: None,
            foot: None,
        }
    }

    /// So many cards are meant to be in it at most. It only shows: `3 / 5`, and a sign when there are more. To
    /// refuse one, see [`Kanban::may`].
    #[must_use]
    pub fn limit(mut self, limit: Option<usize>) -> Self {
        self.limit = limit;
        self
    }

    /// It can be folded, and whether it is open now. Folded it shows its head alone, and still takes cards from the
    /// pointer. The keyboard goes past it.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// How high its cards are, else as [`Kanban::card_height`] says.
    #[must_use]
    pub fn heights(mut self, heights: impl Into<Heights<'a>>) -> Self {
        self.heights = Some(heights.into());
        self
    }

    /// What stands at the end of its head, such as a button for a new card.
    #[must_use]
    pub fn beside(mut self, build: impl Fn() -> Element<'a, Message, Renderer> + 'a) -> Self {
        self.beside = Some(Rc::new(build));
        self
    }

    /// What stands below its cards and scrolls with them.
    #[must_use]
    pub fn foot(mut self, build: impl Fn() -> Element<'a, Message, Renderer> + 'a) -> Self {
        self.foot = Some(Rc::new(build));
        self
    }

    fn is_open(&self) -> bool {
        self.open != Some(false)
    }
}

type Say<'a, Column, Card, Message> = Rc<dyn Fn(Event<Column, Card>) -> Message + 'a>;
/// Builds what is on a card.
type Face<'a, Card, Message, R> = Rc<dyn Fn(&Card) -> Element<'a, Message, R> + 'a>;
type May<'a, Column, Card> = Rc<dyn Fn(&Card, &Column) -> bool + 'a>;

/// Cards in columns, moved with the mouse, a finger or the keyboard. See the [module](super).
///
/// It fills the room it gets. Columns without room are scrolled to.
pub struct Kanban<'a, Column, Card, Message, Renderer = iced_widget::Renderer> {
    label: String,
    who: u64,
    words: Words,
    lanes: Vec<Lane<'a, Column, Card, Message, Renderer>>,
    state: &'a State<Column, Card>,
    name: Rc<dyn Fn(&Card) -> String + 'a>,
    card: Face<'a, Card, Message, Renderer>,
    say: Say<'a, Column, Card, Message>,
    may: May<'a, Column, Card>,
    height: f32,
    least: f32,
    look: Option<look::List>,
}

impl<'a, Column, Card, Message, Renderer> Kanban<'a, Column, Card, Message, Renderer> {
    /// The label says what it is. `name` gives the words of a card, for the letters that lead to it, for the
    /// pointer that drags it and for whoever cannot see it; `card` builds what is on it.
    pub fn new(
        label: impl Into<String>,
        words: Words,
        lanes: impl IntoIterator<Item = Lane<'a, Column, Card, Message, Renderer>>,
        state: &'a State<Column, Card>,
        name: impl Fn(&Card) -> String + 'a,
        card: impl Fn(&Card) -> Element<'a, Message, Renderer> + 'a,
        on_event: impl Fn(Event<Column, Card>) -> Message + 'a,
    ) -> Self {
        let label = label.into();
        Self {
            who: key(&label),
            label,
            words,
            lanes: lanes.into_iter().collect(),
            state,
            name: Rc::new(name),
            card: Rc::new(card),
            say: Rc::new(on_event),
            may: Rc::new(|_, _| true),
            height: 64.0,
            least: 240.0,
            look: None,
        }
    }

    /// Whether this card may go to this other column. One that takes it not shows no place for it, and the
    /// keyboard goes past it. Within its column a card can always be moved.
    #[must_use]
    pub fn may(mut self, may: impl Fn(&Card, &Column) -> bool + 'a) -> Self {
        self.may = Rc::new(may);
        self
    }

    /// How high a card is, with the 8 between it and the next one. Without this it is 64, for two lines.
    #[must_use]
    pub fn card_height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The least width of a column, else 240. With more room they share it. In a window that is narrower a column is
    /// as wide as the window.
    #[must_use]
    pub fn lane_width(mut self, least: f32) -> Self {
        self.least = least.max(1.0);
        self
    }

    /// The cards look and behave as the program says, instead of [`card_height`](Self::card_height).
    #[must_use]
    pub fn look(mut self, look: look::List) -> Self {
        self.look = Some(look);
        self
    }

    /// Names it whatever its label says, for two with the same label in one window.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.who = key(id.into());
        self
    }
}

/// A card: a ground of its own with an edge.
fn card(theme: &Theme, status: RowStatus) -> RowStyle {
    let colors = Colors::of(theme);
    let ground = if status.chosen {
        Role::Selection
    } else {
        Role::Background
    };
    let has_keys = status.cursor && status.focused;
    let edge = if has_keys {
        colors.get(Role::Text)
    } else if status.chosen || status.hovered {
        colors.get(Role::Accent)
    } else {
        colors.field_border()
    };
    RowStyle {
        ground: Some(Background::Color(colors.get(ground).into())),
        text: Some(colors.get(Role::Text).into()),
        border: Border::default()
            .rounded(RADIUS)
            .width(if has_keys { 2.0 } else { 1.0 })
            .color(Color::from(edge)),
        pill: status.chosen.then(|| colors.accent_text().into()),
    }
}

fn cards_look(height: f32) -> look::List {
    let line = look::Line {
        above: 0.0,
        height: 0.0,
        below: space::SMALL,
    };
    look::List::new(card)
        .row(height, space::MEDIUM)
        .line(line, |_| Color::TRANSPARENT)
        .drag(look::Drag::default().line_alone())
}

/// The name of a column among the parts of the block.
fn part_of(who: u64, lane: &impl Hash) -> u64 {
    key((who, lane))
}

impl<'a, Column, Card, Message, R> Kanban<'a, Column, Card, Message, R>
where
    Column: Clone + Eq + Hash + 'static,
    Card: Ord + Clone + 'static,
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn say(&self, did: Did<Column, Card>) -> Message {
        (self.say)(Event(did))
    }

    /// How wide an open column is, and whether all of them have room.
    fn width(&self, room: f32) -> (f32, bool) {
        let open = self.lanes.iter().filter(|lane| lane.is_open()).count();
        let folded = self.lanes.len() - open;
        let gaps = self.lanes.len().saturating_sub(1) as f32 * GAP;
        let rest = room - gaps - folded as f32 * FOLDED;
        let least = self.least.min(room).max(1.0);
        let width = (rest / open.max(1) as f32).floor().max(least);
        let taken = gaps + folded as f32 * FOLDED + open as f32 * width;
        (width, taken <= room + 0.5)
    }

    /// What is in the hand, if this column can take it.
    fn hand(&self, lane: &Lane<'a, Column, Card, Message, R>) -> Option<&'a Hand> {
        let state: &'a State<Column, Card> = self.state;
        let held = state.held.as_ref()?;
        let takes = held.from == lane.key || (self.may)(&held.card, &lane.key);
        takes.then_some(&held.hand)
    }

    fn head(&self, lane: &Lane<'a, Column, Card, Message, R>) -> Element<'a, Message, R> {
        let part = part_of(self.who, &lane.key);
        let fold = lane.open.map(|open| {
            let [fold, unfold] = &self.words.fold;
            let words = if open { fold } else { unfold };
            let sign = if open { Icon::Collapse } else { Icon::Expand };
            let name = format!("{}, {words}", lane.title);
            let turn = self.say(Did::Fold(lane.key.clone(), !open));
            let button = icon_button(sign, name, Some(turn)).density(Density::Compact);
            // Its words change while it stays the same button.
            let button = button.stop().id(format!("kanban-fold-{part}"));
            Tooltip::new(button, words.clone())
        });
        let is_over = self.is_over(lane);
        let count = shortened(self.count(lane));
        let count: Element<'a, Message, R> = if is_over {
            let warns = |theme: &Theme| iced_widget::text::Style {
                color: Some(Colors::of(theme).get(Role::Warning).into()),
            };
            let row = Row::new()
                .push(icon(Icon::Warning, 16).style(warns))
                .push(count.style(warns));
            let row = row.spacing(space::TINY).align_y(Alignment::Center);
            Tooltip::new(row, self.words.over.clone()).into()
        } else {
            count.style(muted).into()
        };
        Row::new()
            .push(fold)
            .push(shortened(lane.title.clone()).width(Length::Fill))
            .push(count)
            .push(lane.beside.as_ref().map(|build| build()))
            .spacing(space::SMALL)
            .align_y(Alignment::Center)
            .height(Density::Normal.control())
            .into()
    }

    fn count(&self, lane: &Lane<'a, Column, Card, Message, R>) -> String {
        let count = lane.cards.len();
        lane.limit
            .map_or_else(|| count.to_string(), |limit| format!("{count} / {limit}"))
    }

    fn is_over(&self, lane: &Lane<'a, Column, Card, Message, R>) -> bool {
        lane.limit.is_some_and(|limit| lane.cards.len() > limit)
    }

    fn list(&self, lane: &Lane<'a, Column, Card, Message, R>) -> Element<'a, Message, R> {
        let state: &'a State<Column, Card> = self.state;
        let (names, builds) = (lane.cards.clone(), lane.cards.clone());
        let (name, build) = (Rc::clone(&self.name), Rc::clone(&self.card));
        let (say, column) = (Rc::clone(&self.say), lane.key.clone());
        let part = part_of(self.who, &lane.key);
        let hand = state.held.as_ref().map(|held| &held.hand);
        let mut look = self.look.clone().unwrap_or_else(|| cards_look(self.height));
        // With Shift the wheel is for the columns.
        look.sideways = true;
        let mut list = List::new(
            lane.title.clone(),
            lane.cards.clone(),
            &state.chosen,
            move |row| names.get(row).map(|card| name(&card)).unwrap_or_default(),
            move |row| {
                builds
                    .get(row)
                    .map_or_else(|| gap().into(), |card| build(&card))
            },
        )
        .id(format!("kanban-{part}"))
        // A card that came along is the chosen one already.
        .shows((state.goes.1.as_ref() == Some(&lane.key)).then_some(state.goes.0))
        .single()
        .look(look)
        .empty(Text::new(self.words.empty.clone()).style(muted))
        .on_event(move |event| say(Event(Did::List(column.clone(), event))))
        .sortable()
        .gives(hand)
        .takes(self.hand(lane));
        if let Some(heights) = &lane.heights {
            list = list.heights(heights.clone());
        }
        if let Some(foot) = &lane.foot {
            list = list.foot(foot());
        }
        self::part(part, list)
    }

    fn lane(
        &self,
        lane: &Lane<'a, Column, Card, Message, R>,
        width: f32,
    ) -> Element<'a, Message, R> {
        let is_open = lane.is_open();
        let list = is_open.then(|| self.list(lane));
        let inside = Below::new()
            .push(self.head(lane))
            .push(list)
            .spacing(space::SMALL);
        let inside = container(inside)
            .padding(space::SMALL)
            .width(if is_open { width } else { FOLDED })
            .height(Length::Fill)
            .style(|theme: &Theme| {
                let colors = Colors::of(theme);
                container::background(Color::from(colors.get(Role::Surface))).border(
                    Border::default()
                        .rounded(RADIUS_LARGE)
                        .width(1.0)
                        .color(Color::from(colors.get(Role::Border))),
                )
            });
        let hand = self.hand(lane).filter(|_| !is_open);
        let put = self.say(Did::Drop(lane.key.clone()));
        let mut info = Info::new(access::Role::Group, lane.title.clone());
        info.state.value = Some(self.count(lane));
        info.state.expanded = lane.open;
        info.description = self.is_over(lane).then(|| self.words.over.clone());
        let goal = goal(inside, hand, put).radius(RADIUS_LARGE);
        told(goal.name(lane.title.clone()), info)
    }

    fn lanes(&self, room: f32) -> Element<'a, Message, R> {
        let (width, fits) = self.width(room);
        let lanes = self.lanes.iter().map(|lane| self.lane(lane, width));
        let below = if fits { 0.0 } else { BAR };
        let row = Row::with_children(lanes)
            .spacing(GAP)
            .height(Length::Fill)
            .padding(Padding::ZERO.bottom(below));
        let names = self.lanes.iter().map(|lane| part_of(self.who, &lane.key));
        let row = ByName {
            content: row.into(),
            names: names.collect(),
        };
        let state: &'a State<Column, Card> = self.state;
        Element::new(Desk {
            content: scrollable(Element::new(row))
                .direction(Direction::Horizontal(Scrollbar::default()))
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
            label: self.label.clone(),
            told: &state.told,
            hand: state.held.as_ref().map(|held| &held.hand),
        })
    }

    /// Left and Right go to the next column, with Alt the card goes along.
    fn key(&self, part: u64, pressed: &Pressed, modifiers: Modifiers) -> Option<Message> {
        let on = match pressed {
            Pressed::Named(Named::ArrowLeft) => false,
            Pressed::Named(Named::ArrowRight) => true,
            _ => return None,
        };
        let brings = modifiers == Modifiers::ALT;
        if !brings && !modifiers.is_empty() {
            return None;
        }
        let here = self.lanes.iter();
        let here = here
            .clone()
            .position(|lane| part_of(self.who, &lane.key) == part)?;
        let own = &self.lanes[here];
        let card = self.state.chosen();
        let row = card.and_then(|card| own.cards.find(card));
        let card = card.filter(|_| row.is_some());
        if brings && card.is_none() {
            return None;
        }
        let mut next: Box<dyn Iterator<Item = &Lane<'a, Column, Card, Message, R>>> = if on {
            Box::new(self.lanes[here + 1..].iter())
        } else {
            Box::new(self.lanes[..here].iter().rev())
        };
        let next = next.find(|lane| {
            let takes = |card| !brings || (self.may)(card, &lane.key);
            lane.is_open() && card.is_none_or(takes)
        })?;
        let (to, len) = (next.key.clone(), next.cards.len());
        let row = row.unwrap_or(0);
        let Some(card) = card.filter(|_| brings) else {
            let card = next.cards.get(row.min(len.saturating_sub(1)));
            return Some(self.say(Did::Go(to, card)));
        };
        let last = || next.cards.get(len.checked_sub(1)?).map(Place::After);
        let place = next.cards.get(row).map(Place::Before).or_else(last);
        Some(self.say(Did::Move(Move {
            card: card.clone(),
            from: own.key.clone(),
            to,
            place: place.unwrap_or(Place::Alone),
        })))
    }
}

impl<'a, Column, Card, Message, R> From<Kanban<'a, Column, Card, Message, R>>
    for Element<'a, Message, R>
where
    Column: Clone + Eq + Hash + 'static,
    Card: Ord + Clone + 'static,
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(kanban: Kanban<'a, Column, Card, Message, R>) -> Self {
        let (number, lane) = &kanban.state.goes;
        // After a move that the program did not do the card is still where it was.
        let chosen = kanban.state.chosen();
        let holds = |lane: &&Lane<'a, Column, Card, Message, R>| {
            chosen.is_some_and(|card| lane.cards.find(card).is_some())
        };
        let goes = kanban
            .lanes
            .iter()
            .find(|one| Some(&one.key) == lane.as_ref());
        let other = || kanban.lanes.iter().find(holds).map(|lane| &lane.key);
        let lane = match goes {
            Some(goes) if chosen.is_none() || holds(&goes) => lane.as_ref(),
            _ => other().or(lane.as_ref()),
        };
        let to = (*number, lane.map(|lane| part_of(kanban.who, lane)));
        let kanban = Rc::new(kanban);
        let keys = Rc::clone(&kanban);
        // How wide they are follows from the room, known only when it is laid out.
        let content = responsive::<Message, Theme, R>(move |size| kanban.lanes(size.width))
            .width(Length::Fill)
            .height(Length::Fill);
        Guide {
            content: content.into(),
            to,
            on_key: Box::new(move |part, key, modifiers| keys.key(part, key, modifiers)),
        }
        .into()
    }
}

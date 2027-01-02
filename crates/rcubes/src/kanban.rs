//! Cards in columns, such as tasks that are open, begun and done.
//!
//! The program keeps the cards and their order, and one [`State`] for what is chosen and what is on its
//! way. That turns each [`Event`] into a [`Change`], and the program does it: [`Move::bring`] moves a card.
//! Each column is a [list], so only the cards in sight are built. For items that lie freely
//! there is the board of the feature `board`.
//!
//! ```
//! use iced_widget::text;
//! use rcubes::Element;
//! use rcubes::kanban::{Change, Event, Kanban, Lane, State, Words};
//! use rcubes::list::Keys;
//!
//! struct Tasks {
//!     /// The name of each column and its cards.
//!     lanes: Vec<(&'static str, Vec<u32>)>,
//!     state: State<&'static str, u32>,
//!     words: Words,
//! }
//!
//! impl Tasks {
//!     fn view(&self) -> Element<'_, Event<&'static str, u32>> {
//!         let lanes = self.lanes.iter();
//!         let lanes = lanes.map(|(name, cards)| Lane::new(*name, *name, Keys::from(&cards[..])));
//!         Kanban::new(
//!             "Tasks",
//!             self.words.clone(),
//!             lanes,
//!             &self.state,
//!             |card| format!("Task {card}"),
//!             |card| text(format!("Task {card}")).into(),
//!             |event| event,
//!         )
//!         .into()
//!     }
//!
//!     fn update(&mut self, event: Event<&'static str, u32>) {
//!         if let Some(Change::Move(to)) = self.state.update(event) {
//!             if to.bring(&mut self.lanes, |lane| lane.0, |lane| &mut lane.1, |card| *card) {
//!                 self.state.tell(format!("Task {} is in {} now", to.card, to.to));
//!             }
//!         }
//!     }
//! }
//! ```

mod block;
mod desk;
#[cfg(test)]
mod tests;

pub use block::{Kanban, Lane, Words};

use iced_core::Point;

use crate::carry::Effect;
use crate::guide;
use crate::list::{self, Arrows, Chosen, Hand, Keys, Place};

/// A card goes to another place. The program does it, for example with [`bring`](Self::bring), or leaves it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Move<Column, Card> {
    /// The card.
    pub card: Card,
    /// The column that it stands in.
    pub from: Column,
    /// The column that it goes to, which may be the same.
    pub to: Column,
    /// Where it belongs there, beside a card that is shown. [`Place::Alone`] is the end.
    pub place: Place<Card>,
}

impl<Column: PartialEq, Card: Ord + Clone> Move<Column, Card> {
    /// Moves the card in the columns of a program. `name` gives the key of a column, `cards` its cards and
    /// `key` the key of a card. Whether it did: nothing happens when the card or its column is gone.
    #[must_use = "a card that is gone was not moved"]
    pub fn bring<Lane, One>(
        &self,
        lanes: &mut [Lane],
        name: impl Fn(&Lane) -> Column,
        cards: impl Fn(&mut Lane) -> &mut Vec<One>,
        key: impl Fn(&One) -> Card,
    ) -> bool {
        let find = |wanted: &Column| lanes.iter().position(|lane| name(lane) == *wanted);
        let Some((from, to)) = find(&self.from).zip(find(&self.to)) else {
            return false;
        };
        let source = cards(&mut lanes[from]);
        let Some(at) = source.iter().position(|one| key(one) == self.card) else {
            return false;
        };
        let card = source.remove(at);
        let target = cards(&mut lanes[to]);
        let at = self.place.index(target, key);
        target.insert(at, card);
        true
    }
}

/// What [`State::update`] makes of an event: what is for the program to do.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Change<Column, Card> {
    /// A card goes to another place.
    Move(Move<Column, Card>),
    /// A double click on a card, or Enter.
    Open(Card),
    /// A right click on a card or the menu key. The card is chosen by then.
    Menu {
        /// The card.
        card: Card,
        /// Where the menu belongs, in the window.
        at: Point,
    },
    /// A column is to be folded, or to be opened again.
    Fold {
        /// The column.
        lane: Column,
        /// Whether its cards are to be shown.
        open: bool,
    },
}

/// What somebody did, for [`State::update`].
#[derive(Debug, Clone, PartialEq)]
pub struct Event<Column, Card>(Did<Column, Card>);

#[derive(Debug, Clone, PartialEq)]
enum Did<Column, Card> {
    /// In the list of a column.
    List(Column, list::Event<Card>),
    /// The keyboard goes to another column, and to this card in it.
    Go(Column, Option<Card>),
    /// The keyboard brings a card to another column.
    Move(Move<Column, Card>),
    /// What is in the hand is put onto a folded column.
    Drop(Column),
    Fold(Column, bool),
}

/// The card on its way.
#[derive(Debug, Clone)]
struct Held<Column, Card> {
    hand: Hand,
    from: Column,
    card: Card,
}

/// What a [`Kanban`] knows beside the cards: which one is chosen and which one is on its way. The program
/// keeps it.
#[derive(Debug, Clone)]
pub struct State<Column, Card> {
    chosen: Chosen<Card>,
    held: Option<Held<Column, Card>>,
    /// The number of the last time that the keyboard went to a column, and which one that was.
    goes: (u64, Option<Column>),
    told: String,
}

impl<Column, Card> Default for State<Column, Card> {
    fn default() -> Self {
        Self {
            chosen: Chosen::default(),
            held: None,
            goes: (0, None),
            told: String::new(),
        }
    }
}

impl<Column: Clone, Card: Ord + Clone> State<Column, Card> {
    /// The card that is chosen, on which the keyboard is.
    pub fn chosen(&self) -> Option<&Card> {
        self.chosen.cursor()
    }

    /// Chooses a card, which comes into sight in its column, or none.
    pub fn choose(&mut self, card: Option<Card>) {
        self.chosen = card.map_or_else(Chosen::default, Chosen::one);
    }

    /// The card that is on its way, dragged or cut.
    pub fn held(&self) -> Option<&Card> {
        self.held.as_ref().map(|held| &held.card)
    }

    /// Says to whoever cannot see it what was done, such as "Paint the door is in Done now, 2 of 5". It holds
    /// until somebody does something else.
    pub fn tell(&mut self, words: impl Into<String>) {
        self.told = words.into();
    }

    /// Takes an event, and gives what the program has to do.
    pub fn update(&mut self, event: Event<Column, Card>) -> Option<Change<Column, Card>> {
        match event.0 {
            Did::List(lane, event) => self.hears(lane, event),
            Did::Go(lane, card) => {
                self.told.clear();
                self.choose(card);
                self.go(lane);
                None
            }
            Did::Move(to) => {
                // What was cut is no longer where it was cut.
                self.held = None;
                Some(self.moved(to))
            }
            Did::Drop(lane) => self.put(lane, Place::Alone),
            Did::Fold(lane, open) => Some(Change::Fold { lane, open }),
        }
    }

    fn hears(&mut self, lane: Column, event: list::Event<Card>) -> Option<Change<Column, Card>> {
        // One card is chosen at a time, so nobody has to know the others.
        let none: [Card; 0] = [];
        self.chosen
            .follow(&event, Arrows::Choose, &Keys::from(&none[..]));
        match event {
            list::Event::Click { .. } | list::Event::Go { .. } => self.told.clear(),
            list::Event::Open(card) => return Some(Change::Open(card)),
            list::Event::Menu { key: card, at } => return Some(Change::Menu { card, at }),
            list::Event::Take { keys, hand } => {
                let card = keys.into_iter().next()?;
                self.held = Some(Held {
                    hand: hand.effects([Effect::Move]),
                    from: lane,
                    card,
                });
            }
            list::Event::Move { keys, place } => {
                self.held = None;
                return Some(self.moved(Move {
                    card: keys.into_iter().next()?,
                    from: lane.clone(),
                    to: lane,
                    place,
                }));
            }
            list::Event::Put(place) => return self.put(lane, place),
            list::Event::LetGo => self.held = None,
            _ => {}
        }
        None
    }

    fn put(&mut self, to: Column, place: Place<Card>) -> Option<Change<Column, Card>> {
        let Held { from, card, .. } = self.held.take()?;
        let to = Move {
            card,
            from,
            to,
            place,
        };
        Some(self.moved(to))
    }

    /// The card stays the chosen one, and the keyboard goes along with it.
    fn moved(&mut self, to: Move<Column, Card>) -> Change<Column, Card> {
        self.told.clear();
        self.choose(Some(to.card.clone()));
        self.go(to.to.clone());
        Change::Move(to)
    }

    fn go(&mut self, lane: Column) {
        self.goes = (guide::next(), Some(lane));
    }
}

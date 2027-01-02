//! Entries that stand as small chips in a field, each to be taken out by itself.
//!
//! The program keeps the entries and what is typed, and says what an entry is: the field knows no
//! addresses, only words. [`Event::apply`] does what the events say to a list of words.
//!
//! ```
//! use rcubes::chips::{Chip, Chips, Event};
//!
//! struct Labels {
//!     labels: Vec<String>,
//!     typed: String,
//! }
//!
//! fn view(state: &Labels) -> rcubes::Element<'_, Event> {
//!     let chips: Vec<_> = state.labels.iter().map(|label| Chip::new(label)).collect();
//!     Chips::new("Labels", chips, &state.typed, |event| event)
//!         .cross("Remove")
//!         .into()
//! }
//!
//! fn update(state: &mut Labels, event: Event) {
//!     event.apply(&mut state.labels, &mut state.typed);
//! }
//! # let mut state = Labels { labels: Vec::new(), typed: String::new() };
//! # update(&mut state, Event::Added { words: vec!["Travel".into()], typed: String::new() });
//! # assert_eq!(state.labels, ["Travel"]);
//! # let _ = view(&state);
//! ```

mod carry;
mod flow;
#[cfg(test)]
mod tests;

use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;

use iced_core::text::Renderer;
use iced_core::widget::Id;
use iced_core::{Color, Font, Length, Padding};

use crate::Element;
use crate::float::Tooltip;
use crate::float::typing::Typing;
use crate::focus::{Live, Marked, Stop};
use crate::input::around;
use crate::list::Hand;
use crate::look;
use crate::text::reveal;
use crate::theme::{Density, space};

pub(crate) use flow::{End, Flow};

/// One entry.
#[derive(Debug, Clone, PartialEq)]
pub struct Chip<'a> {
    pub(crate) words: Cow<'a, str>,
    pub(crate) note: Option<Cow<'a, str>>,
    pub(crate) wrong: bool,
    pub(crate) fixed: bool,
    pub(crate) color: Option<Color>,
}

impl<'a> Chip<'a> {
    /// These words. What would hide in them is written out.
    pub fn new(words: impl Into<Cow<'a, str>>) -> Self {
        let words = match words.into() {
            Cow::Borrowed(words) => reveal(words),
            Cow::Owned(words) => match reveal(&words) {
                Cow::Borrowed(_) => Cow::Owned(words),
                Cow::Owned(shown) => Cow::Owned(shown),
            },
        };
        Self {
            words,
            note: None,
            wrong: false,
            fixed: false,
            color: None,
        }
    }

    /// Something to know about it, in a word or two behind its own, such as `external`.
    #[must_use]
    pub fn note(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        self.note = Some(words.into());
        self
    }

    /// Something is wrong with it. The words say what, because a colour alone does not.
    #[must_use]
    pub fn wrong(mut self, words: impl Into<Cow<'a, str>>) -> Self {
        (self.note, self.wrong) = (Some(words.into()), true);
        self
    }

    /// A small square of this colour stands before its words, such as that of a category.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// It cannot be taken out, dragged or opened.
    #[must_use]
    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }

    /// All that it says.
    pub(crate) fn whole(&self) -> Cow<'_, str> {
        match &self.note {
            Some(note) => format!("{} \u{b7} {note}", self.words).into(),
            None => Cow::Borrowed(&self.words),
        }
    }
}

/// What happens in the field.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
    /// This stands in the field now.
    Typed(String),
    /// These become chips behind the others, and this stands in the field from now on. Many at once
    /// come from what was pasted.
    Added {
        /// The words of each, without spaces round them. None is empty.
        words: Vec<String>,
        /// What is still typed.
        typed: String,
    },
    /// The chip with this number goes.
    Removed(usize),
    /// The chip with this number goes, and its words stand in the field to be changed. What was typed
    /// there becomes a chip.
    Opened(usize),
    /// The chip with this number is dragged, or cut with Ctrl+X. It stays until it is put somewhere. The
    /// program keeps the hand and the number, and gives the hand to all fields that
    /// [take it](Chips::moves).
    Take {
        /// The number of the chip.
        at: usize,
        /// What holds it.
        hand: Hand,
    },
    /// Something comes over the field that it takes, or leaves it. The field shows that by itself. This is
    /// for a program that wants to mark more, and counts only while it has the hand.
    Over(bool),
    /// What is in the hand is put into this field. It comes never for a chip of the field itself.
    Put,
    /// The hand is empty, and nothing has moved. Several fields may say so.
    LetGo,
}

impl Event {
    /// Does it to the entries of a program and to what is typed.
    pub fn apply(self, entries: &mut Vec<String>, text: &mut String) {
        match self {
            Self::Typed(typed) => *text = typed,
            Self::Added { words, typed } => {
                entries.extend(words);
                *text = typed;
            }
            Self::Removed(at) if at < entries.len() => {
                entries.remove(at);
            }
            Self::Opened(at) if at < entries.len() => {
                let typed = std::mem::replace(text, entries.remove(at));
                if !typed.trim().is_empty() {
                    entries.push(typed.trim().to_owned());
                }
            }
            // Those are between two fields.
            Self::Take { .. } | Self::Over(_) | Self::Put | Self::LetGo => {}
            Self::Removed(_) | Self::Opened(_) => {}
        }
    }
}

/// A field with chips. Enter or one of the [`separators`](Self::separators) makes a chip of what is
/// typed. What is pasted with line ends, tabs or separators in it becomes one chip for each part, and
/// what is typed stays.
///
/// Left or Backspace at the start of the text goes to the last chip. There the arrows, Home and End go
/// on, Delete and Backspace take the chip out, Enter and F2 open it, as a double click does, and so does
/// Enter with nothing typed for the last one. Escape goes back into the text, and typing goes on there.
/// Tab passes the chips over.
pub struct Chips<'a, Message> {
    pub(crate) label: Marked,
    chips: Cow<'a, [Chip<'a>]>,
    pub(crate) text: &'a str,
    pub(crate) on_event: Rc<dyn Fn(Event) -> Message + 'a>,
    separators: Cow<'a, [char]>,
    cross: Option<String>,
    placeholder: String,
    help: Option<String>,
    error: Option<String>,
    width: Length,
    pub(crate) enabled: bool,
    id: Option<Id>,
    density: Density,
    look: Option<look::Chips>,
    moves: Option<Option<Hand>>,
    pub(crate) live: Option<Rc<Live>>,
    pub(crate) fresh: Option<Rc<Cell<bool>>>,
    pub(crate) arrow: f32,
}

impl<'a, Message> Chips<'a, Message> {
    /// The label stands above the field and names it for whoever cannot see it. The text is what is
    /// typed.
    pub fn new(
        label: impl Into<Marked>,
        chips: impl Into<Cow<'a, [Chip<'a>]>>,
        text: &'a str,
        on_event: impl Fn(Event) -> Message + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            chips: chips.into(),
            text,
            on_event: Rc::new(on_event),
            separators: Cow::Borrowed(&[';', ',']),
            cross: None,
            placeholder: String::new(),
            help: None,
            error: None,
            width: Length::Fill,
            enabled: true,
            id: None,
            density: Density::default(),
            look: None,
            moves: None,
            live: None,
            fresh: None,
            arrow: 0.0,
        }
    }

    /// Each chip has a cross that takes it out. The name says so to whoever cannot see it, such as
    /// `Remove`.
    #[must_use]
    pub fn cross(mut self, name: impl Into<String>) -> Self {
        self.cross = Some(name.into());
        self
    }

    /// The signs that end an entry, else `;` and `,`. Line ends and tabs always do.
    #[must_use]
    pub fn separators(mut self, separators: impl Into<Cow<'a, [char]>>) -> Self {
        self.separators = separators.into();
        self
    }

    /// What the empty field says.
    #[must_use]
    pub fn placeholder(mut self, words: impl Into<String>) -> Self {
        self.placeholder = words.into();
        self
    }

    /// A line of explanation below it.
    #[must_use]
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// What is wrong with all of it. A single chip says that [itself](Chip::wrong).
    #[must_use]
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// The width. Without this it takes all there is.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Its chips can be dragged into another field, with the mouse or with a finger that rests on one, and
    /// it takes what is in the hand: from another field or from a [list](crate::list::List::gives). The hand
    /// is what the program keeps from [`Event::Take`] on. Ctrl+X on a chip and Ctrl+V in another field do the
    /// same, and Escape leaves all as it was. Fields that give to each other need different labels.
    #[must_use]
    pub fn moves(mut self, hand: Option<&Hand>) -> Self {
        self.moves = Some(hand.cloned());
        self
    }

    /// Whether it can be changed.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled &= enabled;
        self
    }

    /// Names it whatever its label says, and lets an operation find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How high it is with one line of chips.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Chips) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<Chips<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(chips: Chips<'a, Message>) -> Self {
        let own = chips.look.as_ref().map(|look| look.field.clone());
        let look = chips.look;
        let look = look.unwrap_or_else(|| look::Chips::usual(chips.density));
        let above = look.field.padding.top + space::TINY;
        let more: Vec<_> = [&chips.error, &chips.help]
            .into_iter()
            .filter_map(|words| words.as_deref())
            .collect();
        let typing = Typing {
            input: None,
            value: String::new(),
            given: Some(chips.text.to_owned()),
            placeholder: if chips.chips.is_empty() {
                chips.placeholder
            } else {
                String::new()
            },
            enabled: chips.enabled,
            width: Length::Fill,
            id: chips.id.clone(),
            look: look.inside(),
            arrow: 0.0,
            short: false,
            says: std::marker::PhantomData,
        };
        let mut stop = Stop::field(typing, &chips.label.text)
            .live(chips.live)
            .letter(chips.label.letter)
            .enabled(chips.enabled)
            .invalid(chips.error.is_some())
            .value(chips.text)
            .look(look.field.focus);
        if let Some(id) = chips.id {
            stop = stop.id(id);
        }
        if !more.is_empty() {
            stop = stop.description(more.join("\n"));
        }
        let on_event = chips.on_event;
        let flow = Flow {
            label: chips.label.text.clone(),
            chips: chips.chips,
            end: End::Field(Box::new(stop)),
            on_event: Box::new(move |event| on_event(event)),
            separators: chips.separators,
            cross: chips.cross,
            enabled: chips.enabled,
            wrong: chips.error.is_some(),
            opens: true,
            moves: chips.moves,
            counts: false,
            fresh: chips.fresh,
            arrow: chips.arrow,
            id: None,
            look,
        };
        let whole = hinted(flow);
        around(
            whole,
            Some(chips.label),
            chips.error,
            chips.help,
            chips.width,
            own.as_ref(),
            Some(above),
        )
    }
}

/// Chips to look at in one line, such as the categories in a row of a list. As many show as there is room
/// for, at least one, and behind them how many more there are, such as `+3`. The pointer on that shows the
/// others, and on a shortened chip all of its words. The keyboard passes them over.
///
/// The label names them for whoever cannot see them.
pub fn line<'a, Message, R>(
    label: impl Into<String>,
    chips: impl Into<Cow<'a, [Chip<'a>]>>,
    look: Option<look::Chips>,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    let mut look = look.unwrap_or_else(|| look::Chips::usual(Density::Compact));
    look.field.padding = Padding::ZERO;
    look.one_line = true;
    hinted(Flow {
        label: label.into(),
        chips: chips.into(),
        end: End::Other(None),
        on_event: Box::new(|_| unreachable!("they are only to look at")),
        separators: Cow::Borrowed(&[]),
        cross: None,
        enabled: true,
        wrong: false,
        opens: false,
        moves: None,
        counts: true,
        fresh: None,
        arrow: 0.0,
        id: None,
        look,
    })
}

/// With the whole words of a shortened chip while the pointer rests on it.
pub(crate) fn hinted<'a, Message, R>(flow: Flow<'a, Message, R>) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    match flow.look.tip.clone() {
        Some(tip) => Tooltip::whole(Element::new(flow)).look(tip).into(),
        None => Element::new(flow),
    }
}

/// The entries in a text, without spaces round them.
fn parts(text: &str, separators: &[char]) -> Vec<String> {
    let ends = |letter: char| matches!(letter, '\n' | '\r' | '\t') || separators.contains(&letter);
    let parts = text.split(ends).map(str::trim);
    let parts = parts.filter(|part| !part.is_empty());
    parts.map(str::to_owned).collect()
}

/// What ends an entry in a text, if anything does.
fn has_end(text: &str, separators: &[char]) -> bool {
    text.contains(['\n', '\r', '\t']) || text.contains(separators)
}

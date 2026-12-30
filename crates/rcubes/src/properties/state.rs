//! What somebody does with properties, and what comes of it for the program.

use super::Value;
use crate::input::PickedColor;
use crate::sheet::{Sheet, Typed};
use crate::table::{CellEvent, CellTyping};
use crate::theme::Rgb;

/// A line of the table.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Line<Key> {
    Heading(Key),
    Property(Key),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Of {
    Name,
    Value,
    Reset,
}

/// What somebody did. Give it to [`State::update`].
#[derive(Debug, Clone)]
pub struct Event<Key>(pub(super) Did<Key>);

#[derive(Debug, Clone)]
pub(super) enum Did<Key> {
    /// Nothing that can be done.
    Nothing,
    Go(CellEvent<Line<Key>, Of>),
    /// A text or a number is to be typed, or a value to be chosen. With the value as it is, how it is
    /// written, and the words for a wrong number.
    Edit {
        key: Key,
        value: Value,
        text: String,
        wrong: String,
        typed: Option<String>,
    },
    Typing(CellTyping<Line<Key>, Of>),
    /// By a control or a key in its own cell.
    Press(Key, Value),
    Set(Vec<(Key, Value)>),
    Open(Key, Rgb),
    Pick(PickedColor),
    Picked,
    Close,
    Reset(Key),
    Fold(Key, bool),
    Show(Key, bool),
}

/// What the program is to do with its properties.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Change<Key> {
    /// These properties get these values, each of the kind that it had. Several come from the clipboard.
    Set(Vec<(Key, Value)>),
    /// The property gets back the value that it has without anybody's doing.
    Reset(Key),
    /// A group opens or closes.
    Fold {
        /// The group.
        key: Key,
        /// Whether its properties show.
        open: bool,
    },
    /// The value of a [secret](super::Property::secret) is to be seen, or no longer.
    Show {
        /// The property.
        key: Key,
        /// Whether it is to be seen.
        shown: bool,
    },
}

/// The value that is being edited, and the words for a wrong number.
pub(super) type Edited = (Value, String);

/// A colour while somebody picks it.
#[derive(Debug, Clone)]
pub(super) struct Picking<Key> {
    pub key: Key,
    pub color: PickedColor,
    /// What the program has.
    sent: Rgb,
}

/// Where the cursor is, and what is being typed or picked. The program keeps it and never saves it.
#[derive(Debug, Clone)]
pub struct State<Key> {
    pub(super) sheet: Sheet<Line<Key>, Of, Edited>,
    pub(super) picking: Option<Picking<Key>>,
}

impl<Key: Ord + Clone> Default for State<Key> {
    fn default() -> Self {
        Self {
            sheet: Sheet::default(),
            picking: None,
        }
    }
}

impl<Key: Ord + Clone> State<Key> {
    /// The cursor is on the value of this property.
    pub fn at(key: Key) -> Self {
        let mut state = Self::default();
        state.sheet.go(Line::Property(key), Of::Value);
        state
    }

    /// The property where the cursor is. None on a heading.
    pub fn cursor(&self) -> Option<&Key> {
        match self.sheet.choice.cursor()? {
            (Line::Property(key), _) => Some(key),
            (Line::Heading(_), _) => None,
        }
    }

    /// Does what an event asks for, as far as it is about the cursor and what is typed, and says what is left
    /// for the program.
    pub fn update(&mut self, event: Event<Key>) -> Option<Change<Key>> {
        self.sheet.forget();
        match event.0 {
            Did::Nothing => None,
            Did::Go(event) => {
                self.sheet.follow(&event);
                None
            }
            Did::Edit {
                key,
                value,
                text,
                wrong,
                typed,
            } => {
                let at = (Line::Property(key), Of::Value);
                let other = self.sheet.begin(at, text, typed, (value, wrong))?;
                self.taken(other)
            }
            Did::Typing(typing) => {
                let typed = self.sheet.typing(typing)?;
                self.taken(typed)
            }
            Did::Press(key, value) => {
                self.sheet.edit = None;
                self.sheet.go(Line::Property(key.clone()), Of::Value);
                Some(Change::Set(vec![(key, value)]))
            }
            Did::Set(values) => (!values.is_empty()).then_some(Change::Set(values)),
            Did::Open(key, color) => {
                self.sheet.go(Line::Property(key.clone()), Of::Value);
                self.picking = Some(Picking {
                    key,
                    color: color.into(),
                    sent: color,
                });
                None
            }
            Did::Pick(color) => {
                self.picking.as_mut()?.color = color;
                None
            }
            Did::Picked => self.picked(),
            Did::Close => {
                let change = self.picked();
                self.picking = None;
                change
            }
            Did::Reset(key) => {
                self.sheet.go(Line::Property(key.clone()), Of::Value);
                Some(Change::Reset(key))
            }
            Did::Fold(key, open) => {
                self.sheet.go(Line::Heading(key.clone()), Of::Name);
                Some(Change::Fold { key, open })
            }
            Did::Show(key, shown) => {
                self.sheet.go(Line::Property(key.clone()), Of::Value);
                Some(Change::Show { key, shown })
            }
        }
    }

    /// The program does not take the text that [`update`](Self::update) has just told it. It is back in its
    /// field, with the cursor, and the words say why.
    pub fn refuse(&mut self, why: impl Into<String>) {
        self.sheet.refuse(why.into());
    }

    fn taken(&mut self, typed: Typed<Line<Key>, Of, Edited>) -> Option<Change<Key>> {
        let (value, wrong) = typed.with;
        let Line::Property(key) = typed.row else {
            return None;
        };
        match value.read(&typed.text, ["", ""]) {
            Ok(value) => Some(Change::Set(vec![(key, value)])),
            Err(_) => {
                self.sheet.refuse(wrong);
                None
            }
        }
    }

    fn picked(&mut self) -> Option<Change<Key>> {
        let picking = self.picking.as_mut()?;
        let color = picking.color.rgb();
        let before = std::mem::replace(&mut picking.sent, color);
        let key = picking.key.clone();
        (before != color).then(|| Change::Set(vec![(key, Value::Color(color))]))
    }
}

//! A round knob, as devices for sound have them.

mod entry;
mod face;
mod grid;
mod turn;

use std::ops::RangeInclusive;
use std::rc::Rc;

use iced_core::text::{Alignment, Renderer};
use iced_core::widget::Id;
use iced_core::{Font, Length};
use iced_widget::graphics::geometry;
use iced_widget::{Column, Container, Space, Text};

use self::entry::Entry;
use self::turn::Turn;
use super::Numbers;
use super::steps::Steps;
use crate::Element;
use crate::access;
use crate::focus::{Label, Marked, Stop, key};
use crate::look;
use crate::text::muted;
use crate::theme::space;
pub use grid::{knob_grid, knobs};

/// A value on a round scale, made by [`knob`].
pub struct Knob<'a, Message> {
    label: Marked,
    words: String,
    value: f64,
    steps: Steps,
    fine: Option<f64>,
    usual: Option<f64>,
    zero: Option<f64>,
    typed: Option<(String, Numbers<'a>)>,
    on_change: Option<Rc<dyn Fn(f64) -> Message + 'a>>,
    on_end: Option<Message>,
    id: Option<Id>,
    size: f32,
    bare: bool,
    look: look::Knob,
}

/// A knob for a value of which the size counts more than the digits, where many of them stand beside
/// each other. Its label stands above it, and `words` below it say the value, such as "40 %". It is
/// disabled until [`Knob::on_change`] gives it a message.
///
/// A drag up makes it more and a drag down less, wherever the pointer goes meanwhile; 200 points are
/// the whole way, with Shift ten times as many. The arrows and the wheel go in steps, Page up and
/// Page down about a tenth of the way, Home and End to the ends.
///
/// It needs the feature `knob`.
pub fn knob<'a, Message>(
    label: impl Into<Marked>,
    value: f64,
    range: RangeInclusive<f64>,
    words: impl Into<String>,
) -> Knob<'a, Message> {
    let (low, high) = range.into_inner();
    Knob {
        label: label.into(),
        words: words.into(),
        value,
        steps: Steps {
            low,
            high,
            step: 1.0,
        },
        fine: None,
        usual: None,
        zero: None,
        typed: None,
        on_change: None,
        on_end: None,
        id: None,
        size: 72.0,
        bare: false,
        look: look::Knob::usual(),
    }
}

impl<'a, Message> Knob<'a, Message> {
    /// How far one step goes, else 1. It is ignored when it is not above 0.
    #[must_use]
    pub fn step(mut self, step: f64) -> Self {
        self.steps = self.steps.by(step);
        self
    }

    /// How far one step of the arrows and the wheel goes while Shift is held, else as far as
    /// without it.
    #[must_use]
    pub fn fine(mut self, step: f64) -> Self {
        self.fine = Some(step);
        self
    }

    /// The value that a double click and the key Delete bring back.
    #[must_use]
    pub fn usual(mut self, value: f64) -> Self {
        self.usual = Some(value);
        self
    }

    /// The value where the arc begins, such as the middle for a balance. Else it begins at the low
    /// end.
    #[must_use]
    pub fn zero(mut self, value: f64) -> Self {
        self.zero = Some(value);
        self
    }

    /// The value below the knob is a field with this name, in which somebody can type a number.
    /// It counts with Enter or when the focus goes on, at most up to the ends. Escape drops it, and
    /// what is no number changes nothing.
    #[must_use]
    pub fn typed(mut self, name: impl Into<String>, numbers: Numbers<'a>) -> Self {
        self.typed = Some((name.into(), numbers));
        self
    }

    /// What is sent with each new value, also in the middle of a drag.
    #[must_use]
    pub fn on_change(mut self, on_change: impl Fn(f64) -> Message + 'a) -> Self {
        self.on_change = Some(Rc::new(on_change));
        self
    }

    /// What is sent once after a drag that changed something, after a typed number, and after wheel
    /// or keys have come to rest. All changes before it are one thing to undo. It does not come
    /// when the knob leaves the view before.
    #[must_use]
    pub fn on_end(mut self, on_end: Message) -> Self {
        self.on_end = Some(on_end);
        self
    }

    /// The name for iced's `focus`, and for operations that look for the knob.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How wide the knob is, else 72. It is a little less high.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Only the knob, where the program shows the label and the value itself. They still say what it
    /// is to whoever cannot see it.
    #[must_use]
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Knob) -> Self {
        self.look = look;
        self
    }
}

impl<'a, Message, R> From<Knob<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + geometry::Renderer + 'a,
{
    fn from(knob: Knob<'a, Message>) -> Self {
        let Knob {
            label,
            words,
            value,
            steps,
            fine,
            usual,
            zero,
            typed,
            on_change,
            on_end,
            id,
            size,
            bare,
            look,
        } = knob;
        let on_change = on_change.filter(|_| steps.has_way());
        let room = Space::new().width(size).height(size * face::HIGH);
        let mut stop = Stop::choice(room, &label.text, None, None)
            .role(access::Role::Slider)
            .value(&words)
            .amount(steps.amount(value))
            .enabled(on_change.is_some())
            .letter(label.letter)
            .look(look.focus);
        let mut who = key(&label.text);
        if let Some(id) = id {
            who = key(&id);
            stop = stop.id(id);
        }
        let turn = Element::new(Turn {
            content: stop.into(),
            who,
            value,
            steps,
            fine: fine.map(|fine| steps.by(fine)),
            usual,
            zero: zero.unwrap_or(steps.low),
            on_change: on_change.clone(),
            on_end: on_end.clone(),
            look,
        });
        if bare {
            return turn;
        }
        let below: Element<'a, Message, R> = match typed {
            Some((name, numbers)) => {
                let entry = Element::new(Entry {
                    input: None,
                    who: key((who, &name)),
                    words: words.clone(),
                    value,
                    steps,
                    numbers,
                    width: size.max(ENTRY),
                    on_change: on_change.clone(),
                    on_end,
                });
                let entry = Stop::field(entry, name).value(words);
                entry.enabled(on_change.is_some()).into()
            }
            None => {
                let words = Text::new(words).align_x(Alignment::Center);
                let words = if on_change.is_some() {
                    words
                } else {
                    words.style(muted)
                };
                // As high as a field, so both kinds stand on one line.
                Container::new(words).padding([entry::PADDING, 0.0]).into()
            }
        };
        Column::new()
            .push(Label::new(label).wrap(Alignment::Center))
            .push(turn)
            .push(below)
            // The ring needs it.
            .spacing(space::SMALL)
            .align_x(iced_core::Alignment::Center)
            .width(Length::Shrink)
            .into()
    }
}

/// The least width of the field for a number.
const ENTRY: f32 = 56.0;

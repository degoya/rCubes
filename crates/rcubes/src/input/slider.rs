//! A value on a line.

use std::ops::RangeInclusive;

use iced_core::text::{Alignment, Renderer};
use iced_core::widget::Id;
use iced_core::{Font, Length};
use iced_widget::{Column, Row, Space, Text, container};

use super::drag::{Drag, Face};
use super::steps::Steps;
use crate::Element;
use crate::access;
use crate::focus::{Label, Marked, Stop, key};
use crate::theme::{Density, space};

/// A value on a line under its label, made by [`slider`].
pub struct Slider<'a, Message> {
    label: Marked,
    words: String,
    value: f64,
    steps: Steps,
    fine: Option<f64>,
    usual: Option<f64>,
    on_change: Option<Box<dyn Fn(f64) -> Message + 'a>>,
    on_end: Option<Message>,
    id: Option<Id>,
    density: Density,
    width: Length,
}

/// A slider for a value of which the size counts more than the digits. `words` say the value, such
/// as "40 %", and stand beside the label. It is disabled until [`Slider::on_change`] gives it a
/// message.
///
/// The arrows, the wheel and a drag go in steps, Page up and Page down go about a tenth of the way,
/// Home and End to the ends. With Shift, arrows, wheel and drag are finer.
pub fn slider<'a, Message>(
    label: impl Into<Marked>,
    value: f64,
    range: RangeInclusive<f64>,
    words: impl Into<String>,
) -> Slider<'a, Message> {
    let (low, high) = range.into_inner();
    Slider {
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
        on_change: None,
        on_end: None,
        id: None,
        density: Density::default(),
        width: Length::Fill,
    }
}

impl<'a, Message> Slider<'a, Message> {
    /// How far one step goes, else 1. It is ignored when it is not above 0.
    #[must_use]
    pub fn step(mut self, step: f64) -> Self {
        self.steps = self.steps.by(step);
        self
    }

    /// How far one step goes while Shift is held, else as far as without it.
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

    /// What is sent with each new value, also in the middle of a drag.
    #[must_use]
    pub fn on_change(mut self, on_change: impl Fn(f64) -> Message + 'a) -> Self {
        self.on_change = Some(Box::new(on_change));
        self
    }

    /// What is sent once after a drag that changed something, and after wheel or keys have come to
    /// rest. All changes before it are one thing to undo. It does not come when the slider leaves
    /// the view before.
    #[must_use]
    pub fn on_end(mut self, on_end: Message) -> Self {
        self.on_end = Some(on_end);
        self
    }

    /// The name for iced's `focus`, and for operations that look for the slider.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How high the part is that can be clicked.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// How wide it is, else as wide as its room.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}

impl<'a, Message, R> From<Slider<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(slider: Slider<'a, Message>) -> Self {
        let Slider {
            label,
            words,
            value,
            steps,
            fine,
            usual,
            on_change,
            on_end,
            id,
            density,
            width,
        } = slider;
        let on_change = on_change.filter(|_| steps.has_way());
        let room = Space::new().width(Length::Fill).height(density.control());
        let mut stop = Stop::choice(room, &label.text, None, None)
            .role(access::Role::Slider)
            .value(&words)
            .enabled(on_change.is_some())
            .letter(label.letter);
        let mut who = key(&label.text);
        if let Some(id) = id {
            who = key(&id);
            stop = stop.id(id);
        }
        let line = Element::new(Drag {
            content: stop.into(),
            face: Face::Line,
            who,
            value: [value, 0.0],
            steps: [steps, Steps::NONE],
            fine: [steps.by(fine.unwrap_or(steps.step)), Steps::NONE],
            usual,
            on_change: on_change.map(|send| {
                let send = move |[value, _]: [f64; 2]| (send(value), true);
                Box::new(send) as Box<dyn Fn(_) -> _ + 'a>
            }),
            on_end,
        });
        let label = container(Label::new(label).wrap(Alignment::Default)).width(Length::Fill);
        let above = Row::new().push(label).push(Text::new(words));
        Column::new()
            .push(above.spacing(space::SMALL))
            .push(line)
            // The ring needs it.
            .spacing(space::TINY)
            .width(width)
            .into()
    }
}

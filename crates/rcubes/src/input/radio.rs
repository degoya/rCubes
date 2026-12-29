//! One of several.

use iced_core::text::{Alignment, Renderer};
use iced_core::widget::Id;
use iced_core::{Font, Length, Pixels};
use iced_widget::{Column, container};

use super::dots::dotted_if;
use super::tick::{MARK, Paint, pressed, spot};
use crate::Element;
use crate::access::Role;
use crate::focus::{Label, Marked, Stop, neighbours};
use crate::theme::{Colors, Density, space};

/// A group of radio buttons under its label, made by [`radio`].
pub struct Radio<'a, T, Message> {
    label: Marked,
    options: Vec<(T, String)>,
    chosen: Option<T>,
    on_choose: Option<Box<dyn Fn(T) -> Message + 'a>>,
    id: Option<Id>,
    density: Density,
    text: Option<Pixels>,
}

/// One of a few that all can be seen, each with its words. The group is one stop: the arrows choose,
/// and its letter leads there. It is disabled until [`Radio::on_choose`] gives it a message.
pub fn radio<'a, T, Message>(
    label: impl Into<Marked>,
    options: impl IntoIterator<Item = (T, impl Into<String>)>,
    chosen: Option<T>,
) -> Radio<'a, T, Message> {
    let options = options.into_iter();
    Radio {
        label: label.into(),
        options: options
            .map(|(value, words)| (value, words.into()))
            .collect(),
        chosen,
        on_choose: None,
        id: None,
        density: Density::default(),
        text: None,
    }
}

impl<'a, T, Message> Radio<'a, T, Message> {
    /// What is sent with the new choice.
    #[must_use]
    pub fn on_choose(mut self, on_choose: impl Fn(T) -> Message + 'a) -> Self {
        self.on_choose = Some(Box::new(on_choose));
        self
    }

    /// The name for iced's `focus`.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How high each of them is.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// The size of the words, else that of the program.
    #[cfg(feature = "ribbon")]
    #[must_use]
    pub(crate) fn text(mut self, size: Option<Pixels>) -> Self {
        self.text = size;
        self
    }
}

impl<'a, T, Message, R> From<Radio<'a, T, Message>> for Element<'a, Message, R>
where
    T: Clone + PartialEq,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(radio: Radio<'a, T, Message>) -> Self {
        let Radio {
            label,
            options,
            chosen,
            on_choose,
            id,
            density,
            text,
        } = radio;
        let send = |value: &T| on_choose.as_ref().map(|choose| choose(value.clone()));
        let disabled = on_choose.is_none();
        let values: Vec<T> = options.iter().map(|(value, _)| value.clone()).collect();
        let (before, after) = neighbours(&values, chosen.as_ref());
        let (before, after) = (before.and_then(send), after.and_then(send));
        let mut words = None;
        let buttons = options.into_iter().map(|(value, name)| {
            let on = chosen.as_ref() == Some(&value);
            if on {
                words = Some(name.clone());
            }
            pressed(
                circle(on, disabled),
                sized(Label::new(name.into()), text),
                (density, Length::Shrink),
                send(&value),
            )
        });
        let buttons = Column::with_children(buttons);
        let mut stop = Stop::choice(buttons, &label.text, before, after)
            .role(Role::Radio)
            .enabled(!disabled)
            .letter(label.letter);
        if let Some(words) = words {
            stop = stop.value(words);
        }
        if let Some(id) = id {
            stop = stop.id(id);
        }
        Column::new()
            .push(sized(Label::new(label), text).wrap(Alignment::Default))
            .push(stop)
            .spacing(space::TINY)
            .into()
    }
}

fn sized(label: Label, size: Option<Pixels>) -> Label {
    match size {
        Some(size) => label.size(size),
        None => label,
    }
}

fn circle<'a, Message, R>(on: bool, disabled: bool) -> Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    let circle = container(on.then(|| spot((8.0, 8.0), on, disabled)))
        .center(Length::Fixed(MARK))
        .style(move |theme| Paint::of(&Colors::of(theme), on, disabled).style(MARK / 2.0));
    dotted_if(disabled, MARK / 2.0, circle)
}

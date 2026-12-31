//! One of several.

use iced_core::text::{Alignment, Renderer, Wrapping};
use iced_core::widget::Id;
use iced_core::{Font, Length, Pixels};
use iced_widget::{Column, Row, container};

use super::dots::dotted_if;
use super::tick::{MARK, Paint, pressed, spot};
use crate::Element;
use crate::access::Role;
use crate::focus::{Label, Marked, Stop, neighbours};
use crate::look;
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
    bare: bool,
    beside: Option<f32>,
    look: Option<look::Radio>,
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
        bare: false,
        beside: None,
        look: None,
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

    /// Leaves the label out, because the program shows it elsewhere. A screen reader still says it.
    #[must_use]
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// The options stand beside each other with so much between them, and those without room go on in
    /// another line. The arrows are the same.
    #[must_use]
    pub fn beside(mut self, spacing: f32) -> Self {
        self.beside = Some(spacing);
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Radio) -> Self {
        self.look = Some(look);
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
            bare,
            beside,
            look,
        } = radio;
        // iced has no disabled ones.
        let look = look.filter(|_| on_choose.is_some());
        let send = |value: &T| on_choose.as_ref().map(|choose| choose(value.clone()));
        let disabled = on_choose.is_none();
        let values: Vec<T> = options.iter().map(|(value, _)| value.clone()).collect();
        let (before, after) = neighbours(&values, chosen.as_ref());
        let (before, after) = (before.and_then(send), after.and_then(send));
        let mut words = None;
        let chosen_at = values
            .iter()
            .position(|value| Some(value) == chosen.as_ref());
        let own = look.clone();
        let buttons = options.into_iter().enumerate().map(|(nth, (value, name))| {
            let on = chosen.as_ref() == Some(&value);
            if on {
                words = Some(name.clone());
            }
            if let (Some(look), Some(message)) = (&own, send(&value)) {
                return painted(look, name, (nth, chosen_at), message, beside.is_some());
            }
            pressed(
                circle(on, disabled),
                sized(Label::new(name.into()), text),
                (density, Length::Shrink),
                send(&value),
            )
        });
        let buttons: Element<'a, Message, R> = match beside {
            Some(spacing) => Row::with_children(buttons).spacing(spacing).wrap().into(),
            None => {
                let spacing = look.as_ref().map_or(0.0, |look| look.spacing);
                Column::with_children(buttons).spacing(spacing).into()
            }
        };
        let mut stop = Stop::choice(buttons, &label.text, before, after)
            .role(Role::Radio)
            .enabled(!disabled)
            .letter(label.letter);
        if let Some(look) = &look {
            stop = stop.look(look.focus);
        }
        if let Some(words) = words {
            stop = stop.value(words);
        }
        if let Some(id) = id {
            stop = stop.id(id);
        }
        if bare {
            return stop.into();
        }
        Column::new()
            .push(sized(Label::new(label), text).wrap(Alignment::Default))
            .push(stop)
            .spacing(space::TINY)
            .into()
    }
}

/// One of iced, which has a look of the program.
fn painted<'a, Message, R>(
    look: &look::Radio,
    name: String,
    (nth, chosen): (usize, Option<usize>),
    message: Message,
    beside: bool,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    let paint = look.paint.clone();
    // no-keyboard: the group is one stop
    let mut one = iced_widget::radio(name, nth, chosen, move |_| message)
        .size(look.size)
        .spacing(look.gap)
        .text_wrapping(Wrapping::WordOrGlyph)
        .width(if beside { Length::Shrink } else { Length::Fill })
        .style(move |theme, status| paint.style(theme, status));
    if let Some(size) = look.text {
        one = one.text_size(size);
    }
    if let Some(font) = look.font {
        one = one.font(font);
    }
    one.into()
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

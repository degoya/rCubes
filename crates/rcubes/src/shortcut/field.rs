//! A field that shows a shortcut and records another one.

use iced_core::text::{Alignment, Renderer};
use iced_core::{Font, Length};
use iced_widget::{Column, Row, Stack, button, container, text_input};

use super::{Chord, Record};
use crate::Element;
use crate::focus::{Label, Marked, Stop};
use crate::icon::{Icon, icon};
use crate::input::{dotted_if, field_style, icon_button, problem};
use crate::look;
use crate::text::shortened;
use crate::theme::{Colors, Density, RADIUS, space};

/// Shows a shortcut under its label. A click, Enter or Space begins to record: then the next
/// shortcut that is pressed goes to the program, Escape and a click elsewhere cancel.
///
/// The program keeps whether it records, and says with [`problem`](Self::problem) which command has
/// the shortcut already.
pub struct Shortcut<'a, Message> {
    label: Marked,
    keys: String,
    prompt: String,
    records: bool,
    on_record: Option<Message>,
    on_chord: Box<dyn Fn(Chord) -> Message + 'a>,
    on_cancel: Message,
    problem: Option<String>,
    clear: Option<(String, Message)>,
    density: Density,
    width: Length,
    look: Option<look::Field>,
}

impl<'a, Message> Shortcut<'a, Message> {
    /// `keys` is the shortcut as it is shown, from [`Chord::shown`], or empty. `on_record` begins to
    /// record, without it the field is disabled.
    pub fn new(
        label: impl Into<Marked>,
        keys: impl Into<String>,
        on_record: Option<Message>,
        on_chord: impl Fn(Chord) -> Message + 'a,
        on_cancel: Message,
    ) -> Self {
        Self {
            label: label.into(),
            keys: keys.into(),
            prompt: String::new(),
            records: false,
            on_record,
            on_chord: Box::new(on_chord),
            on_cancel,
            problem: None,
            clear: None,
            density: Density::default(),
            width: Length::Fill,
            look: None,
        }
    }

    /// Whether it records now, and the words in the field meanwhile, such as "Press the keys".
    #[must_use]
    pub fn recording(mut self, records: bool, prompt: impl Into<String>) -> Self {
        self.records = records;
        self.prompt = prompt.into();
        self
    }

    /// Why the last shortcut cannot be taken: which command has it, or that the system keeps it.
    #[must_use]
    pub fn problem(mut self, words: Option<impl Into<String>>) -> Self {
        self.problem = words.map(Into::into);
        self
    }

    /// A small button in the field that takes the shortcut away. Its name says so.
    #[must_use]
    pub fn clear(mut self, name: impl Into<String>, message: Message) -> Self {
        self.clear = Some((name.into(), message));
        self
    }

    /// How high it is.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// The width, else as wide as there is room.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Draws it as the fields of the program.
    #[must_use]
    pub fn look(mut self, look: look::Field) -> Self {
        self.look = Some(look);
        self
    }
}

/// How a field of iced would be painted here.
fn status(status: button::Status, records: bool) -> text_input::Status {
    match status {
        button::Status::Disabled => text_input::Status::Disabled,
        _ if records => text_input::Status::Focused { is_hovered: false },
        button::Status::Active => text_input::Status::Active,
        button::Status::Hovered | button::Status::Pressed => text_input::Status::Hovered,
    }
}

impl<'a, Message, R> From<Shortcut<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(field: Shortcut<'a, Message>) -> Self {
        let Shortcut {
            label,
            keys,
            prompt,
            records,
            on_record,
            on_chord,
            on_cancel,
            problem: wrong,
            clear,
            density,
            width,
            look,
        } = field;
        let (disabled, is_wrong) = (on_record.is_none(), wrong.is_some());
        let can_clear = !disabled && !records && !keys.is_empty();
        let words = if records { &prompt } else { &keys };
        let mut words = shortened(words.clone());
        let mut padding = iced_core::Padding::from([0.0, space::SMALL]);
        if let Some(look) = &look {
            padding = look.padding;
            if let Some(size) = look.text {
                words = words.points(size);
            }
            if let Some(font) = look.font {
                words = words.font(font);
            }
        }
        if clear.is_some() {
            padding.right += Density::Compact.control();
        }
        let line = Row::new()
            .push(icon(Icon::Keyboard, 16))
            .push(container(words).width(Length::Fill))
            .spacing(space::SMALL)
            .align_y(iced_core::Alignment::Center);
        let line = container(line).padding(padding).width(Length::Fill);
        let line = match &look {
            None => line.center_y(density.control()),
            Some(_) => line,
        };
        let paint = look.as_ref().map(|look| look.paint.clone());
        // no-keyboard: the stop goes round it
        let face = button(line)
            .padding(0)
            .width(Length::Fill)
            .style(move |theme, pressed| {
                let status = status(pressed, records);
                let style = match &paint {
                    Some(paint) => paint.style(theme, status),
                    None => field_style(&Colors::of(theme), is_wrong, status),
                };
                button::Style {
                    background: Some(style.background),
                    // The words that ask for the keys are none of them.
                    text_color: if records {
                        Colors::of(theme).accent_text().into()
                    } else {
                        style.value
                    },
                    border: style.border,
                    ..button::Style::default()
                }
            })
            .on_press_maybe(if records {
                Some(on_cancel.clone())
            } else {
                on_record.clone()
            });
        let face = dotted_if(disabled && look.is_none(), RADIUS, face);
        let about = [records.then_some(&prompt), wrong.as_ref()];
        let about: Vec<_> = about.into_iter().flatten().map(String::as_str).collect();
        let mut stop = Stop::button(face, &label.text, on_record)
            .letter(label.letter)
            .value(&keys)
            .invalid(is_wrong)
            .look(look.as_ref().map(|look| look.focus).unwrap_or_default());
        if !about.is_empty() {
            stop = stop.description(about.join("\n"));
        }
        let clear = clear.map(|(name, message)| {
            let button = icon_button(Icon::Close, name, Some(message));
            let button = can_clear.then(|| button.density(Density::Compact));
            container(Row::new().push(button))
                .align_right(Length::Fill)
                .center_y(Length::Fill)
        });
        let mut whole = Record::new(
            Stack::new().push(stop).push(clear),
            records,
            on_chord,
            on_cancel,
        );
        whole.leaves = true;
        let words = Label::new(label).wrap(Alignment::Default);
        Column::new()
            .push(words)
            .push(
                Column::new()
                    .push(whole)
                    .push(wrong.map(problem))
                    .spacing(space::TINY),
            )
            .spacing(space::TINY)
            .width(width)
            .into()
    }
}

//! A text field with what belongs to it.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::alignment::Vertical;
use iced_core::text::{Alignment, LineHeight, Renderer};
use iced_core::widget::Id;
use iced_core::{Color, Font, Length, Padding, Theme, border};
use iced_widget::text::Wrapping;
use iced_widget::text_input::{Status, Style};
use iced_widget::{Column, Row, Space, Stack, Text, TextInput, container};

use super::dots::dotted_if;
use super::leave::Leave;
use super::{BUTTON, ICON, Numbers, icon_button};
use crate::Element;
use crate::date::{self, Dates, Month};
use crate::focus::{Label, Marked, Stop, key};
use crate::icon::{self, Icon};
use crate::look::{self, Place};
use crate::text::{Cut, Size, muted, shortened};
use crate::theme::{Colors, Density, RADIUS, Role, space};
use crate::time::{self, Offers, Times};

/// What the button of a field opens.
pub(crate) enum Opening<'a, Message> {
    Day(Box<(Dates, Month<'a, Message>)>),
    Time(Box<(Times, Offers<'a, Message>)>),
}

/// A field for one line of text under its label, made by [`field`].
pub struct Field<'a, Message> {
    pub(crate) label: Marked,
    pub(crate) value: &'a str,
    placeholder: &'a str,
    on_input: Option<Rc<dyn Fn(String) -> Message + 'a>>,
    on_submit: Option<Message>,
    on_leave: Option<Message>,
    on_cancel: Option<Message>,
    help: Option<String>,
    /// What is said about the field elsewhere, for `access`.
    pub(crate) about: Option<String>,
    error: Option<String>,
    unit: Option<String>,
    clear: Option<(String, Message)>,
    secret: bool,
    numbers: Option<Numbers<'a>>,
    opening: Option<Opening<'a, Message>>,
    id: Option<Id>,
    density: Density,
    width: Length,
    look: Option<look::Field>,
}

/// A field for one line of text. The label stands above it and stays while somebody types. It is
/// disabled until [`Field::on_input`] gives it a message.
pub fn field<'a, Message>(label: impl Into<Marked>, value: &'a str) -> Field<'a, Message> {
    Field {
        label: label.into(),
        value,
        placeholder: "",
        on_input: None,
        on_submit: None,
        on_leave: None,
        on_cancel: None,
        help: None,
        about: None,
        error: None,
        unit: None,
        clear: None,
        secret: false,
        numbers: None,
        opening: None,
        id: None,
        density: Density::default(),
        width: Length::Fill,
        look: None,
    }
}

/// A [`field`] for a number, with a button for one step up and one for one step down. The arrows of
/// the keyboard do the same.
///
/// The program keeps the text, so what is half typed stays as it is. [`Numbers::read`] makes the
/// number of it or says what is wrong, and the program gives its words to [`Field::error`]. A step
/// sends the new text like typing does, always within the limits.
pub fn number<'a, Message>(
    label: impl Into<Marked>,
    text: &'a str,
    numbers: Numbers<'a>,
) -> Field<'a, Message> {
    Field {
        numbers: Some(numbers),
        unit: numbers.units.first().map(|&unit| unit.to_owned()),
        ..field(label, text)
    }
}

/// A [`field`] with a button that opens something, see [`date::field`] and [`time::field`].
pub(crate) fn opening_field<'a, Message>(
    label: Marked,
    text: &'a str,
    opening: Opening<'a, Message>,
) -> Field<'a, Message> {
    Field {
        opening: Some(opening),
        ..field(label, text)
    }
}

impl<'a, Message> Field<'a, Message> {
    /// What is sent with the whole text after each change.
    #[must_use]
    pub fn on_input(mut self, on_input: impl Fn(String) -> Message + 'a) -> Self {
        self.on_input = Some(Rc::new(on_input));
        self
    }

    /// What Enter sends.
    #[must_use]
    pub fn on_submit(mut self, on_submit: Message) -> Self {
        self.on_submit = Some(on_submit);
        self
    }

    /// What is sent when somebody is done with the field: with Enter, with Tab, and with a click
    /// elsewhere. For a field that stands there only while somebody types. Neither the field nor
    /// anything else hears of the two keys, so [`on_submit`](Self::on_submit) does not come and the
    /// focus stays until the program takes the field away. It does not come when the window loses
    /// the focus.
    #[must_use]
    pub fn on_leave(mut self, on_leave: Message) -> Self {
        self.on_leave = Some(on_leave);
        self
    }

    /// What Escape sends, instead of [`on_leave`](Self::on_leave). Nothing else hears of the key.
    #[must_use]
    pub fn on_cancel(mut self, on_cancel: Message) -> Self {
        self.on_cancel = Some(on_cancel);
        self
    }

    /// An example while the field is empty. Nothing that somebody must know, because it goes with
    /// the first letter.
    #[must_use]
    pub fn placeholder(mut self, example: &'a str) -> Self {
        self.placeholder = example;
        self
    }

    /// An explanation below the field.
    #[must_use]
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// What is wrong with the text, right below the field. It says how to put it right.
    #[must_use]
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// The unit behind the field.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// A button in the field that empties it, while there is something in it. The program empties
    /// its text and gives the focus back to the [`id`](Self::id) of the field.
    #[must_use]
    pub fn clear(mut self, name: impl Into<String>, on_clear: Message) -> Self {
        self.clear = Some((name.into(), on_clear));
        self
    }

    /// Shows dots instead of the text, for passwords. Then `access` does not tell the text either.
    #[must_use]
    pub fn secret(mut self) -> Self {
        self.secret = true;
        self
    }

    /// The name for iced's `focus`, and for operations that look for the field.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How high it is.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// How wide the field is with its unit, else as wide as its room.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}

impl<Message> Field<'_, Message> {
    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Field) -> Self {
        self.look = Some(look);
        self
    }

    /// The same where the program has given none.
    pub(crate) fn usual_look(mut self, look: look::Field) -> Self {
        self.look.get_or_insert(look);
        self
    }
}

impl<'a, Message, R> From<Field<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(field: Field<'a, Message>) -> Self {
        let Field {
            label,
            value,
            placeholder,
            on_input,
            on_submit,
            on_leave,
            on_cancel,
            help,
            about,
            error,
            unit,
            clear,
            secret,
            numbers,
            opening,
            id,
            density,
            width,
            look,
        } = field;
        let (disabled, wrong) = (on_input.is_none(), error.is_some());
        let steps = numbers.map(|numbers| {
            let send = |up| Some(on_input.as_ref()?(numbers.stepped(value, up)?));
            [true, false].map(send)
        });
        // The buttons in the field, one after the other.
        let mut buttons = Row::new();
        let mut padding = look
            .as_ref()
            .map_or(Padding::from([2.0, space::SMALL]), |look| look.padding);
        if let Some((name, message)) = &clear {
            padding.right += Density::Compact.control() - space::TINY;
            let there = !disabled && !value.is_empty();
            let button = icon_button(Icon::Close, name, Some(message.clone()));
            buttons = buttons.push(there.then(|| button.density(Density::Compact)));
        }
        if let Some(steps) = &steps {
            padding.right += 2.0 * Density::Compact.control() - space::TINY;
            for (icon, step) in [Icon::MoveUp, Icon::MoveDown].into_iter().zip(steps) {
                // The arrows do the same, so Tab passes them over and they need no name.
                let button = icon_button(icon, "", step.clone()).density(Density::Compact);
                buttons = buttons.push((!disabled).then(|| button.face()));
            }
        }
        let is_inside = match &opening {
            Some(Opening::Day(day)) => day.1.is_inside(),
            Some(Opening::Time(time)) => time.1.is_inside(),
            None => false,
        };
        if is_inside {
            // Its button lies there later, with what it opens.
            padding.right += BUTTON - space::TINY;
            buttons = buttons.push(Space::new().width(BUTTON));
        }
        let has_buttons = clear.is_some() || steps.is_some();
        let framed = Rc::<Cell<bool>>::default();
        let seen = opening.is_some().then(|| Rc::clone(&framed));
        // While its panel has the keys, the field only looks as if it had them.
        let seen = move |status| match &seen {
            Some(framed) if framed.get() => Status::Focused { is_hovered: false },
            _ => status,
        };
        let typed = on_input.clone();
        let who = id.as_ref().map_or_else(|| key(&label.text), key);
        // The line takes the whole height, whatever size the program chose for its text.
        let line = LineHeight::Absolute((density.control() - 4.0).into());
        // no-label: the stop below has it
        let mut input = TextInput::new(placeholder, value)
            .on_input_maybe(typed.map(|on_input| move |text| on_input(text)))
            // Never with on_leave, also when that is silent because the field is disabled.
            .on_submit_maybe(on_submit.filter(|_| on_leave.is_none()))
            .secure(secret)
            .padding(padding);
        input = match look.clone() {
            None => input
                .line_height(line)
                .style(move |theme, status| style(&Colors::of(theme), wrong, seen(status))),
            Some(look::Field {
                paint,
                text,
                font,
                line,
                centred,
                ..
            }) => {
                if let Some(line) = line {
                    input = input.line_height(LineHeight::Absolute(line.into()));
                }
                if let Some(size) = text {
                    input = input.size(size);
                }
                if let Some(font) = font {
                    input = input.font(font);
                }
                if centred {
                    input = input.align_x(iced_core::Alignment::Center);
                }
                input.style(move |theme, status| paint.style(theme, seen(status)))
            }
        };
        if let Some(id) = &id {
            input = input.id(id.clone());
        }
        let mut content = dotted_if(disabled && look.is_none(), RADIUS, input);
        if on_leave.is_some() || on_cancel.is_some() {
            // It stays round a disabled one, so that the field in it is still the same.
            content = Element::new(Leave {
                content,
                on_leave: on_leave.filter(|_| !disabled),
                on_cancel: on_cancel.filter(|_| !disabled),
            });
        }
        let mut stop = Stop::field(content, &label.text)
            .letter(label.letter)
            .enabled(!disabled)
            .invalid(wrong)
            .look(look.as_ref().map(|look| look.focus).unwrap_or_default());
        if let Some(id) = id {
            stop = stop.id(id);
        }
        if let Some(steps) = steps {
            stop = stop.steps(steps);
        }
        if !secret {
            stop = stop.value(value);
        }
        let more = [&unit, &error, &help, &about].map(|words| words.as_deref());
        let more: Vec<_> = more.into_iter().flatten().collect();
        if !more.is_empty() {
            stop = stop.description(more.join("\n"));
        }

        let buttons = has_buttons.then(|| {
            container(buttons)
                .align_right(Length::Fill)
                .center_y(Length::Fill)
        });
        let whole = Stack::new().push(stop).push(buttons);
        let whole = match opening {
            Some(Opening::Day(day)) => {
                date::opens(whole.into(), who, value, on_input, *day, framed).into()
            }
            Some(Opening::Time(time)) => {
                let label = label.text.clone();
                time::opens(
                    whole.into(),
                    (who, label),
                    value,
                    on_input,
                    *time,
                    density,
                    framed,
                )
                .into()
            }
            None => Element::from(whole),
        };
        let unit = unit.map(|unit| Text::new(unit).wrapping(Wrapping::None));
        let whole = Row::new()
            .push(whole)
            .push(unit)
            .spacing(space::SMALL)
            .align_y(Vertical::Center);
        let error = error.map(problem);
        let help = help.map(|help| {
            let words = shortened(help).size(Size::Note).style(muted);
            words.cut(Cut::Lines(u16::MAX))
        });
        // The field keeps its place in the view when an error comes.
        let words = Label::new(label).wrap(Alignment::Default);
        let below = |first| {
            let column = Column::new().push(first).push(error).push(help);
            column.spacing(space::TINY)
        };
        let Some(look) = look else {
            let whole = Column::new().push(words).push(below(whole));
            return whole.spacing(space::TINY).width(width).into();
        };
        let words = words.underlined(look.letters);
        let words = match look.label {
            Some(size) => words.size(size),
            None => words,
        };
        let words = words.font(look.label_font);
        match look.place {
            Place::Above(gap) => Column::new()
                .push(words)
                .push(below(whole))
                .spacing(gap)
                .width(width)
                .into(),
            Place::Beside(column, gap) => Row::new()
                .push(container(words).width(column))
                .push(below(whole))
                .spacing(gap)
                .align_y(Vertical::Center)
                .width(width)
                .into(),
            Place::Hidden => below(whole).width(width).into(),
        }
    }
}

/// Says below a field what is wrong.
pub(crate) fn problem<'a, Message, R>(words: String) -> Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    let words = shortened(words).size(Size::Note).cut(Cut::Lines(u16::MAX));
    container(icon::labelled(Icon::Error, ICON, words))
        .style(danger)
        .into()
}

fn danger(theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(Colors::of(theme).get(Role::Danger).into()),
        ..container::Style::default()
    }
}

/// That of `rcubes`, for a block that has a field inside.
pub(crate) fn usual_field(theme: &Theme, status: Status) -> Style {
    style(&Colors::of(theme), false, status)
}

/// The edge is 2 wide where the keyboard is, so the focus is seen without colours, too.
pub(crate) fn style(colors: &Colors, wrong: bool, status: Status) -> Style {
    let focused = matches!(status, Status::Focused { .. });
    let edge = match status {
        _ if wrong => colors.get(Role::Danger),
        Status::Active | Status::Disabled => colors.field_border(),
        Status::Hovered => colors.get(Role::Text),
        Status::Focused { .. } => colors.accent_text(),
    };
    let (ground, text, width) = if status == Status::Disabled {
        (Role::Background, Role::TextMuted, 0.0)
    } else {
        (Role::Surface, Role::Text, if focused { 2.0 } else { 1.0 })
    };
    let of = |role| Color::from(colors.get(role));
    Style {
        background: of(ground).into(),
        border: border::rounded(RADIUS)
            .color(Color::from(edge))
            .width(width),
        icon: of(Role::TextMuted),
        placeholder: of(Role::TextMuted),
        value: of(text),
        selection: of(Role::Selection),
    }
}

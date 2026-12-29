//! The kinds of buttons.

use iced_core::text::{Alignment, LineHeight, Renderer};
use iced_core::{Border, Color, Font, Length, Theme, border};
use iced_widget::button::{Status, Style};
use iced_widget::{Row, container};

use super::color::sample;
use super::dots::dotted_if;
use super::{ICON, strut};
use crate::Element;
use crate::focus::{Label, Marked, Stop};
use crate::icon::{self, Glyph};
use crate::look;
use crate::theme::{Colors, Density, RADIUS, Rgb, Role, space};

/// The room for one line of words. What is left of the height lies above and below all lines.
const LINE: f32 = 22.0;

/// What a button is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    /// What the window or the group is for. One of them at most.
    Main,
    /// Every other one, in a frame.
    #[default]
    Secondary,
    /// Without a frame, for what stands beside more important things.
    Quiet,
    /// Something is lost. Its words name the deed, because red alone says nothing.
    Danger,
}

/// A button, made by [`button`], [`icon_button`] or [`color_button`].
#[derive(Debug, Clone)]
pub struct Button<Message> {
    pub(crate) label: Marked,
    icon: Option<Glyph>,
    /// The icon alone, without the words.
    alone: bool,
    /// A colour before the words, and what it is for. Then the words say the colour.
    shows: Option<(Rgb, String)>,
    kind: Kind,
    on_press: Option<Message>,
    density: Density,
    width: Length,
    look: Option<look::Button>,
}

/// A button with words. Words without room take more lines. Without a message it is disabled.
///
/// When its words change, it is another button and loses the focus. One that stays the same with
/// other words, such as "Play" and "Pause", needs an [`id`](Stop::id) on its [`stop`](Button::stop).
pub fn button<Message>(words: impl Into<Marked>, on_press: Option<Message>) -> Button<Message> {
    Button {
        label: words.into(),
        icon: None,
        alone: false,
        shows: None,
        kind: Kind::Secondary,
        on_press,
        density: Density::default(),
        width: Length::Shrink,
        look: None,
    }
}

/// A square and quiet button that shows only an icon. Nobody sees its name here, so it belongs into
/// a hint, too.
pub fn icon_button<Message>(
    icon: impl Into<Glyph>,
    name: impl Into<String>,
    on_press: Option<Message>,
) -> Button<Message> {
    let button = Button {
        alone: true,
        ..self::button(name.into(), on_press)
    };
    button.icon(icon).kind(Kind::Quiet)
}

/// A button that shows a colour and its name or value in `words`, to open a
/// [`color_picker`](super::color_picker). `label` says what the colour is for. Nobody sees it here,
/// so it stands beside or above it, too.
pub fn color_button<Message>(
    label: impl Into<String>,
    color: Rgb,
    words: impl Into<String>,
    on_press: Option<Message>,
) -> Button<Message> {
    Button {
        shows: Some((color, label.into())),
        ..self::button(words.into(), on_press)
    }
}

impl<Message> Button<Message> {
    /// What it is for.
    #[must_use]
    pub fn kind(mut self, kind: Kind) -> Self {
        self.kind = kind;
        self
    }

    /// A picture before the words.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Glyph>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// How high it is.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// How wide it is, else as its words. A button with an icon alone stays square.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Draws it as the program does, instead of its [`kind`](Self::kind) and its
    /// [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Button) -> Self {
        self.look = Some(look);
        self
    }

    /// The button as a stop, for what else there is to say: an id, that it is the safe answer, or
    /// whether what belongs to it is open.
    pub fn stop<'a, R>(self) -> Stop<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let (name, letter) = (self.label.text.clone(), self.label.letter);
        let on_press = self.on_press.clone();
        let focus = self
            .look
            .as_ref()
            .map(|look| look.focus)
            .unwrap_or_default();
        if let Some((_, label)) = self.shows.clone() {
            return Stop::button(self.face(), label, on_press)
                .value(name)
                .look(focus);
        }
        Stop::button(self.face(), name, on_press)
            .letter(letter)
            .look(focus)
    }

    /// The button without the stop, for what has the keyboard already.
    pub(super) fn face<'a, R>(self) -> Element<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let Self {
            label,
            icon,
            alone,
            shows,
            kind,
            on_press,
            density,
            width,
            look,
        } = self;
        if let Some(look) = look {
            let color = shows.map(|(color, _)| sample(color, look.icon.0));
            let label = (!alone).then_some(label);
            return painted(look, (label, icon), color, width, on_press);
        }
        let (height, disabled) = (density.control(), on_press.is_none());
        let icon = icon.map(|icon| icon::icon(icon, ICON));
        let face = if alone {
            container(icon).center(height)
        } else {
            let words = Label::new(label).wrap(Alignment::Center);
            let color = shows.map(|(color, _)| sample(color, ICON));
            let words = Row::new()
                .push(color)
                .push(icon)
                .push(words)
                .spacing(space::TINY);
            // The strut lies outside of the spacing.
            let words = Row::new()
                .push(strut(LINE))
                .push(words.align_y(iced_core::Alignment::Center));
            let width = if width == Length::Shrink {
                Length::Shrink
            } else {
                Length::Fill
            };
            container(words.align_y(iced_core::Alignment::Center))
                .center_x(width)
                .padding([(height - LINE) / 2.0, space::MEDIUM])
        };
        // no-keyboard: the stop above goes round it, with the dots between them
        let face = iced_widget::button(face)
            .padding(0)
            .width(if alone { Length::Shrink } else { width })
            .style(move |theme, status| style(&Colors::of(theme), kind, status))
            .on_press_maybe(on_press);
        dotted_if(disabled, RADIUS, face)
    }
}

impl<'a, Message, R> From<Button<Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(button: Button<Message>) -> Self {
        button.stop().into()
    }
}

/// The button of a program with a look of its own.
fn painted<'a, Message, R>(
    look: look::Button,
    (label, icon): (Option<Marked>, Option<Glyph>),
    color: Option<Element<'a, Message, R>>,
    width: Length,
    on_press: Option<Message>,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    let words = label.map(|label| {
        let label = Label::new(label).font(look.font).underlined(look.letters);
        let label = match look.text {
            Some(size) => label.size(size),
            None => label,
        };
        if look.wrap {
            label.wrap(if look.left {
                Alignment::Default
            } else {
                Alignment::Center
            })
        } else {
            label
        }
    });
    let icon = icon.map(|icon| {
        let icon = icon::icon(icon, look.icon);
        let icon = match look
            .text
            .map(|size| LineHeight::default().to_absolute(size))
        {
            Some(line) if !look.whole_icon => icon.line_height(line),
            _ => icon,
        };
        let (color, enabled) = (look.icon_color.clone(), on_press.is_some());
        icon.style(move |theme| iced_widget::text::Style {
            color: color.as_ref().map(|color| color.style(theme, enabled)),
        })
    });
    let face = Row::new()
        .push(color)
        .push(icon)
        .push(words)
        .spacing(look.gap)
        .align_y(iced_core::Alignment::Center);
    let face = if width == Length::Shrink {
        container(face)
    } else if look.left {
        container(face).width(Length::Fill)
    } else {
        container(face).center_x(Length::Fill)
    };
    // no-keyboard: the stop goes round it
    iced_widget::button(face)
        .padding(look.padding)
        .width(width)
        .style(move |theme, status| look.paint.style(theme, status))
        .on_press_maybe(on_press)
        .into()
}

/// What a disabled one lacks here has its dotted edge instead.
pub(super) fn style(colors: &Colors, kind: Kind, status: Status) -> Style {
    let text = colors.get(Role::Text);
    let edge = |color, width| {
        border::rounded(RADIUS)
            .color(Color::from(color))
            .width(width)
    };
    let (fill, ink, border) = match (kind, status) {
        (_, Status::Disabled) => (None, colors.get(Role::TextMuted), Border::default()),
        (Kind::Main | Kind::Danger, _) => {
            let role = if kind == Kind::Main {
                Role::Accent
            } else {
                Role::Danger
            };
            let fill = colors.get(role);
            let fill = match status {
                Status::Hovered => fill.hover(),
                Status::Pressed => fill.hover().hover(),
                _ => fill,
            };
            (Some(fill), fill.on(), border::rounded(RADIUS))
        }
        (Kind::Secondary, Status::Active) => (
            Some(colors.get(Role::Surface)),
            text,
            edge(colors.field_border(), 1.0),
        ),
        (Kind::Quiet, Status::Active) => (None, colors.accent_text(), Border::default()),
        (Kind::Secondary, Status::Hovered) => (
            Some(colors.get(Role::Selection)),
            text,
            edge(colors.field_border(), 1.0),
        ),
        (Kind::Quiet, Status::Hovered) => (
            Some(colors.get(Role::Selection)),
            text,
            border::rounded(RADIUS),
        ),
        (_, Status::Pressed) => (Some(colors.get(Role::Selection)), text, edge(text, 1.0)),
    };
    Style {
        background: fill.map(|fill| Color::from(fill).into()),
        text_color: ink.into(),
        border,
        ..Style::default()
    }
}

/// Words that press like the control beside them, without a look of their own.
pub(super) fn plain(theme: &Theme, status: Status) -> Style {
    let colors = Colors::of(theme);
    let role = if status == Status::Disabled {
        Role::TextMuted
    } else {
        Role::Text
    };
    Style {
        text_color: colors.get(role).into(),
        ..Style::default()
    }
}

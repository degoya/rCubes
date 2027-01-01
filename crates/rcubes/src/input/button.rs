//! The kinds of buttons.

use iced_core::text::{Alignment, LineHeight, Renderer};
use iced_core::{Border, Color, Font, Length, Theme, border};
use iced_widget::button::{Status, Style};
use iced_widget::{Row, Space, Stack, Text, container};

use super::color::sample;
use super::dots::dotted_if;
use super::{ICON, strut};
use crate::Element;
use crate::focus::{Label, Marked, Stop};
use crate::icon::{self, Glyph, Icon, Pictures};
use crate::look::{self, Focus, Ring};
use crate::theme::{Colors, Density, RADIUS, RING_WIDTH, Rgb, Role, space};

/// The room for one line of words. What is left of the height lies above and below all lines.
const LINE: f32 = 22.0;

/// The arrow of one that opens something.
const ARROW: f32 = 12.0;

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

/// Where a button stands, for its usual look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Alone,
    /// One of several in a frame.
    InGroup,
    /// The same where the frame says that all are disabled.
    InDots,
    /// The first part of a split button, and the one with the arrow. That is as high as its room.
    Acts,
    Opens,
}

/// What a button says of itself, for what stands in its place.
pub(crate) struct Told<'b> {
    pub label: &'b Marked,
    pub name: &'b str,
    pub alone: bool,
    pub icon: Option<Glyph>,
    pub picture: Option<u64>,
    pub shows: Option<&'b (Rgb, String)>,
    pub enabled: bool,
    pub on: Option<bool>,
}

/// A button, made by [`button`], [`icon_button`] or [`color_button`].
#[derive(Debug, Clone)]
pub struct Button<Message> {
    pub(crate) label: Marked,
    /// What few buttons have. Beside the button, so that the others stay small.
    spoken: Option<Box<Spoken>>,
    icon: Option<Glyph>,
    /// A picture of the program in the place of the icon, by its number.
    pub(crate) picture: Option<u64>,
    /// The icon alone, without the words.
    pub(super) alone: bool,
    /// A colour before the words, and what it is for. Then the words say the colour.
    shows: Option<(Rgb, String)>,
    pub(crate) kind: Kind,
    pub(super) on_press: Option<Message>,
    pub(super) density: Density,
    pub(super) width: Length,
    pub(super) look: Option<look::Button>,
    /// For one that stays pressed.
    pub(super) on: Option<bool>,
    pub(super) part: Part,
    pub(super) bar: InBar,
}

/// What is told to whoever cannot see a button.
#[derive(Debug, Clone, Default)]
struct Spoken {
    /// What it is called, where its words do not tell it from others.
    name: Option<String>,
    /// The keys that do the same.
    keys: Option<String>,
}

/// What a button has more in a [toolbar](crate::toolbar).
#[derive(Debug, Clone, Default)]
pub(crate) struct InBar {
    /// It is one of many. A quiet one has the colour of the text then, and its ring lies inside.
    pub is: bool,
    /// It shares a narrow width with others, so its words go nearly up to its edges.
    pub tight: bool,
    /// The size of its icon.
    pub icon: Option<f32>,
    /// An arrow says that something opens.
    pub arrow: bool,
    /// What its hint says instead of its name.
    pub hint: Option<String>,
}

/// A button with words. Words without room take more lines. Without a message it is disabled.
///
/// When its words change, it is another button and loses the focus. One that stays the same with
/// other words, such as "Play" and "Pause", needs an [`id`](Stop::id) on its [`stop`](Button::stop).
pub fn button<Message>(words: impl Into<Marked>, on_press: Option<Message>) -> Button<Message> {
    Button {
        label: words.into(),
        spoken: None,
        icon: None,
        picture: None,
        alone: false,
        shows: None,
        kind: Kind::Secondary,
        on_press,
        density: Density::default(),
        width: Length::Shrink,
        look: None,
        on: None,
        part: Part::Alone,
        bar: InBar::default(),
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

    /// The picture with this number in the place of the icon, which stays for where no
    /// [`Pictures`] are given: only a [toolbar](crate::toolbar::Toolbar::pictures) with them and
    /// [`pictured`](Self::pictured) show it. It is as large as an icon there.
    #[must_use]
    pub fn picture(mut self, number: u64) -> Self {
        self.picture = Some(number);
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

    /// What a screen reader says instead of the words, where these alone do not tell it from others,
    /// such as "Play, left" for one of two that show "Play". Begin with the words that show, so that
    /// somebody who speaks to the computer finds it by them.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.spoken.get_or_insert_default().name = Some(name.into());
        self
    }

    /// Draws it as the program does, instead of its [`kind`](Self::kind) and its
    /// [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Button) -> Self {
        self.look = Some(look);
        self
    }

    /// Whether it is on, for a button that stays pressed. One that is on looks the same in every
    /// [`kind`](Self::kind). With a [`look`](Self::look) the program gives another one for it.
    ///
    /// Its words do not change with it: "Bold", never "Bold is on".
    #[must_use]
    pub fn on(mut self, on: bool) -> Self {
        self.on = Some(on);
        self
    }

    /// The keys that do the same, in words, for whoever cannot see the button. Where they are to be seen,
    /// a hint has them.
    #[must_use]
    pub fn keys(mut self, words: impl Into<String>) -> Self {
        self.spoken.get_or_insert_default().keys =
            Some(words.into()).filter(|keys| !keys.is_empty());
        self
    }

    /// The button as a stop, for what else there is to say: an id, that it is the safe answer, or
    /// whether what belongs to it is open.
    pub fn stop<'a, R>(self) -> Stop<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        self.stop_with(None)
    }

    /// The same with its [picture](Self::picture), for one that stands alone. A
    /// [toolbar](crate::toolbar::Toolbar::pictures) does it for all of its own.
    pub fn pictured<'a, R>(self, pictures: &Pictures<'a, R>) -> Stop<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        self.stop_with(Some(pictures))
    }

    pub(crate) fn stop_with<'a, R>(self, pictures: Option<&Pictures<'a, R>>) -> Stop<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let (name, letter) = (self.label.text.clone(), self.label.letter);
        let Spoken { name: own, keys } = self.spoken.as_deref().cloned().unwrap_or_default();
        let on_press = self.on_press.clone();
        let focus = match &self.look {
            Some(look) => look.focus,
            None if self.part == Part::Alone && !self.bar.is => Focus::default(),
            None => Focus::Ring(inside(self.kind, self.on)),
        };
        let on = self.on;
        if let Some((_, label)) = self.shows.clone() {
            let label = own.unwrap_or(label);
            let mut stop = Stop::button(self.face_with(pictures), label, on_press)
                .value(name)
                .look(focus);
            stop.info.state.keys = keys;
            return stop;
        }
        let mut stop = Stop::button(self.face_with(pictures), own.unwrap_or(name), on_press)
            .letter(letter)
            .look(focus);
        stop.info.state.keys = keys;
        match on {
            Some(on) => stop.checked(on),
            None => stop,
        }
    }

    /// The same with another message.
    pub(crate) fn map<To>(self, to: impl FnOnce(Message) -> To) -> Button<To> {
        Button {
            on_press: self.on_press.map(to),
            label: self.label,
            spoken: self.spoken,
            icon: self.icon,
            picture: self.picture,
            alone: self.alone,
            shows: self.shows,
            kind: self.kind,
            density: self.density,
            width: self.width,
            look: self.look,
            on: self.on,
            part: self.part,
            bar: self.bar,
        }
    }

    /// As one of a bar, framed or flat.
    pub(crate) fn in_bar(mut self, framed: bool, icon: f32, density: Density) -> Self {
        self.kind = match self.kind {
            Kind::Secondary | Kind::Quiet if framed => Kind::Secondary,
            Kind::Secondary => Kind::Quiet,
            kind => kind,
        };
        self.density = density;
        (self.bar.is, self.bar.icon) = (true, Some(icon));
        self
    }

    pub(crate) fn hinted(mut self, words: Option<String>) -> Self {
        self.bar.hint = words;
        self
    }

    pub(crate) fn pressing(mut self, message: Option<Message>) -> Self {
        self.on_press = message;
        self
    }

    /// Something opens with it.
    pub(crate) fn opening(mut self) -> Self {
        self.bar.arrow = true;
        self
    }

    /// Its name, whether that shows, and whether it can be used and is on.
    pub(crate) fn told(&self) -> Told<'_> {
        Told {
            label: &self.label,
            name: (self.spoken.as_ref())
                .and_then(|spoken| spoken.name.as_deref())
                .unwrap_or(&self.label.text),
            alone: self.alone,
            icon: self.icon,
            picture: self.picture,
            shows: self.shows.as_ref(),
            enabled: self.on_press.is_some(),
            on: self.on,
        }
    }

    pub(crate) fn message(&self) -> Option<&Message> {
        self.on_press.as_ref()
    }

    /// A look, where it has none of its own.
    pub(crate) fn look_or(mut self, look: impl FnOnce() -> look::Button) -> Self {
        self.look.get_or_insert_with(look);
        self
    }

    /// The button without the stop, for what has the keyboard already.
    pub(crate) fn face<'a, R>(self) -> Element<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        self.face_with(None)
    }

    fn face_with<'a, R>(self, pictures: Option<&Pictures<'a, R>>) -> Element<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let Self {
            label,
            spoken: _,
            icon,
            picture,
            alone,
            shows,
            kind,
            on_press,
            density,
            width,
            look,
            on,
            part,
            bar,
        } = self;
        let on = on == Some(true);
        let size = match &look {
            Some(look) => look.icon.0,
            None => bar.icon.unwrap_or(ICON),
        };
        let picture = picture
            .zip(pictures)
            .map(|(number, all)| all.one(number, size));
        let arrow = bar
            .arrow
            .then(|| icon::icon::<Theme, R>(Icon::Expand, ARROW));
        if let Some(look) = look {
            let color = shows.map(|(color, _)| sample(color, look.icon.0));
            let label = (!alone).then_some(label);
            let own = look
                .arrow
                .as_deref()
                .map(|(sign, size)| icon::icon(*sign, *size));
            let arrow = arrow.map(|usual| own.unwrap_or(usual));
            let icon = match picture {
                Some(picture) => Some(Sign::Picture(picture)),
                None => icon.map(Sign::Icon),
            };
            return painted(look, (label, icon, arrow), color, (width, part), on_press);
        }
        let sign = bar.icon.unwrap_or(ICON);
        let height = density.control().max(sign + 2.0 * space::TINY);
        let disabled = on_press.is_none();
        let icon = icon.map(|icon| icon::icon::<Theme, R>(icon, sign));
        let icon = match picture {
            Some(picture) => Some(picture),
            None if alone => icon.map(|icon| in_middle(icon).into()),
            None => icon.map(Element::from),
        };
        let face = if alone {
            let high = match height_of(part) {
                Length::Fill => Length::Fill,
                _ => height.into(),
            };
            let width = height + if arrow.is_some() { ARROW } else { 0.0 };
            let face = Row::new().push(icon).push(arrow);
            let face = face.align_y(iced_core::Alignment::Center);
            container(face).center_x(width).center_y(high)
        } else {
            let line = if icon.is_some() { LINE.max(sign) } else { LINE };
            let words = Label::new(label).wrap(Alignment::Center);
            let color = shows.map(|(color, _)| sample::<Message, R>(color, ICON));
            let words = Row::new()
                .push(color)
                .push(icon)
                .push(words)
                .push(arrow)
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
                .padding([
                    (height - line) / 2.0,
                    match (bar.tight, bar.is) {
                        (true, _) => space::TINY,
                        (_, true) => space::SMALL,
                        _ => space::MEDIUM,
                    },
                ])
        };
        // no-keyboard: the stop above goes round it, with the dots between them
        let face = iced_widget::button(face)
            .padding(0)
            .width(if alone { Length::Shrink } else { width })
            .height(height_of(part))
            .style(move |theme, status| {
                let colors = Colors::of(theme);
                let mut style = standing(&colors, (kind, part), on, status);
                if bar.is && kind == Kind::Quiet && status == Status::Active {
                    style.text_color = colors.get(Role::Text).into();
                }
                style
            })
            .on_press_maybe(on_press);
        let face: Element<'a, Message, R> = if disabled && on {
            Stack::new().push(face).push(pale_line()).into()
        } else {
            face.into()
        };
        dotted_if(disabled && part != Part::InDots, RADIUS, face)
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

/// Where a button is narrower than its icon, that reaches as far over its room at both sides.
fn in_middle<'a, R>(icon: Text<'a, Theme, R>) -> Text<'a, Theme, R>
where
    R: Renderer<Font = Font>,
{
    icon.align_x(Alignment::Center)
}

/// What stands before the words.
enum Sign<'a, Message, R> {
    Icon(Glyph),
    Picture(Element<'a, Message, R>),
}

/// The words, what stands before them, and the arrow behind them.
type Shown<'a, Message, R> = (
    Option<Marked>,
    Option<Sign<'a, Message, R>>,
    Option<Text<'a, Theme, R>>,
);

/// The button of a program with a look of its own.
fn painted<'a, Message, R>(
    look: look::Button,
    (label, icon, arrow): Shown<'a, Message, R>,
    color: Option<Element<'a, Message, R>>,
    (width, part): (Length, Part),
    on_press: Option<Message>,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    let alone = label.is_none();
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
    let icon = icon.map(|sign| {
        let icon = match sign {
            Sign::Icon(icon) => icon,
            Sign::Picture(picture) => return picture,
        };
        let icon = icon::icon(icon, look.icon);
        let icon = if alone { in_middle(icon) } else { icon };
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
        .into()
    });
    let face = Row::new()
        .push(color)
        .push(icon)
        .push(words)
        .push(arrow)
        .spacing(look.gap)
        .align_y(iced_core::Alignment::Center);
    let face = if width == Length::Shrink {
        container(face)
    } else if look.left {
        container(face).width(Length::Fill)
    } else {
        container(face).center_x(Length::Fill)
    };
    let face = if part == Part::Opens {
        face.center_y(Length::Fill)
    } else {
        face
    };
    // no-keyboard: the stop goes round it
    iced_widget::button(face)
        .padding(look.padding)
        .width(width)
        .height(height_of(part))
        .style(move |theme, status| look.paint.style(theme, status))
        .on_press_maybe(on_press)
        .into()
}

fn height_of(part: Part) -> Length {
    if part == Part::Opens {
        Length::Fill
    } else {
        Length::Shrink
    }
}

/// The ring in a button that touches others, or they would cover it. It has the colour of the words.
fn inside(kind: Kind, on: Option<bool>) -> Ring {
    let color: Option<fn(&Theme) -> Color> = match kind {
        Kind::Main if on != Some(true) => {
            Some(|theme| Colors::of(theme).get(Role::Accent).on().into())
        }
        Kind::Danger if on != Some(true) => {
            Some(|theme| Colors::of(theme).get(Role::Danger).on().into())
        }
        _ => None,
    };
    Ring {
        gap: -2.0 * RING_WIDTH,
        radius: RADIUS - RING_WIDTH,
        color,
        ..Ring::default()
    }
}

/// A place in a [`rail`](crate::rail::rail) of the library.
pub(crate) fn in_rail(theme: &Theme, on: bool, status: Status) -> Style {
    let colors = Colors::of(theme);
    let mut style = standing(&colors, (Kind::Quiet, Part::Alone), on, status);
    if status == Status::Active {
        style.text_color = colors.get(Role::Text).into();
    }
    style
}

/// Its ring.
pub(crate) fn ring_inside() -> Ring {
    inside(Kind::Quiet, None)
}

/// Says inside of the dots that a disabled one is on.
fn pale_line<'a, Message: 'a, R: iced_core::Renderer + 'a>() -> Element<'a, Message, R> {
    let line = container(Space::new())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|theme| {
            let color: Color = Colors::of(theme).get(Role::TextMuted).into();
            let edge = border::rounded(RADIUS - 1.0).width(1).color(color);
            container::Style::default().border(edge)
        });
    container(line).padding(3).into()
}

/// [`style`] for where it stands and for one that is on.
pub(super) fn standing(
    colors: &Colors,
    (kind, part): (Kind, Part),
    on: bool,
    status: Status,
) -> Style {
    let in_group = matches!(part, Part::InGroup | Part::InDots);
    let kind = if in_group || on {
        Kind::Secondary
    } else {
        kind
    };
    let mut style = style(colors, kind, status);
    if on && status != Status::Disabled {
        style.background = Some(Color::from(colors.get(Role::Selection)).into());
        if status != Status::Pressed {
            style.border.color = colors.accent_text().into();
        }
        style.border.width = 2.0;
    } else if in_group && status == Status::Active {
        // The frame round all has both.
        (style.background, style.border) = (None, Border::default());
    }
    let sides = match part {
        Part::Acts => border::left(RADIUS),
        Part::Opens => border::right(RADIUS),
        _ => return style,
    };
    style.border.radius = sides;
    style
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

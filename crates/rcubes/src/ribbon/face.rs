//! The parts of a ribbon: its commands in all their forms, and the buttons of its own.

use iced_core::text::{LineHeight, Renderer, Shaping, Wrapping};
use iced_core::{
    Alignment, Border, Font, Length, Padding, Pixels, Rectangle, Size, Theme, mouse, widget::Id,
};
use iced_widget::button::Status;
use iced_widget::scrollable::{Direction, Scrollbar};
use iced_widget::{
    Column, Container, Row, Space, Stack, Text, button, container, mouse_area, scrollable,
};

use super::command::{Command, Opens};
use super::fit::{Form, two_lines};
use super::state::{At, Bar, Change, Display, Event};
use super::typing::Typing;
use crate::Element;
use crate::access::Role;
use crate::float::{Menu, Popover, Tooltip};
use crate::focus;
use crate::focus::Stop;
use crate::icon::{Glyph, icon};
use crate::input::{dotted_if, tick_box};
use crate::look::{self, CommandStatus, FieldStatus, TabStatus};
use crate::text::{Size as TextSize, shortened};
use crate::theme::RADIUS;

/// How large the icons are.
const LARGE_ICON: f32 = 32.0;
const SMALL_ICON: f32 = 16.0;
const FIELD_ICON: f32 = 14.0;
/// How large an arrow is, and a sign in the corner.
const ARROW: f32 = 10.0;
const CORNER_ICON: f32 = 12.0;
/// The room of the arrow of a split command.
const ARROW_ROOM: f32 = 16.0;
/// The height of the stroke that shows a colour.
const STROKE: f32 = 3.0;
/// The smallest that can be hit.
pub(super) const TARGET: f32 = 24.0;
/// The button of the list.
pub(super) const MORE: Size = Size::new(super::fit::MORE_DRAWN, 28.0);
/// The height of the last button of the band, where nothing says otherwise.
const END: Size = Size::new(24.0, 20.0);

/// What a part says.
#[derive(Debug, Clone)]
pub(super) enum Act<T, Message> {
    Change(Change<T>),
    /// A command of the program. What is open closes before it.
    Run(Message),
    /// The same, but what is open stays.
    Keep(Message),
}

/// The heights that depend on the size of the words.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Sizes {
    /// The usual size of words in this window.
    pub body: Pixels,
    /// The size of the words of the commands, and of the names of the groups.
    pub words: Pixels,
    pub caption: Pixels,
    /// A small command. Three of them are as high as a large one.
    pub small: f32,
    /// The line with the name of a group.
    pub line: f32,
}

impl Sizes {
    pub fn of(look: &look::Ribbon, body: Pixels) -> Self {
        let words = look.text.unwrap_or_else(|| TextSize::Note.of(body));
        let caption = look.caption.unwrap_or(words);
        let high = |size| LineHeight::default().to_absolute(size).0;
        let (small, line) = if look.usual {
            // The large icon and two lines have to fit into three small commands.
            let small = (LARGE_ICON + 8.0 + 2.0 * high(words)) / 3.0;
            (small.ceil().max(TARGET), high(caption).ceil().max(16.0))
        } else {
            (TARGET, 14.0)
        };
        Self {
            body,
            words,
            caption,
            small,
            line,
        }
    }

    pub fn large(&self) -> f32 {
        3.0 * self.small
    }
}

/// The button in the corner of a group.
pub(super) fn corner(look: &look::Ribbon) -> Size {
    if look.usual {
        Size::new(TARGET, TARGET)
    } else {
        Size::new(16.0, 14.0)
    }
}

/// The last button of the band.
pub(super) fn end(look: &look::Ribbon) -> Size {
    if look.usual {
        Size::new(TARGET, TARGET)
    } else {
        END
    }
}

/// What the arrow of a split command takes more than other arrows, so that both parts can be hit.
pub(super) fn split_more(look: &look::Ribbon) -> f32 {
    if look.usual { 9.0 } else { 0.0 }
}

/// Where a part stands and how it is shown.
#[derive(Debug, Clone, Copy)]
pub(super) struct Place {
    pub form: Form,
    pub width: f32,
    /// What lies between it and its hint, beside the gap of the look.
    pub under: f32,
    /// Its menu is open and stands here.
    pub open: bool,
}

pub(super) struct Maker<'l> {
    pub look: &'l look::Ribbon,
    pub sizes: Sizes,
    /// No hint shows, because something is open.
    pub quiet: bool,
    /// The program has the keyboard while the list is open.
    pub led_list: bool,
    /// What the key is called that shows the letters, and the letters of the chosen tab. Only for whoever
    /// cannot see them.
    pub alt: (&'l str, &'l str),
}

/// What the look hears of a command: whether it is on, and whether its menu is open.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Lit {
    pub on: bool,
    pub open: bool,
}

impl Lit {
    pub(super) fn of<Message>(command: &Command<'_, Message>, open: bool) -> Self {
        let on = command.on == Some(true);
        Self { on, open }
    }
}

/// A part of a ribbon.
pub(super) type Made<'a, T, Message, R> = Element<'a, Act<T, Message>, R>;
/// A command, and what stands in its open panel.
pub(super) type Hung<'c, 'a, T, Message, R> =
    (&'c Command<'a, Message>, Option<Made<'a, T, Message, R>>);
/// What stands in the list, each with the number of its group, and how wide all of it is.
type Listed<'a, T, Message, R> = (Vec<(usize, Made<'a, T, Message, R>)>, f32);

/// One key after the other in words, such as "Alt, H, W".
pub(super) fn after(alt: &str, letters: &str) -> String {
    let keys = letters.chars();
    keys.fold(alt.to_owned(), |all, key| format!("{all}, {key}"))
}

impl Maker<'_> {
    pub(super) fn text<'a, R: Renderer<Font = Font> + 'a>(
        &self,
        words: &str,
    ) -> Text<'a, Theme, R> {
        let words = Text::new(words.to_owned()).size(self.sizes.words);
        words.shaping(self.look.shaping).wrapping(Wrapping::None)
    }

    fn arrow<'a, R: Renderer<Font = Font> + 'a>(&self) -> Text<'a, Theme, R> {
        square(self.look.arrow, ARROW)
    }

    /// A button in the look of a command, without its stop.
    pub(super) fn pressed<'a, T, Message, R>(
        &self,
        face: impl Into<Made<'a, T, Message, R>>,
        size: Size<Length>,
        padding: impl Into<Padding>,
        lit: Lit,
        on_press: Option<Act<T, Message>>,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let paint = self.look.command.clone();
        let disabled = on_press.is_none();
        // no-keyboard: the stop goes round it
        let face = button(face)
            .width(size.width)
            .height(size.height)
            .padding(padding)
            .style(move |theme, status| {
                let Lit { on, open } = lit;
                paint.style(theme, CommandStatus { status, on, open })
            })
            .on_press_maybe(on_press);
        dotted_if(disabled && self.look.usual, RADIUS, face)
    }

    pub(super) fn hint<'a, T, Message, R>(
        &self,
        content: impl Into<Made<'a, T, Message, R>>,
        words: &str,
        under: f32,
    ) -> Made<'a, T, Message, R>
    where
        T: 'a,
        Message: 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let mut look = self.look.tip.clone();
        look.gap += under;
        let words = if self.quiet { "" } else { words };
        Tooltip::new(content, words.to_owned()).look(look).into()
    }

    /// A command with all that belongs to it. `panel` is what stands in its open panel.
    pub fn command<'a, T, Message, R>(
        &self,
        command: &Command<'a, Message>,
        panel: Option<Made<'a, T, Message, R>>,
        place: Place,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let face = if command.is_enabled() && command.has_two_parts() {
            self.split(command, place)
        } else {
            self.whole(command, place)
        };
        self.hang(face, Some((command, panel)), place.open, true)
    }

    /// Hangs the menu or the panel of a command at something. The shape is the same without one.
    pub fn hung<'a, T, Message, R>(
        &self,
        face: Made<'a, T, Message, R>,
        command: Option<Hung<'_, 'a, T, Message, R>>,
        open: bool,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        self.hang(face, command, open, false)
    }

    /// `is_own`: at the command itself, which may be a field that is typed in.
    fn hang<'a, T, Message, R>(
        &self,
        face: Made<'a, T, Message, R>,
        command: Option<Hung<'_, 'a, T, Message, R>>,
        open: bool,
        is_own: bool,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let send = |message, stays| match stays {
            true => Act::Keep(message),
            false => Act::Run(message),
        };
        let (command, panel) = command.unzip();
        let opens = command.and_then(|command| command.opens.as_ref());
        let label = opens.map_or("", Opens::label);
        let entries = match opens {
            Some(Opens::Menu { entries, .. }) if open => Some(entries()),
            _ => None,
        };
        let items = entries.map(|items| items.into_iter().map(|item| item.map(&send)).collect());
        let close = Act::Change(Change::Menu(None));
        let mut menu = Menu::new(face, label, items, close.clone()).look(self.look.menu.clone());
        // At the button of the list the menus of several commands stand one after the other.
        #[expect(clippy::cast_possible_truncation, reason = "only tells them apart")]
        let page =
            |command: &Command<'_, Message>| focus::key((command.key(), command.page)) as usize;
        menu = menu.page(command.map_or(0, page));
        if let Some(way) = command.and_then(|command| command.lit.as_ref()) {
            menu = menu.lit(way.iter().copied());
        }
        if let Some(says) = command.and_then(|command| command.on_lit.clone()) {
            menu = menu.on_lit(move |way| Act::Keep(says(way)));
        }
        let typed = command.filter(|_| is_own);
        if let Some(typing) = typed.and_then(|command| command.is_typed_in(open)) {
            let submit = typing.on_submit.as_ref();
            let submit = submit.map(|says| Act::Run(says(typing.typed.clone())));
            menu = menu.below_field(typing.typed.clone(), submit);
        }
        let popover = Popover::new(menu, label, panel.flatten(), close);
        let mut popover = popover.look(self.look.panel.clone());
        if matches!(opens, Some(Opens::Panel(panel)) if panel.wide) {
            popover = popover.as_wide();
        }
        match opens {
            Some(Opens::Panel(panel)) if panel.led => popover.led().into(),
            _ => popover.into(),
        }
    }

    /// The keys that lead to a command after each other, such as "Alt, H, W".
    fn led_by<Message>(&self, command: &Command<'_, Message>) -> Option<String> {
        let (alt, tab) = self.alt;
        let letters = &command.letters;
        if alt.is_empty() || letters.is_empty() {
            return None;
        }
        let is_far = command.spot.bar == Bar::Band;
        if is_far && tab.is_empty() {
            return None;
        }
        let tab = if is_far { tab } else { "" };
        Some(after(alt, &format!("{tab}{letters}")))
    }

    /// The icon of a command, with its stroke below it.
    fn sign_of<'a, T, Message, R>(
        &self,
        command: &Command<'a, Message>,
        size: f32,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let sign = square(command.icon, size);
        let Some(color) = command.stroke else {
            return sign.into();
        };
        let paint = self.look.paint.clone();
        let bar = container(Space::new().width(size).height(STROKE)).style(move |theme| {
            container::background(color).border(Border {
                // A colour like that of the band is seen by its edge.
                color: paint.style(theme, ()).line,
                width: 0.5,
                radius: 1.0.into(),
            })
        });
        let bar = container(bar)
            .width(size)
            .height(size + 1.0)
            .align_y(Alignment::End);
        Stack::new()
            .push(sign)
            .push(bar)
            .width(size)
            .height(size + 1.0)
            .into()
    }

    /// The stop of a command that is one button.
    pub(super) fn stop<'a, T, Message, R>(
        &self,
        face: Made<'a, T, Message, R>,
        command: &Command<'a, Message>,
        open: bool,
    ) -> Stop<'a, Act<T, Message>, R>
    where
        Message: Clone,
        T: Clone,
    {
        let typing = match command.form {
            Form::Field(_) => command.is_typed_in(open),
            _ => None,
        };
        let stop = match typing {
            Some(_) => Stop::field(face, command.label.clone()),
            None => Stop::button(face, command.label.clone(), act(command)),
        };
        let mut stop = stop.id(id(command)).look(self.look.focus);
        if let Some(on) = command.on {
            stop = stop.checked(on);
        }
        if command.opens.is_some() {
            stop = stop.expanded(open);
        }
        if let Some(hint) = command.description() {
            stop = stop.description(hint);
        }
        if !command.keys.is_empty() {
            stop = stop.keys(command.keys.clone());
        }
        stop = stop.letters(self.led_by(command));
        match command.form {
            Form::Check => stop.role(Role::Checkbox),
            Form::Field(_) => stop.value(
                typing
                    .map_or(&command.value, |typing| &typing.typed)
                    .clone(),
            ),
            _ => stop,
        }
    }

    fn whole<'a, T, Message, R>(
        &self,
        command: &Command<'a, Message>,
        place: Place,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let Place { form, width, .. } = place;
        let lit = Lit::of(command, place.open);
        let arrow = command.has_arrow();
        let act = act(command);
        let size = |height| Size::new(Length::Fixed(width), Length::Fixed(height));
        let small = size(self.sizes.small);
        let face = match form {
            Form::Large => {
                let (first, second) = two_lines(&command.label);
                let second = Row::new()
                    .push(self.text(second))
                    .push(arrow.then(|| self.arrow()))
                    .spacing(2)
                    .align_y(Alignment::Center);
                let face = Column::new()
                    .push(self.sign_of(command, LARGE_ICON))
                    .push(self.text(first))
                    .push(second)
                    .spacing(2)
                    .align_x(Alignment::Center);
                let face = container(face).center_x(Length::Fill);
                self.pressed(face, size(self.sizes.large()), [4, 2], lit, act)
            }
            Form::Small | Form::Icon | Form::Valued => {
                let words = (form != Form::Icon).then(|| self.text(&command.label));
                let sides = if form == Form::Icon { 6.0 } else { 8.0 };
                let value = (form == Form::Valued).then(|| {
                    let value = shortened(command.value.clone()).points(self.sizes.words);
                    let value = value.shaping(Shaping::Advanced);
                    container(value).align_right(Length::Fill)
                });
                let face = Row::new()
                    .push(self.sign_of(command, SMALL_ICON))
                    .push(words)
                    .push(value)
                    .push(arrow.then(|| self.arrow()))
                    .spacing(6)
                    .align_y(Alignment::Center);
                let face = container(face);
                let face = if command.stroke.is_some() {
                    // The icon stays where it is without the stroke.
                    let around = (self.sizes.small - SMALL_ICON) / 2.0;
                    face.padding(Padding::ZERO.top(around).bottom(around))
                } else {
                    face.center_y(Length::Fill)
                };
                self.pressed(face, small, [0.0, sides], lit, act)
            }
            Form::Check => {
                let on = command.on == Some(true);
                let face = Row::new()
                    .push(tick_box(self.look.tick.clone(), on, &act))
                    .push(self.text(&command.label))
                    .spacing(8)
                    .height(Length::Fill)
                    .align_y(Alignment::Center);
                let small = Size::new(Length::Shrink, small.height);
                self.pressed(face, small, [0, 6], Lit::default(), act)
            }
            Form::Field(_) => self.field(command, place, act),
        };
        let stop = self.stop(face, command, place.open);
        self.hint(stop, &command.words(form), place.under)
    }

    fn field<'a, T, Message, R>(
        &self,
        command: &Command<'a, Message>,
        Place { width, open, .. }: Place,
        act: Option<Act<T, Message>>,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        if let Some(typing) = command.is_typed_in(open) {
            return self.typed_field(command, typing, width);
        }
        let plain = command.plain;
        let value = if command.value.is_empty() && !plain {
            &command.label
        } else {
            &command.value
        };
        let value: Made<'a, T, Message, R> = if self.look.usual {
            let value = shortened(value.clone()).points(self.sizes.words);
            value.shaping(Shaping::Advanced).into()
        } else {
            self.text(value).into()
        };
        let arrow = command.has_arrow().then(|| {
            let arrow = container(self.arrow());
            arrow.center_x(if plain { ARROW_ROOM } else { ARROW })
        });
        let face = Row::new()
            .push((!plain).then(|| square(command.icon, FIELD_ICON)))
            .push(container(value).width(Length::Fill).clip(true))
            .push(arrow)
            .spacing(if plain { 0 } else { 6 })
            .align_y(Alignment::Center);
        let padding = if plain {
            Padding::ZERO.left(8)
        } else {
            [0, 6].into()
        };
        let height = if self.look.usual || plain && act.is_some() {
            self.sizes.small
        } else {
            self.sizes.small - 2.0
        };
        let paint = self.look.field.clone();
        let disabled = act.is_none();
        if self.look.fields_on_press && !plain {
            let status = if disabled {
                Status::Disabled
            } else {
                Status::Active
            };
            let face = container(face)
                .width(width)
                .center_y(height)
                .padding(padding)
                .clip(true)
                .style(move |theme| {
                    let now = FieldStatus {
                        status,
                        open,
                        plain,
                    };
                    in_container(paint.style(theme, now))
                });
            let face = dotted_if(disabled && self.look.usual, RADIUS, face);
            let face = container(face).center_y(self.sizes.small);
            return match act {
                // no-keyboard: the stop goes round it
                Some(act) => mouse_area(face)
                    .on_press(act)
                    .interaction(mouse::Interaction::Pointer)
                    .into(),
                None => face.into(),
            };
        }
        // no-keyboard: the stop goes round it
        let face = button(container(face).center_y(Length::Fill))
            .width(width)
            .height(height)
            .padding(padding)
            .clip(true)
            .style(move |theme, status| {
                let now = FieldStatus {
                    status,
                    open,
                    plain,
                };
                paint.style(theme, now)
            })
            .on_press_maybe(act);
        let face = dotted_if(disabled && self.look.usual, RADIUS, face);
        container(face).center_y(self.sizes.small).into()
    }

    /// The same while it can be typed in. Nothing in it moves by a dot.
    fn typed_field<'a, T, Message, R>(
        &self,
        command: &Command<'a, Message>,
        typing: &Typing<'a, Message>,
        width: f32,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let plain = command.plain;
        let (left, room) = if plain {
            (8.0, ARROW_ROOM)
        } else {
            (6.0, 6.0 + ARROW + 6.0)
        };
        let small = self.sizes.small;
        let height = if self.look.usual || plain {
            small
        } else {
            small - 2.0
        };
        let arrow = command.has_arrow().then(|| {
            // As wide as it needs to be hit, with the arrow where it was.
            let beside = (room - ARROW) / 2.0;
            let wide = if self.look.usual { TARGET } else { room };
            let size = Size::new(Length::Fixed(wide), Length::Fill);
            let close = Act::Change(Change::Menu(None));
            let arrow = container(self.arrow())
                .align_right(Length::Fill)
                .center_y(Length::Fill)
                .padding(Padding::ZERO.right(beside));
            self.pressed(arrow, size, 0, Lit::default(), Some(close))
        });
        let icon = if plain { 0.0 } else { FIELD_ICON + 6.0 };
        let input = self.input(command, typing, id(command), (left + icon, height));
        let face = Row::new()
            .push((!plain).then(|| square(command.icon, FIELD_ICON)))
            .push((!plain).then(|| Space::new().width(6)))
            .push(input)
            .push(arrow)
            .align_y(Alignment::Center);
        let paint = self.look.field.clone();
        let face = container(face)
            .padding(Padding::ZERO.left(left))
            .width(width)
            .height(height)
            .align_y(Alignment::Center)
            .style(move |theme| in_container(paint.style(theme, FieldStatus::typed(plain))));
        container(face).center_y(small).into()
    }

    /// A command that acts and has an arrow of its own for its menu.
    fn split<'a, T, Message, R>(
        &self,
        command: &Command<'a, Message>,
        place: Place,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let Place { form, width, .. } = place;
        let acting = Lit::of(command, false);
        let opening = Lit {
            on: false,
            open: place.open,
        };
        let run = command.on_press.clone().map(Act::Run);
        let title = command.opens.as_ref().map_or("", Opens::label);
        let open = Act::Change(Change::Menu((!place.open).then(|| at(command))));
        let fixed = |width, height| Size::new(Length::Fixed(width), Length::Fixed(height));
        let acts = |face: Made<'a, T, Message, R>| {
            let mut stop = Stop::button(face, command.label.clone(), run.clone())
                .id(id(command))
                .look(self.look.focus);
            if let Some(on) = command.on {
                stop = stop.checked(on);
            }
            if let Some(hint) = command.description() {
                stop = stop.description(hint);
            }
            if !command.keys.is_empty() {
                stop = stop.keys(command.keys.clone());
            }
            if command.letters_act {
                stop = stop.letters(self.led_by(command));
            }
            self.hint(stop, &command.words(form), place.under)
        };
        let opens = |face: Made<'a, T, Message, R>| {
            let mut stop = Stop::button(face, title, Some(open.clone()))
                .expanded(place.open)
                .look(self.look.focus);
            if !command.letters_act {
                stop = stop.letters(self.led_by(command));
            }
            self.hint(stop, title, place.under)
        };
        if form == Form::Large {
            let height = self.sizes.large();
            let above = (height * 0.55).floor();
            let sign = container(self.sign_of(command, LARGE_ICON)).center(Length::Fill);
            let top = self.pressed(sign, fixed(width, above), 0, acting, run.clone());
            let words = Column::new()
                .push(self.text(&command.label))
                .push(self.arrow())
                .spacing(2)
                .align_x(Alignment::Center);
            let words = container(words).center_x(Length::Fill);
            let low = fixed(width, height - above - 1.0);
            let low = self.pressed(words, low, [2, 0], opening, Some(open.clone()));
            return Column::new()
                .push(acts(top))
                .push(self.line(width - 16.0, 1.0))
                .push(opens(low))
                .align_x(Alignment::Center)
                .into();
        }
        let height = self.sizes.small;
        let room = if self.look.usual { TARGET } else { ARROW_ROOM };
        let left = Row::new()
            .push(self.sign_of(command, SMALL_ICON))
            .push((form != Form::Icon).then(|| self.text(&command.label)))
            .spacing(6)
            .align_y(Alignment::Center);
        let left = container(left).center_y(Length::Fill);
        let left = self.pressed(
            left,
            fixed(width - room - 1.0, height),
            [0, 5],
            acting,
            run.clone(),
        );
        let arrow = container(self.arrow()).center(Length::Fill);
        let arrow = self.pressed(arrow, fixed(room, height), 0, opening, Some(open.clone()));
        Row::new()
            .push(acts(left))
            .push(self.line(1.0, height - 8.0))
            .push(opens(arrow))
            .align_y(Alignment::Center)
            .into()
    }

    /// A line in the colour of those between the groups.
    fn line<'a, Own: 'a, R: Renderer<Font = Font> + 'a>(
        &self,
        width: f32,
        height: f32,
    ) -> Container<'a, Own, Theme, R> {
        let paint = self.look.paint.clone();
        container(Space::new().width(width).height(height))
            .style(move |theme| container::background(paint.style(theme, ()).line))
    }

    /// A button that shows only a sign, which is so large.
    pub(super) fn sign_face<'a, T, Message, R>(
        &self,
        (sign, dots): (Glyph, f32),
        size: Size,
        lit: Lit,
        act: Option<Act<T, Message>>,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let face = container(square(sign, dots)).center(Length::Fill);
        let fixed = Size::new(Length::Fixed(size.width), Length::Fixed(size.height));
        self.pressed(face, fixed, 0, lit, act)
    }

    /// One of the ribbon's own. `open` is what it opens.
    pub(super) fn sign<'a, T, Message, R>(
        &self,
        (sign, dots, words): (Glyph, f32, &str),
        size: Size,
        open: bool,
        act: Act<T, Message>,
        id: Option<&'static str>,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let face = self.sign_face((sign, dots), size, Lit::default(), Some(act.clone()));
        let mut stop = Stop::button(face, words, Some(act))
            .look(self.look.focus)
            .expanded(open);
        if let Some(id) = id {
            stop = stop.id(id);
        }
        self.hint(stop, words, 0.0)
    }

    /// A command that is a sign and nothing else.
    pub(super) fn command_sign<'a, T, Message, R>(
        &self,
        command: &Command<'a, Message>,
        panel: Option<Made<'a, T, Message, R>>,
        (sign, size): ((Glyph, f32), Size),
        open: bool,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let face = self.sign_face(sign, size, Lit::of(command, false), act(command));
        let stop = self.stop(face, command, open);
        let face = self.hint(stop, &command.words(Form::Icon), 0.0);
        self.hung(face, Some((command, panel)), open)
    }

    /// The button of the list. `holds`: what somebody opened in there hangs at it.
    pub fn more_button<'a, T, Message, R>(
        &self,
        words: &str,
        open: bool,
        holds: bool,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let act = Act::Change(Change::More(!open));
        let sign = (self.look.more, SMALL_ICON, words);
        self.sign(sign, MORE, open || holds, act, Some("rcubes.ribbon.more"))
    }

    /// The command that stands in place of the last button of the band. `holds`: the menu of another one
    /// hangs at it.
    pub fn end<'a, T, Message, R>(
        &self,
        command: &Command<'a, Message>,
        panel: Option<Made<'a, T, Message, R>>,
        open: bool,
        holds: bool,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let sign = (command.icon, SMALL_ICON);
        let lit = Lit::of(command, false);
        let face = self.sign_face(sign, end(self.look), lit, act(command));
        let mut stop = self.stop(face, command, open);
        if holds {
            stop = stop.expanded(true);
        }
        let face = self.hint(stop, &command.words(Form::Icon), 0.0);
        self.hung(face, Some((command, panel)), open)
    }

    /// The button in the corner of a group.
    pub fn launcher<'a, T, Message, R>(
        &self,
        command: &Command<'a, Message>,
        panel: Option<Made<'a, T, Message, R>>,
        open: bool,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let sign = ((self.look.launcher, CORNER_ICON), corner(self.look));
        self.command_sign(command, panel, sign, open)
    }

    /// A command that looks like a tab.
    pub fn first<'a, T, Message, R>(
        &self,
        command: &Command<'a, Message>,
        panel: Option<Made<'a, T, Message, R>>,
        open: bool,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let look = &self.look.tabs;
        let mut words = Text::new(command.label.clone())
            .shaping(look.shaping)
            .wrapping(Wrapping::None);
        if let Some(size) = look.text {
            words = words.size(size);
        }
        if let Some(font) = look.font {
            words = words.font(font);
        }
        let act = act(command);
        let paint = look.tab.clone();
        let face = container(words);
        let face = match look.height {
            Some(height) => face.center_y((height - look.padding.y()).max(0.0)),
            None => face,
        };
        // no-keyboard: the stop goes round it
        let face = button(face)
            .padding(look.padding)
            .style(move |theme, status| {
                let style = paint.style(
                    theme,
                    TabStatus {
                        hovered: status == Status::Hovered,
                        pressed: status == Status::Pressed,
                        ..TabStatus::default()
                    },
                );
                button::Style {
                    background: style.ground,
                    text_color: style.text,
                    border: style.border,
                    shadow: style.shadow,
                    ..button::Style::default()
                }
            })
            .on_press_maybe(act);
        let face = self.stop(face.into(), command, open);
        let face = self.hint(face, &command.words(Form::Small), 0.0);
        // Where the tabs have their bar. What opens stands below that, too.
        let below = Space::new().height(look.mark.0 + look.mark_gap);
        let face = Column::new().push(face).push(below);
        self.hung(face.into(), Some((command, panel)), open)
    }

    /// The name of a group, cut off where it is too long.
    pub fn caption<'a, Own: 'a, R: Renderer<Font = Font> + 'a>(
        &self,
        words: &str,
        is_long: bool,
    ) -> Element<'a, Own, R> {
        let paint = self.look.paint.clone();
        let words = Text::new(words.to_owned())
            .size(self.sizes.caption)
            .shaping(self.look.shaping)
            .wrapping(Wrapping::None)
            .style(move |theme: &Theme| iced_widget::text::Style {
                color: Some(paint.style(theme, ()).caption),
            });
        container(words).clip(is_long).into()
    }

    /// The button of the list, with the list while it is open. `entries` are its commands with the
    /// number of their group.
    pub fn more<'a, T, Message, R>(
        &self,
        words: &str,
        button: Made<'a, T, Message, R>,
        list: Option<Listed<'a, T, Message, R>>,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let panel = list.map(|(entries, width)| {
            let mut column = Column::new().width(width);
            let mut last = None;
            for (group, entry) in entries {
                if last.is_some_and(|last| last != group) {
                    let line = self.line(0.0, 1.0).width(Length::Fill);
                    column = column.push(container(line).padding([3, 0]));
                }
                last = Some(group);
                column = column.push(entry);
            }
            let bar = Direction::Vertical(Scrollbar::new().spacing(2));
            scrollable(super::band::lead(column)).direction(bar).into()
        });
        let close = Act::Change(Change::More(false));
        let list = Popover::new(button, words, panel, close).look(self.look.list.clone());
        if self.led_list { list.led() } else { list }.into()
    }

    /// Letters after Alt.
    pub fn letters<'a, Own: 'a, R: Renderer<Font = Font> + 'a>(
        &self,
        words: &str,
    ) -> Element<'a, Own, R> {
        let (size, font) = self.look.letters;
        let mut words = Text::new(words.to_owned())
            .size(size.unwrap_or(self.sizes.caption))
            .shaping(self.look.shaping);
        if let Some(font) = font {
            words = words.font(font);
        }
        let paint = self.look.paint.clone();
        container(words)
            .padding([0, 3])
            .style(move |theme| paint.style(theme, ()).letters)
            .into()
    }

    /// The button that shows less of the ribbon or more of it.
    pub fn fold<'a, T, Message, R>(
        &self,
        words: &str,
        less: bool,
        size: Size,
        to: Change<T>,
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let sign = if less {
            self.look.less
        } else {
            self.look.arrow
        };
        self.sign((sign, SMALL_ICON, words), size, less, Act::Change(to), None)
    }

    /// The button at the end of the band that folds the ribbon to its tabs.
    pub fn folds<'a, T, Message, R>(&self, words: &str) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let to = Change::Display(Display::Tabs);
        self.fold(words, true, end(self.look), to)
    }

    /// The line in place of a ribbon that is away.
    pub fn away<'a, T, Message, R>(&self, words: &str, size: Size) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let act = Act::Change(Change::Peek(true));
        let sign = (self.look.more, SMALL_ICON, words);
        self.sign(sign, size, false, act, None)
    }
}

/// What a press on a command does.
pub(super) fn act<T, Message: Clone>(command: &Command<'_, Message>) -> Option<Act<T, Message>> {
    if !command.is_enabled() {
        return None;
    }
    Some(match (&command.opens, &command.on_press) {
        (Some(_), _) => Act::Change(Change::Menu(Some(at(command)))),
        (None, Some(message)) => Act::Run(message.clone()),
        (None, None) => return None,
    })
}

/// How the state names it.
fn at<Message>(command: &Command<'_, Message>) -> At {
    At {
        bar: Some(command.spot.bar),
        twin: Some(command.spot.twin),
        name: command.name.clone(),
    }
}

/// Turns what a part says into messages of the program.
pub(super) fn say<T, Message>(
    act: Act<T, Message>,
    is_open: bool,
    on_event: &dyn Fn(Event<T>) -> Message,
    send: &mut dyn FnMut(Message),
) {
    match act {
        Act::Change(change) => send(on_event(Event(change))),
        Act::Keep(message) => send(message),
        Act::Run(message) => {
            if is_open {
                send(on_event(Event(Change::Shut)));
            }
            send(message);
        }
    }
}

/// Its name for operations.
fn id<Message>(command: &Command<'_, Message>) -> Id {
    let own = || Id::from(format!("rcubes.ribbon.{}", command.name));
    command.id.clone().unwrap_or_else(own)
}

/// Where letters stand at a large command: left of the lower end of its icon. Gives the left and the
/// lower edge.
pub(super) fn beside_picture(place: Rectangle) -> (f32, f32) {
    let x = place.center_x() - LARGE_ICON / 2.0 - 8.0;
    (x, place.y + 4.0 + LARGE_ICON)
}

/// The look of a button for something that is none.
fn in_container(style: button::Style) -> container::Style {
    container::Style {
        text_color: Some(style.text_color),
        background: style.background,
        border: style.border,
        shadow: style.shadow,
        snap: style.snap,
    }
}

/// An icon in the middle of its square.
pub(super) fn square<'a, R: Renderer<Font = Font> + 'a>(
    glyph: Glyph,
    size: f32,
) -> Text<'a, Theme, R> {
    icon(glyph, size).width(size).height(size).center()
}

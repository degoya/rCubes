//! Which step of a task it is, and which are done.

use iced_core::layout::Limits;
use iced_core::text::Renderer;
use iced_core::{Alignment, Color, Font, Length, Point, Size, Theme, border};
use iced_widget::{Row, button, container, space as gap, text};

use super::placed::{Lay, Placed};
use crate::Element;
use crate::access::{Info, Role};
use crate::float::Tooltip;
use crate::focus::Stop;
use crate::icon::{Icon, icon};
use crate::notice::told;
use crate::text::shortened;
use crate::theme::{Colors, Density, RADIUS, Role as Ink, space};

/// The circle before a name.
const MARK: f32 = 22.0;
/// Around it, within what can be pressed.
const INSET: f32 = 4.0;
/// A longer name is shortened.
const WIDEST: f32 = 200.0;
/// The line between two steps in a row.
const LINE: (f32, f32) = (12.0, 48.0);
/// The line between two steps below each other.
const DOWN: f32 = 8.0;

/// What there is to say of a step beside its name.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Went {
    Not,
    Well(String),
    Wrong(String),
}

/// One step of [`steps`]. Without more it is still to come.
#[derive(Debug, Clone)]
pub struct Step<Message> {
    name: String,
    went: Went,
    on_press: Option<Message>,
}

impl<Message> Step<Message> {
    /// Its name, in one or two words. Two steps beside each other have different names.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            went: Went::Not,
            on_press: None,
        }
    }

    /// It is done and has a tick. The word for that, such as "done", is for whoever cannot see it.
    #[must_use]
    pub fn done(mut self, word: impl Into<String>) -> Self {
        self.went = Went::Well(word.into());
        self
    }

    /// Something is wrong in it. The words say what, in a hint and to whoever cannot see it.
    #[must_use]
    pub fn fault(mut self, words: impl Into<String>) -> Self {
        self.went = Went::Wrong(words.into());
        self
    }

    /// Leads back to it. It counts for a step that is done or has a fault and is not the one that
    /// shows; one that is to come cannot be pressed.
    #[must_use]
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }
}

/// The steps of a task in a row, made by [`steps`]: a tick for what is done, a filled circle where one
/// is, a number for what is to come, and `!` for a fault. Where they have no room, only the words for
/// the place stand there.
#[derive(Debug, Clone)]
pub struct Steps<Message> {
    label: String,
    all: Vec<Step<Message>>,
    pub(super) now: usize,
    place: String,
    upright: bool,
    density: Density,
}

/// Shows how far a task is. `label` names all of it, `now` is the step that shows, counted from 0, and
/// `place` says that in words, such as "Step 2 of 4".
pub fn steps<Message>(
    label: impl Into<String>,
    all: impl IntoIterator<Item = Step<Message>>,
    now: usize,
    place: impl Into<String>,
) -> Steps<Message> {
    Steps {
        label: label.into(),
        all: all.into_iter().collect(),
        now,
        place: place.into(),
        upright: false,
        density: Density::default(),
    }
}

impl<Message> Steps<Message> {
    /// Below each other instead.
    #[must_use]
    pub fn upright(mut self) -> Self {
        self.upright = true;
        self
    }

    /// How high a step is.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Which wizard it is, and which page of it.
    pub(super) fn key(&self) -> (u64, u64) {
        let name = self.name();
        // Another step may have the same name.
        let before = self.all.iter().take(self.now);
        let nth = before.filter(|step| step.name == name).count();
        (
            crate::focus::key(&self.label),
            crate::focus::key((name, nth)),
        )
    }

    /// The name of the step that shows.
    pub(super) fn name(&self) -> &str {
        self.all.get(self.now).map_or("", |step| &step.name)
    }

    /// How high they are below each other.
    pub(super) fn tall(&self) -> f32 {
        let count = self.all.len() as f32;
        count * self.density.control() + (count - 1.0).max(0.0) * DOWN
    }

    /// The steps for whoever cannot see them, and nothing else.
    pub(super) fn unseen<'a, R>(self) -> Element<'a, Message, R>
    where
        Message: 'a,
        R: iced_core::Renderer + 'a,
    {
        let info = self.info();
        told(gap().height(1), info)
    }

    fn info(&self) -> Info {
        let mut info = Info::new(Role::Steps, self.label.clone());
        info.state.value = Some(self.place.clone());
        info
    }
}

impl<'a, Message, R> From<Steps<Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(steps: Steps<Message>) -> Self {
        let info = steps.info();
        let count = steps.all.len();
        let short = shortened(steps.place).width(Length::Shrink);
        let short = container(short).center_y(steps.density.control());
        let mut parts = vec![short.into()];
        for (at, step) in steps.all.into_iter().enumerate() {
            if at > 0 {
                parts.push(line());
            }
            let place = (at + 1, count);
            parts.push(one(step, place, at == steps.now, steps.density));
        }
        let place: fn(Lay<'_>, Size, usize) -> _ = if steps.upright { column } else { row };
        let all = Placed {
            width: Length::Fill,
            parts,
            place: Box::new(move |lay, room| place(lay, room, count)),
            keys: Vec::new(),
            row: true,
        };
        told(Self::new(all), info)
    }
}

/// The line between two steps.
fn line<'a, Message: 'a, R: iced_core::Renderer + 'a>() -> Element<'a, Message, R> {
    container(gap())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|theme: &Theme| container::background(Color::from(Colors::of(theme).field_border())))
        .into()
}

/// How the circle of a step looks: whether it is filled, and its colour.
fn mark(colors: &Colors, went: &Went, now: bool) -> container::Style {
    let ink = match went {
        Went::Wrong(_) => colors.get(Ink::Danger),
        Went::Not if !now => colors.field_border(),
        Went::Not | Went::Well(_) => colors.accent_text(),
    };
    let edge = border::rounded(MARK / 2.0).width(1.5).color(ink);
    let style = container::Style::default().border(edge);
    if now {
        style.background(Color::from(ink)).color(ink.on())
    } else if *went == Went::Not {
        style.color(colors.get(Ink::TextMuted))
    } else {
        style.color(ink)
    }
}

fn one<'a, Message, R>(
    step: Step<Message>,
    place: (usize, usize),
    now: bool,
    density: Density,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    let Step {
        name,
        went,
        on_press,
    } = step;
    let on_press = on_press.filter(|_| !now && went != Went::Not);
    let sign: Element<'a, Message, R> = match went {
        Went::Well(_) if !now => icon(Icon::Confirm, 14).into(),
        Went::Wrong(_) => text("!").size(14).into(),
        _ => text(place.0.to_string()).size(12).into(),
    };
    let ink = if now || went != Went::Not {
        Ink::Text
    } else {
        Ink::TextMuted
    };
    let circle = went.clone();
    let sign = container(sign)
        .center(MARK)
        .style(move |theme| mark(&Colors::of(theme), &circle, now));
    let words = shortened(name.clone()).style(move |theme: &Theme| text::Style {
        color: Some(Colors::of(theme).get(ink).into()),
    });
    let face = Row::new()
        .push(sign)
        .push(container(words).max_width(WIDEST))
        .spacing(space::SMALL)
        .align_y(Alignment::Center);
    let height = density.control();
    let face = container(face).padding([0.0, INSET]).center_y(height);

    let mut info = Info::new(Role::Step, name.clone());
    info.state.checked = Some(now);
    info.state.position = Some(place);
    let hint = match went {
        Went::Not => String::new(),
        Went::Well(word) => {
            info.state.value = Some(word);
            String::new()
        }
        Went::Wrong(words) => {
            info.state.value = Some(words.clone());
            info.state.invalid = true;
            words
        }
    };
    let face: Element<'a, Message, R> = if on_press.is_some() {
        // no-keyboard: the stop goes round it
        let face = button(face)
            .padding(0)
            .style(pressed)
            .on_press_maybe(on_press.clone());
        let mut stop = Stop::button(face, name, on_press);
        stop.info = info;
        stop.into()
    } else {
        told(face, info)
    };
    Tooltip::new(face, hint).into()
}

/// A step that leads back.
fn pressed(theme: &Theme, status: button::Status) -> button::Style {
    let colors = Colors::of(theme);
    let ground = match status {
        button::Status::Hovered | button::Status::Pressed => {
            Some(Color::from(colors.get(Ink::Selection)).into())
        }
        button::Status::Active | button::Status::Disabled => None,
    };
    button::Style {
        background: ground,
        border: border::rounded(RADIUS),
        ..button::Style::default()
    }
}

/// Nothing of it is there.
fn hide(lay: Lay<'_>, at: usize) {
    lay(at, Limits::new(Size::ZERO, Size::ZERO));
}

/// The part of a step and of the line before it.
const fn part(step: usize) -> usize {
    1 + 2 * step
}

/// Only the words for the place.
fn short(lay: Lay<'_>, room: Size, count: usize) -> (Size, Vec<Point>) {
    for at in 1..part(count).max(2) - 1 {
        hide(lay, at);
    }
    let size = lay(0, Limits::new(Size::ZERO, room));
    let places = vec![Point::ORIGIN; part(count).max(2) - 1];
    (size, places)
}

/// Beside each other, with a line between two.
fn row(lay: Lay<'_>, room: Size, count: usize) -> (Size, Vec<Point>) {
    let free = Limits::new(Size::ZERO, Size::new(f32::INFINITY, room.height));
    let sizes: Vec<_> = (0..count).map(|step| lay(part(step), free)).collect();
    let lines = count.saturating_sub(1) as f32;
    let words: f32 = sizes.iter().map(|size| size.width).sum();
    let least = words + lines * (LINE.0 + 2.0 * space::TINY);
    if least > room.width || count == 0 {
        return short(lay, room, count);
    }
    hide(lay, 0);
    let long = (room.width - words) / lines.max(1.0) - 2.0 * space::TINY;
    let long = long.min(LINE.1);
    let height = sizes.iter().map(|size| size.height).fold(0.0, f32::max);
    let (mut places, mut x) = (vec![Point::ORIGIN], 0.0);
    for (step, size) in sizes.iter().enumerate() {
        if step > 0 {
            let line = Size::new(long, 1.0);
            lay(part(step) - 1, Limits::new(line, line));
            places.push(Point::new(x + space::TINY, (height / 2.0).floor()));
            x += long + 2.0 * space::TINY;
        }
        places.push(Point::new(x, 0.0));
        x += size.width;
    }
    (Size::new(x, height), places)
}

/// Below each other, the lines between the circles. Too low a room has only the words for the place.
fn column(lay: Lay<'_>, room: Size, count: usize) -> (Size, Vec<Point>) {
    let free = Limits::new(Size::ZERO, Size::new(room.width, f32::INFINITY));
    let sizes: Vec<_> = (0..count).map(|step| lay(part(step), free)).collect();
    let all: f32 = sizes.iter().map(|size| size.height).sum();
    let lines = count.saturating_sub(1) as f32;
    if all + lines * DOWN > room.height || count == 0 {
        return short(lay, room, count);
    }
    hide(lay, 0);
    let (mut places, mut y) = (vec![Point::ORIGIN], 0.0);
    for (step, size) in sizes.iter().enumerate() {
        if step > 0 {
            let line = Size::new(1.0, DOWN);
            lay(part(step) - 1, Limits::new(line, line));
            places.push(Point::new(INSET + (MARK / 2.0).floor(), y));
            y += DOWN;
        }
        places.push(Point::new(0.0, y));
        y += size.height;
    }
    let width = sizes.iter().map(|size| size.width).fold(0.0, f32::max);
    (Size::new(width, y), places)
}

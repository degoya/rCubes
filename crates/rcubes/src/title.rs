//! A title bar that the program draws, and the edges of a window without a frame of the system.
//!
//! Both only say what is to happen. The program hands it on to iced, see [`TitleEvent`].
//!
//! ```
//! # use rcubes::{Element, title::{TitleEvent, Words, title_bar, window_frame}};
//! # #[derive(Clone)] enum Message { Title(TitleEvent) }
//! # fn view<'a>(page: Element<'a, Message>, maximized: bool) -> Element<'a, Message> {
//! let words = Words {
//!     bar: "Window".into(),
//!     minimize: "Minimize".into(),
//!     maximize: "Maximize".into(),
//!     restore: "Restore".into(),
//!     close: "Close".into(),
//! };
//! let bar = title_bar("Letters", words, Message::Title).maximized(maximized);
//! let window = iced_widget::column![bar, page];
//! window_frame(window, Message::Title).maximized(maximized).into()
//! # }
//! ```

mod frame;
mod handle;

use iced_core::layout::Limits;
use iced_core::text::Renderer;
use iced_core::window::Direction;
use iced_core::{Alignment, Font, Length, Point, Size};
use iced_widget::{Row, Space, container};

use crate::Element;
use crate::float::Tooltip;
use crate::icon::{self, Glyph, Icon};
use crate::input::{icon_button, in_tools};
use crate::layout::{Lay, Placed};
use crate::look;
use crate::text::shortened;
pub use frame::{WindowFrame, window_frame};
use handle::Handle;

/// What a title bar or an edge of the window asks for. Each has its task in iced, which the program
/// runs with the id of its window.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum TitleEvent {
    /// The window goes with the pointer from now on: `window::drag`.
    Drag,
    /// The menu of the system for the window: `window::show_system_menu`.
    Menu,
    /// `window::minimize`.
    Minimize,
    /// To the whole screen or back: `window::toggle_maximize`.
    Maximize,
    /// `window::close`, or a question first.
    Close,
    /// This edge or corner goes with the pointer from now on: `window::drag_resize`.
    Resize(Direction),
}

/// What the buttons are called, in the language of the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// What the buttons are together, such as "Window". Nobody sees it.
    pub bar: String,
    /// Such as "Minimize".
    pub minimize: String,
    /// Such as "Maximize".
    pub maximize: String,
    /// Such as "Restore", while the window is maximized.
    pub restore: String,
    /// Such as "Close".
    pub close: String,
}

/// One of the buttons for the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    /// Makes the window go into the bar of the system.
    Minimize,
    /// Gives it the whole screen, or its own size again.
    Maximize,
    /// Closes it.
    Close,
}

/// A title bar, made by [`title_bar`].
pub struct TitleBar<'a, Message, Renderer = iced_widget::Renderer> {
    title: String,
    words: Words,
    on_event: Box<dyn Fn(TitleEvent) -> Message + 'a>,
    icon: Option<Glyph>,
    content: Option<Element<'a, Message, Renderer>>,
    middle: Option<Element<'a, Message, Renderer>>,
    parts: Vec<Element<'a, Message, Renderer>>,
    left: Vec<Control>,
    right: Vec<Control>,
    room: f32,
    maximized: bool,
    twice: Option<Control>,
    look: Option<look::TitleBar>,
}

/// The bar at the top of a window that has no frame of the system. Wherever nothing can be pressed,
/// it moves the window, a double click maximizes it, and a right click asks for the menu of the
/// system. The title is shortened when it has no room.
///
/// On Linux and Windows the three buttons stand at the right. On a Mac there are none, because the
/// window keeps those of the system there, and the bar leaves room for them.
pub fn title_bar<'a, Message, Renderer>(
    title: impl Into<String>,
    words: Words,
    on_event: impl Fn(TitleEvent) -> Message + 'a,
) -> TitleBar<'a, Message, Renderer> {
    TitleBar {
        title: title.into(),
        words,
        on_event: Box::new(on_event),
        icon: None,
        content: None,
        middle: None,
        parts: Vec::new(),
        left: Vec::new(),
        right: if crate::MAC {
            Vec::new()
        } else {
            vec![Control::Minimize, Control::Maximize, Control::Close]
        },
        room: if crate::MAC { 78.0 } else { 0.0 },
        maximized: false,
        twice: Some(Control::Maximize),
        look: None,
    }
}

impl<'a, Message, Renderer> TitleBar<'a, Message, Renderer> {
    /// What a double click on the bar does, else it maximizes the window. On a Mac somebody may have
    /// chosen in the system that it goes into the dock, or that nothing happens; the system does not
    /// tell it here.
    #[must_use]
    pub fn double_click(mut self, control: Option<Control>) -> Self {
        self.twice = control;
        self
    }

    /// A sign before the title.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Glyph>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Takes the place of the title and all the room there is, such as [`Tabs`](crate::tabs::Tabs).
    #[must_use]
    pub fn content(mut self, content: impl Into<Element<'a, Message, Renderer>>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Stands in the middle of the window, as far as the title and the other parts let it, such as a
    /// field to search. Give it a width.
    #[must_use]
    pub fn middle(mut self, part: impl Into<Element<'a, Message, Renderer>>) -> Self {
        self.middle = Some(part.into());
        self
    }

    /// Stands before the buttons at the right, behind the parts that are there already. Nothing of it
    /// is ever cut.
    #[must_use]
    pub fn part(mut self, part: impl Into<Element<'a, Message, Renderer>>) -> Self {
        self.parts.push(part.into());
        self
    }

    /// Which buttons there are, at the left and at the right, in their order.
    #[must_use]
    pub fn controls(mut self, left: &[Control], right: &[Control]) -> Self {
        (self.left, self.right) = (left.to_vec(), right.to_vec());
        self
    }

    /// Room at the left that stays free, for the buttons of the system on a Mac: 78 there without
    /// this, and none elsewhere.
    #[must_use]
    pub fn room(mut self, width: f32) -> Self {
        self.room = width.max(0.0);
        self
    }

    /// Whether the window has the whole screen now. Ask iced with `window::is_maximized` after each
    /// new size.
    #[must_use]
    pub fn maximized(mut self, maximized: bool) -> Self {
        self.maximized = maximized;
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::TitleBar) -> Self {
        self.look = Some(look);
        self
    }
}

/// Where a part stands in the bar, in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum At {
    Left,
    Title,
    Middle,
    Right,
}

impl<'a, Message, R> From<TitleBar<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(bar: TitleBar<'a, Message, R>) -> Self {
        let look = bar.look.unwrap_or_default();
        let (words, maximized, on_event) = (bar.words, bar.maximized, bar.on_event);
        let button = |control: &Control| -> Element<'a, Message, R> {
            let (icon, name, event, look) = match control {
                Control::Minimize => (
                    Icon::Less,
                    &words.minimize,
                    TitleEvent::Minimize,
                    &look.button,
                ),
                Control::Maximize if maximized => (
                    Icon::Restore,
                    &words.restore,
                    TitleEvent::Maximize,
                    &look.button,
                ),
                Control::Maximize => (
                    Icon::Maximize,
                    &words.maximize,
                    TitleEvent::Maximize,
                    &look.button,
                ),
                Control::Close => (Icon::Close, &words.close, TitleEvent::Close, &look.close),
            };
            let button = icon_button(icon, name, Some(on_event(event)));
            button.look(look.clone()).into()
        };
        let buttons = |controls: &[Control]| {
            let row = Row::with_children(controls.iter().map(&button)).spacing(look.gap);
            (!controls.is_empty()).then(|| in_tools(row, words.bar.clone()))
        };
        let (left, right) = (buttons(&bar.left), buttons(&bar.right));
        let title = bar.content.unwrap_or_else(|| {
            let icon = bar.icon.map(|icon| icon::icon(icon, look.icon));
            let title = shortened(bar.title);
            let title = match look.text {
                Some(size) => title.points(size),
                None => title.size(crate::text::Size::Note),
            };
            let title = match look.font {
                Some(font) => title.font(font),
                None => title,
            };
            let row = Row::new().push(icon).push(title).spacing(look.spacing);
            Tooltip::whole(row.align_y(Alignment::Center)).into()
        });
        let mut all = vec![(At::Title, title)];
        if let Some(left) = left {
            all.insert(0, (At::Left, left));
        }
        all.extend(bar.middle.map(|middle| (At::Middle, middle)));
        all.extend(bar.parts.into_iter().map(|part| (At::Right, part)));
        all.extend(right.map(|right| (At::Right, right)));
        let (at, parts): (Vec<_>, Vec<_>) = all.into_iter().unzip();
        // Each kind of part keeps what it had when one of another kind comes or goes.
        let mut nth = [0_u64; 4];
        let keys = at.iter().map(|at| {
            let nth = &mut nth[*at as usize];
            *nth += 4;
            *nth + *at as u64
        });
        let keys = keys.collect();
        let (spacing, room) = (look.spacing, bar.room);
        // The middle of the bar, not of what the padding leaves.
        let aside = (look.padding.right - look.padding.left) / 2.0;
        let line = Element::new(Placed {
            parts,
            place: Box::new(move |lay, size| place(lay, size.width, &at, spacing, room, aside)),
            keys,
            row: false,
            width: Length::Fill,
        });
        let line = container(line).padding(look.padding).width(Length::Fill);
        // Whatever is lower than the bar stands in the middle of it, and what is higher makes it higher.
        let least = Space::new().height(look.height);
        let line = Row::new().push(line).push(least).align_y(Alignment::Center);
        Element::new(Handle {
            content: line.into(),
            on_event,
            paint: look.paint,
            maximized,
            twice: bar.twice,
        })
    }
}

/// All in one line: what is at the ends has its size, the middle stands in the middle of the bar as
/// far as it can, and the title takes what is left.
fn place(
    lay: Lay<'_>,
    width: f32,
    at: &[At],
    spacing: f32,
    room: f32,
    aside: f32,
) -> (Size, Vec<Point>) {
    let up_to = |width: f32| Limits::new(Size::ZERO, Size::new(width.max(0.0), f32::INFINITY));
    let mut sizes = vec![Size::ZERO; at.len()];
    let mut places = vec![Point::ORIGIN; at.len()];
    let (mut start, mut end) = (room, width);
    for (one, _) in at.iter().enumerate().filter(|(_, at)| **at == At::Left) {
        sizes[one] = lay(one, up_to(end - start));
        places[one].x = start;
        start += sizes[one].width + spacing;
    }
    for (one, _) in at
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, at)| **at == At::Right)
    {
        sizes[one] = lay(one, up_to(end - start));
        end -= sizes[one].width;
        places[one].x = end;
        end -= spacing;
    }
    if let Some(one) = at.iter().position(|at| *at == At::Middle) {
        // The title keeps a third of the room, or the middle would take all of it.
        let most = (end - start) * 2.0 / 3.0;
        sizes[one] = lay(one, up_to(most));
        let x = ((width - sizes[one].width) / 2.0 + aside).min(end - sizes[one].width);
        places[one].x = x.max(end - most).max(start);
        end = places[one].x - spacing;
    }
    if let Some(one) = at.iter().position(|at| *at == At::Title) {
        sizes[one] = lay(one, up_to(end - start));
        places[one].x = start;
    }
    let high = sizes.iter().map(|size| size.height).fold(0.0, f32::max);
    for (place, size) in places.iter_mut().zip(&sizes) {
        place.y = (high - size.height) / 2.0;
    }
    (Size::new(width, high), places)
}

#[cfg(test)]
mod tests;

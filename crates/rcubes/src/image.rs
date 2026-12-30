//! Pictures to look at: as large as the window lets them be, or larger and moved about.
//!
//! The program opens the file, decides how large a picture it takes, and gives in the [`Handle`]. The
//! library opens no file. It is behind the feature `image`, because iced needs its pictures for it.
//!
//! ```
//! use rcubes::Element;
//! use rcubes::image::{Handle, View, viewer};
//!
//! struct App {
//!     photo: Handle,
//!     view: View,
//! }
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Seen(View),
//! }
//!
//! fn view(app: &App) -> Element<'_, Message> {
//!     viewer("Garden", app.photo.clone(), app.view, Message::Seen).into()
//! }
//!
//! fn update(app: &mut App, Message::Seen(view): Message) {
//!     app.view = view;
//! }
//! ```

use std::cell::Cell;
use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

use iced_core::image::Renderer;
use iced_core::widget::Id;
use iced_core::{Font, Size, text};
use iced_widget::scrollable::{Direction, Scrollbar};
use iced_widget::{Container, Scrollable, scrollable};

pub use iced_core::image::{FilterMethod, Handle};

use crate::access::Role;
use crate::focus::Stop;
use crate::{Element, look};

mod sheet;
#[cfg(test)]
mod tests;
mod widget;

use sheet::Sheet;
use widget::Frame;

/// How a picture is seen: as large as there is room for or at a scale, and turned by quarters. The program
/// keeps it and may change it at any time, for example with the buttons of [`input::zoom`](crate::input::zoom).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// It fits into the room, and is never larger than it is.
    pub fit: bool,
    /// How large it is, 1.0 for a dot of the picture on a dot of the window. While it fits, the viewer
    /// says here how large that is.
    pub scale: f32,
    /// How often it is turned to the right by a quarter.
    pub turns: u8,
}

impl Default for View {
    /// It fits, and is not turned.
    fn default() -> Self {
        Self {
            fit: true,
            scale: 1.0,
            turns: 0,
        }
    }
}

impl View {
    /// The smallest scale that somebody can choose.
    pub const LEAST: f32 = 0.05;
    /// The largest one.
    pub const MOST: f32 = 16.0;
    /// What one step makes of it.
    pub const STEP: f32 = 1.25;

    /// This large, within the limits.
    #[must_use]
    pub fn at(self, scale: f32) -> Self {
        let scale = if scale.is_finite() { scale } else { 1.0 };
        Self {
            fit: false,
            scale: scale.clamp(Self::LEAST, Self::MOST),
            ..self
        }
    }

    /// Larger by a quarter than it is seen now. On the way it stands once at exactly 100 percent.
    #[must_use]
    pub fn nearer(self) -> Self {
        self.by(1.0)
    }

    /// Smaller by the same step.
    #[must_use]
    pub fn farther(self) -> Self {
        self.by(-1.0)
    }

    /// So many steps nearer, also parts of one.
    fn by(self, steps: f32) -> Self {
        let next = self.scale * Self::STEP.powf(steps);
        let passes =
            (self.scale - 0.999) * (next - 1.001) < 0.0 && (self.scale - 1.0).abs() > 0.001;
        // One that fits may lie beyond the limits. It never goes the wrong way from there.
        let next = match steps > 0.0 {
            _ if passes => 1.0,
            true => next.min(Self::MOST).max(self.scale),
            false => next.max(Self::LEAST).min(self.scale),
        };
        Self {
            fit: false,
            scale: next,
            ..self
        }
    }

    /// Whether [`nearer`](Self::nearer) changes something.
    pub fn can_nearer(self) -> bool {
        self.scale < Self::MOST
    }

    /// Whether [`farther`](Self::farther) changes something.
    pub fn can_farther(self) -> bool {
        self.scale > Self::LEAST
    }

    /// As large as there is room for, or at 100 percent if it was so already.
    #[must_use]
    pub fn fitted(self) -> Self {
        Self {
            fit: !self.fit,
            scale: if self.fit { 1.0 } else { self.scale },
            ..self
        }
    }

    /// Turned by a quarter to the right, or to the left.
    #[must_use]
    pub fn turned(self, right: bool) -> Self {
        Self {
            turns: (self.turns % 4 + if right { 1 } else { 3 }) % 4,
            ..self
        }
    }

    /// How large it is in percent, for the words beside it.
    pub fn percent(self) -> u32 {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a small number that is never below zero"
        )]
        let percent = (self.scale * 100.0).round() as u32;
        percent
    }

    fn angle(self) -> f32 {
        FRAC_PI_2 * f32::from(self.turns % 4)
    }

    /// The scale at which it is drawn, with this size as it lies there.
    fn shown(self, size: Size, room: Size) -> f32 {
        if !self.fit {
            return self.scale;
        }
        let ways = (room.width / size.width).min(room.height / size.height);
        if ways.is_finite() {
            ways.clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// The size of the picture as it lies there.
    fn lying(self, size: Size) -> Size {
        if self.turns % 2 == 1 {
            Size::new(size.height, size.width)
        } else {
            size
        }
    }
}

/// A picture that somebody can enlarge and move. Made by [`viewer`].
pub struct Viewer<'a, Message> {
    label: String,
    picture: Handle,
    view: View,
    on_change: Box<dyn Fn(View) -> Message + 'a>,
    words: Option<String>,
    filter: FilterMethod,
    id: Option<Id>,
    look: Option<look::Viewer>,
}

/// A picture that fills the room it gets. The label says what is on it, for whoever cannot see it.
///
/// Ctrl with the wheel and two fingers enlarge it, and what is below the pointer stays there. The mouse
/// and one finger move it, and so does the wheel. With the keyboard on it, Plus, Minus and F change its size
/// and the arrows, Page up and Page down move it.
pub fn viewer<'a, Message>(
    label: impl Into<String>,
    picture: impl Into<Handle>,
    view: View,
    on_change: impl Fn(View) -> Message + 'a,
) -> Viewer<'a, Message> {
    Viewer {
        label: label.into(),
        picture: picture.into(),
        view,
        on_change: Box::new(on_change),
        words: None,
        filter: FilterMethod::default(),
        id: None,
        look: None,
    }
}

impl<Message> Viewer<'_, Message> {
    /// How large it is, in the language of the program, for whoever cannot see it. Else the percent.
    #[must_use]
    pub fn words(mut self, words: impl Into<String>) -> Self {
        self.words = Some(words.into());
        self
    }

    /// How it is enlarged: softly, or with every dot to be seen as a square.
    #[must_use]
    pub fn filter(mut self, filter: FilterMethod) -> Self {
        self.filter = filter;
        self
    }

    /// Lets an operation find it, and keeps it the same one when its label changes.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Viewer) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<Viewer<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Handle = Handle> + text::Renderer<Font = Font> + 'a,
{
    fn from(viewer: Viewer<'a, Message>) -> Self {
        let look = viewer.look.unwrap_or_default();
        let room = Rc::new(Cell::new(Size::ZERO));
        let sheet = Sheet {
            picture: viewer.picture.clone(),
            view: viewer.view,
            filter: viewer.filter,
            room: Rc::clone(&room),
            corner: look.corner,
        };
        let bar = || {
            Scrollbar::new()
                .width(look.bar.0)
                .scroller_width(look.bar.1)
        };
        let paint = look.paint.clone();
        let inside = Scrollable::with_direction(
            Element::new(sheet),
            Direction::Both {
                vertical: bar(),
                horizontal: bar(),
            },
        )
        .width(iced_core::Length::Fill)
        .height(iced_core::Length::Fill)
        .style(move |theme, status| paint.style(theme, status));
        let inside: Element<'a, Message, R> = scrollable_on(inside, &look);
        let words = viewer
            .words
            .unwrap_or_else(|| format!("{}\u{a0}%", viewer.view.percent()));
        let mut stop = Stop::choice(inside, viewer.label.clone(), None, None)
            .role(Role::Image)
            .value(words)
            .look(look.focus);
        if let Some(id) = viewer.id {
            stop = stop.id(id);
        }
        Element::new(Frame {
            content: stop.into(),
            picture: viewer.picture,
            view: viewer.view,
            on_change: viewer.on_change,
            room,
            inset: look.inset,
            corner: look.corner,
        })
    }
}

/// With room for the ring round it, so that it never lies on the picture.
fn scrollable_on<'a, Message, R>(
    inside: scrollable::Scrollable<'a, Message, iced_core::Theme, R>,
    look: &look::Viewer,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let ground = look.ground.clone();
    Container::new(inside)
        .padding(look.inset)
        .style(move |theme| ground.style(theme, ()))
        .into()
}

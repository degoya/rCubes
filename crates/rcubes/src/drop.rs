//! Files that are dragged into the window from another program.
//!
//! ```
//! use std::path::Path;
//! use rcubes::Element;
//! use rcubes::drop::{Files, area};
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Came(Files),
//!     Choose,
//! }
//!
//! fn only_pictures(file: &Path) -> Result<(), String> {
//!     let is_one = file.extension().is_some_and(|end| end == "png");
//!     is_one.then_some(()).ok_or_else(|| "Only pictures fit here".to_owned())
//! }
//!
//! fn view<'a>() -> Element<'a, Message> {
//!     area("Drag pictures here", "Let go to add them", Message::Came)
//!         .takes(only_pictures)
//!         .button("Choose files…", Message::Choose)
//!         .into()
//! }
//! ```
//!
//! iced says only that a file is over the window, not where. So a window should show one place for files at
//! a time. If there are several, the first one that is enabled gets them. With Wayland no window hears of
//! files (winit 0.30), so there is always the button, or another way.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use iced_core::text::Renderer;
use iced_core::{Alignment, Font, Length};
use iced_widget::{Column, Container, Text, container};

use crate::access::Role;
use crate::focus::Marked;
use crate::icon::{Icon, icon};
use crate::input::{self, problem};
use crate::notice::said;
use crate::text::{Cut, Size, muted, shortened};
use crate::theme::space;
use crate::{Element, look};

#[cfg(test)]
mod tests;
mod widget;

use widget::Catch;

/// What was let go over the window, all of it together.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Files {
    /// Those that fit, in the order in which the system gave them.
    pub taken: Vec<PathBuf>,
    /// Those that do not, each with the reason.
    pub refused: Vec<(PathBuf, String)>,
}

/// Whether a file fits, else the reason in the language of the program.
type Takes<'a> = Box<dyn Fn(&Path) -> Result<(), String> + 'a>;

/// A place for files. Made by [`area`] or [`over`].
pub struct Drop<'a, Message, Renderer = iced_widget::Renderer> {
    content: Content<'a, Message, Renderer>,
    over: String,
    takes: Takes<'a>,
    on_drop: Box<dyn Fn(Files) -> Message + 'a>,
    enabled: bool,
    look: Option<look::Drop>,
}

enum Content<'a, Message, Renderer> {
    /// What the program shows there.
    Page(Element<'a, Message, Renderer>),
    Area(Area<Message>),
}

struct Area<Message> {
    words: String,
    button: Option<(Marked, Message)>,
    help: Option<String>,
    error: Option<String>,
    height: Length,
}

/// A frame that says that files can be dragged there. `words` stand in it, and `over` instead of them while
/// files are over the window. Give it a [`button`](Drop::button), because not everybody can drag.
pub fn area<'a, Message, Renderer>(
    words: impl Into<String>,
    over: impl Into<String>,
    on_drop: impl Fn(Files) -> Message + 'a,
) -> Drop<'a, Message, Renderer> {
    let area = Area {
        words: words.into(),
        button: None,
        help: None,
        error: None,
        height: Length::Shrink,
    };
    of(Content::Area(area), over.into(), Box::new(on_drop))
}

/// Takes files anywhere on this part of the window. Nothing of it can be seen until files are over the
/// window. Then the part is dimmed and the words lie on it. The program shows another way beside it, such as
/// a button that opens the window of the system for choosing files.
pub fn over<'a, Message, Renderer>(
    content: impl Into<Element<'a, Message, Renderer>>,
    words: impl Into<String>,
    on_drop: impl Fn(Files) -> Message + 'a,
) -> Drop<'a, Message, Renderer> {
    of(
        Content::Page(content.into()),
        words.into(),
        Box::new(on_drop),
    )
}

fn of<'a, Message, Renderer>(
    content: Content<'a, Message, Renderer>,
    over: String,
    on_drop: Box<dyn Fn(Files) -> Message + 'a>,
) -> Drop<'a, Message, Renderer> {
    Drop {
        content,
        over,
        takes: Box::new(|_| Ok(())),
        on_drop,
        enabled: true,
        look: None,
    }
}

impl<'a, Message, Renderer> Drop<'a, Message, Renderer> {
    /// Which files fit, and why another one does not. If none of them does, the reason shows already
    /// while they are over the window. The function gets only the path; whatever needs a look into the
    /// file is for the program to do afterwards.
    #[must_use]
    pub fn takes(mut self, takes: impl Fn(&Path) -> Result<(), String> + 'a) -> Self {
        self.takes = Box::new(takes);
        self
    }

    /// Whether it takes anything now.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn in_area(mut self, change: impl FnOnce(&mut Area<Message>)) -> Self {
        if let Content::Area(area) = &mut self.content {
            change(area);
        }
        self
    }

    /// A button in an [`area`] that does the same without dragging.
    #[must_use]
    pub fn button(self, words: impl Into<Marked>, message: Message) -> Self {
        let button = Some((words.into(), message));
        self.in_area(|area| area.button = button)
    }

    /// A line below an [`area`], such as what fits.
    #[must_use]
    pub fn help(self, help: impl Into<String>) -> Self {
        let help = Some(help.into());
        self.in_area(|area| area.help = help)
    }

    /// What was wrong with the last files, below an [`area`].
    #[must_use]
    pub fn error(self, error: Option<impl Into<String>>) -> Self {
        let error = error.map(Into::into);
        self.in_area(|area| area.error = error)
    }

    /// How high the frame of an [`area`] is, else as high as what is in it.
    #[must_use]
    pub fn height(self, height: impl Into<Length>) -> Self {
        let height = height.into();
        self.in_area(|area| area.height = height)
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Drop) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<Drop<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(drop: Drop<'a, Message, R>) -> Self {
        let Drop {
            content,
            over,
            takes,
            on_drop,
            enabled,
            look,
        } = drop;
        let is_area = matches!(content, Content::Area(_));
        let look = Rc::new(look.unwrap_or_else(|| {
            if is_area {
                look::Drop::in_frame()
            } else {
                look::Drop::default()
            }
        }));
        let (content, below) = match content {
            Content::Page(content) => (content, None),
            Content::Area(mut area) => {
                let below = (area.error.take(), area.help.take());
                (frame(area, enabled, &look), Some(below))
            }
        };
        let cover_look = Rc::clone(&look);
        let caught = Element::new(Catch {
            content,
            cover: None,
            words: over,
            takes,
            on_drop,
            enabled,
            draw: Box::new(move |words, fits| cover(words, fits, is_area, &cover_look)),
        });
        let Some((error, help)) = below else {
            return caught;
        };
        let help = help.map(|help| {
            let words = shortened(help).size(Size::Note).style(muted);
            words.cut(Cut::Lines(u16::MAX))
        });
        Column::new()
            .push(caught)
            .push(error.map(problem))
            .push(help)
            .spacing(space::TINY)
            .into()
    }
}

/// The frame, its words and its button.
fn frame<'a, Message, R>(
    area: Area<Message>,
    enabled: bool,
    look: &look::Drop,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    let button = area.button.map(|(words, message)| {
        let button = input::button(words, enabled.then_some(message));
        match &look.button {
            Some(look) => button.look(look.clone()),
            None => button,
        }
    });
    let words = Text::new(area.words.clone())
        .align_x(Alignment::Center)
        .style(muted);
    let inside = Column::new()
        .push(icon(look.sign, look.icon).style(muted))
        .push(words)
        .push(button)
        .spacing(space::SMALL)
        .align_x(Alignment::Center);
    let ground = look.frame.clone();
    let framed = Container::new(inside)
        .padding(space::LARGE)
        .center_x(Length::Fill)
        .align_y(Alignment::Center)
        .height(area.height)
        .style(move |theme| ground.style(theme, enabled));
    said(framed, Role::Group, area.words, None, None)
}

/// What lies over it while files are over the window.
fn cover<'a, Message, R>(
    words: String,
    fits: bool,
    is_area: bool,
    look: &look::Drop,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    let shown = Text::new(words.clone()).align_x(Alignment::Center);
    let shown = match look.text {
        Some(size) => shown.size(size),
        None => shown,
    };
    let sign = if fits { look.sign } else { Icon::Error.into() };
    let sign = look.signs.then(|| icon(sign, look.icon));
    let inside = Column::new()
        .push(sign)
        .push(shown)
        .spacing(space::SMALL)
        .align_x(Alignment::Center);
    let hint = look.hint.clone();
    let hint = Container::new(inside)
        .padding(look.padding)
        .style(move |theme| hint.style(theme, fits));
    let ground = look.cover.clone();
    let edge = if is_area { 0.0 } else { space::LARGE };
    let whole = Container::new(hint)
        .padding(if look.signs { edge } else { 0.0 })
        .center(Length::Fill)
        .style(move |theme| -> container::Style { ground.style(theme, fits) });
    said(whole, Role::Status, words, None, None)
}

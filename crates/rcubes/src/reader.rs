//! Lets the screen readers of Windows and Linux read the windows of a program and use them.
//!
//! What a reader hears is what every block tells already, see [`access`](crate::access). A program does three
//! things:
//!
//! - It runs [`start`] once, or [`listen`] when it opens its windows itself.
//! - It opens its windows with [`open()`], or gives its first one the [`settings`]. Windows wants to know of
//!   a reader before a window is seen.
//! - It puts a [`Window`] round everything in each of them, outside of [`focus::Window`](crate::focus::Window).
//!
//! ```no_run
//! use iced_runtime::Task;
//!
//! # type Element<'a> = rcubes::Element<'a, ()>;
//! # struct App;
//! # fn page(_: &App) -> Element<'_> { iced_widget::Space::new().into() }
//! fn boot() -> (App, Task<()>) {
//!     (App, rcubes::reader::start())
//! }
//!
//! fn view(app: &App) -> Element<'_> {
//!     let page = rcubes::focus::Window::new(page(app));
//!     rcubes::reader::Window::new(page, "Notes").into()
//! }
//! ```
//!
//! Without [`start`] or [`listen`] nothing of it runs, so a program can leave the choice to its user. With it,
//! but without a reader, a picture costs one look at a number.
//!
//! On a Mac and on other systems all of this compiles and does nothing.

use iced_core::keyboard;
use iced_core::window::{self, Settings};
use iced_core::{Clipboard, Event, Layout, Rectangle, Shell, Theme, Widget, layout, mouse, widget};
use iced_runtime::Task;
use iced_runtime::window as windows;

use crate::Element;

#[cfg(any(windows, target_os = "linux"))]
mod act;
#[cfg(any(windows, target_os = "linux"))]
mod collect;
#[cfg(any(windows, target_os = "linux"))]
mod live;
#[cfg(any(windows, target_os = "linux"))]
mod seat;
#[cfg(all(feature = "rich", any(windows, target_os = "linux")))]
mod text;
#[cfg(any(windows, target_os = "linux"))]
mod tree;

#[cfg(not(any(windows, target_os = "linux")))]
#[path = "reader/still.rs"]
mod live;
#[cfg(not(any(windows, target_os = "linux")))]
use live as seat;

#[cfg_attr(test, path = "reader/system/noted.rs")]
#[cfg_attr(all(windows, not(test)), path = "reader/system/windows.rs")]
#[cfg_attr(all(target_os = "linux", not(test)), path = "reader/system/linux.rs")]
#[cfg(any(windows, target_os = "linux"))]
mod system;

#[cfg(all(test, any(windows, target_os = "linux")))]
mod tests;
#[cfg(all(test, feature = "rich", any(windows, target_os = "linux")))]
mod text_tests;

/// Goes round everything in a window, so that a screen reader can read and use it. It changes nothing of how the
/// window looks and behaves.
///
/// It stays round the content for as long as the window is open. What is told is what
/// [`access::tree`](crate::access::tree) finds. While a dialog is open only the dialog is told, and what gives
/// notice, such as a toast.
pub struct Window<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    title: String,
    id: Option<window::Id>,
    scale: f32,
}

impl<'a, Message, Renderer> Window<'a, Message, Renderer> {
    /// Tells this content. The title is that of the window.
    pub fn new(
        content: impl Into<Element<'a, Message, Renderer>>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            content: content.into(),
            title: title.into(),
            id: None,
            scale: 1.0,
        }
    }

    /// Which window it is. A program with one window does not need it.
    #[must_use]
    pub fn id(mut self, id: window::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// How much larger the program draws than the system asks for, if it does.
    #[must_use]
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

/// [`listen`] for a program with one window that iced opens: it also makes that window known, and shows it when the
/// [`settings`] kept it hidden. The program returns it once, when it starts. On Windows no reader finds a first window
/// that was opened without them.
pub fn start<T: Send + 'static>() -> Task<T> {
    if !HIDES {
        return listen();
    }
    // One without them is seen already, and the system's side panics for such a one.
    let Some(first) = seat::first() else {
        return listen();
    };
    let first = windows::oldest().then(move |id| match id {
        Some(id) if first.visible => shown(id, first.full),
        Some(id) => known(id),
        None => Task::none(),
    });
    Task::batch([first, listen()])
}

/// Waits for screen readers for as long as the program runs. The program returns it once, when it starts, together
/// with what [`open()`]s its windows.
pub fn listen<T: Send + 'static>() -> Task<T> {
    seat::listen()
}

/// The settings for the window that iced opens for the program. On Windows it is hidden until [`start`] shows it.
#[must_use]
pub fn settings(settings: Settings) -> Settings {
    seat::remember(seat::First {
        visible: settings.visible,
        full: settings.fullscreen,
    });
    Settings {
        visible: settings.visible && !HIDES,
        ..settings
    }
}

/// Opens a window that screen readers can find, as [`iced_runtime::window::open`] opens any other.
pub fn open(settings: Settings) -> (window::Id, Task<window::Id>) {
    if !HIDES {
        return windows::open(settings);
    }
    let (visible, full) = (settings.visible, settings.fullscreen);
    let (id, opened) = windows::open(Settings {
        visible: false,
        ..settings
    });
    let shown = opened.then(move |id| {
        let known = if visible { shown(id, full) } else { known(id) };
        known.chain(Task::done(id))
    });
    (id, shown)
}

/// Whether a window has to be known before it is first seen.
const HIDES: bool = cfg!(windows);

/// Makes a hidden window known to the system.
fn known<T: Send + 'static>(id: window::Id) -> Task<T> {
    windows::run(id, move |window| live::attach(id, window)).then(|()| Task::none())
}

/// The same, and shows it.
fn shown<T: Send + 'static>(id: window::Id, full: bool) -> Task<T> {
    let mode = if full {
        window::Mode::Fullscreen
    } else {
        window::Mode::Windowed
    };
    known(id).chain(windows::set_mode(id, mode))
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Window<'_, Message, Renderer>
where
    Renderer: iced_core::text::Renderer,
{
    pass_on!(children, size, operate, mouse_interaction, draw, overlay);

    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<live::State>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(live::State::default())
    }

    fn diff(&self, tree: &mut widget::Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut widget::Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        tree.state.downcast_mut::<live::State>().size = limits.max();
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, limits)
    }

    fn update(
        &mut self,
        tree: &mut widget::Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<live::State>();
        if let Event::Keyboard(keyboard::Event::ModifiersChanged(held)) = event {
            state.held = *held;
        }
        if let Event::Window(event) = event {
            let size = state.size;
            let instead = state.hear(
                event,
                live::Told {
                    title: &self.title,
                    id: self.id,
                    scale: self.scale,
                },
                live::View {
                    content: &mut self.content,
                    tree: &mut tree.children[0],
                    layout,
                    size,
                    renderer,
                    #[cfg(all(feature = "rich", any(windows, target_os = "linux")))]
                    texts: Vec::new(),
                },
                clipboard,
                shell,
            );
            if instead {
                return;
            }
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }
}

impl<'a, Message, Renderer> From<Window<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::text::Renderer + 'a,
{
    fn from(window: Window<'a, Message, Renderer>) -> Self {
        Self::new(window)
    }
}

//! The look of a title bar and of the edges of a window.

use iced_core::{Border, Color, Font, Padding, Pixels, Theme};
use iced_widget::button::{self, Status};
use iced_widget::container::Style;

use super::{Button, Paint};
use crate::theme::{Colors, Role, space};

/// How a title bar is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct WindowStatus {
    /// The window has the keyboard.
    pub active: bool,
    /// The window has the whole screen.
    pub maximized: bool,
}

/// How a program draws its title bar, for [`TitleBar::look`](crate::title::TitleBar::look).
#[derive(Debug, Clone)]
pub struct TitleBar {
    pub(crate) paint: Paint<WindowStatus, Style>,
    pub(crate) button: Button,
    pub(crate) close: Button,
    pub(crate) height: f32,
    pub(crate) padding: Padding,
    pub(crate) spacing: f32,
    pub(crate) gap: f32,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) icon: Pixels,
}

/// A flat button that gets a ground under the pointer: `danger` that of a warning.
fn flat(danger: bool) -> Button {
    let style = move |theme: &Theme, status: Status| {
        let colors = Colors::of(theme);
        let (ground, words) = match status {
            Status::Active | Status::Disabled => (None, colors.get(Role::Text)),
            Status::Hovered | Status::Pressed if danger => {
                let danger = colors.get(Role::Danger);
                (Some(danger), danger.on())
            }
            Status::Hovered | Status::Pressed => {
                (Some(colors.get(Role::Selection)), colors.get(Role::Text))
            }
        };
        button::Style {
            background: ground.map(|ground| Color::from(ground).into()),
            text_color: words.into(),
            ..button::Style::default()
        }
    };
    // no-keyboard: only the look of one
    Button::new(style).padding([7.0, 15.0]).icon(16.0, 0.0)
}

impl Default for TitleBar {
    /// That of `rcubes`: the ground of a card, and weaker words while another window has the keyboard.
    fn default() -> Self {
        Self::new(|theme, status| {
            let colors = Colors::of(theme);
            let (ground, words) = if status.active {
                (Role::Surface, Role::Text)
            } else {
                (Role::Background, Role::TextMuted)
            };
            Style::default()
                .background(Color::from(colors.get(ground)))
                .color(Color::from(colors.get(words)))
        })
    }
}

impl TitleBar {
    /// Painted like this: the ground, and the colour of the title and its sign.
    pub fn new(style: impl Fn(&Theme, WindowStatus) -> Style + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            button: flat(false),
            close: flat(true),
            height: 34.0,
            padding: Padding::ZERO.left(space::MEDIUM),
            spacing: space::SMALL,
            gap: 0.0,
            text: None,
            font: None,
            icon: Pixels(16.0),
        }
    }

    /// The buttons, and the one that closes the window.
    #[must_use]
    pub fn buttons(mut self, button: Button, close: Button) -> Self {
        (self.button, self.close) = (button, close);
        self
    }

    /// How high the bar is, unless something in it is higher.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Between the edges and what is in it.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Between the parts, and between the buttons.
    #[must_use]
    pub fn spacing(mut self, parts: f32, buttons: f32) -> Self {
        (self.spacing, self.gap) = (parts, buttons);
        self
    }

    /// The size of the title, else that of a note.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// The font of the title, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// The size of the sign before the title.
    #[must_use]
    pub fn icon(mut self, size: impl Into<Pixels>) -> Self {
        self.icon = size.into();
        self
    }
}

/// How a program draws the line round its window, for
/// [`WindowFrame::look`](crate::title::WindowFrame::look).
#[derive(Debug, Clone)]
pub struct WindowFrame {
    pub(crate) paint: Paint<(), Border>,
}

impl Default for WindowFrame {
    /// That of `rcubes`: one dot in the colour of borders.
    fn default() -> Self {
        Self::new(|theme| {
            let color = Colors::of(theme).get(Role::Border);
            Border::default().width(1.0).color(Color::from(color))
        })
    }
}

impl WindowFrame {
    /// A line like this. A window without a frame of the system has no round corners by itself.
    pub fn new(line: impl Fn(&Theme) -> Border + 'static) -> Self {
        Self {
            paint: Paint::new(move |theme, ()| line(theme)),
        }
    }
}

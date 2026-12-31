//! The look of the toasts and of the message bar.

use iced_core::{Color, Font, Padding, Pixels, Theme, border};
use iced_widget::container::{self, Style};

use super::{Button, Focus, Paint, Tooltip};
use crate::icon::{Glyph, Icon};
use crate::notice::Kind;
use crate::theme::{Colors, RADIUS, RADIUS_LARGE, Role, space};

/// The words and the buttons, which both have.
#[derive(Debug, Clone)]
pub(crate) struct Says {
    pub text: Option<Pixels>,
    pub font: Option<Font>,
    /// How wide the words get.
    pub widest: f32,
    /// In boxes, because most programs have only some of them.
    pub action: Option<Box<Button>>,
    pub close: Option<Box<(Glyph, Button)>>,
    pub focus: Option<Focus>,
}

impl Says {
    const USUAL: Self = Self {
        text: None,
        font: None,
        widest: f32::INFINITY,
        action: None,
        close: None,
        focus: None,
    };
}

/// How a program draws its toasts, for [`Toasts::look`](crate::notice::Toasts::look).
#[derive(Debug, Clone)]
pub struct Toasts {
    pub(crate) ground: Paint<(), Style>,
    pub(crate) says: Says,
    pub(crate) padding: Padding,
    pub(crate) spacing: f32,
    pub(crate) widest: f32,
    pub(crate) fills: bool,
    pub(crate) narrow: f32,
    pub(crate) margin: Padding,
}

impl Default for Toasts {
    /// That of `rcubes`: a surface with an edge, always as wide as it gets.
    fn default() -> Self {
        Self::new(|theme| {
            let colors = Colors::of(theme);
            let edge = border::rounded(RADIUS_LARGE).width(1.0);
            container::background(Color::from(colors.get(Role::Surface)))
                .border(edge.color(colors.field_border()))
        })
        .fills()
    }
}

impl Toasts {
    /// On a ground painted like this, and only as wide as the words and the buttons need.
    pub fn new(ground: impl Fn(&Theme) -> Style + 'static) -> Self {
        Self {
            ground: Paint::new(move |theme, ()| ground(theme)),
            says: Says::USUAL,
            padding: [space::SMALL, space::MEDIUM].into(),
            spacing: space::SMALL,
            widest: 440.0,
            fills: false,
            narrow: 260.0,
            margin: space::HUGE.into(),
        }
    }

    /// Between the edge and what is inside.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Between the words and the buttons.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// How wide a toast gets, with its padding.
    #[must_use]
    pub fn widest(mut self, width: f32) -> Self {
        self.widest = width;
        self
    }

    /// It is always as wide as it gets, also with few words.
    #[must_use]
    pub fn fills(mut self) -> Self {
        self.fills = true;
        self
    }

    /// How wide the words get. Without this they take what the buttons leave.
    #[must_use]
    pub fn words(mut self, width: f32) -> Self {
        self.says.widest = width;
        self
    }

    /// With less room than this its button stands below the words, with 0 never.
    #[must_use]
    pub fn narrow(mut self, width: f32) -> Self {
        self.narrow = width;
        self
    }

    /// Between a toast and the edges of the window.
    #[must_use]
    pub fn margin(mut self, margin: impl Into<Padding>) -> Self {
        self.margin = margin.into();
        self
    }

    /// The size of the words, else that of the program.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.says.text = Some(size.into());
        self
    }

    /// The font of the words, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.says.font = Some(font);
        self
    }

    /// Its button.
    #[must_use]
    pub fn button(mut self, button: Button) -> Self {
        self.says.action = Some(Box::new(button));
        self
    }

    /// The button that puts it away, and its sign.
    #[must_use]
    pub fn close(mut self, sign: impl Into<Glyph>, button: Button) -> Self {
        self.says.close = Some(Box::new((sign.into(), button)));
        self
    }

    /// What both buttons have to do with the keyboard, else what their own looks say. With
    /// [`Focus::Program`] no key and no letter gets to a toast, and the program has to offer its way
    /// back in another way, such as Ctrl+Z.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.says.focus = Some(focus);
        self
    }
}

/// How a program draws its message bar, for [`Bar::look`](crate::notice::Bar::look).
#[derive(Debug, Clone)]
pub struct MessageBar {
    pub(crate) ground: Paint<Kind, Style>,
    pub(crate) sign: Paint<Kind, Color>,
    pub(crate) says: Says,
    pub(crate) padding: Padding,
    pub(crate) spacing: f32,
    pub(crate) between: f32,
    /// The cross stands with the buttons and has their distance.
    pub(crate) together: bool,
    pub(crate) lines: f32,
    pub(crate) icon: Pixels,
    pub(crate) narrow: f32,
    pub(crate) more: Option<Box<Button>>,
    pub(crate) signs: Option<[Glyph; 2]>,
    pub(crate) tip: Option<Box<Tooltip>>,
}

impl Default for MessageBar {
    /// That of `rcubes`: a surface with an edge in the colour of the most important message.
    fn default() -> Self {
        let color = |theme: &Theme, kind: Kind| Color::from(kind.color(&Colors::of(theme)));
        let ground = move |theme: &Theme, kind| {
            let edge = border::rounded(RADIUS).width(1.0);
            container::background(Color::from(Colors::of(theme).get(Role::Surface)))
                .border(edge.color(color(theme, kind)))
        };
        Self {
            together: false,
            ..Self::new(ground, color)
        }
    }
}

impl MessageBar {
    /// On a ground painted like this, with the icons in this colour. The ground gets the kind of the
    /// most important message, an icon that of its own.
    pub fn new(
        ground: impl Fn(&Theme, Kind) -> Style + 'static,
        icon: impl Fn(&Theme, Kind) -> Color + 'static,
    ) -> Self {
        Self {
            ground: Paint::new(ground),
            sign: Paint::new(icon),
            says: Says::USUAL,
            padding: [space::SMALL, space::MEDIUM].into(),
            spacing: space::SMALL,
            between: space::SMALL,
            together: true,
            lines: space::SMALL,
            icon: Pixels(20.0),
            narrow: 520.0,
            more: None,
            signs: Some([Icon::Expand.into(), Icon::Collapse.into()]),
            tip: None,
        }
    }

    /// Between the edge and what is inside.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Between the icon, the words and the buttons, and between two buttons.
    #[must_use]
    pub fn spacing(mut self, parts: f32, buttons: f32) -> Self {
        (self.spacing, self.between) = (parts, buttons);
        self
    }

    /// Between two messages when all of them show.
    #[must_use]
    pub fn lines(mut self, gap: f32) -> Self {
        self.lines = gap;
        self
    }

    /// How wide the words get. Without this they take what the buttons leave.
    #[must_use]
    pub fn words(mut self, width: f32) -> Self {
        self.says.widest = width;
        self
    }

    /// With less room than this the buttons stand below the words, with 0 never.
    #[must_use]
    pub fn narrow(mut self, width: f32) -> Self {
        self.narrow = width;
        self
    }

    /// The size of the words, else that of the program.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.says.text = Some(size.into());
        self
    }

    /// The font of the words, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.says.font = Some(font);
        self
    }

    /// The size of the icon before the words.
    #[must_use]
    pub fn icon(mut self, size: impl Into<Pixels>) -> Self {
        self.icon = size.into();
        self
    }

    /// The button of a message.
    #[must_use]
    pub fn button(mut self, button: Button) -> Self {
        self.says.action = Some(Box::new(button));
        self
    }

    /// The button that shows the other messages.
    #[must_use]
    pub fn more(mut self, button: Button) -> Self {
        self.more = Some(Box::new(button));
        self
    }

    /// The signs of that button while the others are hidden and while they show, or `None` for its
    /// words alone.
    #[must_use]
    pub fn signs(mut self, signs: Option<[Glyph; 2]>) -> Self {
        self.signs = signs;
        self
    }

    /// The button that puts the bar away, and its sign.
    #[must_use]
    pub fn close(mut self, sign: impl Into<Glyph>, button: Button) -> Self {
        self.says.close = Some(Box::new((sign.into(), button)));
        self
    }

    /// A hint with the name of that button.
    #[must_use]
    pub fn tip(mut self, tip: Tooltip) -> Self {
        self.tip = Some(Box::new(tip));
        self
    }

    /// What all its buttons have to do with the keyboard, else what their own looks say.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.says.focus = Some(focus);
        self
    }
}

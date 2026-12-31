//! The look of a menu bar.

use iced_core::text::Shaping;
use iced_core::{Border, Color, Font, Pixels, Theme};

use super::{Focus, Menu, Paint, Ring};
use crate::theme::{Colors, Density, RADIUS, Role, space};

/// How a title is now, or the button behind them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TitleStatus {
    /// Its menu is open, or the keyboard is on it.
    pub open: bool,
    /// The pointer is on it.
    pub hovered: bool,
    /// The bar cannot be used now.
    pub disabled: bool,
}

/// The colours of a title.
#[derive(Debug, Clone, Copy, Default)]
pub struct TitleStyle {
    /// Behind the words.
    pub ground: Option<Color>,
    /// The edge and the corners of that ground.
    pub border: Border,
    /// The words and the sign of the button.
    pub text: Color,
}

impl TitleStyle {
    /// Those of `rcubes`, for `..TitleStyle::of(theme, status)`.
    pub fn of(theme: &Theme, status: TitleStatus) -> Self {
        let colors = Colors::of(theme);
        let color = |role| Color::from(colors.get(role));
        let lit = (status.open || status.hovered) && !status.disabled;
        Self {
            ground: lit.then(|| color(Role::Selection)),
            border: Border::default().rounded(RADIUS),
            text: if status.disabled {
                color(Role::TextMuted).scale_alpha(0.7)
            } else {
                color(Role::Text)
            },
        }
    }
}

/// How a program draws its menu bar, for [`MenuBar::look`](crate::menu_bar::MenuBar::look).
#[derive(Debug, Clone)]
pub struct MenuBar {
    pub(crate) paint: Paint<TitleStatus, TitleStyle>,
    pub(crate) height: f32,
    pub(crate) sides: f32,
    pub(crate) spacing: f32,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) shaping: Shaping,
    pub(crate) focus: Focus,
    pub(crate) dots: bool,
    pub(crate) letters: bool,
    pub(crate) stands: Option<(f32, f32)>,
    pub(crate) menu: Menu,
}

impl MenuBar {
    /// That of `rcubes`.
    pub(crate) fn usual(density: Density) -> Self {
        let ring = Ring {
            gap: -2.0,
            width: 2.0,
            radius: RADIUS,
            color: None,
        };
        Self {
            paint: Paint::new(TitleStyle::of),
            height: density.control(),
            sides: space::TINY,
            spacing: 10.0,
            text: None,
            font: None,
            shaping: Shaping::Advanced,
            focus: Focus::Ring(ring),
            dots: true,
            letters: false,
            stands: None,
            menu: Menu::usual(density),
        }
    }

    /// Painted like this, with these menus. Nothing but the colours tells that the bar cannot be used:
    /// the dots of `rcubes` are off.
    pub fn new(title: impl Fn(&Theme, TitleStatus) -> TitleStyle + 'static, menu: Menu) -> Self {
        Self {
            paint: Paint::new(title),
            shaping: Shaping::default(),
            dots: false,
            menu,
            ..Self::usual(Density::default())
        }
    }

    /// How high a title is, and the room left and right of its words. A title is never narrower than
    /// 24 dots.
    #[must_use]
    pub fn title(mut self, height: f32, sides: f32) -> Self {
        (self.height, self.sides) = (height, sides);
        self
    }

    /// Between two titles, else 10 dots.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Between a title and its menu, and how near a menu comes to the edge of the window. Else both are 4.
    #[must_use]
    pub fn menu_at(mut self, gap: f32, edge: f32) -> Self {
        self.stands = Some((gap, edge));
        self
    }

    /// The size of the words, else that of the program.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// The font of the words, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// Sets the words with kerning. Else they are set as iced does it by default.
    #[must_use]
    pub fn kerning(mut self) -> Self {
        self.shaping = Shaping::Advanced;
        self
    }

    /// The letters of the titles are always underlined, not only while Alt is held or the keyboard is in
    /// the bar. For the entries there is [`Menu::letters`]. A bar that no key leads into has none.
    #[must_use]
    pub fn letters(mut self) -> Self {
        self.letters = true;
        self
    }

    /// The ring round the title that the keyboard is on. With [`Focus::Program`] no key leads into the bar,
    /// and its menus are those of the pointer.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}

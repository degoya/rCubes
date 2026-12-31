//! The look of a board.

use iced_core::{Color, Font, Pixels, Theme};

use super::{Focus, Paint};
use crate::theme::{Colors, Role};

/// The colours of a board.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoardStyle {
    /// What the items lie on.
    pub ground: Color,
    /// The lines of the grid.
    pub grid: Color,
    /// The ground of an item. One with a colour of its own has a little of that in it.
    pub item: Color,
    /// How much of its own colour that is.
    pub share: f32,
    /// The edge of an item without a colour of its own.
    pub edge: Color,
    /// The names, and the edge and the grips of what is chosen.
    pub text: Color,
    /// The lines that show what pulls, and the frame that chooses.
    pub guide: Color,
    /// The ground of the overview.
    pub map: Color,
    /// Whether the colour of an item is moved until it can be seen.
    pub readable: bool,
}

impl BoardStyle {
    /// Those of `rcubes`, for `..BoardStyle::of(theme)`.
    pub fn of(theme: &Theme) -> Self {
        let colors = Colors::of(theme);
        let color = |role| Color::from(colors.get(role));
        Self {
            ground: color(Role::Background),
            // They are a help and not to be louder than the items.
            grid: color(Role::Border).scale_alpha(0.4),
            item: color(Role::Surface),
            share: 0.18,
            edge: colors.field_border().into(),
            text: color(Role::Text),
            guide: colors.accent_text().into(),
            map: color(Role::Surface),
            readable: true,
        }
    }
}

/// How a program draws its boards, for [`Board::look`](crate::board::Board::look).
#[derive(Debug, Clone)]
pub struct Board {
    pub(crate) paint: Paint<(), BoardStyle>,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) radius: f32,
    pub(crate) focus: Focus,
}

impl Board {
    /// That of `rcubes`.
    pub(crate) fn usual() -> Self {
        Self::new(BoardStyle::of)
    }

    /// Painted like this.
    pub fn new(style: impl Fn(&Theme) -> BoardStyle + 'static) -> Self {
        Self {
            paint: Paint::new(move |theme, ()| style(theme)),
            text: None,
            font: None,
            radius: 6.0,
            focus: Focus::default(),
        }
    }

    /// How large the names are at 100 percent, else as large as the text of the program.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// The font of the names, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// How round the corners of a box are at 100 percent, else 6.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// What it has to do with the keyboard.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}

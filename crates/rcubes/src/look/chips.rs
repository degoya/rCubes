//! The look of entries that stand as chips in a field or a bar.

use iced_core::text::Shaping;
use iced_core::{Background, Border, Color, Font, Padding, Pixels, Theme, border};

use super::{Field, Paint, Tooltip};
use crate::icon::{Glyph, Icon};
use crate::input::usual_field;
use crate::theme::{Colors, Density, RADIUS, Role, space};

/// How a chip is now.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub struct ChipStatus {
    /// The keyboard is on it.
    pub chosen: bool,
    /// The pointer is on it.
    pub hovered: bool,
    /// Something is [wrong](crate::chips::Chip::wrong) with it. Its words say what.
    pub wrong: bool,
    /// It has a [note](crate::chips::Chip::note) behind its words.
    pub noted: bool,
    /// The whole field cannot be used.
    pub disabled: bool,
    /// It is dragged or was cut, and stands here until it is put elsewhere.
    pub held: bool,
    /// Its own [colour](crate::chips::Chip::color).
    pub color: Option<Color>,
}

/// The colours of a chip.
///
/// A later version may add some, so end yours with `..ChipStyle::default()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct ChipStyle {
    /// Its words.
    pub text: Color,
    /// Its cross.
    pub cross: Color,
    /// Behind it.
    pub ground: Option<Background>,
    /// Its edge and its corners.
    pub border: Border,
    /// The square of a chip with a [colour](crate::chips::Chip::color), else in that colour.
    pub square: Option<Color>,
    /// The edge and the corners of the square.
    pub square_border: Border,
}

/// How a program draws its chips, for [`Chips::look`](crate::chips::Chips::look) and
/// [`Filters::look`](crate::filter::Filters::look).
#[derive(Debug, Clone)]
pub struct Chips {
    pub(crate) field: Field,
    pub(crate) chip: Paint<ChipStatus, ChipStyle>,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) shaping: Shaping,
    pub(crate) height: f32,
    pub(crate) sides: (f32, f32),
    /// How large the cross is, and how far away from the words.
    pub(crate) cross: (f32, f32),
    pub(crate) sign: Glyph,
    /// How large the square of a colour is, and how far away from the words.
    pub(crate) square: (f32, f32),
    /// The number of the chips without room in a line.
    pub(crate) more: Option<Paint<(), Color>>,
    /// Before the text that is typed.
    pub(crate) inset: f32,
    pub(crate) gap: f32,
    pub(crate) widest: f32,
    /// The room that is left to type.
    pub(crate) typing: f32,
    pub(crate) lines: f32,
    /// All stand in one line, which scrolls to the side.
    pub(crate) one_line: bool,
    pub(crate) tip: Option<Tooltip>,
}

impl ChipStyle {
    /// That of `rcubes`, for `..ChipStyle::of(theme, status)`.
    pub fn of(theme: &Theme, status: ChipStatus) -> Self {
        let colors = Colors::of(theme);
        let color = |role| Color::from(colors.get(role));
        let edge = if status.chosen {
            colors.accent_text().into()
        } else if status.wrong {
            color(Role::Danger)
        } else if status.noted {
            colors.accent_text().into()
        } else if status.hovered && !status.disabled {
            color(Role::Text)
        } else {
            colors.field_border().into()
        };
        Self {
            text: if status.disabled || status.held {
                color(Role::TextMuted)
            } else if status.wrong && !status.chosen && !status.hovered {
                color(Role::Danger)
            } else {
                color(Role::Text)
            },
            cross: color(if status.hovered || status.chosen {
                Role::Text
            } else {
                Role::TextMuted
            }),
            // While it is on its way only its place is here.
            ground: (!status.held).then(|| {
                color(if status.chosen || status.hovered && !status.disabled {
                    Role::Selection
                } else {
                    Role::Background
                })
                .into()
            }),
            border: border::rounded(RADIUS).color(edge).width(if status.chosen {
                2.0
            } else {
                1.0
            }),
            square: None,
            square_border: border::rounded(2).color(colors.field_border()).width(1),
        }
    }
}

impl Chips {
    /// That of `rcubes`.
    pub(crate) fn usual(density: Density) -> Self {
        // No less: a finger has to hit the cross.
        let height = 24.0_f32;
        let above = ((density.control() - height) / 2.0).max(2.0);
        let field = Field::new(usual_field)
            .padding([above, space::SMALL])
            .line(height);
        Self::new(field, ChipStyle::of).height(height).kerning()
    }

    /// The field and its chips painted like this. The field gives its ground, its edge, its padding and
    /// how the typed text is set. Everything else is as in `rcubes`.
    pub fn new(field: Field, chip: impl Fn(&Theme, ChipStatus) -> ChipStyle + 'static) -> Self {
        Self {
            field,
            chip: Paint::new(chip),
            text: None,
            font: None,
            shaping: Shaping::Auto,
            height: 24.0,
            sides: (space::SMALL, space::SMALL),
            cross: (14.0, space::TINY),
            sign: Icon::Close.into(),
            square: (10.0, space::TINY),
            more: None,
            inset: 0.0,
            gap: space::TINY,
            widest: 240.0,
            typing: 64.0,
            lines: 4.0,
            one_line: false,
            tip: Some(Tooltip::default()),
        }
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

    /// Sets the words with kerning, as [`Menu::kerning`](super::Menu::kerning).
    #[must_use]
    pub fn kerning(mut self) -> Self {
        self.shaping = Shaping::Advanced;
        self
    }

    /// How high a chip is.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(1.0);
        self
    }

    /// Between the edges of a chip and what stands in it.
    #[must_use]
    pub fn sides(mut self, left: f32, right: f32) -> Self {
        self.sides = (left, right);
        self
    }

    /// How large the cross is, and how far away from the words. What takes a click is larger.
    #[must_use]
    pub fn cross(mut self, size: f32, gap: f32) -> Self {
        self.cross = (size, gap);
        self
    }

    /// Another cross than that of `rcubes`.
    #[must_use]
    pub fn sign(mut self, sign: impl Into<Glyph>) -> Self {
        self.sign = sign.into();
        self
    }

    /// How large the square of a chip with a [colour](crate::chips::Chip::color) is, and how far away from
    /// the words.
    #[must_use]
    pub fn square(mut self, size: f32, gap: f32) -> Self {
        self.square = (size, gap);
        self
    }

    /// The colour of the number behind a [line](crate::chips::line) of chips that has too little room.
    #[must_use]
    pub fn more(mut self, color: impl Fn(&Theme) -> Color + 'static) -> Self {
        self.more = Some(Paint::new(move |theme, ()| color(theme)));
        self
    }

    /// How far the typed text is from the edge and from the last chip, where the gap is less.
    #[must_use]
    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = inset;
        self
    }

    /// Between two chips, and between two lines of them.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Longer words are shortened, and the whole of them stands in the hint.
    #[must_use]
    pub fn widest(mut self, width: f32) -> Self {
        self.widest = width;
        self
    }

    /// The least room to type behind the last chip. Where there is less, a new line begins.
    #[must_use]
    pub fn typing(mut self, width: f32) -> Self {
        self.typing = width;
        self
    }

    /// The field grows up to so many lines, then it scrolls. A half one shows that there is more.
    #[must_use]
    pub fn lines(mut self, lines: f32) -> Self {
        self.lines = lines.max(1.0);
        self.one_line = false;
        self
    }

    /// All chips stand in one line, which scrolls to the side.
    #[must_use]
    pub fn one_line(mut self) -> Self {
        self.one_line = true;
        self
    }

    /// The hint with the whole words, or none.
    #[must_use]
    pub fn tip(mut self, tip: Option<Tooltip>) -> Self {
        self.tip = tip;
        self
    }

    /// How the typed text is painted: all the rest belongs to the whole field.
    pub(crate) fn inside(&self) -> Field {
        let paint = self.field.paint.clone();
        let mut field = self.field.clone();
        field.paint = Paint::new(move |theme, status| {
            let mut style = paint.style(theme, status);
            style.background = Color::TRANSPARENT.into();
            style.border = Border::default();
            style
        });
        field.padding = Padding::ZERO;
        field
    }
}

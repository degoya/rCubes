//! The look of a card, of a frame round fields and of a line between parts.

use iced_core::{Border, Color, Font, Padding, Pixels, Theme};
use iced_widget::container::Style;

use super::Paint;
use crate::theme::{Colors, RADIUS_LARGE, Role, space};

/// How a program draws its cards, for [`Card::look`](crate::layout::Card::look).
#[derive(Debug, Clone)]
pub struct Card {
    pub(crate) paint: Paint<(), Style>,
    pub(crate) padding: Padding,
    pub(crate) spacing: f32,
    pub(crate) title: Option<Pixels>,
    pub(crate) font: Option<Font>,
    /// How thick, and its colour.
    pub(crate) edge: Option<(f32, Paint<(), Color>)>,
}

impl Default for Card {
    /// That of `rcubes`: a surface with an edge.
    fn default() -> Self {
        Self::new(|theme| {
            let colors = Colors::of(theme);
            let color = |role| Color::from(colors.get(role));
            let edge = Border::default().rounded(RADIUS_LARGE).width(1);
            Style::default()
                .background(color(Role::Surface))
                .color(color(Role::Text))
                .border(edge.color(color(Role::Border)))
        })
    }
}

impl Card {
    /// Cards painted like this.
    pub fn new(style: impl Fn(&Theme) -> Style + 'static) -> Self {
        Self {
            paint: Paint::new(move |theme, ()| style(theme)),
            padding: space::MEDIUM.into(),
            spacing: space::MEDIUM,
            title: None,
            font: None,
            edge: None,
        }
    }

    /// Between the edge and what is inside.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Between the head, the content and the actions.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// The size of the title, else that of a heading.
    #[must_use]
    pub fn title(mut self, size: impl Into<Pixels>) -> Self {
        self.title = Some(size.into());
        self
    }

    /// The font of the title, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// An edge of this colour along the top, so thick, which follows the corners, up to a radius of 16. It tells cards of the same kind
    /// apart, and their titles have to do that, too.
    #[must_use]
    pub fn edge(mut self, thick: f32, color: impl Fn(&Theme) -> Color + 'static) -> Self {
        self.edge = Some((thick, Paint::new(move |theme, ()| color(theme))));
        self
    }
}

/// How a program draws the lines between parts, for [`Divider::look`](crate::layout::Divider::look).
#[derive(Debug, Clone)]
pub struct Divider {
    pub(crate) color: Paint<(), Color>,
    pub(crate) width: f32,
    pub(crate) gap: f32,
    pub(crate) text: Option<Pixels>,
}

impl Default for Divider {
    /// That of `rcubes`: one dot in the colour of edges.
    fn default() -> Self {
        Self::new(|theme| Colors::of(theme).get(Role::Border).into())
    }
}

impl Divider {
    /// Lines in this colour.
    pub fn new(color: impl Fn(&Theme) -> Color + 'static) -> Self {
        Self {
            color: Paint::new(move |theme, ()| color(theme)),
            width: 1.0,
            gap: space::SMALL,
            text: None,
        }
    }

    /// How thick it is.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Between the line and its word.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// The size of the word, else that of a note.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }
}

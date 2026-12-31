//! The look of the head of a table.

use iced_core::text::Shaping;
use iced_core::{Background, Color, Font, Pixels, Theme};
use iced_widget::button;

use super::{Paint, Ring, Tooltip};
use crate::theme::{Colors, Density, Role, space};

/// The colours of the head of a table.
#[derive(Debug, Clone, Copy)]
pub struct HeadStyle {
    /// Behind all of it.
    pub ground: Option<Background>,
    /// The line below it.
    pub line: Color,
    /// The mark between two columns, where a width can be dragged.
    pub grip: Color,
    /// Where a dragged column will stand.
    pub place: Color,
}

impl HeadStyle {
    /// Those of `rcubes`.
    pub fn of(theme: &Theme) -> Self {
        let color = |role| Color::from(Colors::of(theme).get(role));
        Self {
            ground: None,
            line: color(Role::Border),
            grip: color(Role::Border),
            place: color(Role::Accent),
        }
    }
}

/// How a program draws the heads of its tables, for [`Table::head`](crate::table::Table::head).
#[derive(Debug, Clone)]
pub struct Head {
    pub(crate) paint: Paint<(), HeadStyle>,
    pub(crate) title: Paint<button::Status, button::Style>,
    pub(crate) height: f32,
    pub(crate) gap: f32,
    pub(crate) grip: f32,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) shaping: Shaping,
    pub(crate) arrow: Option<(f32, f32)>,
    pub(crate) arrow_at_edge: bool,
    pub(crate) line: f32,
    pub(crate) inset: f32,
    pub(crate) tip: Option<Tooltip>,
    pub(crate) ring: Ring,
    pub(crate) keyless: bool,
}

/// The title of a column.
fn usual_title(theme: &Theme, status: button::Status) -> button::Style {
    let colors = Colors::of(theme);
    let lit = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let role = if lit { Role::Text } else { Role::TextMuted };
    button::Style {
        text_color: colors.get(role).into(),
        ..button::Style::default()
    }
}

impl Head {
    /// That of `rcubes`.
    pub(crate) fn usual(density: Density) -> Self {
        Self {
            height: density.row(),
            shaping: Shaping::Advanced,
            ..Self::new(HeadStyle::of, usual_title)
        }
    }

    /// Painted like this: all of it, and the title of a column.
    pub fn new(
        style: impl Fn(&Theme) -> HeadStyle + 'static,
        title: impl Fn(&Theme, button::Status) -> button::Style + 'static,
    ) -> Self {
        Self {
            paint: Paint::new(move |theme, ()| style(theme)),
            title: Paint::new(title),
            height: Density::default().row(),
            gap: space::SMALL,
            grip: 14.0,
            text: None,
            font: None,
            shaping: Shaping::default(),
            arrow: Some((12.0, space::TINY)),
            arrow_at_edge: false,
            line: 1.0,
            inset: 0.0,
            tip: None,
            ring: Ring::default(),
            keyless: false,
        }
    }

    /// How high it is, without the line below it.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Between two columns, in the rows, too, and how high the mark there is.
    #[must_use]
    pub fn gap(mut self, gap: f32, grip: f32) -> Self {
        (self.gap, self.grip) = (gap, grip);
        self
    }

    /// The size of the titles, else that of the program.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// The font of the titles, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// Sets the titles with kerning. Else they are set as iced does it by default, which leaves it
    /// out where it can.
    #[must_use]
    pub fn kerning(mut self) -> Self {
        self.shaping = Shaping::Advanced;
        self
    }

    /// No arrow at the sorted column, because its title says it.
    #[must_use]
    pub fn no_arrow(mut self) -> Self {
        self.arrow = None;
        self
    }

    /// The size of the arrow at the sorted column, and the room between it and the title.
    #[must_use]
    pub fn arrow(mut self, size: f32, gap: f32) -> Self {
        self.arrow = Some((size, gap));
        self
    }

    /// The arrow stands at the end of the column and not behind the title.
    #[must_use]
    pub fn arrow_at_edge(mut self) -> Self {
        self.arrow_at_edge = true;
        self
    }

    /// How thick the line below it is, 0 for none.
    #[must_use]
    pub fn line(mut self, height: f32) -> Self {
        self.line = height;
        self
    }

    /// The room above and below the ground of a title.
    #[must_use]
    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = inset;
        self
    }

    /// The hint of a column that has a sign in place of its title.
    #[must_use]
    pub fn tip(mut self, look: Tooltip) -> Self {
        self.tip = Some(look);
        self
    }

    /// The keys belong to the program: Tab passes the head by. The program has keys of its own then for
    /// what the pointer does here.
    #[must_use]
    pub fn keyless(mut self) -> Self {
        self.keyless = true;
        self
    }

    /// The ring round the title that the keyboard is on. It lies inside of the title.
    #[must_use]
    pub fn ring(mut self, ring: Ring) -> Self {
        self.ring = ring;
        self
    }
}

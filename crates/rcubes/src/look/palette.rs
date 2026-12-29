//! The look of a palette.

use iced_core::text::Shaping;
use iced_core::{Color, Font, Padding, Pixels, Theme};
use iced_widget::container;
use iced_widget::text_input::{Status, Style};

use super::list::usual_row;
use super::{Field, Focus, Paint, Place, RowStatus, RowStyle};
use crate::float::paint::usual_card;
use crate::input::usual_field;
use crate::theme::{Colors, Density, RADIUS_LARGE, Role, space};

/// The colours of a palette.
#[derive(Debug, Clone, Copy)]
pub struct PaletteStyle {
    /// Over the window.
    pub backdrop: Color,
    /// Its ground, its edge and its shadow.
    pub card: container::Style,
    /// Groups, keys, headings, and that nothing was found.
    pub quiet: Color,
    /// The name of an entry that cannot be chosen.
    pub disabled: Color,
    /// That one has to be chosen first.
    pub danger: Color,
}

impl PaletteStyle {
    /// Those of `rcubes`, for `..PaletteStyle::of(theme)`.
    pub fn of(theme: &Theme) -> Self {
        let colors = Colors::of(theme);
        let color = |role| Color::from(colors.get(role));
        Self {
            // fixed-colour: it dims whatever lies below, in every look
            backdrop: Color::BLACK.scale_alpha(0.5),
            card: usual_card(theme, RADIUS_LARGE),
            quiet: color(Role::TextMuted),
            disabled: color(Role::TextMuted).scale_alpha(0.7),
            danger: color(Role::Danger),
        }
    }
}

/// How a program draws its palette, for [`Palette::look`](crate::palette::Palette::look).
#[derive(Debug, Clone)]
pub struct Palette {
    pub(crate) paint: Paint<(), PaletteStyle>,
    pub(crate) rows: Paint<RowStatus, RowStyle>,
    pub(crate) field: Field,
    pub(crate) width: f32,
    pub(crate) margin: Padding,
    pub(crate) padding: Padding,
    pub(crate) spacing: (f32, f32),
    pub(crate) row: (f32, f32),
    pub(crate) gap: f32,
    pub(crate) columns: f32,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) title: Option<Font>,
    pub(crate) heading: (Option<Pixels>, Option<Font>, f32),
    pub(crate) shaping: Shaping,
    /// What was found is marked, and disabled entries and the warning have a sign.
    pub(crate) signs: bool,
    pub(crate) beside: bool,
    pub(crate) turns: bool,
    pub(crate) on_press: bool,
    pub(crate) focus: Focus,
}

impl Palette {
    /// That of `rcubes`.
    pub(crate) fn usual(density: Density) -> Self {
        let field = |theme: &Theme, status: Status| -> Style { usual_field(theme, status) };
        let height = (density.control() - 4.0).max(0.0);
        Self {
            paint: Paint::new(|theme, ()| PaletteStyle::of(theme)),
            rows: Paint::new(usual_row),
            field: Field::new(field)
                .padding([2.0, space::SMALL])
                .line(height)
                .place(Place::Hidden),
            width: 560.0,
            margin: Padding::new(space::HUGE).top(48),
            padding: space::MEDIUM.into(),
            spacing: (space::SMALL, space::SMALL),
            row: (density.row(), space::SMALL),
            gap: 0.0,
            columns: space::MEDIUM,
            text: None,
            font: None,
            title: None,
            heading: (None, None, density.row()),
            shaping: Shaping::Advanced,
            signs: true,
            beside: true,
            turns: true,
            on_press: false,
            focus: Focus::default(),
        }
    }

    /// Painted like this. Nothing but the colours tells what is chosen and what is disabled, and
    /// what was found is not marked, unless there are [`signs`](Self::signs).
    pub fn new(
        style: impl Fn(&Theme) -> PaletteStyle + 'static,
        rows: impl Fn(&Theme, RowStatus) -> RowStyle + 'static,
        field: Field,
    ) -> Self {
        Self {
            paint: Paint::new(move |theme, ()| style(theme)),
            rows: Paint::new(rows),
            field: field.place(Place::Hidden),
            shaping: Shaping::default(),
            signs: false,
            ..Self::usual(Density::default())
        }
    }

    /// How wide it is at most.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Between the palette and the edge of the window.
    #[must_use]
    pub fn margin(mut self, margin: impl Into<Padding>) -> Self {
        self.margin = margin.into();
        self
    }

    /// Between the edge of the palette and what is in it.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Between the title and the field, and between the field and the entries.
    #[must_use]
    pub fn spacing(mut self, title: f32, entries: f32) -> Self {
        self.spacing = (title, entries);
        self
    }

    /// How high an entry is, the room left and right of its words, and the room between two entries.
    #[must_use]
    pub fn row(mut self, height: f32, sides: f32, gap: f32) -> Self {
        (self.row, self.gap) = ((height, sides), gap);
        self
    }

    /// Between the name, the group and the keys of an entry.
    #[must_use]
    pub fn columns(mut self, gap: f32) -> Self {
        self.columns = gap;
        self
    }

    /// The size and the font of the words, else those of the program.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>, font: impl Into<Option<Font>>) -> Self {
        (self.text, self.font) = (Some(size.into()), font.into());
        self
    }

    /// The font of the title, else that of the words.
    #[must_use]
    pub fn title(mut self, font: Font) -> Self {
        self.title = Some(font);
        self
    }

    /// The size and the height of what stands above and below the entries, and the font of the
    /// headings.
    #[must_use]
    pub fn heading(mut self, size: impl Into<Pixels>, font: Font, height: f32) -> Self {
        self.heading = (Some(size.into()), Some(font), height);
        self
    }

    /// Sets the words with kerning, as [`Menu::kerning`](super::Menu::kerning).
    #[must_use]
    pub fn kerning(mut self) -> Self {
        self.shaping = Shaping::Advanced;
        self
    }

    /// Marks what was found with an edge, and gives disabled entries and the warning their signs.
    #[must_use]
    pub fn signs(mut self) -> Self {
        self.signs = true;
        self
    }

    /// A click beside it does nothing. Else it closes the palette.
    #[must_use]
    pub fn click_beside_stays(mut self) -> Self {
        self.beside = false;
        self
    }

    /// Neither the wheel nor a finger moves the entries, and no room is kept for them when nothing
    /// was found.
    #[must_use]
    pub fn still(mut self) -> Self {
        self.turns = false;
        self
    }

    /// An entry acts when the button or the finger goes down, not when it comes up again. The
    /// pointer has no hand over it then, and a finger cannot move the entries.
    #[must_use]
    pub fn on_press(mut self) -> Self {
        self.on_press = true;
        self
    }

    /// With [`Focus::Program`] the program has the keys and sends the
    /// [events](crate::palette::Event) for them.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}

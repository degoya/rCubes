//! The look of a choice with a search.

use iced_core::{Color, Theme};
use iced_widget::scrollable;
use iced_widget::text_input::{Status, Style};

use super::list::iced_bar;
use super::{Bar, BarStatus, Field, Menu, Paint, Place};
use crate::input::usual_field;
use crate::theme::{Colors, Density, Role, space};

/// How a program draws its choices with a search, for
/// [`float::Combo::look`](crate::float::Combo::look).
#[derive(Debug, Clone)]
pub struct Combo {
    pub(crate) field: Field,
    pub(crate) list: Menu,
    pub(crate) most: f32,
    /// The list is always so high.
    pub(crate) fixed: bool,
    pub(crate) gap: f32,
    pub(crate) eager: bool,
    pub(crate) keeps: bool,
    pub(crate) loose: bool,
    /// Without one a thin mark shows where the list stands.
    pub(crate) bar: Option<(Bar, Paint<BarStatus, scrollable::Rail>)>,
    /// The arrow, and the edges of what was found.
    pub(crate) signs: bool,
    pub(crate) arrow: Arrow,
}

/// How large the arrow is, how far from the right edge, and its colour.
#[derive(Debug, Clone)]
pub(crate) struct Arrow {
    pub size: f32,
    pub right: f32,
    pub color: Paint<(), Color>,
}

impl Arrow {
    /// The room that the text leaves for it.
    pub fn room(&self) -> f32 {
        self.size + self.right
    }
}

impl Combo {
    /// That of `rcubes`.
    pub(crate) fn usual(density: Density) -> Self {
        let field = |theme: &Theme, status: Status| -> Style { usual_field(theme, status) };
        let list = Menu::usual(density);
        Self {
            field: Field::new(field)
                .padding([2.0, space::SMALL])
                .line((density.control() - 4.0).max(0.0)),
            // The half row shows that there is more.
            most: 12.5 * list.row + 2.0 * list.padding,
            fixed: false,
            list,
            gap: space::TINY,
            eager: false,
            keeps: false,
            loose: false,
            bar: None,
            signs: true,
            arrow: Arrow {
                size: 14.0,
                right: space::SMALL,
                color: Paint::new(|theme, ()| Colors::of(theme).get(Role::TextMuted).into()),
            },
        }
    }

    /// The field and its list painted like this. It has no arrow, and what was found is not marked,
    /// unless there are [`signs`](Self::signs).
    pub fn new(field: Field, list: Menu) -> Self {
        Self {
            field: field.place(Place::Hidden),
            list,
            signs: false,
            ..Self::usual(Density::default())
        }
    }

    /// The room of the arrow, if it has one.
    pub(crate) fn room(&self) -> f32 {
        if self.signs { self.arrow.room() } else { 0.0 }
    }

    /// Between the field and its list.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// The list is at most this high, then it scrolls.
    #[must_use]
    pub fn highest(mut self, height: f32) -> Self {
        self.most = height;
        self
    }

    /// The list is always this high, however few there are.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        (self.most, self.fixed) = (height, true);
        self
    }

    /// The list scrolls as a `scrollable` of iced with this style, and its bar can be dragged.
    #[must_use]
    pub fn scrollable(
        mut self,
        style: impl Fn(&Theme, scrollable::Status) -> scrollable::Style + 'static,
    ) -> Self {
        self.bar = Some(iced_bar(0.0, style));
        self
    }

    /// As the combo box of iced: the list is open as long as the field has the focus, Tab goes on in
    /// the list, a choice takes the focus away, and the list stands above the field when there is
    /// more room.
    #[must_use]
    pub fn eager(mut self) -> Self {
        self.eager = true;
        self
    }

    /// What was typed and the row are still there when the list opens again, as in the combo box of
    /// iced. Only a choice empties the field. Without this the list begins anew on the chosen value.
    /// The first time it begins on the first row.
    #[must_use]
    pub fn keeps(mut self) -> Self {
        self.keeps = true;
        self
    }

    /// Blanks and signs do not count while somebody searches, as in the combo box of iced:
    /// `candybasins` finds "Candy Basins".
    #[must_use]
    pub fn loose(mut self) -> Self {
        self.loose = true;
        self
    }

    /// Has the arrow in this size, so far from the right edge and in this colour, and marks what was
    /// found with an edge.
    #[must_use]
    pub fn arrow(
        mut self,
        size: f32,
        right: f32,
        color: impl Fn(&Theme) -> Color + 'static,
    ) -> Self {
        self.arrow = Arrow {
            size,
            right,
            color: Paint::new(move |theme, ()| color(theme)),
        };
        self.signs()
    }

    /// Has the arrow, and marks what was found with an edge.
    #[must_use]
    pub fn signs(mut self) -> Self {
        self.signs = true;
        self
    }
}

//! The look of the list in which somebody chooses the columns of a table.

use iced_core::text::Shaping;
use iced_core::{Color, Pixels, Theme, border};
use iced_widget::container::{self, Style};

use super::{Button, List, Paint, Tick, Tooltip};
use crate::icon::{Glyph, Icon};
use crate::theme::{Colors, Density, RADIUS, Role, space};

/// How a program draws the list of columns and the buttons below it, for
/// [`ChooserView::look`](crate::table::ChooserView::look).
#[derive(Debug, Clone)]
pub struct Chooser {
    pub(crate) list: List,
    pub(crate) frame: Paint<(), Style>,
    pub(crate) tick: Option<Tick>,
    pub(crate) arrows: Option<Button>,
    pub(crate) usual: Option<Button>,
    pub(crate) signs: [Glyph; 2],
    pub(crate) tip: Tooltip,
    pub(crate) text: Option<Pixels>,
    pub(crate) shaping: Shaping,
    pub(crate) gap: f32,
    pub(crate) spacing: f32,
    pub(crate) between: f32,
}

impl Chooser {
    /// That of `rcubes` with rows of this height.
    pub fn usual(density: Density) -> Self {
        Self {
            list: List::usual(density),
            frame: Paint::new(|theme: &Theme, ()| {
                let colors = Colors::of(theme);
                let edge = border::rounded(RADIUS).width(1);
                container::background(Color::from(colors.get(Role::Surface)))
                    .border(edge.color(Color::from(colors.field_border())))
            }),
            tick: None,
            arrows: None,
            usual: None,
            signs: [Icon::MoveUp.into(), Icon::MoveDown.into()],
            tip: Tooltip::default(),
            text: None,
            shaping: Shaping::Advanced,
            gap: space::SMALL,
            spacing: space::SMALL,
            between: space::SMALL,
        }
    }

    /// The rows.
    #[must_use]
    pub fn list(mut self, list: List) -> Self {
        self.list = list;
        self
    }

    /// What lies behind the rows and round them.
    #[must_use]
    pub fn frame(mut self, frame: impl Fn(&Theme) -> Style + 'static) -> Self {
        self.frame = Paint::new(move |theme, ()| frame(theme));
        self
    }

    /// The box in each row.
    #[must_use]
    pub fn tick(mut self, tick: Tick) -> Self {
        self.tick = Some(tick);
        self
    }

    /// The two buttons that move a column, and the one that brings back the usual columns.
    #[must_use]
    pub fn buttons(mut self, arrows: Button, usual: Button) -> Self {
        (self.arrows, self.usual) = (Some(arrows), Some(usual));
        self
    }

    /// The signs of the two buttons, up and down.
    #[must_use]
    pub fn signs(mut self, up: impl Into<Glyph>, down: impl Into<Glyph>) -> Self {
        self.signs = [up.into(), down.into()];
        self
    }

    /// The hints that say what those two do.
    #[must_use]
    pub fn tip(mut self, tip: Tooltip) -> Self {
        self.tip = tip;
        self
    }

    /// The size of the names, else that of the program.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// Sets the names as iced does it by default, which leaves out the kerning of simple letters.
    #[must_use]
    pub fn no_kerning(mut self) -> Self {
        self.shaping = Shaping::default();
        self
    }

    /// Between the box and the name.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Between the list and the buttons, and from one button to the next.
    #[must_use]
    pub fn spacing(mut self, below: f32, between: f32) -> Self {
        (self.spacing, self.between) = (below, between);
        self
    }
}

//! The look of a chart.

use iced_core::{Color, Font, Pixels, Theme};
use iced_widget::container::Style;

use super::{Focus, Paint};
use crate::float::paint::usual_card;
use crate::theme::{Colors, RADIUS, Rgb, Role};

/// The colours of a chart, but for those of its series.
#[derive(Debug, Clone, Copy)]
pub struct ChartStyle {
    /// What the chart stands on. Gaps, hatching and the rings round dots have it, and the colours of
    /// the series are moved until they can be seen on it.
    pub ground: Rgb,
    /// The thin lines at the numbers.
    pub grid: Color,
    /// The line at 0, and that at the value which is looked at.
    pub line: Color,
    /// The numbers and words beside the chart.
    pub words: Color,
    /// The card with the values.
    pub card: Style,
}

impl ChartStyle {
    /// That of `rcubes`, for `..ChartStyle::of(theme)`.
    pub fn of(theme: &Theme) -> Self {
        let colors = Colors::of(theme);
        Self {
            ground: colors.get(Role::Background),
            grid: colors.get(Role::Border).into(),
            line: colors.field_border().into(),
            words: colors.get(Role::TextMuted).into(),
            card: usual_card(theme, RADIUS),
        }
    }
}

/// How a program draws its charts, for [`Chart::look`](crate::chart::Chart::look).
#[derive(Debug, Clone)]
pub struct Chart {
    pub(crate) paint: Paint<(), ChartStyle>,
    pub(crate) colors: Option<Vec<Rgb>>,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) focus: Focus,
}

impl Default for Chart {
    /// That of `rcubes`.
    fn default() -> Self {
        Self::new(ChartStyle::of)
    }
}

impl Chart {
    /// Charts painted like this.
    pub fn new(style: impl Fn(&Theme) -> ChartStyle + 'static) -> Self {
        Self {
            paint: Paint::new(move |theme, ()| style(theme)),
            colors: None,
            text: None,
            font: None,
            focus: Focus::default(),
        }
    }

    /// The colours of the series, in this order. Those of `rcubes` are eight that people who see colours
    /// in another way can tell from the one beside them, too.
    #[must_use]
    pub fn colors(mut self, colors: impl IntoIterator<Item = Rgb>) -> Self {
        self.colors = Some(colors.into_iter().collect()).filter(|all: &Vec<_>| !all.is_empty());
        self
    }

    /// The size of the numbers and words, else that of a note.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// Their font, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// What the chart has to do with the keyboard.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}

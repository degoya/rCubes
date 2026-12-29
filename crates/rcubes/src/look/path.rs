//! The look of a path bar.

use iced_core::text::Shaping;
use iced_core::{Background, Border, Color, Font, Padding, Pixels, Theme};

use super::{Field, Focus, Paint, Ring, Tooltip};
use crate::theme::{Colors, Density, RADIUS, Role, space};

/// How a step is now, or the `…` for the hidden ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct StepStatus {
    /// It is on the side that has the keyboard, or there is only one side.
    pub active: bool,
    /// The pointer is on it.
    pub hovered: bool,
    /// It is held.
    pub pressed: bool,
}

/// The colours of a step.
///
/// A later version may add some, so end yours with `..StepStyle::default()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct StepStyle {
    /// Its name.
    pub text: Color,
    /// Behind it.
    pub ground: Option<Background>,
    /// The edge and the corners of that ground.
    pub border: Border,
}

/// The colours of the rest.
#[derive(Debug, Clone, Copy)]
pub struct PathStyle {
    /// Behind all of it.
    pub ground: Option<Background>,
    /// The edge of that ground, and its corners, each by itself.
    pub border: Border,
    /// The line at its bottom.
    pub line: Color,
    /// What stands between two steps.
    pub sign: Color,
    /// The words below the steps.
    pub below: Color,
    /// The upright mark at the left edge.
    pub mark: Option<Color>,
}

/// How a program draws a path bar, for [`PathBar::look`](crate::path::PathBar::look).
#[derive(Debug, Clone)]
pub struct PathBar {
    pub(crate) bar: Paint<Option<bool>, PathStyle>,
    pub(crate) step: Paint<StepStatus, StepStyle>,
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) shaping: Shaping,
    /// Round everything.
    pub(crate) padding: Padding,
    /// In a step.
    pub(crate) inner: Padding,
    pub(crate) height: Option<f32>,
    pub(crate) least: f32,
    pub(crate) sign: (String, f32),
    pub(crate) root_ends: bool,
    pub(crate) free: f32,
    pub(crate) gap: f32,
    pub(crate) below: (f32, Option<Pixels>, Option<Font>),
    pub(crate) line: f32,
    pub(crate) on_press: bool,
    pub(crate) focus: Focus,
    pub(crate) tip: Option<Tooltip>,
}

fn usual_step(theme: &Theme, status: StepStatus) -> StepStyle {
    let colors = Colors::of(theme);
    let color = |role| Color::from(colors.get(role));
    let lit = status.hovered || status.pressed;
    StepStyle {
        text: if lit {
            color(Role::Text)
        } else if status.active {
            colors.accent_text().into()
        } else {
            color(Role::TextMuted)
        },
        ground: lit.then(|| color(Role::Selection).into()),
        border: Border::default().rounded(RADIUS),
    }
}

impl PathStyle {
    /// Those of `rcubes`, for `..PathStyle::of(theme, active)`. `active` is `None` where there are no
    /// several sides.
    pub fn of(theme: &Theme, active: Option<bool>) -> Self {
        let color = |role| Color::from(Colors::of(theme).get(role));
        Self {
            ground: Some(color(Role::Surface).into()),
            border: Border::default(),
            line: color(Role::Border),
            sign: color(Role::TextMuted),
            below: color(Role::TextMuted),
            // The active side is not told by the colour of its names alone.
            mark: (active == Some(true)).then(|| Colors::of(theme).accent_text().into()),
        }
    }
}

impl PathBar {
    /// That of `rcubes`.
    pub(crate) fn usual(density: Density) -> Self {
        Self {
            shaping: Shaping::Advanced,
            padding: Padding::from([space::TINY, space::MEDIUM]),
            height: Some(density.control()),
            least: 24.0,
            free: 24.0,
            focus: Focus::Ring(Ring {
                gap: -2.0,
                width: 2.0,
                radius: RADIUS,
                color: None,
            }),
            tip: Some(Tooltip::default()),
            ..Self::new(PathStyle::of, usual_step)
        }
    }

    /// The field for a path, exactly as high as the steps.
    pub(crate) fn field(&self) -> Field {
        let mut field = Field::inside(self.height);
        if self.height.is_none() {
            field = field.padding(
                Padding::from([0.0, space::SMALL])
                    .top(self.inner.top)
                    .bottom(self.inner.bottom),
            );
        }
        (field.text, field.font) = (self.text, self.font);
        field
    }

    /// Painted like this. The first function hears whether this side is the active one, or `None`
    /// where the program did not say it.
    ///
    /// Everything else begins without extras: a step is as large as its name with 4 at its sides,
    /// it has no hint, and no room is kept free behind the last one.
    pub fn new(
        bar: impl Fn(&Theme, Option<bool>) -> PathStyle + 'static,
        step: impl Fn(&Theme, StepStatus) -> StepStyle + 'static,
    ) -> Self {
        Self {
            bar: Paint::new(bar),
            step: Paint::new(step),
            text: None,
            font: None,
            shaping: Shaping::default(),
            padding: Padding::from([7.0, space::MEDIUM]),
            inner: Padding::from([0.0, space::TINY]),
            height: None,
            least: 0.0,
            sign: ("\u{203a}".to_owned(), 2.0),
            root_ends: false,
            free: 0.0,
            gap: space::MEDIUM,
            below: (2.0, None, None),
            line: 1.0,
            on_press: false,
            focus: Focus::default(),
            tip: None,
        }
    }

    /// The size of the names, else that of the program.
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

    /// Sets the words with kerning, as [`Tabs::kerning`](super::Tabs::kerning).
    #[must_use]
    pub fn kerning(mut self) -> Self {
        self.shaping = Shaping::Advanced;
        self
    }

    /// Between the edge of the bar and what is in it.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Between the edge of a step and its name.
    #[must_use]
    pub fn step(mut self, padding: impl Into<Padding>) -> Self {
        self.inner = padding.into();
        self
    }

    /// The least width of a step, and of the free room behind the last one that lets somebody type
    /// a path.
    #[must_use]
    pub fn least(mut self, step: f32, free: f32) -> Self {
        (self.least, self.free) = (step, free);
        self
    }

    /// What stands between two steps, and the room at each side of it.
    #[must_use]
    pub fn sign(mut self, sign: impl Into<String>, sides: f32) -> Self {
        self.sign = (sign.into(), sides);
        self
    }

    /// Nothing stands behind the root, because its name ends with the sign, such as `/`.
    #[must_use]
    pub fn root_ends(mut self) -> Self {
        self.root_ends = true;
        self
    }

    /// Between the steps and what the program puts at the right.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// How far below the steps the words stand, their size and their font.
    #[must_use]
    pub fn below(
        mut self,
        gap: f32,
        size: impl Into<Pixels>,
        font: impl Into<Option<Font>>,
    ) -> Self {
        self.below = (gap, Some(size.into()), font.into());
        self
    }

    /// How thick the line at the bottom is, 0 for none.
    #[must_use]
    pub fn line(mut self, height: f32) -> Self {
        self.line = height;
        self
    }

    /// A step opens when the button goes down, not when it comes up again.
    #[must_use]
    pub fn on_press(mut self) -> Self {
        self.on_press = true;
        self
    }

    /// The ring round the step that the keyboard is on, or that it takes none.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }

    /// Hints with what is shortened and where `…` leads.
    #[must_use]
    pub fn tip(mut self, look: Tooltip) -> Self {
        self.tip = Some(look);
        self
    }
}

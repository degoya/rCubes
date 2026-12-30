//! The look of a slider with two ends.

use iced_core::{Color, Theme};

use super::{Focus, Paint};
use crate::theme::{Colors, Role};

/// What the hand does with a range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum RangeStatus {
    /// Nothing.
    #[default]
    Resting,
    /// The pointer is over it.
    Hovered,
    /// It is held.
    Dragged,
    /// It cannot be used.
    Disabled,
}

/// The colours of a range, and how thick its lines are.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RangeStyle {
    /// The whole line.
    pub line: (Color, f32),
    /// The part between both ends.
    pub between: (Color, f32),
    /// The knobs.
    pub knob: Color,
    /// The edge of the knobs, inside of them.
    pub edge: (Color, f32),
    /// How much smaller a knob is drawn than its place, on each side.
    pub smaller: f32,
    /// When the ends may cross, the second knob is a ring so wide around this ground.
    pub ring: (Color, f32),
    /// A line around the knobs and how far away it is, for a program that has the keyboard itself.
    pub around: Option<(Color, f32, f32)>,
    /// The dot of the value now, and the edge around it.
    pub now: (Color, Color),
}

impl RangeStyle {
    /// Those of `rcubes`, for `..RangeStyle::of(theme, status)`.
    pub fn of(theme: &Theme, status: RangeStatus) -> Self {
        let colors = Colors::of(theme);
        let accent = Color::from(colors.accent_text());
        let edge = match status {
            RangeStatus::Hovered | RangeStatus::Dragged => (colors.get(Role::Text).into(), 2.0),
            _ => (accent, 1.0),
        };
        let line = Color::from(colors.field_border());
        let is_off = status == RangeStatus::Disabled;
        Self {
            line: (line, 4.0),
            between: (if is_off { line } else { accent }, 4.0),
            knob: colors.get(Role::Accent).into(),
            edge,
            smaller: 0.0,
            ring: (colors.get(Role::Surface).into(), 4.0),
            around: None,
            now: (
                colors.get(Role::Surface).into(),
                colors.get(Role::Text).into(),
            ),
        }
    }
}

/// How a program draws its sliders with two ends, for
/// [`input::Range::look`](crate::input::Range::look). Only the line: the label and the words are for
/// `access` alone, and the program shows them where it wants.
#[derive(Debug, Clone)]
pub struct Range {
    pub(crate) paint: Paint<RangeStatus, RangeStyle>,
    pub(crate) thick: f32,
    pub(crate) knob: f32,
    pub(crate) inset: bool,
    pub(crate) whole: bool,
    pub(crate) focus: Focus,
}

impl Range {
    /// That of `rcubes`.
    pub(crate) fn usual(thick: f32) -> Self {
        Self::new(RangeStyle::of).thick(thick)
    }

    /// Painted like this.
    pub fn new(style: impl Fn(&Theme, RangeStatus) -> RangeStyle + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            thick: 24.0,
            knob: 16.0,
            inset: false,
            whole: true,
            focus: Focus::default(),
        }
    }

    /// How high the part is that can be clicked.
    #[must_use]
    pub fn thick(mut self, dots: f32) -> Self {
        self.thick = dots;
        self
    }

    /// How large the place of a knob is, from one side to the other.
    #[must_use]
    pub fn knob(mut self, dots: f32) -> Self {
        self.knob = dots;
        self
    }

    /// The line goes only as far as the middle of a knob does, not to the edges.
    #[must_use]
    pub fn inset(mut self) -> Self {
        self.inset = true;
        self
    }

    /// A press between both ends takes the closer one, as everywhere else on the line. Else it takes
    /// both, and the closer end comes only to a click that did not move.
    #[must_use]
    pub fn closer(mut self) -> Self {
        self.whole = false;
        self
    }

    /// What it has to do with the keyboard.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{EDGE, Rgb};

    #[test]
    fn it_has_enough_contrast() {
        let rgb = |color: Color| {
            let [red, green, blue, _] = color.into_rgba8();
            Rgb([red, green, blue])
        };
        for colors in Colors::ALL {
            let theme = colors.theme("Range");
            let surface = colors.get(Role::Surface);
            for status in [RangeStatus::Resting, RangeStatus::Hovered] {
                let style = RangeStyle::of(&theme, status);
                for color in [style.line.0, style.between.0, style.edge.0] {
                    assert!(rgb(color).contrast(surface) >= EDGE);
                }
                assert!(rgb(style.now.0).contrast(rgb(style.now.1)) >= EDGE);
            }
        }
    }
}

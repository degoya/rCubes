//! The look of a ring and a spinner.

use iced_core::{Color, Pixels, Theme};

use super::Paint;
use crate::theme::{Colors, Role};

/// The colours of a ring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpinnerStyle {
    /// The part that is done, and the arc that turns.
    pub arc: Color,
    /// The thin line of the whole way, below a share.
    pub track: Color,
    /// The ring and its tick when all is done.
    pub done: Color,
}

impl SpinnerStyle {
    /// Those of `rcubes`, for `..SpinnerStyle::of(theme)`.
    pub fn of(theme: &Theme) -> Self {
        let colors = Colors::of(theme);
        Self {
            arc: colors.accent_text().into(),
            track: colors.field_border().into(),
            done: colors.get(Role::Success).into(),
        }
    }
}

/// How a program draws its rings and spinners, for [`notice::Ring::look`](crate::notice::Ring::look).
///
/// It is only the ring. The name and the words are for `access` alone: the program shows them where it
/// wants.
#[derive(Debug, Clone)]
pub struct Spinner {
    pub(crate) paint: Paint<(), SpinnerStyle>,
    pub(crate) size: f32,
    pub(crate) thick: f32,
}

impl Spinner {
    /// Painted like this, 14 wide and 2 thick.
    pub fn new(style: impl Fn(&Theme) -> SpinnerStyle + 'static) -> Self {
        Self {
            paint: Paint::new(move |theme, ()| style(theme)),
            size: 14.0,
            thick: 2.0,
        }
    }

    /// How wide it is and how thick its line is.
    #[must_use]
    pub fn size(mut self, size: impl Into<Pixels>, thick: f32) -> Self {
        self.size = size.into().0;
        self.thick = thick;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{EDGE, Rgb};

    #[test]
    fn it_has_enough_contrast() {
        for colors in Colors::ALL {
            let style = SpinnerStyle::of(&colors.theme("Ring"));
            for color in [style.arc, style.track, style.done] {
                let [red, green, blue, _] = color.into_rgba8();
                for ground in [Role::Background, Role::Surface] {
                    let contrast = Rgb([red, green, blue]).contrast(colors.get(ground));
                    assert!(contrast >= EDGE, "{color:?}: {contrast}");
                }
            }
        }
    }
}

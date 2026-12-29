//! The look of a knob.

use iced_core::{Color, Theme};

use super::{Focus, Paint};
use crate::theme::{Colors, Rgb, Role};

/// What the hand does with a knob.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnobStatus {
    /// Nothing.
    Resting,
    /// The pointer is over it.
    Hovered,
    /// It is turned.
    Held,
    /// It cannot be turned.
    Disabled,
}

/// The colours of a knob.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KnobStyle {
    /// The scale.
    pub tick: Color,
    /// Every fifth line of the scale, which is longer.
    pub long_tick: Color,
    /// The arc of the whole way.
    pub track: Color,
    /// The arc from the zero to the value.
    pub fill: Color,
    /// Below the cap, where it is darkest. It gets paler by itself.
    pub shadow: Color,
    /// The rim of the cap, above and below.
    pub rim: [Color; 2],
    /// The cap, above and below.
    pub cap: [Color; 2],
    /// A line round the cap.
    pub edge: Option<Color>,
    /// The line on the cap that shows the value.
    pub pointer: Color,
}

impl KnobStyle {
    /// Those of `rcubes`, for `..KnobStyle::of(theme, status)`. The cap is dark in every theme, lit
    /// from above, and gets an edge where the ground is dark, too.
    pub fn of(theme: &Theme, status: KnobStatus) -> Self {
        let colors = Colors::of(theme);
        let color = |role| Color::from(colors.get(role));
        let up = match status {
            KnobStatus::Hovered | KnobStatus::Held => 14,
            KnobStatus::Resting | KnobStatus::Disabled => 0,
        };
        // fixed-colour: the cap is dark in every theme
        let grey = |light: u8| Rgb([light + up, light + up, light + up + 3]);
        let (rim, cap) = ([92, 26].map(grey), [58, 34].map(grey));
        let grounds = [Role::Background, Role::Surface];
        let is_seen = |role| colors.get(role).contrast(cap[0]) >= crate::theme::EDGE;
        let disabled = status == KnobStatus::Disabled;
        Self {
            tick: color(Role::TextMuted),
            long_tick: color(if disabled {
                Role::TextMuted
            } else {
                Role::Text
            }),
            track: colors.field_border().into(),
            fill: if disabled {
                color(Role::TextMuted)
            } else {
                colors.accent_text().into()
            },
            // fixed-colour: a shadow is black in every look
            shadow: Color::BLACK,
            rim: rim.map(Color::from),
            cap: cap.map(Color::from),
            edge: (!grounds.into_iter().all(is_seen)).then(|| colors.field_border().into()),
            pointer: if disabled {
                color(Role::TextMuted)
            } else {
                // fixed-colour: on the cap, which is always dark
                Color::WHITE
            },
        }
    }
}

/// How a program draws its knobs, for [`input::Knob::look`](crate::input::Knob::look).
#[derive(Debug, Clone)]
pub struct Knob {
    pub(crate) paint: Paint<KnobStatus, KnobStyle>,
    /// A disabled one is a ring of dots.
    pub(crate) dots: bool,
    pub(crate) always_ends: bool,
    pub(crate) focus: Focus,
}

impl Knob {
    /// That of `rcubes`.
    pub(crate) fn usual() -> Self {
        Self {
            dots: true,
            ..Self::new(KnobStyle::of)
        }
    }

    /// Painted like this.
    pub fn new(style: impl Fn(&Theme, KnobStatus) -> KnobStyle + 'static) -> Self {
        Self {
            paint: Paint::new(style),
            dots: false,
            always_ends: false,
            focus: Focus::default(),
        }
    }

    /// Sends the [end](crate::input::Knob::on_end) whenever it is let go and after each use of the
    /// wheel and the keys, also when nothing changed.
    #[must_use]
    pub fn always_ends(mut self) -> Self {
        self.always_ends = true;
        self
    }

    /// What it has to do with the keyboard. With [`Focus::Program`] it takes no focus, but the
    /// arrows up and down turn it while the pointer is over it.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::EDGE;

    /// What says the value is seen in all four looks, also when it cannot be turned.
    #[test]
    fn it_has_enough_contrast() {
        let rgb = |color: Color| {
            let [red, green, blue, _] = color.into_rgba8();
            Rgb([red, green, blue])
        };
        for colors in Colors::ALL {
            let theme = colors.theme("Knob");
            for status in [
                KnobStatus::Resting,
                KnobStatus::Hovered,
                KnobStatus::Held,
                KnobStatus::Disabled,
            ] {
                let style = KnobStyle::of(&theme, status);
                let disabled = status == KnobStatus::Disabled;
                for role in [Role::Background, Role::Surface] {
                    let ground = colors.get(role);
                    let mut shown = vec![style.tick, style.long_tick, style.track, style.fill];
                    if disabled {
                        // The ground is seen in place of the cap.
                        shown.push(style.pointer);
                    } else {
                        // The cap itself, or else its edge.
                        shown.push(style.edge.unwrap_or(style.cap[0]));
                    }
                    for color in shown {
                        let contrast = rgb(color).contrast(ground);
                        assert!(contrast >= EDGE, "{status:?} {color:?}: {contrast}");
                    }
                }
                if !disabled {
                    for cap in style.cap {
                        assert!(rgb(style.pointer).contrast(rgb(cap)) >= 7.0);
                    }
                }
            }
        }
    }
}

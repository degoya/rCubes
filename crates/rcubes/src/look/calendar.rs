//! The look of a calendar.

use iced_core::{Color, Font, Pixels, Theme};

use super::{Focus, Paint};
use crate::theme::{Colors, Density, EDGE, Rgb, Role, TEXT};

/// The colours of a calendar without its events.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalendarStyle {
    /// What the calendar lies on, which is the window unless the program says else. It is painted only where something has to be hidden again, such as
    /// behind an event that takes no time.
    pub ground: Color,
    /// Hours without work, and the days of another month.
    pub off: Color,
    /// Lines between days and hours.
    pub line: Color,
    /// Lines within an hour.
    pub faint: Color,
    /// Names, numbers and titles.
    pub text: Color,
    /// Hours, and what is said beside a name.
    pub quiet: Color,
    /// Today, and the edge of what is chosen or written.
    pub accent: Color,
    /// The hours or days that are chosen, and a chosen row of the list.
    pub chosen: Color,
    /// Over the column or the cell of today.
    pub today: Color,
    /// The line of now, and its way over the other days.
    pub now: [Color; 2],
}

impl CalendarStyle {
    /// Those of `rcubes`, for `..CalendarStyle::of(theme)`.
    pub fn of(theme: &Theme) -> Self {
        let colors = Colors::of(theme);
        let get = |role| colors.get(role);
        let grounds = [Role::Surface, Role::Background, Role::Selection].map(get);
        let line = Color::from(get(Role::Border));
        let now = Color::from(get(Role::Danger).readable(&grounds, EDGE));
        let white = if get(Role::Background).is_dark() {
            0.05
        } else {
            0.6
        };
        Self {
            ground: get(Role::Background).into(),
            off: get(Role::Surface).into(),
            line,
            faint: line.scale_alpha(0.45),
            text: get(Role::Text).into(),
            quiet: get(Role::TextMuted).readable(&grounds, TEXT).into(),
            accent: colors.accent_text().readable(&grounds, TEXT).into(),
            chosen: get(Role::Selection).into(),
            // fixed-colour: light on any ground, as thin as a veil
            today: Color::WHITE.scale_alpha(white),
            now: [now, now.scale_alpha(0.4)],
        }
    }
}

/// The colours of an event.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EventStyle {
    /// Its block.
    pub ground: Color,
    /// Its edge and its border.
    pub edge: Color,
    /// Its words.
    pub text: Color,
}

impl EventStyle {
    /// Those of `rcubes` for an event of this colour: a tint of it, as strong as the words stay
    /// readable on, and the colour itself at the edge.
    pub fn of(theme: &Theme, color: Option<Rgb>) -> Self {
        let colors = Colors::of(theme);
        let (window, text) = (colors.get(Role::Background), colors.get(Role::Text));
        let color = color.unwrap_or_else(|| colors.get(Role::Accent));
        let edge = color.readable(&[window, colors.get(Role::Surface)], EDGE);
        let shares = if window.is_dark() {
            [0.28, 0.17, 0.09]
        } else {
            [0.19, 0.13, 0.06]
        };
        let tints = shares.map(|share| over(edge, window, share));
        let ground = tints.into_iter().find(|tint| text.contrast(*tint) >= TEXT);
        Self {
            ground: ground.unwrap_or(window).into(),
            edge: edge.into(),
            text: text.into(),
        }
    }
}

/// So much of one colour over another.
fn over(top: Rgb, below: Rgb, share: f32) -> Rgb {
    let mix = |at: usize| {
        let (top, below) = (f32::from(top.0[at]), f32::from(below.0[at]));
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "between two colours"
        )]
        let mixed = (below + (top - below) * share).round() as u8;
        mixed
    };
    // fixed-colour: worked out of two of the theme
    Rgb([mix(0), mix(1), mix(2)])
}

/// How a program draws a calendar, for [`Calendar::look`](crate::calendar::Calendar::look).
#[derive(Debug, Clone)]
pub struct Calendar {
    pub(crate) style: Paint<(), CalendarStyle>,
    pub(crate) event: Paint<Option<Rgb>, EventStyle>,
    pub(crate) sizes: Option<[Pixels; 3]>,
    pub(crate) font: Option<Font>,
    pub(crate) strong: Option<Font>,
    pub(crate) rows: Option<[f32; 2]>,
    pub(crate) focus: Focus,
}

impl Calendar {
    /// Painted like this, and its events like that, by their colour.
    pub fn new(
        style: impl Fn(&Theme) -> CalendarStyle + 'static,
        event: impl Fn(&Theme, Option<Rgb>) -> EventStyle + 'static,
    ) -> Self {
        Self {
            style: Paint::new(move |theme, ()| style(theme)),
            event: Paint::new(event),
            sizes: None,
            font: None,
            strong: None,
            rows: None,
            focus: Focus::default(),
        }
    }

    /// The sizes of what stands in events and beside the hours, of names and rows of the list, and of
    /// the numbers over the days. All other measures grow with the first.
    #[must_use]
    pub fn text(
        mut self,
        small: impl Into<Pixels>,
        text: impl Into<Pixels>,
        title: impl Into<Pixels>,
    ) -> Self {
        self.sizes = Some([small.into(), text.into(), title.into()]);
        self
    }

    /// The font, and the one of what stands out, else that of the program and the same in bold.
    #[must_use]
    pub fn fonts(mut self, font: Font, strong: Font) -> Self {
        (self.font, self.strong) = (Some(font), Some(strong));
        self
    }

    /// How high the time from one line of the hours to the next is, and a row of events.
    #[must_use]
    pub fn rows(mut self, slot: f32, row: f32) -> Self {
        self.rows = Some([slot, row]);
        self
    }

    /// What it has to do with the keyboard. With [`Focus::Program`] it takes no key.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }

    /// That of `rcubes`.
    pub(crate) fn usual() -> Self {
        Self::new(CalendarStyle::of, EventStyle::of)
    }

    /// The time between two lines and a row, for words of this size.
    pub(crate) fn heights(&self, density: Density, small: f32) -> [f32; 2] {
        self.rows.unwrap_or_else(|| {
            let slot = match density {
                Density::Compact => 20.0,
                Density::Normal => 24.0,
                Density::Comfortable => 30.0,
            };
            let slot = (slot * small / 12.0_f32).round();
            [slot, slot.min((2.0 * small).round())]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(color: Color) -> Rgb {
        let [red, green, blue, _] = color.into_rgba8();
        Rgb([red, green, blue])
    }

    /// Everything can be read, also in the hours of today, and the edge of an event is seen.
    #[test]
    fn it_has_enough_contrast() {
        for colors in Colors::ALL {
            // It lies on the window, so hours without work must be another colour than that.
            let style = CalendarStyle::of(&colors.theme("Calendar"));
            assert_eq!(rgb(style.ground), colors.get(Role::Background));
            assert_ne!(style.off, style.ground);
            let theme = colors.theme("Calendar");
            let style = CalendarStyle::of(&theme);
            let lit = |ground: Rgb| over(Rgb([255; 3]), ground, style.today.a);
            let [ground, off, chosen] = [style.ground, style.off, style.chosen].map(rgb);
            for ground in [ground, off, chosen, lit(ground), lit(off)] {
                for text in [style.text, style.quiet, style.accent] {
                    let contrast = rgb(text).contrast(ground);
                    assert!(contrast >= TEXT, "{text:?} on {ground:?}: {contrast}");
                }
            }
            for color in [
                None,
                Some(Rgb([255, 240, 80])),
                Some(Rgb([20, 20, 90])),
                Some(Rgb([200, 40, 40])),
                Some(Rgb([128, 128, 128])),
            ] {
                let event = EventStyle::of(&theme, color);
                assert!(rgb(event.text).contrast(rgb(event.ground)) >= TEXT);
                assert!(rgb(event.edge).contrast(ground) >= EDGE);
                assert!(rgb(event.edge).contrast(off) >= EDGE);
            }
        }
    }
}

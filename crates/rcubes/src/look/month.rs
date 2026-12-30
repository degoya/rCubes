//! The look of a month to choose a day in.

use iced_core::text::Shaping;
use iced_core::{Background, Border, Color, Font, Padding, Pixels, Theme, border};

use super::offers::{Beside, Opener};
use super::{Button, Focus, Paint, Popover, Tooltip};
use crate::icon::{Glyph, Icon};
use crate::theme::{Colors, Density, RADIUS, RING_WIDTH, Role, space};

/// What a day is, and what the pointer and the keyboard do with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
#[expect(clippy::struct_excessive_bools, reason = "each can be true at once")]
pub struct DayStatus {
    /// It is the value.
    pub chosen: bool,
    /// It is today.
    pub today: bool,
    /// It belongs to the month before or after the one that shows.
    pub outside: bool,
    /// It lies between the first and the last day of a span. Both of them are `chosen`.
    pub within: bool,
    /// It cannot be chosen.
    pub disabled: bool,
    /// The pointer is over it.
    pub hovered: bool,
    /// It is held down.
    pub pressed: bool,
    /// The keys are on it, or would be if the month had them.
    pub cursor: bool,
    /// The month has the keys.
    pub focused: bool,
}

/// The colours of a day.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DayStyle {
    /// Behind the number.
    pub ground: Option<Background>,
    /// The corners of the ground.
    pub radius: f32,
    /// A disc on the ground, as high as that.
    pub disc: Option<Color>,
    /// Above all of it.
    pub frame: Border,
    /// The number.
    pub text: Color,
    /// A short bar below the number.
    pub mark: Option<Color>,
    /// A line through the number.
    pub line: Option<Color>,
}

impl DayStyle {
    /// Those of `rcubes`, for `..DayStyle::of(theme, status)`. The chosen day is filled, today has a
    /// bar below its number, a disabled one a line through it, and the keys have the ring.
    pub fn of(theme: &Theme, status: DayStatus) -> Self {
        let colors = Colors::of(theme);
        let fill = colors.accent_text();
        let lit = (status.hovered || status.pressed) && !status.disabled;
        let (ground, text) = if status.chosen {
            (Some(fill), fill.on())
        } else if status.within {
            // On the ground of the span, where pale words are too pale.
            (None, colors.get(Role::Text))
        } else if lit {
            (Some(colors.get(Role::Selection)), colors.get(Role::Text))
        } else if status.outside || status.disabled {
            (None, colors.get(Role::TextMuted))
        } else {
            (None, colors.get(Role::Text))
        };
        let text = Color::from(text);
        let frame = if status.cursor && status.focused {
            border::rounded(RADIUS)
                .width(RING_WIDTH)
                .color(Color::from(colors.get(Role::Text)))
        } else {
            Border::default()
        };
        Self {
            ground: ground.map(|ground| Color::from(ground).into()),
            radius: RADIUS,
            disc: None,
            frame,
            text,
            mark: status.today.then_some(text),
            line: status.disabled.then_some(text),
        }
    }
}

/// How a program draws a month, for [`Month::look`](crate::date::Month::look), and how a
/// [`field`](crate::date::field) opens it.
#[derive(Debug, Clone)]
pub struct Month {
    pub(crate) day: Paint<DayStatus, DayStyle>,
    pub(crate) names: Paint<(), Color>,
    pub(crate) between: Paint<(), (Color, Color)>,
    pub(crate) width: f32,
    pub(crate) row: f32,
    pub(crate) inset: (Padding, Padding),
    pub(crate) text: Option<Pixels>,
    pub(crate) font: Option<Font>,
    pub(crate) today: Option<Font>,
    pub(crate) head: (f32, f32, f32),
    pub(crate) title: (Option<Pixels>, Option<Font>),
    pub(crate) shaping: Shaping,
    pub(crate) arrows: Option<Button>,
    pub(crate) signs: [Glyph; 2],
    pub(crate) weeks: (f32, f32),
    pub(crate) on_press: bool,
    pub(crate) arrow_pointer: bool,
    pub(crate) marks: bool,
    pub(crate) hints: Option<Tooltip>,
    pub(crate) focus: Focus,
    pub(crate) sign: Glyph,
    pub(crate) beside: Option<Beside>,
    pub(crate) card: Popover,
}

impl Month {
    /// That of `rcubes`.
    pub(crate) fn usual(density: Density) -> Self {
        let row = density.row();
        let look = Self::new(DayStyle::of, |theme| {
            Colors::of(theme).get(Role::TextMuted).into()
        })
        .size(7.0 * (row + space::SMALL), row)
        .inset(3, 0)
        .head(density.control(), space::TINY, space::SMALL);
        look.kerning()
    }

    /// How a field opens it.
    pub(crate) fn opener(&self) -> Opener {
        Opener {
            sign: self.sign,
            beside: self.beside.clone(),
            hints: self.hints.clone(),
            marks: self.marks,
        }
    }

    /// The days painted like this, and the names of the weekdays and the numbers of the weeks in
    /// this colour.
    pub fn new(
        day: impl Fn(&Theme, DayStatus) -> DayStyle + 'static,
        names: impl Fn(&Theme) -> Color + 'static,
    ) -> Self {
        Self {
            day: Paint::new(day),
            names: Paint::new(move |theme, ()| names(theme)),
            between: Paint::new(|theme, ()| {
                let colors = Colors::of(theme);
                let edge = colors.accent_text();
                (colors.get(Role::Selection).into(), edge.into())
            }),
            width: 252.0,
            row: 28.0,
            inset: (Padding::ZERO, Padding::ZERO),
            text: None,
            font: None,
            today: None,
            head: (28.0, space::TINY, 0.0),
            title: (None, None),
            shaping: Shaping::default(),
            arrows: None,
            signs: [Icon::Back.into(), Icon::Forward.into()],
            weeks: (space::HUGE + space::TINY, space::TINY),
            on_press: false,
            arrow_pointer: false,
            marks: false,
            hints: Some(Tooltip::default()),
            focus: Focus::default(),
            sign: Icon::Calendar.into(),
            beside: None,
            card: Popover::default(),
        }
    }

    /// How wide the days are, and how high a week is. The numbers of the weeks do not make it wider,
    /// but the days narrower.
    #[must_use]
    pub fn size(mut self, width: f32, row: f32) -> Self {
        (self.width, self.row) = (width, row);
        self
    }

    /// From the edges of a day to its ground, and to its frame.
    #[must_use]
    pub fn inset(mut self, ground: impl Into<Padding>, frame: impl Into<Padding>) -> Self {
        self.inset = (ground.into(), frame.into());
        self
    }

    /// The ground of the days of a [span](crate::date::Month::span), and the lines above and below it.
    /// It goes from the middle of the first day to the middle of the last one.
    #[must_use]
    pub fn between(mut self, colors: impl Fn(&Theme) -> (Color, Color) + 'static) -> Self {
        self.between = Paint::new(move |theme, ()| colors(theme));
        self
    }

    /// The size of the numbers and the names, else the numbers have that of the program and the
    /// names that of a note.
    #[must_use]
    pub fn text(mut self, size: impl Into<Pixels>) -> Self {
        self.text = Some(size.into());
        self
    }

    /// The font of the numbers and the names, else that of the program.
    #[must_use]
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// The font of today's number, else that of the others.
    #[must_use]
    pub fn today_font(mut self, font: Font) -> Self {
        self.today = Some(font);
        self
    }

    /// How high the line with the month is, how far above the weekdays, and how far its words are
    /// from the left edge.
    #[must_use]
    pub fn head(mut self, height: f32, gap: f32, inset: f32) -> Self {
        self.head = (height, gap, inset);
        self
    }

    /// The size and the font of the month, else those of the program.
    #[must_use]
    pub fn title(mut self, size: impl Into<Pixels>, font: Option<Font>) -> Self {
        self.title = (Some(size.into()), font);
        self
    }

    /// Sets the month with kerning. Else it is set as iced does it by default, which leaves it out
    /// where it can.
    #[must_use]
    pub fn kerning(mut self) -> Self {
        self.shaping = Shaping::Advanced;
        self
    }

    /// The buttons to the month before and after, with these icons.
    #[must_use]
    pub fn arrows(
        mut self,
        button: Button,
        previous: impl Into<Glyph>,
        next: impl Into<Glyph>,
    ) -> Self {
        self.arrows = Some(button);
        self.signs = [previous.into(), next.into()];
        self
    }

    /// How wide the column with the numbers of the weeks is, and how much of that is the gap before the
    /// days.
    #[must_use]
    pub fn weeks(mut self, width: f32, gap: f32) -> Self {
        self.weeks = (width, gap);
        self
    }

    /// A day is taken when the button goes down, not when it comes up. A finger still takes it when
    /// it comes up, because until then it may scroll.
    #[must_use]
    pub fn on_press(mut self) -> Self {
        self.on_press = true;
        self
    }

    /// The pointer stays an arrow over the days, else it is a hand over those that can be taken.
    #[must_use]
    pub fn arrow_pointer(mut self) -> Self {
        self.arrow_pointer = true;
        self
    }

    /// When the month below a [`field`](crate::date::field) closes, the whole text of the field is
    /// marked, so that typing replaces it. Else the caret is at its end.
    #[must_use]
    pub fn marks_text(mut self) -> Self {
        self.marks = true;
        self
    }

    /// The hints of the buttons look like this, or do not show.
    #[must_use]
    pub fn hints(mut self, hints: Option<Tooltip>) -> Self {
        self.hints = hints;
        self
    }

    /// What it has to do with the keyboard. With [`Focus::Program`] it takes no key, and the program
    /// leads it with [`Month::at`](crate::date::Month::at). Below a field that opened it, it
    /// has the keys all the same.
    #[must_use]
    pub fn focus(mut self, focus: Focus) -> Self {
        self.focus = focus;
        self
    }

    /// The icon of the button that opens it, in a [`field`](crate::date::field).
    #[must_use]
    pub fn sign(mut self, icon: impl Into<Glyph>) -> Self {
        self.sign = icon.into();
        self
    }

    /// That button stands behind the field and not inside of it, so far away, and the month opens
    /// below the button. `open` is how it looks while the month is open, as large as before.
    #[must_use]
    pub fn beside(mut self, button: Button, open: Button, gap: f32) -> Self {
        self.beside = Some(Beside { button, open, gap });
        self
    }

    /// What it lies on below a field.
    #[must_use]
    pub fn card(mut self, card: Popover) -> Self {
        self.card = card;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{EDGE, Rgb, TEXT};

    fn rgb(color: Color) -> Rgb {
        let [red, green, blue, _] = color.into_rgba8();
        Rgb([red, green, blue])
    }

    /// Every number can be read, and what says that a day is chosen or has the keys is seen.
    #[test]
    fn it_has_enough_contrast() {
        for colors in Colors::ALL {
            let theme = colors.theme("Month");
            let surface = colors.get(Role::Surface);
            for bits in 0..128_u8 {
                let bit = |at: u8| bits & (1 << at) != 0;
                let status = DayStatus {
                    chosen: bit(0),
                    today: bit(1),
                    outside: bit(2),
                    disabled: bit(3),
                    hovered: bit(4),
                    cursor: bit(5),
                    focused: true,
                    // Never both.
                    within: bit(6) && !bit(0),
                    ..DayStatus::default()
                };
                let style = DayStyle::of(&theme, status);
                let ground = match style.ground {
                    Some(Background::Color(color)) => rgb(color),
                    _ if status.within => colors.get(Role::Selection),
                    _ => surface,
                };
                assert!(rgb(style.text).contrast(ground) >= TEXT, "{status:?}");
                if status.chosen {
                    assert!(ground.contrast(surface) >= EDGE, "{status:?}");
                }
                if status.cursor {
                    let ring = rgb(style.frame.color);
                    assert!(ring.contrast(surface) >= EDGE, "{status:?}");
                }
                assert_eq!(style.mark.is_some(), status.today);
                assert_eq!(style.line.is_some(), status.disabled);
            }
        }
    }
}

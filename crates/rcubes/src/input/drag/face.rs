//! How a line or an area with a knob looks.

use iced_core::{Color, Rectangle, Theme, border, renderer};

use super::super::color::paint;
use super::super::{dots, tick::MARK};
use super::Pair;
use crate::theme::{Colors, EDGE, RADIUS, Rgb, Role};

/// How high the line is that the knob moves on.
const LINE: f32 = 4.0;
/// The mark across a line at its middle.
const MIDDLE: f32 = 12.0;
/// The same for the line of all hues, because it shows something.
const STRIP: f32 = 12.0;

/// What the knob moves on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in super::super) enum Face {
    /// A line that is filled up to the knob, from this part of the way or from the low end.
    Line {
        zero: Option<f64>,
        tint: Option<Rgb>,
    },
    /// All hues, from 0 to 360.
    Hues,
    /// Saturation and brightness of this hue, each from 0 to 100.
    Shades(f64),
}

/// Where everything is, and how.
pub(super) struct Place {
    pub bounds: Rectangle,
    pub knob: Rectangle,
    /// Where a line is that stands. The other two are as if it lay.
    pub stands: Option<Rectangle>,
    /// The low end is at the other side.
    pub reversed: bool,
    /// The pointer is over it or holds it.
    pub near: bool,
    pub disabled: bool,
}

impl Face {
    pub(super) fn draw<R: iced_core::Renderer>(
        self,
        [x, y]: Pair<f64>,
        place: &Place,
        renderer: &mut R,
        theme: &Theme,
    ) {
        let colors = Colors::of(theme);
        let color = match self {
            Self::Line { zero, tint } => return line(renderer, &colors, place, (zero, tint)),
            Self::Hues => [x, 100.0, 100.0],
            Self::Shades(hue) => [hue, x, y],
        };
        let (area, radius) = if self == Self::Hues {
            let above = (place.bounds.height - STRIP) / 2.0;
            let strip = Rectangle {
                y: place.bounds.y + above,
                height: STRIP,
                ..place.bounds
            };
            (strip, STRIP / 2.0)
        } else {
            (place.bounds, 0.0)
        };
        if place.disabled {
            dots::draw(renderer, &colors, area, radius.max(RADIUS));
            dots::draw(renderer, &colors, place.knob, MARK / 2.0);
            return;
        }
        if area.width < MARK || area.height < MARK && self != Self::Hues {
            return;
        }
        match self {
            Self::Shades(hue) => paint::shades(renderer, area, hue),
            // Below the middle of the edge, or the colours show outside of it on shared dots.
            _ => paint::hues(renderer, area.shrink(0.5)),
        }
        let edge = renderer::Quad {
            bounds: area,
            border: border::rounded(radius)
                .color(Color::from(colors.field_border()))
                .width(1),
            ..renderer::Quad::default()
        };
        renderer.fill_quad(edge, Color::TRANSPARENT);
        paint::knob(renderer, place.knob, color, place.near);
    }
}

fn line<R: iced_core::Renderer>(
    renderer: &mut R,
    colors: &Colors,
    place: &Place,
    (zero, tint): (Option<f64>, Option<Rgb>),
) {
    let grounds = [Role::Background, Role::Surface].map(|role| colors.get(role));
    let tint = tint.map(|tint| tint.readable(&grounds, EDGE));
    let accent = tint.unwrap_or(colors.accent_text());
    let Place {
        bounds,
        knob,
        near,
        disabled,
        stands,
        reversed,
    } = *place;
    let real = |mut laid: Rectangle| {
        if reversed {
            laid.x = 2.0 * bounds.center_x() - laid.x - laid.width;
        }
        stands.map_or(laid, |stands| super::super::scale::stands(laid, stands))
    };
    let mut line = |from: f32, to: f32, color| {
        let line = renderer::Quad {
            bounds: real(Rectangle {
                x: from,
                y: bounds.center_y() - LINE / 2.0,
                width: to - from,
                height: LINE,
            }),
            border: border::rounded(LINE / 2.0),
            ..renderer::Quad::default()
        };
        renderer.fill_quad(line, Color::from(color));
    };
    // A gap at the disabled knob, because it is empty.
    let (left, right) = (bounds.x, bounds.x + bounds.width);
    line(knob.x + knob.width, right, colors.field_border());
    let filled = if disabled {
        colors.field_border()
    } else {
        accent
    };
    if let Some(zero) = zero {
        line(left, knob.x, colors.field_border());
        let zero = left + MARK / 2.0 + zero as f32 * (bounds.width - MARK).max(0.0);
        if zero < knob.x {
            line(zero, knob.x, filled);
        } else if zero > knob.x + knob.width {
            line(knob.x + knob.width, zero, filled);
        }
        // The middle can be seen, also when nothing is filled.
        let middle = renderer::Quad {
            bounds: real(Rectangle {
                x: zero - 1.0,
                y: bounds.center_y() - MIDDLE / 2.0,
                width: 2.0,
                height: MIDDLE,
            }),
            ..renderer::Quad::default()
        };
        renderer.fill_quad(middle, Color::from(colors.field_border()));
    } else {
        line(left, knob.x, filled);
    }
    let knob = real(knob);
    if disabled {
        dots::draw(renderer, colors, knob, MARK / 2.0);
    } else {
        let edge = if near {
            (colors.get(Role::Text), 2.0)
        } else {
            (accent, 1.0)
        };
        let knob = renderer::Quad {
            bounds: knob,
            border: border::rounded(MARK / 2.0)
                .color(Color::from(edge.0))
                .width(edge.1),
            ..renderer::Quad::default()
        };
        renderer.fill_quad(knob, Color::from(tint.unwrap_or(colors.get(Role::Accent))));
    }
}

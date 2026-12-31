//! A colour made lighter or darker until it reads, its hue kept.
//!
//! fixed-colour: the colours are the document's own, and black and white are the ends of the way

use iced_core::Color;

use crate::theme::Rgb;

fn rgb(color: Color) -> Rgb {
    let [r, g, b, _] = color.into_rgba8();
    Rgb([r, g, b])
}

/// How well `ink` is read on `ground`.
pub(crate) fn reads(ink: Color, ground: Color) -> f32 {
    rgb(ink).contrast(rgb(ground))
}

/// Hue, saturation and lightness, each 0 to 1.
fn hsl(color: Color) -> (f32, f32, f32) {
    let Color { r, g, b, .. } = color;
    let (most, least) = (r.max(g).max(b), r.min(g).min(b));
    let light = f32::midpoint(most, least);
    let span = most - least;
    if span <= f32::EPSILON {
        return (0.0, 0.0, light);
    }
    let strong = span / (1.0 - (2.0 * light - 1.0).abs()).max(f32::EPSILON);
    let hue = if most.total_cmp(&r).is_eq() {
        ((g - b) / span).rem_euclid(6.0)
    } else if most.total_cmp(&g).is_eq() {
        (b - r) / span + 2.0
    } else {
        (r - g) / span + 4.0
    };
    (hue / 6.0, strong.min(1.0), light)
}

fn of_hsl(hue: f32, strong: f32, light: f32) -> Color {
    let span = (1.0 - (2.0 * light - 1.0).abs()) * strong;
    let side = hue * 6.0;
    let part = span * (1.0 - (side.rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match side as u8 {
        0 => (span, part, 0.0),
        1 => (part, span, 0.0),
        2 => (0.0, span, part),
        3 => (0.0, part, span),
        4 => (part, 0.0, span),
        _ => (span, 0.0, part),
    };
    let base = light - span / 2.0;
    let fit = |value: f32| (value + base).clamp(0.0, 1.0);
    Color::from_rgb(fit(r), fit(g), fit(b))
}

/// `ink` lighter or darker until it is read on `ground`.
pub(crate) fn legible(ink: Color, ground: Color, least: f32) -> Color {
    if reads(ink, ground) >= least {
        return ink;
    }
    let up = reads(Color::WHITE, ground) >= reads(Color::BLACK, ground);
    let (hue, strong, light) = hsl(ink);
    for step in 1_u8..=20 {
        let way = f32::from(step) / 20.0;
        let light = if up {
            light + (1.0 - light) * way
        } else {
            light * (1.0 - way)
        };
        let found = of_hsl(hue, strong, light);
        if reads(found, ground) >= least {
            return found;
        }
    }
    if up { Color::WHITE } else { Color::BLACK }
}

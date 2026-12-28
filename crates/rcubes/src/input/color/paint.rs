//! Areas in all colours. iced draws only gradients of eight colours, and the graphics card mixes
//! two of them in a curve, not evenly. So they are put together of many short ones.
//!
//! fixed-colour: here the colours are what is shown

use iced_core::gradient::Linear;
use iced_core::{Color, Degrees, Rectangle, border, renderer};

use super::super::tick::MARK;
use super::picked::mixed;

/// How many steps a gradient of iced has at most.
const MOST: usize = 7;

/// Saturation to the right and brightness upwards. The outermost colours reach as far as the edge,
/// half a knob beyond the last place of its middle.
pub(in super::super) fn shades<R: iced_core::Renderer>(
    renderer: &mut R,
    area: Rectangle,
    hue: f64,
) {
    let way = (area.width - MARK).max(0.0);
    // With 128 of them, two beside each other differ by 2 of 255 at most.
    let count = (way / 2.0).clamp(2.0, 128.0) as usize;
    let last = count - 1;
    let step = way / last as f32;
    for at in 0..count {
        // Each reaches below the next one, so no seam shows where dots are shared.
        let middle = MARK / 2.0 + at as f32 * step;
        let from = if at == 0 { 0.0 } else { middle - step / 2.0 };
        let to = if at == last {
            area.width
        } else {
            middle + step * 1.5
        };
        let column = Rectangle {
            x: area.x + from,
            width: to - from,
            ..area
        };
        let saturation = 100.0 * at as f64 / last as f64;
        ramp(renderer, column, true, (24, 0.0), |down| {
            mixed([hue, saturation, 100.0 * (1.0 - down)])
        });
    }
}

/// All hues from the left to the right.
pub(in super::super) fn hues<R: iced_core::Renderer>(renderer: &mut R, area: Rectangle) {
    ramp(renderer, area, false, (36, area.height / 2.0), |part| {
        mixed([360.0 * part, 100.0, 100.0])
    });
}

/// Colours from one end to the other in so many steps, each exact at its ends.
fn ramp<R: iced_core::Renderer>(
    renderer: &mut R,
    area: Rectangle,
    down: bool,
    (steps, radius): (usize, f32),
    color: impl Fn(f64) -> Color,
) {
    let whole = if down { area.height } else { area.width };
    let way = (whole - MARK).max(0.0);
    let place = |step: usize| MARK / 2.0 + way * step as f32 / steps as f32;
    let angle = Degrees(if down { 180.0 } else { 90.0 });
    // Each begins where the last step of the one before does, which hides the seam.
    for first in (0..steps).step_by(MOST - 1) {
        let last = (first + MOST).min(steps);
        let from = if first == 0 { 0.0 } else { place(first) };
        let to = if last == steps { whole } else { place(last) };
        let gradient = (first..=last).fold(Linear::new(angle), |gradient, step| {
            let offset = (place(step) - from) / (to - from).max(1.0);
            gradient.add_stop(offset.min(1.0), color(step as f64 / steps as f64))
        });
        let bounds = if down {
            Rectangle {
                y: area.y + from,
                height: to - from,
                ..area
            }
        } else {
            Rectangle {
                x: area.x + from,
                width: to - from,
                ..area
            }
        };
        let left = if first == 0 { radius } else { 0.0 };
        let right = if last == steps { radius } else { 0.0 };
        let quad = renderer::Quad {
            bounds,
            border: border::rounded(border::left(left).right(right)),
            ..renderer::Quad::default()
        };
        renderer.fill_quad(quad, gradient);
    }
}

/// A ring in black and white is seen on every colour.
pub(in super::super) fn knob<R: iced_core::Renderer>(
    renderer: &mut R,
    bounds: Rectangle,
    color: [f64; 3],
    near: bool,
) {
    let width = if near { 4.0 } else { 3.0 };
    for (bounds, color) in [
        (bounds, Color::BLACK),
        (bounds.shrink(1), Color::WHITE),
        (bounds.shrink(width), mixed(color)),
    ] {
        let circle = renderer::Quad {
            bounds,
            border: border::rounded(bounds.width / 2.0),
            ..renderer::Quad::default()
        };
        renderer.fill_quad(circle, color);
    }
}

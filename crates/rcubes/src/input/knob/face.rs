//! How a knob looks: a scale and an arc round a cap with a pointer.

use std::f32::consts::{FRAC_PI_4, PI};

use iced_core::{Color, Point, Radians, Rectangle, Theme, Vector};
use iced_widget::canvas::path::Arc;
use iced_widget::canvas::{Frame, LineCap, Path, Stroke, gradient};
use iced_widget::graphics::geometry;

use super::super::dots;
use crate::look::KnobStyle;
use crate::theme::Colors;

/// The scale begins at the lower left and ends at the lower right.
const START: f32 = 3.0 * FRAC_PI_4;
const ROUND: f32 = 1.5 * PI;
const TICKS: u8 = 20;
/// How far the rim of the cap is from the middle.
const RIM: f32 = 0.67;

/// The scale is open below, so a knob is less high than wide.
pub(super) const HIGH: f32 = 0.87;

fn angle(part: f32) -> f32 {
    START + ROUND * part
}

/// Where the value is and where the arc begins, as parts of the way.
pub(super) struct Place {
    pub now: f32,
    pub zero: f32,
    /// In place of the cap there is a ring of dots.
    pub dots: bool,
}

pub(super) fn draw<R: geometry::Renderer>(
    renderer: &mut R,
    theme: &Theme,
    bounds: Rectangle,
    place: &Place,
    style: &KnobStyle,
) {
    if bounds.width < 1.0 || bounds.height < 1.0 {
        return;
    }
    let mut frame = Frame::new(renderer, bounds.size());
    let all = bounds.width / 2.0;
    let middle = Point::new(all, all);
    let on = |angle: f32, far: f32| {
        middle + Vector::new(angle.cos() * far * all, angle.sin() * far * all)
    };
    let line = |color: Color, width: f32| {
        Stroke::default()
            .with_color(color)
            .with_width(width)
            .with_line_cap(LineCap::Round)
    };

    for (long, color) in [(false, style.tick), (true, style.long_tick)] {
        let ticks = Path::new(|path| {
            for tick in (0..=TICKS).filter(|tick| (tick % 5 == 0) == long) {
                let at = angle(f32::from(tick) / f32::from(TICKS));
                path.move_to(on(at, if long { 0.89 } else { 0.92 }));
                path.line_to(on(at, 0.98));
            }
        });
        frame.stroke(&ticks, line(color, 1.0));
    }

    let arc = |from: f32, to: f32| {
        Path::new(|path| {
            path.arc(Arc {
                center: middle,
                radius: 0.8 * all,
                start_angle: Radians(angle(from)),
                end_angle: Radians(angle(to)),
            });
        })
    };
    let wide = 0.085 * all;
    frame.stroke(&arc(0.0, 1.0), line(style.track, wide));
    let Place { now, zero, .. } = *place;
    #[expect(clippy::float_cmp, reason = "the same value gives the same part")]
    if now != zero {
        let filled = arc(now.min(zero), now.max(zero));
        frame.stroke(&filled, line(style.fill, wide));
    }

    if !place.dots {
        for (far, dark) in [(0.71, 0.18), (0.69, 0.3)] {
            let below = middle + Vector::new(0.0, 0.02 * all);
            let shadow = Path::circle(below, far * all);
            frame.fill(&shadow, style.shadow.scale_alpha(dark));
        }
        for (far, [top, bottom]) in [(RIM, style.rim), (0.645, style.cap)] {
            let edge = Vector::new(0.0, far * all);
            let light = gradient::Linear::new(middle - edge, middle + edge)
                .add_stop(0.0, top)
                .add_stop(1.0, bottom);
            frame.fill(&Path::circle(middle, far * all), light);
        }
        if let Some(edge) = style.edge {
            frame.stroke(&Path::circle(middle, RIM * all), line(edge, 1.0));
        }
    }
    let at = angle(now);
    let pointer = Path::line(on(at, 0.3), on(at, 0.57));
    frame.stroke(&pointer, line(style.pointer, 0.045 * all));

    let drawn = frame.into_geometry();
    renderer.with_translation(bounds.position() - Point::ORIGIN, |renderer| {
        renderer.draw_geometry(drawn);
    });
    if place.dots {
        let corner = bounds.position() + Vector::new(all, all) * (1.0 - RIM);
        let size = iced_core::Size::new(2.0 * RIM * all, 2.0 * RIM * all);
        let ring = Rectangle::new(corner, size);
        dots::draw(renderer, &Colors::of(theme), ring, RIM * all);
    }
}

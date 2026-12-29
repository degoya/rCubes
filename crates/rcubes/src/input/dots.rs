//! The edge of what is disabled.

use std::f32::consts::FRAC_PI_2;

use iced_core::widget::Tree;
use iced_core::{
    Layout, Length, Point, Rectangle, Size, Theme, Vector, Widget, border, layout, mouse, renderer,
};
use iced_widget::Stack;

use crate::Element;
use crate::theme::Colors;

const DOT: f32 = 1.5;
/// From one dot to the next, about.
const STEP: f32 = 4.0;

/// Puts a dotted edge on a control that is disabled. It has no focus to lose, so the view may have
/// another shape for it.
pub(crate) fn dotted_if<'a, Message, R>(
    disabled: bool,
    radius: f32,
    control: impl Into<Element<'a, Message, R>>,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    if disabled {
        let dots = Element::new(Dots { radius });
        Stack::new().push(control).push(dots).into()
    } else {
        control.into()
    }
}

struct Dots {
    radius: f32,
}

impl<Message, R: iced_core::Renderer> Widget<Message, Theme, R> for Dots {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, _: &mut Tree, _: &R, limits: &layout::Limits) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn draw(
        &self,
        _: &Tree,
        renderer: &mut R,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        draw(renderer, &Colors::of(theme), layout.bounds(), self.radius);
    }
}

/// Draws the dots on the inside of the edge of an area.
pub(crate) fn draw(
    renderer: &mut impl iced_core::Renderer,
    colors: &Colors,
    area: Rectangle,
    radius: f32,
) {
    let area = area.shrink(DOT / 2.0);
    for place in around(area.size(), radius) {
        let corner = area.position() + (place - Point::new(DOT / 2.0, DOT / 2.0));
        let dot = renderer::Quad {
            bounds: Rectangle::new(corner, Size::new(DOT, DOT)),
            border: border::rounded(DOT / 2.0),
            snap: false,
            ..renderer::Quad::default()
        };
        renderer.fill_quad(dot, iced_core::Color::from(colors.field_border()));
    }
}

/// Places at the same distance on the edge of an area with round corners.
fn around(size: Size, radius: f32) -> Vec<Point> {
    let Size { width, height } = size;
    if !(width > 0.0 && height > 0.0) {
        return Vec::new();
    }
    let radius = radius.min(width / 2.0).min(height / 2.0);
    let (across, down) = (width - 2.0 * radius, height - 2.0 * radius);
    let arc = FRAC_PI_2 * radius;
    // Each side: where it starts, its way, its length and the centre of the corner behind it.
    let (right, bottom) = (width - radius, height - radius);
    let sides = [
        ((radius, 0.0), (1.0, 0.0), across, (right, radius)),
        ((width, radius), (0.0, 1.0), down, (right, bottom)),
        ((right, height), (-1.0, 0.0), across, (radius, bottom)),
        ((0.0, bottom), (0.0, -1.0), down, (radius, radius)),
    ];
    let total = 2.0 * (across + down) + 4.0 * arc;
    let count = (total / STEP).round().max(1.0);
    let step = total / count;
    let mut places = Vec::new();
    // What is left over from the part before.
    let mut at = 0.0;
    for ((x, y), (right, down), length, (middle_x, middle_y)) in sides {
        while at < length {
            places.push(Point::new(x, y) + Vector::new(right, down) * at);
            at += step;
        }
        at -= length;
        while at < arc {
            let (sin, cos) = (at / radius).sin_cos();
            let way = Vector::new(right, down) * sin + Vector::new(down, -right) * cos;
            places.push(Point::new(middle_x, middle_y) + way * radius);
            at += step;
        }
        at -= arc;
    }
    // Rounding may put a last one on the first.
    while places.len() as f32 > count {
        places.pop();
    }
    places
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dots_lie_on_the_edge_at_the_same_distance() {
        for (width, height, radius) in [
            (100.0, 28.0, 4.0),
            (16.0, 16.0, 8.0),
            (32.0, 16.0, 99.0),
            (20.0, 20.0, 0.0),
        ] {
            let places = around(Size::new(width, height), radius);
            assert!(places.len() > 8);
            let next = places.iter().cycle().skip(1);
            for (one, two) in places.iter().zip(next) {
                let far = one.distance(*two);
                assert!(far > STEP * 0.6 && far < STEP * 1.2, "{one:?} {two:?}");
                let within = |at: f32, end: f32| at > -0.01 && at < end + 0.01;
                assert!(within(one.x, width) && within(one.y, height), "{one:?}");
            }
        }
        assert_eq!(around(Size::ZERO, 4.0), []);
    }
}

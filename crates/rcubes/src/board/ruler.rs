//! The rulers above and on the left, and the size beside what changes.

use std::hash::Hash;

use iced_core::text::Shaping;
use iced_core::{Color, Font, Pixels, Point, Rectangle, Size, text};
use iced_widget::container;
use iced_widget::graphics::geometry;

use super::hand::Hand;
use super::paint::Brush;
use super::widget::Surface;
use crate::float::paint::{fill, usual_card, width, write};
use crate::theme::space;

/// How wide the ruler on the left is, and how high the one above.
pub(super) const RULERS: Size = Size::new(34.0, 20.0);
/// The numbers are so large, and so far from one to the next at least.
const TEXT: f32 = 10.0;
const APART: f32 = 56.0;

/// The next larger one of 1, 2, 5, 10, 20, 50 and so on.
fn round(step: f32) -> f32 {
    let mut ten = 1.0;
    // A board goes no further than to 1e9.
    while ten < 1e9 {
        for by in [1.0, 2.0, 5.0] {
            if by * ten >= step {
                return by * ten;
            }
        }
        ten *= 10.0;
    }
    ten
}

impl<K, Message, R> Surface<'_, K, Message, R>
where
    K: Clone + Eq + Hash + 'static,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    /// Whether a point lies on one of the rulers.
    pub(super) fn is_on_ruler(&self, at: Point) -> bool {
        self.own.rulers && (at.x < RULERS.width || at.y < RULERS.height)
    }

    pub(super) fn rulers(&self, hand: &Hand<K>, brush: &Brush<'_>, renderer: &mut R) {
        let (plan, style) = (brush.plan, &brush.style);
        let size = plan.size;
        let set = (Pixels(TEXT), brush.font, Shaping::Advanced);
        let corner = brush.corner;
        let mut paint = |place: Rectangle, color: Color| fill(renderer, place + corner, 0.0, color);
        let above = Rectangle::with_size(Size::new(size.width, RULERS.height));
        let left = Rectangle::with_size(Size::new(RULERS.width, size.height));
        paint(above, style.map);
        paint(left, style.map);
        let step = round(APART / plan.zoom);
        let seen = plan.seen();
        let mut names = Vec::new();
        for is_above in [true, false] {
            let (from, long) = if is_above {
                (seen.x, seen.width)
            } else {
                (seen.y, seen.height)
            };
            let small = step / 5.0;
            let first = (from / small).floor();
            // Counted by itself: far away a number does not grow by one any more.
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "as many as fit on the screen"
            )]
            let count = ((long / small).ceil() as u16).saturating_add(1);
            for nth in 0..count {
                let nth = first + f32::from(nth);
                let number = nth * small;
                let has_name = nth.rem_euclid(5.0) == 0.0;
                let there = plan.point(Point::new(number, number));
                let share = if has_name { 1.0 } else { 0.25 };
                let (place, at) = if is_above {
                    let tall = RULERS.height * share;
                    let x = there.x.round();
                    let place =
                        Rectangle::new(Point::new(x, RULERS.height - tall), Size::new(1.0, tall));
                    (place, Point::new(x + 3.0, TEXT * 0.7))
                } else {
                    let wide = RULERS.width * share;
                    let y = there.y.round();
                    let place =
                        Rectangle::new(Point::new(RULERS.width - wide, y), Size::new(wide, 1.0));
                    (place, Point::new(2.0, y + TEXT * 0.8))
                };
                let shows = if is_above {
                    place.x >= RULERS.width
                } else {
                    place.y >= RULERS.height
                };
                if shows {
                    paint(place, style.edge);
                    if has_name {
                        names.push((format!("{}", number + 0.0), at));
                    }
                }
            }
        }
        if let Some(at) = hand.over {
            let lines = [
                Rectangle::new(Point::new(at.x - 1.0, 0.0), Size::new(2.0, RULERS.height)),
                Rectangle::new(Point::new(0.0, at.y - 1.0), Size::new(RULERS.width, 2.0)),
            ];
            for line in lines {
                paint(line, style.guide);
            }
        }
        // Where both meet there is neither.
        paint(Rectangle::with_size(RULERS), style.map);
        paint(
            Rectangle::new(
                Point::new(0.0, RULERS.height - 1.0),
                Size::new(size.width, 1.0),
            ),
            style.edge,
        );
        paint(
            Rectangle::new(
                Point::new(RULERS.width - 1.0, 0.0),
                Size::new(1.0, size.height),
            ),
            style.edge,
        );
        let clip = Rectangle::with_size(size) + corner;
        for (words, at) in names {
            // A long number has no room on the left, and half of one would be another.
            let is_left = at.x < RULERS.width;
            let room = if is_left {
                RULERS.width - 3.0
            } else {
                size.width - at.x
            };
            if at.y + TEXT / 2.0 > size.height || width::<R>(&words, set) > room {
                continue;
            }
            write(renderer, words, set, (at + corner, style.text), clip);
        }
    }

    /// How large the item is that changes or is drawn.
    pub(super) fn size_beside(&self, place: Rectangle, brush: &Brush<'_>, renderer: &mut R) {
        let words = format!("{:.0} × {:.0}", place.width, place.height);
        let set = (Pixels(brush.size * 0.85), brush.font, Shaping::Advanced);
        let own = Size::new(
            width::<R>(&words, set).ceil() + 2.0 * space::SMALL,
            brush.size * 1.5,
        );
        let seen = brush.plan.place(place);
        let area = brush.plan.size;
        let most = |size: f32, own: f32| (size - own - 2.0).max(0.0);
        let at = Point::new(
            (seen.x + seen.width - own.width).clamp(0.0, most(area.width, own.width)),
            (seen.y + seen.height + space::SMALL).clamp(0.0, most(area.height, own.height)),
        );
        let place = Rectangle::new(at, own) + brush.corner;
        let card = usual_card(brush.theme, 4.0);
        container::draw_background(renderer, &card, place);
        let color = card.text_color.unwrap_or(brush.style.text);
        let at = Point::new(place.x + space::SMALL, place.center_y());
        write(renderer, words, set, (at, color), place);
    }
}

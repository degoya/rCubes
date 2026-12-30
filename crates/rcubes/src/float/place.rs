//! Where something stands that opens at a control.

use iced_core::{Point, Rectangle, Size};

use crate::theme::space;

/// Between a control and what opens there, and between that and the edge of the window.
pub(super) const GAP: f32 = space::TINY;
/// So far a submenu lies over its menu, so that the pointer meets no gap between them.
const OVERLAP: f32 = 3.0;

/// The side of a control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Above,
    Below,
    /// At the right, its middle at that of the control.
    Beside,
}

/// All the room that there can be.
pub(super) fn room(window: Size) -> Size {
    within(window, GAP)
}

/// The window without its edge.
pub(super) fn within(window: Size, edge: f32) -> Size {
    Size::new(
        (window.width - 2.0 * edge).max(0.0),
        (window.height - 2.0 * edge).max(0.0),
    )
}

/// On the wanted side of `face`, or on the other one where it does not fit and there is more room.
/// It begins where the face begins, or has the same middle, but always lies inside the window and
/// is made smaller where it has to be. `gap` lies between both.
pub(super) fn at(
    face: Rectangle,
    size: Size,
    window: Size,
    side: (Side, f32),
    centred: bool,
) -> Rectangle {
    at_edge(face, size, window, side, centred, GAP)
}

/// The same, so close to the edge of the window.
pub(super) fn at_edge(
    face: Rectangle,
    size: Size,
    window: Size,
    (side, gap): (Side, f32),
    centred: bool,
    edge: f32,
) -> Rectangle {
    let width = size.width.min(within(window, edge).width);
    if side == Side::Beside {
        let right = face.x + face.width + gap;
        let left = face.x - gap - width;
        let has_right = right + width + edge <= window.width;
        if has_right || left >= edge {
            let height = size.height.min(within(window, edge).height);
            let y = face.center_y() - height / 2.0;
            let y = y.min(window.height - height - edge).max(edge);
            let x = if has_right { right } else { left };
            return Rectangle::new(Point::new(x, y), Size::new(width, height));
        }
    }
    let x = if centred {
        face.center_x() - width / 2.0
    } else {
        face.x
    };
    let x = x.min(window.width - width - edge).max(edge);
    // What is scrolled out of sight counts as at the edge that it left over.
    let top = face.y.clamp(0.0, window.height);
    let bottom = (face.y + face.height).clamp(0.0, window.height);
    let above = (top - gap - edge).max(0.0);
    let below = (window.height - bottom - gap - edge).max(0.0);
    let is_below = match side {
        Side::Below | Side::Beside => size.height <= below || below >= above,
        Side::Above => size.height > above && below > above,
    };
    let (y, height) = if is_below {
        (bottom + gap, size.height.min(below))
    } else {
        let height = size.height.min(above);
        (top - gap - height, height)
    };
    Rectangle::new(Point::new(x, y), Size::new(width, height))
}

/// Right below `face`, or right above it when there is more room, as the lists of iced.
pub(super) fn roomier(face: Rectangle, size: Size, window: Size) -> Rectangle {
    let above = face.y;
    let below = window.height - face.y - face.height;
    let height = size.height.min(above.max(below)).max(0.0);
    let y = if below > above {
        face.y + face.height
    } else {
        face.y - height
    };
    Rectangle::new(Point::new(face.x, y), Size::new(size.width, height))
}

/// Beside the entry `face` of a menu, its first row at the height of the entry: right of it, left
/// where there is no room, and over it only where neither side has any.
pub(super) fn beside(face: Rectangle, size: Size, window: Size, padding: f32) -> Rectangle {
    let Size { width, height } = room(window);
    let size = Size::new(size.width.min(width), size.height.min(height));
    let right = face.x + face.width - OVERLAP;
    let left = face.x - size.width + OVERLAP;
    let x = if right + size.width + GAP <= window.width {
        right
    } else if left >= GAP {
        left
    } else {
        (window.width - size.width - GAP).max(GAP)
    };
    let y = (face.y - padding)
        .min(window.height - size.height - GAP)
        .max(GAP);
    Rectangle::new(Point::new(x, y), size)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Size = Size::new(400.0, 300.0);

    fn face(x: f32, y: f32) -> Rectangle {
        Rectangle::new(Point::new(x, y), Size::new(60.0, 20.0))
    }

    fn below(face: Rectangle, width: f32, height: f32) -> Rectangle {
        at(
            face,
            Size::new(width, height),
            WINDOW,
            (Side::Below, GAP),
            false,
        )
    }

    #[test]
    fn it_stands_below_and_inside_the_window() {
        let button = face(100.0, 50.0);
        let place = below(button, 200.0, 100.0);
        assert_eq!(place.position(), Point::new(100.0, 74.0));
        assert_eq!(place.size(), Size::new(200.0, 100.0));
        assert_eq!(below(button, 350.0, 100.0).x, 46.0, "moved left");
        let wide = below(button, 900.0, 1.0);
        assert_eq!((wide.x, wide.width), (4.0, 392.0), "cut last");
        let high = below(button, 200.0, 900.0);
        assert_eq!((high.y, high.height), (74.0, 222.0), "it has to scroll");
    }

    #[test]
    fn it_turns_to_the_other_side_at_the_edge() {
        let low = below(face(100.0, 270.0), 200.0, 100.0);
        assert_eq!(low.y + low.height, 266.0);
        let above = |y| {
            let size = Size::new(20.0, 30.0);
            at(face(100.0, y), size, WINDOW, (Side::Above, GAP), true)
        };
        assert_eq!(above(100.0).y, 66.0);
        assert_eq!(above(20.0).y, 44.0, "no room above");
        assert_eq!(above(100.0).x, 120.0, "the same middle");
        // A row that is scrolled out of sight.
        assert_eq!(below(face(100.0, -500.0), 200.0, 100.0).y, GAP);
    }

    #[test]
    fn a_submenu_stands_right_of_its_entry_and_left_where_there_is_no_room() {
        let window = Size::new(800.0, 600.0);
        let of = |x, y| {
            let entry = Rectangle::new(Point::new(x, y), Size::new(250.0, 30.0));
            beside(entry, Size::new(200.0, 300.0), window, 4.0)
        };
        assert_eq!(of(100.0, 100.0).position(), Point::new(347.0, 96.0));
        assert_eq!(of(500.0, 100.0).x + 200.0, 503.0);
        assert_eq!(of(100.0, 560.0).y + 300.0, 596.0, "moved up, whole");
        let entry = Rectangle::new(Point::new(20.0, 10.0), Size::new(250.0, 30.0));
        let small = Size::new(300.0, 200.0);
        let all = beside(entry, Size::new(280.0, 900.0), small, 4.0);
        assert!(all.is_within(&Rectangle::with_size(small)), "{all:?}");
    }
}

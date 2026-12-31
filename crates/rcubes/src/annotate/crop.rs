//! The frame that cuts out a part of a picture.

use iced_core::{Point, Rectangle, Size};

use crate::board::Grip;

/// Which part of a changed frame is allowed: it lies within the picture, in whole dots, and as wide
/// for its height as the ratio says. The side away from the grip stays where it is. At a corner the
/// side counts that changed more since `before`.
pub(super) fn allowed(
    place: Rectangle,
    grip: Grip,
    ratio: Option<f32>,
    picture: Size,
    before: Option<Rectangle>,
) -> Rectangle {
    let is_left = matches!(grip, Grip::UpperLeft | Grip::Left | Grip::LowerLeft);
    let is_above = matches!(grip, Grip::UpperLeft | Grip::Top | Grip::UpperRight);
    // The corner that stays, within the picture. There is room for one dot beside it.
    let stays = |at: f32, all: f32, is_far: bool| {
        if is_far {
            at.round().clamp(1.0, all)
        } else {
            at.round().clamp(0.0, all - 1.0)
        }
    };
    let anchor = Point::new(
        if is_left {
            stays(place.x + place.width, picture.width, true)
        } else {
            stays(place.x, picture.width, false)
        },
        if is_above {
            stays(place.y + place.height, picture.height, true)
        } else {
            stays(place.y, picture.height, false)
        },
    );
    let room = Size::new(
        if is_left {
            anchor.x
        } else {
            picture.width - anchor.x
        },
        if is_above {
            anchor.y
        } else {
            picture.height - anchor.y
        },
    );
    // A drag that began outside brings only what lies within.
    let far = Point::new(
        if is_left {
            place.x
        } else {
            place.x + place.width
        },
        if is_above {
            place.y
        } else {
            place.y + place.height
        },
    );
    let (wide, high) = ((far.x - anchor.x).abs(), (far.y - anchor.y).abs());
    let by_height = |ratio: f32| match grip {
        Grip::Top | Grip::Bottom => true,
        Grip::Left | Grip::Right => false,
        _ => before.is_some_and(|before| {
            (place.height - before.height).abs() * ratio > (place.width - before.width).abs()
        }),
    };
    let (mut wide, mut high) = match ratio {
        Some(ratio) if by_height(ratio) => (high * ratio, high),
        Some(ratio) => (wide, wide / ratio),
        None => (wide.min(room.width), high.min(room.height)),
    };
    if ratio.is_some() {
        let share = (room.width / wide.max(1.0))
            .min(room.height / high.max(1.0))
            .min(1.0);
        (wide, high) = (wide * share, high * share);
    }
    let wide = wide.round().max(1.0);
    let high = high.round().max(1.0);
    Rectangle {
        x: if is_left { anchor.x - wide } else { anchor.x },
        y: if is_above { anchor.y - high } else { anchor.y },
        width: wide,
        height: high,
    }
}

/// The same frame somewhere else, still within the picture.
pub(super) fn moved(place: Rectangle, picture: Size) -> Rectangle {
    let within = |at: f32, long: f32, all: f32| at.round().clamp(0.0, (all - long).max(0.0));
    Rectangle {
        x: within(place.x, place.width, picture.width),
        y: within(place.y, place.height, picture.height),
        ..place
    }
}

//! The arrows between the buttons of a row.

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::{Event, Rectangle};

/// How far rows may overlap, by rounding, and still be two rows.
const SLACK: f32 = 0.5;

/// An arrow key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Arrow {
    Left,
    Right,
    Up,
    Down,
    /// Home and End.
    First,
    Last,
}

/// The arrow that an event presses alone, and whether it is held.
pub(super) fn pressed(event: &Event) -> Option<(Arrow, bool)> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(key),
        modifiers,
        repeat,
        ..
    }) = event
    else {
        return None;
    };
    let arrow = match key {
        Named::ArrowLeft => Arrow::Left,
        Named::ArrowRight => Arrow::Right,
        Named::ArrowUp => Arrow::Up,
        Named::ArrowDown => Arrow::Down,
        Named::Home => Arrow::First,
        Named::End => Arrow::Last,
        _ => return None,
    };
    modifiers.is_empty().then_some((arrow, *repeat))
}

/// Where an arrow leads from the button at `from`: left and right in reading order round the end,
/// up and down to the nearest one of the next line. `None` where there is none.
pub(super) fn next(places: &[Rectangle], from: usize, arrow: Arrow) -> Option<usize> {
    let count = places.len();
    let own = places.get(from)?;
    if count < 2 {
        return None;
    }
    let below = match arrow {
        Arrow::Right => return Some((from + 1) % count),
        Arrow::Left => return Some((from + count - 1) % count),
        Arrow::Down => true,
        Arrow::Up => false,
        Arrow::First => return Some(0),
        Arrow::Last => return Some(count - 1),
    };
    // Below 0 for one beside this one, or the other way.
    let gap = |place: &Rectangle| {
        if below {
            place.y - (own.y + own.height)
        } else {
            own.y - (place.y + place.height)
        }
    };
    let nearest = places
        .iter()
        .map(gap)
        .filter(|gap| *gap >= -SLACK)
        .min_by(f32::total_cmp)?;
    let line = -SLACK..nearest + own.height / 2.0;
    let aside = |place: &Rectangle| (place.center_x() - own.center_x()).abs();
    let there = places.iter().enumerate();
    there
        .filter(|(_, place)| line.contains(&gap(place)))
        .min_by(|(_, one), (_, other)| aside(one).total_cmp(&aside(other)))
        .map(|(at, _)| at)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(x: f32, y: f32, width: f32) -> Rectangle {
        Rectangle {
            x,
            y,
            width,
            height: 28.0,
        }
    }

    /// Three answers, two below them, one far right, and two in the last line.
    fn lines() -> [Rectangle; 8] {
        [
            place(0.0, 0.0, 90.0),
            place(96.0, 0.0, 60.0),
            place(162.0, 0.0, 80.0),
            place(0.0, 38.0, 120.0),
            place(126.0, 38.0, 120.0),
            place(500.0, 76.0, 100.0),
            place(0.0, 114.0, 80.0),
            place(520.0, 114.0, 80.0),
        ]
    }

    #[test]
    fn left_and_right_go_in_reading_order_round_the_end() {
        let next = |from, arrow| next(&lines(), from, arrow);
        assert_eq!(next(0, Arrow::Right), Some(1));
        assert_eq!(next(2, Arrow::Right), Some(3), "on to the next line");
        assert_eq!(next(7, Arrow::Right), Some(0), "round the end");
        assert_eq!(next(0, Arrow::Left), Some(7));
        assert_eq!(next(3, Arrow::Left), Some(2));
    }

    #[test]
    fn up_and_down_go_to_the_nearest_of_the_next_line() {
        let next = |from, arrow| next(&lines(), from, arrow);
        assert_eq!(next(0, Arrow::Down), Some(3));
        assert_eq!(next(2, Arrow::Down), Some(4), "the one below");
        assert_eq!(next(4, Arrow::Down), Some(5), "one line, not two");
        assert_eq!(next(5, Arrow::Down), Some(7));
        assert_eq!(next(7, Arrow::Up), Some(5));
        assert_eq!(next(3, Arrow::Up), Some(0));
        assert_eq!(next(1, Arrow::Up), None, "no line above");
        assert_eq!(next(6, Arrow::Down), None, "no line below");
    }

    #[test]
    fn a_single_line_has_no_up_and_down_and_a_single_button_no_way() {
        let line = &lines()[..3];
        assert_eq!(next(line, 1, Arrow::Up), None);
        assert_eq!(next(line, 1, Arrow::Down), None);
        for arrow in [Arrow::Left, Arrow::Right, Arrow::Up, Arrow::Down] {
            assert_eq!(next(&line[..1], 0, arrow), None, "{arrow:?}");
            assert_eq!(next(&[], 0, arrow), None, "{arrow:?}");
        }
    }
}

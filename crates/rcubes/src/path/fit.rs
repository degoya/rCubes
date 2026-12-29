//! Which steps have room. This knows neither fonts nor windows.

/// Rounding of the widths.
const SLACK: f32 = 0.01;

/// How many steps go at the start, as few as possible. The last one always stays, also when it has too
/// little room.
///
/// `before` is the room between a step and the one before it, `more` that of what stands for the
/// hidden ones.
pub(super) fn hidden(widths: &[f32], before: impl Fn(usize) -> f32, more: f32, room: f32) -> usize {
    let Some(last) = widths.len().checked_sub(1) else {
        return 0;
    };
    let room = room + SLACK;
    let between: f32 = (1..=last).map(&before).sum();
    if widths.iter().sum::<f32>() + between <= room {
        return 0;
    }
    let (mut first, mut taken) = (last, more + widths[last]);
    while first > 1 {
        taken += widths[first - 1] + before(first);
        if taken > room {
            break;
        }
        first -= 1;
    }
    first
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_few_go_as_possible() {
        // Four steps of 10 with 2 between them are 46; what stands for the hidden ones takes 8.
        let steps = [10.0; 4];
        let count = |room| hidden(&steps, |_| 2.0, 8.0, room);
        assert_eq!(count(46.0), 0);
        assert_eq!(count(45.9), 1);
        assert_eq!(count(42.0), 1);
        assert_eq!(count(41.9), 2);
        assert_eq!(count(30.0), 2);
        assert_eq!(count(29.9), 3);
        assert_eq!(count(0.0), 3, "the last one stays");
    }

    #[test]
    fn what_stands_for_them_may_be_wider_than_what_goes() {
        assert_eq!(hidden(&[1.0, 10.0, 10.0], |_| 0.0, 20.0, 20.5), 2);
    }

    #[test]
    fn one_step_or_none_hides_nothing() {
        assert_eq!(hidden(&[90.0], |_| 2.0, 8.0, 10.0), 0);
        assert_eq!(hidden(&[], |_| 2.0, 8.0, 10.0), 0);
    }
}

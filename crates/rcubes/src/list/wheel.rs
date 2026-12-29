//! The wheel and the touchpad of a list.

use iced_core::mouse::ScrollDelta;

/// The rows that one notch scrolls when the program says nothing else.
pub(crate) const NOTCH: f64 = 3.0;

/// What a list has scrolled by less than a step. A touchpad sends small parts, which would all be lost
/// where a list stands only at whole rows. Each list has its own.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Wheel(f64);

impl Wheel {
    /// How far to scroll down when a notch goes so far, in whole `step`s, or freely with 0.
    pub fn turn(&mut self, delta: ScrollDelta, notch: f64, step: f64) -> f64 {
        let by = match delta {
            ScrollDelta::Lines { y, .. } => f64::from(-y) * notch,
            ScrollDelta::Pixels { y, .. } => f64::from(-y),
        };
        let all = self.0 + by;
        if !all.is_finite() || step <= 0.0 {
            self.0 = 0.0;
            return if by.is_finite() { by } else { 0.0 };
        }
        // To the nearest dot as iced draws it, but a row only when all of it is there.
        let steps = all / step;
        let steps = if step > 1.0 {
            steps.trunc()
        } else {
            steps.round()
        };
        let whole = steps * step;
        self.0 = all - whole;
        whole
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixels(y: f32) -> ScrollDelta {
        ScrollDelta::Pixels { x: 0.0, y }
    }

    #[test]
    fn a_notch_is_three_rows() {
        let mut wheel = Wheel::default();
        let notch = |y| ScrollDelta::Lines { x: 0.0, y };
        let three = NOTCH * 24.0;
        assert_eq!(wheel.turn(notch(-1.0), three, 24.0), 72.0);
        assert_eq!(wheel.turn(notch(1.0), three, 24.0), -72.0);
        assert_eq!(wheel.turn(notch(-1.0), three, 0.0), 72.0);
    }

    #[test]
    fn small_steps_of_a_touchpad_add_up_to_rows() {
        let mut wheel = Wheel::default();
        let mut turn = |y| wheel.turn(pixels(y), 32.0, 32.0);
        let moved: Vec<_> = (0..4).map(|_| turn(-8.0)).collect();
        assert_eq!(moved, [0.0, 0.0, 0.0, 32.0]);
        // A step back is kept, too, and taken back first.
        assert_eq!(turn(8.0), 0.0);
        assert_eq!(turn(-8.0), 0.0);
        assert_eq!(turn(32.0), -32.0);
        assert_eq!(turn(f32::NAN), 0.0);
        assert_eq!(turn(-32.0), 32.0, "and it goes on");
    }

    #[test]
    fn without_steps_each_part_counts_at_once() {
        let mut wheel = Wheel::default();
        assert_eq!(wheel.turn(pixels(-2.5), 32.0, 0.0), 2.5);
    }

    #[test]
    fn parts_of_a_dot_go_to_the_nearest_one() {
        let mut wheel = Wheel::default();
        let mut turn = |y| wheel.turn(pixels(y), 32.0, 1.0);
        // 24.6, 49.2, 73.8 and back.
        let moved: Vec<_> = (0..3).map(|_| turn(-24.6)).collect();
        assert_eq!(moved, [25.0, 24.0, 25.0]);
        assert_eq!(turn(73.8), -74.0);
        assert_eq!(turn(-0.3), 0.0);
        assert_eq!(turn(-0.3), 1.0, "small parts add up");
    }

    #[test]
    fn each_list_has_its_own() {
        let (mut one, mut two) = (Wheel::default(), Wheel::default());
        assert_eq!(one.turn(pixels(-20.0), 32.0, 32.0), 0.0);
        assert_eq!(two.turn(pixels(-20.0), 32.0, 32.0), 0.0);
        assert_eq!(one.turn(pixels(-20.0), 32.0, 32.0), 32.0);
    }
}

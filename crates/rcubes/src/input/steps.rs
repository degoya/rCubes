//! What value a drag, a wheel or a key leads to. Nothing here knows how the control looks.

use crate::access::Amount;
use iced_core::mouse::ScrollDelta;

/// Dots of a touchpad for one step.
const NOTCH: f32 = 20.0;
/// A drag moves so much of the usual way while Shift is held.
pub(super) const FINE: f64 = 0.1;

/// Values from one end to the other in steps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Steps {
    pub low: f64,
    pub high: f64,
    pub step: f64,
}

impl Steps {
    /// No way at all.
    pub const NONE: Self = Self {
        low: 0.0,
        high: 0.0,
        step: 1.0,
    };

    /// Another step. One that is no number above 0 changes nothing.
    pub fn by(self, step: f64) -> Self {
        let step = if step > 0.0 && step.is_finite() {
            step
        } else {
            self.step
        };
        Self { step, ..self }
    }

    /// What a screen reader gets of it.
    pub fn amount(self, now: f64) -> Option<Amount> {
        Amount::new(now, self.low..=self.high, self.step)
    }

    /// Whether there is a way from one end to the other.
    pub fn has_way(self) -> bool {
        let way = self.high - self.low;
        way > 0.0 && way.is_finite()
    }

    /// Within the ends. What is no number becomes the low end.
    pub fn within(self, value: f64) -> f64 {
        value.max(self.low).min(self.high)
    }

    /// Which part of the way a value is, from 0 to 1.
    pub fn part(self, value: f64) -> f64 {
        if self.has_way() {
            (self.within(value) - self.low) / (self.high - self.low)
        } else {
            0.0
        }
    }

    /// The step that is closest to a part of the way. The high end counts as one, too.
    pub fn at(self, part: f64) -> f64 {
        self.near(self.low + part * (self.high - self.low))
    }

    /// The step that is closest to a value.
    pub fn near(self, value: f64) -> f64 {
        let value = self.within(value);
        let step = self.low + ((value - self.low) / self.step).round() * self.step;
        if step > self.high || self.high - value < (step - value).abs() {
            self.high
        } else {
            self.within(tidy(step, self.largest(value)))
        }
    }

    /// So many steps further, from wherever the value is.
    pub fn moved(self, value: f64, steps: f64) -> f64 {
        let value = self.within(value);
        let way = steps * self.step;
        self.within(tidy(value + way, value.abs().max(way.abs())))
    }

    /// How many steps are about a tenth of the way.
    pub fn page(self) -> f64 {
        ((self.high - self.low) / 10.0 / self.step).round().max(1.0)
    }

    /// A value between the steps, without what counting in halves adds.
    pub fn tidied(self, value: f64) -> f64 {
        self.within(tidy(value, self.largest(value)))
    }

    fn largest(self, value: f64) -> f64 {
        value.abs().max(self.low.abs()).max(self.step)
    }
}

/// Takes away what counting in halves adds: 0.1 + 0.2 is 0.3 and not 0.30000000000000004.
/// A number has 15 sure digits, and the largest one of the sum says where they end.
fn tidy(value: f64, largest: f64) -> f64 {
    let places = (14.0 - largest.log10().floor()).clamp(0.0, 40.0) as usize;
    // Nobody wants to read -0.
    format!("{value:.places$}").parse().unwrap_or(value) + 0.0
}

/// The part of the way after the pointer went on, which may lie outside of both ends. So the hand
/// can go too far and come back, and Shift in the middle of a drag makes no leap.
pub(super) fn dragged(part: f64, way: f32, whole: f32, fine: bool) -> f64 {
    let speed = if fine { FINE } else { 1.0 };
    part + f64::from(way) / f64::from(whole.max(1.0)) * speed
}

/// Collects a wheel until it makes whole steps, because a touchpad sends small parts.
#[derive(Debug, Default)]
pub(super) struct Wheel(f32);

impl Wheel {
    /// How many steps to go, up or down.
    pub fn turn(&mut self, delta: ScrollDelta, shift: bool) -> f64 {
        let (x, y) = match delta {
            ScrollDelta::Lines { x, y } => (x, y),
            ScrollDelta::Pixels { x, y } => (x / NOTCH, y / NOTCH),
        };
        // Some systems turn the wheel to the side while Shift is held.
        let by = if shift && y == 0.0 { x } else { y };
        if !by.is_finite() {
            return 0.0;
        }
        if by * self.0 < 0.0 {
            self.0 = 0.0;
        }
        self.0 += by;
        let steps = self.0.trunc();
        self.0 -= steps;
        f64::from(steps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HUNDRED: Steps = Steps {
        low: 0.0,
        high: 100.0,
        step: 30.0,
    };

    #[test]
    fn sums_stay_tidy() {
        let tenths = Steps {
            low: -1.0,
            high: 2000.0,
            step: 0.1,
        };
        assert_eq!(tenths.moved(0.2, 1.0), 0.3);
        assert_eq!(tenths.moved(0.3, -1.0), 0.2);
        assert_eq!(tenths.moved(7.25, 1.0), 7.35);
        assert_eq!(tenths.moved(1000.1, -10_000.0), 0.1);
        let nothing = tenths.moved(-0.1, 1.0);
        assert!(nothing == 0.0 && nothing.is_sign_positive());
        let mut value = -1.0;
        for _ in 0..10_000 {
            value = tenths.moved(value, 1.0);
        }
        assert_eq!(value, 999.0);
        for at in 0..=100 {
            let value = Steps {
                low: 0.0,
                high: 1.0,
                step: 0.01,
            }
            .at(f64::from(at) / 100.0);
            assert!(value.to_string().len() <= 4, "{value}");
        }
    }

    #[test]
    fn both_ends_can_be_reached() {
        assert_eq!(
            [-1.0, 0.0, 1.0, 2.0].map(|part| HUNDRED.at(part)),
            [0.0, 0.0, 100.0, 100.0]
        );
        assert_eq!(
            [0.2, 0.93, 0.96].map(|part| HUNDRED.at(part)),
            [30.0, 90.0, 100.0]
        );
        assert_eq!(HUNDRED.moved(90.0, 1.0), 100.0);
        assert_eq!(HUNDRED.moved(10.0, -1.0), 0.0);
        assert_eq!(HUNDRED.part(25.0), 0.25);
        assert_eq!((HUNDRED.page(), HUNDRED.by(1.0).page()), (1.0, 10.0));
    }

    #[test]
    fn what_is_no_number_does_no_harm() {
        let (none, all) = (f64::NAN, f64::INFINITY);
        assert_eq!(
            [none, -all, all].map(|value| HUNDRED.within(value)),
            [0.0, 0.0, 100.0]
        );
        assert_eq!(
            [none, -all, all].map(|value| HUNDRED.part(value)),
            [0.0, 0.0, 1.0]
        );
        assert_eq!(HUNDRED.at(none), 0.0);
        assert_eq!(HUNDRED.moved(none, 1.0), 30.0);
        for step in [none, all, 0.0, -1.0] {
            assert_eq!(HUNDRED.by(step), HUNDRED);
        }
        for (low, high) in [
            (0.0, 0.0),
            (1.0, 0.0),
            (none, 1.0),
            (0.0, all),
            (f64::MIN, f64::MAX),
        ] {
            let steps = Steps {
                low,
                high,
                step: 1.0,
            };
            assert!(!steps.has_way(), "{low} {high}");
            assert_eq!(steps.part(0.5), 0.0);
        }
    }

    #[test]
    fn a_drag_goes_on_outside_and_is_finer_with_shift() {
        let part = dragged(0.5, 300.0, 200.0, false);
        assert_eq!(part, 2.0);
        assert_eq!(dragged(part, -300.0, 200.0, false), 0.5);
        assert_eq!(dragged(0.5, 100.0, 200.0, true), 0.55);
        assert!(dragged(0.5, 1.0, 0.0, false).is_finite());
    }

    #[test]
    fn a_touchpad_adds_up_to_steps() {
        let mut wheel = Wheel::default();
        let mut pixels = |y| wheel.turn(ScrollDelta::Pixels { x: 0.0, y }, false);
        assert_eq!([12.0, 12.0, 36.0].map(&mut pixels), [0.0, 1.0, 2.0]);
        assert_eq!([12.0, -12.0, -12.0].map(&mut pixels), [0.0, 0.0, -1.0]);
        assert_eq!(pixels(f32::NAN), 0.0);
        assert_eq!(pixels(-20.0), -1.0);
        let mut aside = |shift| wheel.turn(ScrollDelta::Lines { x: 2.0, y: 0.0 }, shift);
        assert_eq!([false, true].map(&mut aside), [0.0, 2.0]);
    }
}

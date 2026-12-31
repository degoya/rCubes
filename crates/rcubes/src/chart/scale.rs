//! Which numbers stand beside a chart.

/// From where to where an axis goes, and how far it is from one number on it to the next.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Scale {
    pub low: f64,
    pub high: f64,
    pub step: f64,
}

/// The next larger one of 1, 2, 5, 10, 20, 50 and so on, also below 1.
fn round(step: f64) -> f64 {
    let ten = 10_f64.powf(step.log10().floor());
    let found = [1.0, 2.0, 5.0]
        .into_iter()
        .find(|by| by * ten >= step * 0.999_999);
    let round = found.unwrap_or(10.0) * ten;
    if round.is_normal() { round } else { 1.0 }
}

impl Scale {
    /// Round numbers round these two, with at most about `count` steps.
    pub fn round(low: f64, high: f64, count: usize) -> Self {
        let (low, high) = open(low, high);
        // Two halves, because the whole may be more than a number can be.
        let step = round((high / count.max(1) as f64) - (low / count.max(1) as f64));
        Self {
            low: (low / step).floor() * step,
            high: (high / step).ceil() * step,
            step,
        }
    }

    /// Exactly from the one to the other, with round numbers between them.
    pub fn exact(low: f64, high: f64, count: usize) -> Self {
        let (low, high) = open(low, high);
        let step = round((high / count.max(1) as f64) - (low / count.max(1) as f64));
        Self { low, high, step }
    }

    /// The numbers on the axis.
    pub fn numbers(self) -> impl Iterator<Item = f64> {
        let first = (self.low / self.step - 0.000_1).ceil();
        let last = (self.high / self.step + 0.000_1).floor();
        let count = (last - first).clamp(0.0, 100.0) as u32;
        (0..=count).map(move |at| {
            let number = (first + f64::from(at)) * self.step;
            // No "-0".
            if number == 0.0 { 0.0 } else { number }
        })
    }

    /// A number with as many places as the steps need.
    pub fn words(self, number: f64) -> String {
        if number.abs() >= 1e15 || self.step < 1e-9 {
            return format!("{number:e}");
        }
        let places = (-self.step.log10().floor()).clamp(0.0, 9.0) as usize;
        format!("{number:.places$}")
    }

    /// How far below the upper end a number is, from 0 to 1 within the axis.
    pub fn below(self, number: f64) -> f32 {
        let whole = self.high / 2.0 - self.low / 2.0;
        ((self.high / 2.0 - number / 2.0) / whole) as f32
    }
}

/// Two numbers with some room between them.
fn open(low: f64, high: f64) -> (f64, f64) {
    // Beyond this, sums of two are no numbers.
    let (low, high) = (low.clamp(-1e300, 1e300), high.clamp(-1e300, 1e300));
    let (low, high) = (low.min(high), low.max(high));
    let least = (low.abs().max(high.abs()) * 1e-9).max(1e-300);
    if high - low > least {
        return (low, high);
    }
    if low == 0.0 {
        return (0.0, 1.0);
    }
    let by = low.abs() / 10.0;
    (low - by, high + by)
}

/// How many values lie between two words below the chart, so that each has its room: 1, 2, 5, 10 and so
/// on. `wide` is what the words need at such a distance.
pub(super) fn each(step: f64, count: usize, wide: impl Fn(usize) -> f32) -> usize {
    let mut ten = 1_usize;
    loop {
        for by in [1, 2, 5] {
            let each = ten.saturating_mul(by);
            if each >= count.max(1) || each as f64 * step >= f64::from(wide(each)) {
                return each;
            }
        }
        ten = ten.saturating_mul(10);
    }
}

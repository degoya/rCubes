//! What is in sight of the axis.

/// The axis of a timeline, from 0 on, in the numbers of the program: milliseconds, days, whatever it
/// counts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Axis {
    /// Where it ends. Blocks may lie beyond it, but nobody can drag one there.
    pub length: f64,
    /// How much the closest zoom shows.
    pub closest: f64,
    /// Everything that is dragged comes to a multiple of it, unless a magnet pulls. With 0 it goes
    /// anywhere.
    pub step: f64,
}

impl Axis {
    /// An axis of this length in whole numbers, whose closest zoom shows ten of them.
    pub const fn new(length: f64) -> Self {
        Self {
            length,
            closest: 10.0,
            step: 1.0,
        }
    }

    /// How much the closest zoom shows.
    #[must_use]
    pub const fn closest(mut self, closest: f64) -> Self {
        self.closest = closest;
        self
    }

    /// The multiples to which everything goes that is dragged.
    #[must_use]
    pub const fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// The nearest place that is a whole step.
    pub fn near(&self, at: f64) -> f64 {
        if self.step > 0.0 {
            (at / self.step).round() * self.step
        } else {
            at
        }
    }

    fn least(&self) -> f64 {
        self.closest.max(f64::from(f32::EPSILON))
    }

    /// All of it with a little room behind it.
    fn whole(&self) -> f64 {
        (self.length * 1.02).max(self.least())
    }
}

/// The part of the axis in sight. The program keeps it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// Where it begins.
    pub from: f64,
    /// How much of the axis it shows.
    pub span: f64,
    /// How far the tracks are scrolled down, in points.
    pub top: f32,
}

impl View {
    /// The whole axis with a little room behind it.
    pub fn whole(axis: &Axis) -> Self {
        Self {
            from: 0.0,
            span: axis.whole(),
            top: 0.0,
        }
    }

    /// Within the axis, also when that has changed.
    #[must_use]
    pub fn kept(self, axis: &Axis) -> Self {
        let whole = axis.whole();
        let span = if self.span.is_finite() {
            self.span.clamp(axis.least(), whole)
        } else {
            whole
        };
        // The larger one of a number and none is the number.
        let from = self.from.max(0.0).min(whole - span);
        Self { from, span, ..self }
    }

    /// So much further on.
    #[must_use]
    pub fn shifted(self, by: f64, axis: &Axis) -> Self {
        let from = self.from + by;
        Self { from, ..self }.kept(axis)
    }

    /// `by` below 1 shows less. What is at the place `at` stays where it is.
    #[must_use]
    pub fn zoomed(self, by: f64, at: f64, axis: &Axis) -> Self {
        let view = self.kept(axis);
        let span = (view.span * by).clamp(axis.least(), axis.whole());
        let from = at - (at - view.from) * span / view.span;
        Self { from, span, ..view }.kept(axis)
    }

    /// How close this is, from 0 for the whole axis to 1, for a slider.
    pub fn closeness(self, axis: &Axis) -> f64 {
        let whole = axis.whole();
        let all = (whole / axis.least()).ln().max(f64::EPSILON);
        ((whole / self.span).ln() / all).clamp(0.0, 1.0)
    }

    /// The change for [`zoomed`](Self::zoomed) that leads to this closeness.
    pub fn closer(self, share: f64, axis: &Axis) -> f64 {
        let whole = axis.whole();
        whole * (axis.least() / whole).powf(share) / self.span
    }

    /// Goes just as far as needed to see a place, such as a mark that runs.
    #[must_use]
    pub fn showing(self, at: f64, axis: &Axis) -> Self {
        let edge = self.span * 0.04;
        let from = if at < self.from + edge {
            at - edge
        } else if at > self.from + self.span - edge {
            at - self.span + edge
        } else {
            self.from
        };
        Self { from, ..self }.kept(axis)
    }
}

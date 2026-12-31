//! The numbers of one series.

use std::sync::atomic::{AtomicU64, Ordering};

/// The numbers of one series, in order. One that is no number, such as `f64::NAN`, is a gap and not 0.
///
/// The program keeps them and adds what comes. The chart paints only what is new then.
#[derive(Debug)]
pub struct Values {
    values: Vec<f64>,
    /// How many were dropped before the first one that is still there.
    dropped: usize,
    most: usize,
    /// Another one for all numbers that do not only go on.
    stamp: u64,
}

fn stamp() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, Ordering::Relaxed)
}

impl Clone for Values {
    /// Both may go on in another way, so they are not the same for a chart.
    fn clone(&self) -> Self {
        Self {
            values: self.values.clone(),
            stamp: stamp(),
            ..*self
        }
    }
}

impl Default for Values {
    fn default() -> Self {
        Self::new([])
    }
}

impl Values {
    /// These numbers.
    pub fn new(values: impl IntoIterator<Item = f64>) -> Self {
        Self {
            values: values.into_iter().collect(),
            dropped: 0,
            most: usize::MAX,
            stamp: stamp(),
        }
    }

    /// Keeps only the last ones, at least so many, for values that come in all the time. Each keeps its
    /// number: the first one that ever came is 0.
    #[must_use]
    pub fn most(mut self, count: usize) -> Self {
        self.most = count.max(1);
        self.drop_old();
        self
    }

    /// Adds one at the end.
    pub fn push(&mut self, value: f64) {
        self.values.push(value);
        self.drop_old();
    }

    fn drop_old(&mut self) {
        // Not one by one, that would move all others each time.
        if self.values.len() > self.most.saturating_mul(2) {
            let old = self.values.len() - self.most;
            self.values.drain(..old);
            self.dropped += old;
        }
    }

    /// The number of the first one that is still there.
    pub fn first(&self) -> usize {
        self.dropped
    }

    /// How many there ever were, which is the number of the next one.
    pub fn end(&self) -> usize {
        self.dropped + self.values.len()
    }

    /// The one with this number, if it is there and no gap.
    pub fn get(&self, number: usize) -> Option<f64> {
        let at = number.checked_sub(self.dropped)?;
        self.values
            .get(at)
            .copied()
            .filter(|value| value.is_finite())
    }

    pub(super) fn stamp(&self) -> u64 {
        self.stamp
    }

    /// The least and the greatest from one number up to another.
    pub(super) fn ends(&self, from: usize, to: usize) -> Option<(f64, f64)> {
        let at = |number: usize| number.saturating_sub(self.dropped).min(self.values.len());
        let part = self.values.get(at(from)..at(to)).unwrap_or_default();
        let part = part.iter().filter(|value| value.is_finite());
        part.fold(None, |ends, value| {
            let (low, high) = ends.unwrap_or((*value, *value));
            Some((low.min(*value), high.max(*value)))
        })
    }
}

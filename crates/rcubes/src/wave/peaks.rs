//! What a waveform is painted from, also from far away.

use std::sync::atomic::{AtomicU64, Ordering};

/// One short moment of a sound: the peak, then how much of it is low, middle and high.
pub type Point = [u8; 4];

/// Each step says twice as much time as the one before.
const STEPS: usize = 14;

/// The points of a sound, and the loudest ones of longer and longer moments. It can grow while a
/// file is read.
#[derive(Debug, Clone)]
pub struct Peaks {
    rate: f64,
    steps: Vec<Vec<Point>>,
    /// Another one with each change, so that nobody shows an old picture.
    stamp: u64,
}

fn stamp() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, Ordering::Relaxed)
}

fn louder(one: Point, other: Point) -> Point {
    std::array::from_fn(|band| one[band].max(other[band]))
}

impl Peaks {
    /// `rate` is how many points there are in a second, 200 for instance. One that is not above 0
    /// counts as 1.
    pub fn new(rate: f64, points: impl IntoIterator<Item = Point>) -> Self {
        let mut peaks = Self {
            rate: if rate > 0.0 && rate.is_finite() {
                rate
            } else {
                1.0
            },
            steps: vec![Vec::new(); STEPS],
            stamp: 0,
        };
        peaks.push(points);
        peaks
    }

    /// Adds points at the end.
    pub fn push(&mut self, points: impl IntoIterator<Item = Point>) {
        let mut from = self.steps[0].len();
        self.steps[0].extend(points);
        for step in 1..STEPS {
            // The last one may have had only one half.
            from /= 2;
            let (finer, coarser) = self.steps.split_at_mut(step);
            let (finer, coarser) = (&finer[step - 1], &mut coarser[0]);
            coarser.truncate(from);
            coarser.extend(finer[from * 2..].chunks(2).map(|pair| {
                let last = pair.len() - 1;
                louder(pair[0], pair[last])
            }));
        }
        self.stamp = stamp();
    }

    /// Puts points at the place `first`, over those that are there, for a file that is read from the middle.
    /// Behind the end it grows, and what nobody has given between is silent.
    pub fn put(&mut self, first: usize, points: impl IntoIterator<Item = Point>) {
        let mut end = first;
        for point in points {
            if self.steps[0].len() <= end {
                self.steps[0].resize(end, [0; 4]);
                self.steps[0].push(point);
            } else {
                self.steps[0][end] = point;
            }
            end += 1;
        }
        if end == first {
            return;
        }
        let (mut from, mut to) = (first, end);
        for step in 1..STEPS {
            let (finer, coarser) = self.steps.split_at_mut(step);
            let (finer, coarser) = (&finer[step - 1], &mut coarser[0]);
            from /= 2;
            to = to.div_ceil(2);
            coarser.resize(finer.len().div_ceil(2), [0; 4]);
            for (at, loudest) in coarser.iter_mut().enumerate().take(to).skip(from) {
                let pair = &finer[2 * at..(2 * at + 2).min(finer.len())];
                *loudest = louder(pair[0], pair[pair.len() - 1]);
            }
        }
        self.stamp = stamp();
    }

    /// How long the sound is.
    pub fn seconds(&self) -> f64 {
        self.steps[0].len() as f64 / self.rate
    }

    pub(super) fn stamp(&self) -> u64 {
        self.stamp
    }

    /// The loudest of each band between two times, whatever is there of them. It looks at four
    /// points at most, however long that is.
    pub(super) fn between(&self, from: f64, to: f64) -> Point {
        let (from, to) = (from * self.rate, to * self.rate);
        let wide = to - from;
        if wide < 1.0 {
            return self.mixed((from + to) / 2.0 - 0.5);
        }
        let step = (wide.log2() as usize).min(STEPS - 1);
        let points = &self.steps[step];
        let each = (1_u64 << step) as f64;
        let first = (from / each).floor().max(0.0) as usize;
        let last = ((to / each).ceil().max(0.0) as usize).min(points.len());
        let part = points.get(first..last).unwrap_or_default();
        part.iter().copied().fold([0; 4], louder)
    }

    /// Between two points, for one that is wider than a dot of the screen.
    fn mixed(&self, at: f64) -> Point {
        let point = |at: f64| {
            let at = (at >= 0.0).then_some(at as usize);
            at.and_then(|at| self.steps[0].get(at)).copied()
        };
        let (left, right) = (point(at.floor()), point(at.floor() + 1.0));
        let Some((left, right)) = left.or(right).zip(right.or(left)) else {
            return [0; 4];
        };
        let share = at - at.floor();
        std::array::from_fn(|band| {
            let (left, right) = (f64::from(left[band]), f64::from(right[band]));
            (left + (right - left) * share).round() as u8
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(at: usize) -> Point {
        let some = |by: usize| ((at * by) % 251) as u8;
        [some(7), some(31), some(97), some(5)]
    }

    #[test]
    fn to_grow_in_parts_is_the_same_as_at_once() {
        let whole = Peaks::new(200.0, (0..5003).map(point));
        for parts in [1, 7, 64, 999] {
            let mut grown = Peaks::new(200.0, []);
            for start in (0..5003).step_by(parts) {
                grown.push((start..(start + parts).min(5003)).map(point));
            }
            assert_eq!(grown.steps, whole.steps, "{parts} at a time");
            assert_ne!(grown.stamp(), whole.stamp());
        }
        assert_eq!(whole.seconds(), 5003.0 / 200.0);
    }

    #[test]
    fn to_put_parts_anywhere_is_the_same_as_at_once() {
        let whole = Peaks::new(200.0, (0..5003).map(point));
        for long in [1, 7, 64, 999] {
            let mut put = Peaks::new(200.0, []);
            let mut starts: Vec<_> = (0..5003).step_by(long).collect();
            // Neither in order nor backwards.
            starts.sort_by_key(|start| (start * 7919) % 5003);
            for start in starts {
                put.put(start, (start..(start + long).min(5003)).map(point));
            }
            assert_eq!(put.steps, whole.steps, "{long} at a time");
        }
        let mut gap = Peaks::new(200.0, [[9; 4]; 3]);
        let before = gap.stamp();
        gap.put(1, []);
        assert_eq!(gap.stamp(), before, "nothing came");
        gap.put(100, [[5; 4]]);
        gap.put(1, [[1; 4]]);
        let mut points = vec![[0; 4]; 101];
        (points[0], points[1], points[2], points[100]) = ([9; 4], [1; 4], [9; 4], [5; 4]);
        assert_eq!(gap.steps, Peaks::new(200.0, points).steps);
    }

    #[test]
    fn no_peak_is_lost_from_far_away() {
        let mut points = vec![[10, 0, 0, 0]; 40_000];
        points[23_456] = [250, 0, 0, 9];
        let peaks = Peaks::new(200.0, points);
        for wide in [0.005, 0.02, 0.3, 5.0, 200.0] {
            let column = (23_456.5 / 200.0 / wide) as i64;
            let of = |column: i64| peaks.between(column as f64 * wide, (column + 1) as f64 * wide);
            assert_eq!(of(column), [250, 0, 0, 9], "{wide}");
            assert_eq!(of(0)[0], if wide > 100.0 { 250 } else { 10 }, "{wide}");
        }
    }

    #[test]
    fn outside_of_the_sound_there_is_nothing() {
        let peaks = Peaks::new(100.0, [[200; 4]; 10]);
        for (from, to) in [(-9.0, -8.0), (5.0, 6.0), (-0.02, -0.01), (0.3, 0.301)] {
            assert_eq!(peaks.between(from, to), [0; 4], "{from}");
        }
        assert_eq!(peaks.between(-1.0, 1.0), [200; 4]);
        assert_eq!(peaks.between(0.0501, 0.0502), [200; 4]);
        assert_eq!(Peaks::new(f64::NAN, []).seconds(), 0.0);
    }
}

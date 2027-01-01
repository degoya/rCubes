//! Where the view stands in a long talk. Nobody knows how high a message is before it is laid out, so the
//! place is a message and how much of it is above the edge. That stays right whatever comes above or below.
//! Only the scroll bar needs all heights, and takes the usual one for those that nobody has seen.

use crate::list::Keys;

/// How high a message is that nobody has seen, before any was seen.
const FIRST: f64 = 64.0;

/// The message at the upper edge.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Top<Key> {
    pub key: Key,
    pub at: usize,
    /// How much of it is above the edge.
    pub into: f64,
}

/// How high the messages are, 0 for those that nobody has seen.
#[derive(Debug, Clone, Default)]
pub(super) struct Heights(Vec<f64>);

impl Heights {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn of(&self, at: usize) -> f64 {
        self.0.get(at).copied().unwrap_or_default()
    }

    pub fn note(&mut self, at: usize, height: f64) {
        if let Some(known) = self.0.get_mut(at) {
            *known = height;
        }
    }

    pub fn forget(&mut self) {
        self.0.fill(0.0);
    }

    /// There are other messages: `before` more in front, or all are others with `None`.
    pub fn fit(&mut self, before: Option<usize>, len: usize) {
        match before {
            Some(0) => {}
            Some(more) => drop(self.0.splice(0..0, std::iter::repeat_n(0.0, more))),
            None => self.0.clear(),
        }
        self.0.resize(len, 0.0);
    }

    /// For one that nobody has seen.
    fn usual(&self) -> f64 {
        let seen = self.0.iter().filter(|height| **height > 0.0);
        let (count, sum) = seen.fold((0_u32, 0.0), |(count, sum), height| {
            (count + 1, sum + height)
        });
        if count == 0 {
            FIRST
        } else {
            sum / f64::from(count)
        }
    }

    /// All together, and those above this one.
    pub fn sums(&self, at: usize) -> (f64, f64) {
        let usual = self.usual();
        let (mut all, mut above) = (0.0, 0.0);
        for (row, height) in self.0.iter().enumerate() {
            if row == at {
                above = all;
            }
            all += if *height > 0.0 { *height } else { usual };
        }
        (all, above)
    }

    /// The message so far from the beginning, and how much of it is above that.
    pub fn at(&self, offset: f64) -> (usize, f64) {
        let usual = self.usual();
        let mut rest = offset.max(0.0);
        for (row, height) in self.0.iter().enumerate() {
            let height = if *height > 0.0 { *height } else { usual };
            if rest < height || row + 1 == self.0.len() {
                return (row, rest.min(height));
            }
            rest -= height;
        }
        (0, 0.0)
    }
}

/// How many messages are new in front, when the one that was the first is still there.
pub(super) fn before<Key: PartialEq>(
    first: Option<&Key>,
    was: usize,
    keys: &Keys<'_, Key>,
) -> Option<usize> {
    let first = first?;
    if keys.get(0).as_ref() == Some(first) {
        return Some(0);
    }
    let more = keys.len().checked_sub(was)?;
    // The usual case is that a part was loaded in front, and nothing behind.
    if more > 0 && keys.get(more).as_ref() == Some(first) {
        return Some(more);
    }
    keys.find(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn those_that_nobody_has_seen_are_as_high_as_the_others() {
        let mut heights = Heights::default();
        heights.fit(None, 4);
        assert_eq!(heights.sums(1), (4.0 * FIRST, FIRST));
        heights.note(1, 30.0);
        heights.note(2, 10.0);
        assert_eq!(heights.sums(2), (80.0, 50.0));
        assert_eq!(heights.at(55.0), (2, 5.0));
        assert_eq!(heights.at(-3.0), (0, 0.0));
        assert_eq!(heights.at(1000.0), (3, 20.0));
        heights.fit(Some(2), 6);
        assert_eq!(
            heights.at(20.0 + 20.0 + 20.0 + 30.0).0,
            4,
            "two more in front"
        );
        assert_eq!(Heights::default().at(5.0), (0, 0.0));
    }

    #[test]
    fn it_knows_how_many_came_in_front() {
        let keys = |keys: &'static [u8]| Keys::new(keys.len(), |at| keys[at]);
        assert_eq!(before(Some(&3), 2, &keys(&[3, 4, 5])), Some(0));
        assert_eq!(before(Some(&3), 2, &keys(&[1, 2, 3, 4])), Some(2));
        assert_eq!(before(Some(&3), 2, &keys(&[1, 3, 4, 5])), Some(1));
        assert_eq!(before(Some(&9), 2, &keys(&[1, 3])), None);
        assert_eq!(before(None, 0, &keys(&[1])), None);
    }
}

//! Which panels are open and where, as data.

use iced_core::Point;

/// One open panel, for a program to store.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place<Key> {
    /// Which panel it is.
    pub key: Key,
    /// Its upper left corner, from that of the content.
    pub at: Point,
    /// How wide it is, else as wide as what it shows.
    pub width: Option<f32>,
    /// How high it is with its head, else as high as what it shows.
    pub height: Option<f32>,
    /// Only its head shows.
    pub folded: bool,
}

impl<Key> Place<Key> {
    /// As large as what it shows.
    pub fn new(key: Key, at: Point) -> Self {
        Self {
            key,
            at,
            width: None,
            height: None,
            folded: false,
        }
    }

    /// With a size of its own.
    #[must_use]
    pub fn size(self, width: f32, height: f32) -> Self {
        Self {
            width: Some(width),
            height: Some(height),
            ..self
        }
    }
}

/// What somebody did with a panel.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum PanelEvent<Key> {
    /// It moves or gets another size, step by step.
    Placed(Place<Key>),
    /// That is over. This is the moment to store it.
    Settled(Key),
    /// It was used, so it goes above the others.
    Raised(Key),
    /// It is folded, or unfolded again.
    Folded(Key, bool),
    /// It is to be closed.
    Closed(Key),
}

/// The open panels, which the program keeps.
#[derive(Debug, Clone, PartialEq)]
pub struct Places<Key> {
    /// In the order in which they were opened, which is that of Tab. The number says how far above
    /// the others one lies.
    open: Vec<(Place<Key>, usize)>,
}

impl<Key> Default for Places<Key> {
    fn default() -> Self {
        Self { open: Vec::new() }
    }
}

impl<Key: Clone + PartialEq> Places<Key> {
    /// None is open.
    pub fn new() -> Self {
        Self::default()
    }

    /// Those that [`all`](Self::all) gave, when the program starts again. A place that is no number
    /// counts as 0, a size that is none is left out, and a second one with the same key, too.
    pub fn of(stored: impl IntoIterator<Item = Place<Key>>) -> Self {
        let mut places = Self::default();
        for place in stored {
            if places.get(&place.key).is_none() {
                places.open(place);
            }
        }
        places
    }

    /// All that are open, the uppermost last.
    pub fn all(&self) -> Vec<Place<Key>> {
        let mut all: Vec<_> = self.open.iter().collect();
        all.sort_by_key(|(_, rank)| *rank);
        all.into_iter().map(|(place, _)| place.clone()).collect()
    }

    /// Where a panel is, if it is open.
    pub fn get(&self, key: &Key) -> Option<&Place<Key>> {
        let found = self.open.iter().find(|(place, _)| place.key == *key);
        found.map(|(place, _)| place)
    }

    /// Opens a panel above the others. One that is open stays where it is and only comes up.
    pub fn open(&mut self, place: Place<Key>) {
        if self.get(&place.key).is_none() {
            self.open.push((clean(place.clone()), 0));
        }
        self.raise(&place.key);
    }

    /// Closes a panel.
    pub fn close(&mut self, key: &Key) {
        self.open.retain(|(place, _)| place.key != *key);
    }

    /// Puts a panel above the others.
    pub fn raise(&mut self, key: &Key) {
        for (place, rank) in &mut self.open {
            if place.key == *key {
                *rank = usize::MAX;
            }
        }
        // Without gaps, so that equal ones are equal.
        let mut ranks: Vec<_> = self.open.iter().map(|(_, rank)| *rank).collect();
        ranks.sort_unstable();
        for (_, rank) in &mut self.open {
            *rank = ranks.partition_point(|other| *other < *rank);
        }
    }

    /// Does what an event says. True when there is something to store: not with each step of a move,
    /// but when that has settled.
    pub fn follow(&mut self, event: &PanelEvent<Key>) -> bool {
        match event {
            PanelEvent::Placed(to) => {
                let mut open = self.open.iter_mut().map(|(place, _)| place);
                if let Some(place) = open.find(|place| place.key == to.key) {
                    *place = clean(to.clone());
                }
                false
            }
            PanelEvent::Settled(key) => self.get(key).is_some(),
            PanelEvent::Raised(key) => {
                let was = self.clone();
                self.raise(key);
                *self != was
            }
            PanelEvent::Folded(key, folded) => {
                let mut open = self.open.iter_mut().map(|(place, _)| place);
                open.find(|place| place.key == *key)
                    .is_some_and(|place| std::mem::replace(&mut place.folded, *folded) != *folded)
            }
            PanelEvent::Closed(key) => {
                let count = self.open.len();
                self.close(key);
                self.open.len() != count
            }
        }
    }

    /// In the order of Tab.
    pub(super) fn in_order(&self) -> impl Iterator<Item = &(Place<Key>, usize)> {
        self.open.iter()
    }
}

/// Without numbers that are none.
fn clean<Key>(mut place: Place<Key>) -> Place<Key> {
    let number = |number: f32| if number.is_finite() { number } else { 0.0 };
    place.at = Point::new(number(place.at.x), number(place.at.y));
    let size = |size: &f32| size.is_finite() && *size >= 0.0;
    place.width = place.width.filter(size);
    place.height = place.height.filter(size);
    place
}

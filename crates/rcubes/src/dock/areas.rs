//! How a window is divided into areas, as the program keeps it.

#[cfg(test)]
mod tests;

/// How much of the room a page gets at the edge of the whole grid.
const OUTER: f32 = 1.0 / 3.0;

/// One of the four sides of an area, or of the whole grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// At the left.
    Left,
    /// At the right.
    Right,
    /// Above.
    Top,
    /// Below.
    Bottom,
}

impl Edge {
    /// Whether two parts lie above each other there, and whether the new one is the first.
    fn way(self) -> (bool, bool) {
        match self {
            Self::Left => (false, true),
            Self::Right => (false, false),
            Self::Top => (true, true),
            Self::Bottom => (true, false),
        }
    }
}

/// A part of a grid, in the form in which a program stores it: an area, or two parts beside or above
/// each other, which are divided again as often as somebody likes.
#[derive(Debug, Clone, PartialEq)]
pub enum Part<Key> {
    /// Pages in one place, of which one shows.
    Area {
        /// In the order of their tabs.
        pages: Vec<Key>,
        /// The number of the one that shows, counted from 0.
        chosen: usize,
    },
    /// Two parts with a border between them.
    Split {
        /// The first part lies above the second one, else at its left.
        stacked: bool,
        /// How much of the room the first part has, from 0 to 1.
        share: f32,
        /// The first one and the second one.
        parts: Box<[Self; 2]>,
    },
}

/// Where a page goes in a grid. An area is named by any of its pages.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum To<Key> {
    /// Into the area of this page, as the tab with this number. Counted without the page that moves.
    Tab(Key, usize),
    /// Into an area of its own, which takes half of the room of the area of this page, at this edge.
    /// That page may be the one that moves, when it is not alone in its area.
    Beside(Key, Edge),
    /// Into an area of its own along the whole edge of the grid.
    Outer(Edge),
    /// The area that it is in and the area of this page change places, with all of their pages.
    Swap(Key),
}

/// Which border of a grid it is, as long as nothing else changes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Border(pub(super) Vec<bool>);

/// What happens in a [`Grid`](super::Grid). [`Areas::follow`] does what each of them asks for.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum GridEvent<Key> {
    /// The tab of this page was pressed.
    Chosen(Key),
    /// This page is to be closed. A program that has to ask first does so and closes it then.
    Closed(Key),
    /// This page goes somewhere else.
    Moved(Key, To<Key>),
    /// This border moves, and the part before it has so much of the room. It comes with each step.
    Border(Border, f32),
    /// The move of a border is over.
    Settled,
    /// The area of this page has the whole grid, or no longer.
    Enlarged(Key, bool),
    /// A right click on the tab of this page, or the menu key.
    Menu(Key),
    /// The keyboard or a press went into the area where this page shows.
    Active(Key),
}

/// Pages in areas that divide a window among them. The program keeps this value and gives it to a
/// [`Grid`](super::Grid).
///
/// Each page is in it once. To store it, write what [`part`](Self::part) gives, and
/// [`of`](Self::of) makes it again.
#[derive(Debug, Clone, PartialEq)]
pub struct Areas<Key> {
    root: Option<Part<Key>>,
    /// A page of the area that has all of the room.
    enlarged: Option<Key>,
    /// The page that somebody worked in last.
    active: Option<Key>,
}

impl<Key> Default for Areas<Key> {
    /// Without any page.
    fn default() -> Self {
        Self {
            root: None,
            enlarged: None,
            active: None,
        }
    }
}

impl<Key: Clone + PartialEq> Areas<Key> {
    /// One area with one page.
    pub fn new(page: Key) -> Self {
        Self::of(Part::Area {
            pages: vec![page],
            chosen: 0,
        })
    }

    /// As it was stored. What cannot be is put right: a page that is in it twice stays at its first
    /// place, an area without pages goes, and a share is from 0 to 1.
    pub fn of(part: Part<Key>) -> Self {
        let root = clean(part, &mut Vec::new());
        let mut areas = Self {
            root,
            ..Self::default()
        };
        areas.active = areas.shown().first().map(|page| (*page).clone());
        areas
    }

    /// All of it, `None` without pages.
    pub fn part(&self) -> Option<&Part<Key>> {
        self.root.as_ref()
    }

    /// Whether there is no page.
    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// All pages, area by area.
    pub fn pages(&self) -> Vec<&Key> {
        let areas = self.areas().into_iter();
        areas.flat_map(|(pages, _)| pages).collect()
    }

    /// The page that shows in each area.
    pub fn shown(&self) -> Vec<&Key> {
        let areas = self.areas().into_iter();
        areas.map(|(pages, chosen)| &pages[chosen]).collect()
    }

    /// Whether this page is in it.
    pub fn has(&self, page: &Key) -> bool {
        self.pages().contains(&page)
    }

    /// The page that somebody worked in last: the one for a command that means "this one".
    pub fn active(&self) -> Option<&Key> {
        self.active.as_ref()
    }

    /// A page of the area that has the whole grid now.
    pub fn enlarged(&self) -> Option<&Key> {
        self.enlarged.as_ref()
    }

    /// Does what an event asks for. True when there is something new to store, so not for each step
    /// of a border.
    pub fn follow(&mut self, event: &GridEvent<Key>) -> bool {
        match event {
            GridEvent::Chosen(page) => self.choose(page),
            GridEvent::Closed(page) => self.close(page),
            GridEvent::Moved(page, to) => self.put(page.clone(), to),
            GridEvent::Border(border, share) => {
                self.share(border, *share);
                false
            }
            GridEvent::Settled => true,
            GridEvent::Enlarged(page, on) => {
                let page = Some(page.clone()).filter(|page| *on && self.has(page));
                if let Some(page) = &page {
                    self.active = Some(page.clone());
                }
                self.enlarged = page;
                false
            }
            GridEvent::Menu(_) => false,
            GridEvent::Active(page) => {
                if self.has(page) {
                    self.active = Some(page.clone());
                }
                false
            }
        }
    }

    /// Shows a page in its area. True when it is another one than before.
    pub fn choose(&mut self, page: &Key) -> bool {
        let Some((pages, chosen)) = self.root.as_mut().and_then(|root| area(root, page)) else {
            return false;
        };
        let at = pages.iter().position(|one| one == page).unwrap_or(0);
        let is_new = std::mem::replace(chosen, at) != at;
        self.active = Some(page.clone());
        is_new
    }

    /// Shows a page: where it is, else as the last tab of the area that somebody worked in last.
    pub fn open(&mut self, page: Key) {
        if self.choose(&page) {
            return;
        }
        let beside = self
            .active
            .clone()
            .or(self.pages().first().copied().cloned());
        match beside {
            Some(beside) if beside != page => {
                self.put(page, &To::Tab(beside, usize::MAX));
            }
            Some(_) => {}
            None => *self = Self::new(page),
        }
    }

    /// Takes a page away. Its area goes with the last one, and the part beside gets the room.
    pub fn close(&mut self, page: &Key) -> bool {
        let Some(others) = self.others(page) else {
            return false;
        };
        self.root = self.root.take().and_then(|root| without(root, page));
        // The one that shows in its place.
        let next = others.iter().find(|page| self.shown().contains(page));
        let next = next.cloned();
        if self.enlarged.as_ref() == Some(page) {
            self.enlarged.clone_from(&next);
        }
        if self.active.as_ref() == Some(page) {
            self.active = next.or_else(|| self.shown().first().copied().cloned());
        }
        true
    }

    /// Moves a page, or adds one that is not here yet. False when it cannot go there or is there
    /// already; then nothing changes.
    pub fn put(&mut self, page: Key, to: &To<Key>) -> bool {
        let Some(root) = &self.root else {
            return false;
        };
        let made = match to {
            To::Swap(other) => swapped(root, &page, other),
            To::Outer(edge) => without(root.clone(), &page)
                .map(|rest| beside(rest, alone(page.clone()), *edge, OUTER)),
            To::Tab(other, _) | To::Beside(other, _) => {
                // A place beside itself is one beside those that stay there.
                let others = if *other == page {
                    self.others(&page).unwrap_or_default()
                } else {
                    vec![other.clone()]
                };
                let mark = others.first().filter(|mark| self.has(mark));
                mark.and_then(|mark| {
                    let mut rest = without(root.clone(), &page)?;
                    insert(&mut rest, mark, &page, to);
                    Some(rest)
                })
            }
        };
        let Some(made) = made.filter(|made| !is_same(root, made)) else {
            return false;
        };
        let stays = matches!((to, &self.enlarged), (To::Tab(other, _), Some(large))
            if self.others(large).is_some_and(|others| others.contains(other)) || large == other);
        if !stays {
            self.enlarged = None;
        }
        self.root = Some(made);
        self.active = Some(page);
        true
    }

    /// The part before this border gets so much of the room, from 0 to 1.
    pub fn share(&mut self, border: &Border, to: f32) {
        let mut part = self.root.as_mut();
        for second in &border.0 {
            part = match part {
                Some(Part::Split { parts, .. }) => parts.get_mut(usize::from(*second)),
                _ => None,
            };
        }
        if let Some(Part::Split { share, .. }) = part {
            *share = a_share(to);
        }
    }

    /// The other pages of the area that this page is in. `None` when it is nowhere.
    fn others(&self, page: &Key) -> Option<Vec<Key>> {
        let mut areas = self.areas().into_iter();
        let (pages, _) = areas.find(|(pages, _)| pages.contains(page))?;
        Some(pages.iter().filter(|one| *one != page).cloned().collect())
    }

    /// The pages of each area and the number of the one that shows, in the order of reading.
    pub(super) fn areas(&self) -> Vec<(&[Key], usize)> {
        fn collect<'k, Key>(part: &'k Part<Key>, all: &mut Vec<(&'k [Key], usize)>) {
            match part {
                Part::Area { pages, chosen } => all.push((pages, *chosen)),
                Part::Split { parts, .. } => parts.iter().for_each(|part| collect(part, all)),
            }
        }
        let mut all = Vec::new();
        if let Some(root) = &self.root {
            collect(root, &mut all);
        }
        all
    }
}

fn a_share(share: f32) -> f32 {
    if share.is_nan() {
        0.5
    } else {
        share.clamp(0.0, 1.0)
    }
}

/// The part as it can be, without the pages that were seen before.
fn clean<Key: Clone + PartialEq>(part: Part<Key>, seen: &mut Vec<Key>) -> Option<Part<Key>> {
    match part {
        Part::Area { pages, chosen } => {
            let shown = pages.get(chosen).cloned();
            let mut left = Vec::new();
            for page in pages {
                if !seen.contains(&page) {
                    seen.push(page.clone());
                    left.push(page);
                }
            }
            let chosen = left.iter().position(|page| Some(page) == shown.as_ref());
            (!left.is_empty()).then(|| Part::Area {
                pages: left,
                chosen: chosen.unwrap_or(0),
            })
        }
        Part::Split {
            stacked,
            share,
            parts,
        } => {
            let [first, second] = *parts;
            let (first, second) = (clean(first, seen), clean(second, seen));
            joined(stacked, a_share(share), first, second)
        }
    }
}

/// Two parts, or the one that there is.
fn joined<Key>(
    stacked: bool,
    share: f32,
    first: Option<Part<Key>>,
    second: Option<Part<Key>>,
) -> Option<Part<Key>> {
    match (first, second) {
        (Some(first), Some(second)) => Some(Part::Split {
            stacked,
            share,
            parts: Box::new([first, second]),
        }),
        (first, second) => first.or(second),
    }
}

fn alone<Key>(page: Key) -> Part<Key> {
    Part::Area {
        pages: vec![page],
        chosen: 0,
    }
}

/// The new part at an edge of the other one, with this share of the room.
fn beside<Key>(old: Part<Key>, new: Part<Key>, edge: Edge, share: f32) -> Part<Key> {
    let (stacked, is_first) = edge.way();
    let (share, parts) = if is_first {
        (share, [new, old])
    } else {
        (1.0 - share, [old, new])
    };
    Part::Split {
        stacked,
        share,
        parts: Box::new(parts),
    }
}

/// The pages of the area with this one, and the number of the one that shows.
fn area<'p, Key: PartialEq>(
    part: &'p mut Part<Key>,
    page: &Key,
) -> Option<(&'p mut Vec<Key>, &'p mut usize)> {
    match part {
        Part::Area { pages, chosen } => pages.contains(page).then_some((pages, chosen)),
        Part::Split { parts, .. } => parts.iter_mut().find_map(|part| area(part, page)),
    }
}

/// What is left without this page.
fn without<Key: PartialEq>(part: Part<Key>, page: &Key) -> Option<Part<Key>> {
    match part {
        Part::Area {
            mut pages,
            mut chosen,
        } => {
            if let Some(at) = pages.iter().position(|one| one == page) {
                pages.remove(at);
                if at < chosen || chosen == pages.len() {
                    chosen = chosen.saturating_sub(1);
                }
            }
            (!pages.is_empty()).then_some(Part::Area { pages, chosen })
        }
        Part::Split {
            stacked,
            share,
            parts,
        } => {
            let [first, second] = parts.map(|part| without(part, page));
            joined(stacked, share, first, second)
        }
    }
}

/// Puts a page into the area with the page `mark`, or beside that area.
fn insert<Key: Clone + PartialEq>(part: &mut Part<Key>, mark: &Key, page: &Key, to: &To<Key>) {
    match part {
        Part::Split { parts, .. } => {
            for part in parts.iter_mut() {
                insert(part, mark, page, to);
            }
        }
        Part::Area { pages, chosen } if pages.contains(mark) => match to {
            To::Tab(_, at) => {
                let at = (*at).min(pages.len());
                pages.insert(at, page.clone());
                *chosen = at;
            }
            To::Beside(_, edge) => {
                let old = Part::Area {
                    pages: std::mem::take(pages),
                    chosen: *chosen,
                };
                *part = beside(old, alone(page.clone()), *edge, 0.5);
            }
            To::Outer(_) | To::Swap(_) => {}
        },
        Part::Area { .. } => {}
    }
}

/// The areas of these two pages in each other's place.
fn swapped<Key: Clone + PartialEq>(root: &Part<Key>, one: &Key, two: &Key) -> Option<Part<Key>> {
    let mut made = root.clone();
    let take = |made: &mut Part<Key>, page: &Key| {
        let (pages, chosen) = area(made, page)?;
        Some((pages.clone(), *chosen))
    };
    let first = take(&mut made, one)?;
    let second = take(&mut made, two)?;
    if first == second {
        return None;
    }
    fn change<Key: Clone + PartialEq>(
        part: &mut Part<Key>,
        first: &(Vec<Key>, usize),
        second: &(Vec<Key>, usize),
    ) {
        match part {
            Part::Split { parts, .. } => {
                for part in parts.iter_mut() {
                    change(part, first, second);
                }
            }
            Part::Area { pages, chosen } => {
                let other = if *pages == first.0 {
                    second
                } else if *pages == second.0 {
                    first
                } else {
                    return;
                };
                (*pages, *chosen) = other.clone();
            }
        }
    }
    change(&mut made, &first, &second);
    Some(made)
}

/// Whether both are divided in the same way, however large their parts are and whatever shows.
fn is_same<Key: PartialEq>(one: &Part<Key>, two: &Part<Key>) -> bool {
    match (one, two) {
        (Part::Area { pages: one, .. }, Part::Area { pages: two, .. }) => one == two,
        (
            Part::Split {
                stacked: one,
                parts: ones,
                ..
            },
            Part::Split {
                stacked: two,
                parts: twos,
                ..
            },
        ) => {
            one == two
                && ones
                    .iter()
                    .zip(twos.iter())
                    .all(|(one, two)| is_same(one, two))
        }
        _ => false,
    }
}

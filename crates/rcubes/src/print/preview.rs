//! Which pages are seen, and how large, as data.

use iced_core::{Point, Rectangle, Size};

use super::paper::Setup;
use super::{Event, Sent};
use crate::board::{self, Turn, View};

/// So many points on the screen are a point on the paper at 100 percent.
pub(super) const SCALE: f32 = 96.0 / 72.0;
/// Between two pages.
const GAP: f32 = 16.0;
/// How far it goes with the zoom.
pub(super) const ZOOMS: (f32, f32) = (0.1, 5.0);

/// How the pages lie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Pages {
    /// One alone.
    #[default]
    One,
    /// Two beside each other.
    Two,
    /// All of them below each other.
    All,
}

/// How large they are.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Zoom {
    /// So that the page is seen as a whole, or both of them.
    #[default]
    Whole,
    /// As wide as there is room.
    Wide,
    /// 1 is 100 percent, as large as on paper.
    At(f32),
}

/// What is seen of a document. The program keeps it.
#[derive(Debug, Clone, PartialEq)]
pub struct Preview {
    setup: Setup,
    count: usize,
    page: usize,
    pages: Pages,
    zoom: Zoom,
    view: View,
    /// How large it came out.
    came: Option<f32>,
}

impl Preview {
    /// The first of so many pages, as a whole.
    pub fn new(setup: Setup, count: usize) -> Self {
        let mut preview = Self {
            setup,
            count,
            page: 1,
            pages: Pages::One,
            zoom: Zoom::Whole,
            view: View::START,
            came: None,
        };
        preview.go(1);
        preview
    }

    /// The paper and what is to be printed.
    pub fn setup(&self) -> &Setup {
        &self.setup
    }

    /// Another paper or other margins, and so many pages now. The page stays, if there still is one.
    pub fn change(&mut self, setup: Setup, count: usize) {
        self.setup = setup;
        self.count = count;
        self.go(self.page);
    }

    /// How many pages there are.
    pub fn count(&self) -> usize {
        self.count
    }

    /// The page that is seen, from 1 on.
    pub fn page(&self) -> usize {
        self.page
    }

    /// Goes to a page. Before the first one is the first, and behind the last one the last.
    pub fn go(&mut self, page: usize) {
        self.page = page.clamp(1, self.count.max(1));
        let area = self.area();
        self.view = match self.zoom {
            Zoom::Whole => View::Fit(area),
            Zoom::Wide => View::Top { area, zoom: None },
            Zoom::At(zoom) => View::Top {
                area,
                zoom: Some(zoom),
            },
        };
    }

    /// Where the page lies, or both of them.
    fn area(&self) -> Rectangle {
        match self.pages {
            Pages::Two => self.whole(),
            Pages::One | Pages::All => self.place(self.page),
        }
    }

    /// The page after this one, or after both. None at the end, for a button that is disabled then.
    pub fn next(&self) -> Option<usize> {
        let last = self.seen().last()?;
        let next = if self.pages == Pages::Two {
            last + 1
        } else {
            self.page + 1
        };
        (next <= self.count).then_some(next)
    }

    /// The page before this one, or before both.
    pub fn back(&self) -> Option<usize> {
        let back = if self.pages == Pages::Two {
            self.first().checked_sub(2)
        } else {
            self.page.checked_sub(1)
        };
        back.filter(|page| *page >= 1)
    }

    /// How the pages lie.
    pub fn pages(&self) -> Pages {
        self.pages
    }

    /// Lays them in another way.
    pub fn lay(&mut self, pages: Pages) {
        self.pages = pages;
        self.go(self.page);
    }

    /// How large they are.
    pub fn zoom(&self) -> Zoom {
        self.zoom
    }

    /// Makes them larger or smaller.
    pub fn set_zoom(&mut self, zoom: Zoom) {
        self.zoom = match zoom {
            Zoom::At(zoom) if zoom.is_finite() => Zoom::At(zoom.clamp(ZOOMS.0, ZOOMS.1)),
            Zoom::At(_) => Zoom::At(1.0),
            zoom => zoom,
        };
        if let (Zoom::At(zoom), View::At { .. }) = (self.zoom, self.view) {
            // What is in the middle stays there.
            self.view = self.view.at_zoom(zoom);
        } else {
            self.go(self.page);
        }
    }

    /// How large they are in percent, as soon as that is known.
    pub fn percent(&self) -> Option<f32> {
        let zoom = match self.zoom {
            Zoom::At(zoom) => Some(zoom),
            Zoom::Whole | Zoom::Wide => self.came,
        };
        zoom.map(|zoom| zoom * 100.0)
    }

    /// Does what somebody did with the pages.
    pub fn update(&mut self, Event(sent): Event) {
        match sent {
            Sent::Board(board::Event::View(view)) => {
                self.view = view;
                if let View::At { middle, zoom } = view {
                    // Who only moves the page still has it as wide as there is room.
                    let same = self.came.is_some_and(|came| (came - zoom).abs() < 1e-4);
                    if !same || matches!(self.zoom, Zoom::At(_)) {
                        self.zoom = Zoom::At(zoom);
                    }
                    if self.pages == Pages::All {
                        self.page = self.at(middle.y);
                    }
                }
            }
            Sent::Board(board::Event::Choose(chosen)) => {
                if let [page] = chosen[..] {
                    self.page = page.clamp(1, self.count.max(1));
                }
            }
            Sent::Board(_) => {}
            Sent::Go(page) => self.go(page),
            Sent::Came(zoom) => self.came = Some(zoom),
            Sent::Resized(top) => match self.zoom {
                Zoom::At(_) => {}
                Zoom::Whole => self.go(self.page),
                Zoom::Wide => {
                    let area = Rectangle {
                        y: top,
                        ..self.area()
                    };
                    self.view = View::Top { area, zoom: None };
                }
            },
            Sent::Turn(turn) => match self.turned(turn) {
                Some(page) => self.go(page),
                None if turn == Turn::Whole => self.set_zoom(Zoom::Whole),
                None if turn == Turn::Wide => self.set_zoom(Zoom::Wide),
                None => {}
            },
        }
    }

    /// The page that somebody turns to.
    pub(super) fn turned(&self, turn: Turn) -> Option<usize> {
        match turn {
            Turn::Back => self.back(),
            Turn::Next => self.next(),
            Turn::First => (self.count > 0).then_some(1),
            Turn::Last => (self.count > 0).then_some(self.count),
            Turn::Whole | Turn::Wide => None,
        }
    }

    pub(super) fn view(&self) -> View {
        self.view
    }

    /// The left one of two pages.
    fn first(&self) -> usize {
        (self.page - 1) / 2 * 2 + 1
    }

    /// The pages that are there to be seen.
    pub(super) fn seen(&self) -> std::ops::RangeInclusive<usize> {
        match self.pages {
            Pages::One => self.page..=self.page.min(self.count),
            Pages::Two => self.first()..=(self.first() + 1).min(self.count),
            Pages::All => 1..=self.count,
        }
    }

    /// How large a page is on the board.
    fn size(&self) -> Size {
        let page = self.setup.page();
        Size::new(page.width * SCALE, page.height * SCALE)
    }

    /// Where a page lies on the board.
    pub(super) fn place(&self, page: usize) -> Rectangle {
        #[expect(
            clippy::cast_precision_loss,
            reason = "beyond sixteen million pages they lie a little askew"
        )]
        let before = (page - 1) as f32;
        let size = self.size();
        let at = match self.pages {
            Pages::One => Point::ORIGIN,
            Pages::Two if page.is_multiple_of(2) => Point::new(size.width + GAP, 0.0),
            Pages::Two => Point::ORIGIN,
            Pages::All => Point::new(0.0, before * (size.height + GAP)),
        };
        Rectangle::new(at, size)
    }

    /// Where all of them lie that are seen. The room for a second page is there also without one.
    pub(super) fn whole(&self) -> Rectangle {
        let size = self.size();
        let long = match self.pages {
            Pages::One => size,
            Pages::Two => Size::new(2.0 * size.width + GAP, size.height),
            Pages::All => {
                let last = self.place(self.count.max(1));
                Size::new(size.width, last.y + last.height)
            }
        };
        Rectangle::with_size(long)
    }

    /// The page at this height, when they lie below each other.
    fn at(&self, y: f32) -> usize {
        let nth = (y / (self.size().height + GAP)).max(0.0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "not below 0, and there are fewer pages"
        )]
        let nth = nth as usize;
        (nth + 1).min(self.count.max(1))
    }
}

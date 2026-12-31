//! Paper, margins, and what is to be printed.

use std::fmt;
use std::ops::RangeInclusive;

use iced_core::{Point, Rectangle, Size};

/// So many points are a millimetre. 72 of them are an inch, as in every file for a printer.
const POINTS: f32 = 72.0 / 25.4;

/// So many millimetres in points, for a place on a page.
pub const fn mm(long: f32) -> f32 {
    long * POINTS
}

/// A sheet of paper, upright.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paper {
    /// What it is called. These names are the same in every language.
    pub name: &'static str,
    /// How wide it is, in millimetres.
    pub width: f32,
    /// How high it is, in millimetres.
    pub height: f32,
}

impl Paper {
    /// 297 by 420 mm.
    pub const A3: Self = Self::new("A3", 297.0, 420.0);
    /// 210 by 297 mm.
    pub const A4: Self = Self::new("A4", 210.0, 297.0);
    /// 148 by 210 mm.
    pub const A5: Self = Self::new("A5", 148.0, 210.0);
    /// 8.5 by 11 inches.
    pub const LETTER: Self = Self::new("Letter", 215.9, 279.4);
    /// 8.5 by 14 inches.
    pub const LEGAL: Self = Self::new("Legal", 215.9, 355.6);
    /// All of these.
    pub const ALL: [Self; 5] = [Self::A3, Self::A4, Self::A5, Self::LETTER, Self::LEGAL];

    /// Another one, in millimetres.
    pub const fn new(name: &'static str, width: f32, height: f32) -> Self {
        Self {
            name,
            width,
            height,
        }
    }
}

impl fmt::Display for Paper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}

/// The empty edges of a page, in millimetres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Margins {
    /// Above.
    pub top: f32,
    /// On the right.
    pub right: f32,
    /// Below.
    pub bottom: f32,
    /// On the left.
    pub left: f32,
}

impl Margins {
    /// The same on all sides.
    pub const fn all(wide: f32) -> Self {
        Self {
            top: wide,
            right: wide,
            bottom: wide,
            left: wide,
        }
    }
}

/// What is to be printed, and on what.
#[derive(Debug, Clone, PartialEq)]
pub struct Setup {
    /// The paper.
    pub paper: Paper,
    /// Whether the paper lies on its long side.
    pub landscape: bool,
    /// The empty edges.
    pub margins: Margins,
    /// From which page to which one, from 1 on. None is all of them.
    pub pages: Option<RangeInclusive<usize>>,
    /// How many times.
    pub copies: u16,
}

impl Setup {
    /// All pages once, upright, with margins of 20 mm.
    pub const fn new(paper: Paper) -> Self {
        Self {
            paper,
            landscape: false,
            margins: Margins::all(20.0),
            pages: None,
            copies: 1,
        }
    }

    /// How large a page is in points, as it lies. Paper without a size is a small square.
    pub fn page(&self) -> Size {
        let points = |long: f32| {
            let long = if long.is_finite() { long } else { 0.0 };
            // More than any printer takes, and less than what cannot be shown.
            (long * POINTS).clamp(36.0, 14_400.0)
        };
        let (width, height) = (points(self.paper.width), points(self.paper.height));
        if self.landscape {
            Size::new(height, width)
        } else {
            Size::new(width, height)
        }
    }

    /// The part of a page within the margins, in points. Margins that leave nothing leave a point in
    /// the middle.
    pub fn content(&self) -> Rectangle {
        let page = self.page();
        let within = |before: f32, behind: f32, long: f32| {
            let points = |wide: f32| {
                if wide.is_finite() {
                    wide.max(0.0) * POINTS
                } else {
                    0.0
                }
            };
            let (before, behind) = (points(before), points(behind));
            let room = long - before - behind;
            if room >= 1.0 {
                (before, room)
            } else {
                ((long - 1.0) / 2.0, 1.0)
            }
        };
        let Margins {
            top,
            right,
            bottom,
            left,
        } = self.margins;
        let (x, width) = within(left, right, page.width);
        let (y, height) = within(top, bottom, page.height);
        Rectangle::new(Point::new(x, y), Size::new(width, height))
    }
}

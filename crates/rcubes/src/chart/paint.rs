//! Lines, bars and their signs, on a frame whose left edge is some place of the chart.

use iced_core::{Color, Point, Rectangle, Size, Theme, border};
use iced_widget::canvas::{Frame, LineCap, LineJoin, Path, Stroke, path::Builder};
use iced_widget::graphics::geometry;

use super::scale::Scale;
use super::{Form, Values};
use crate::look;
use crate::theme::{Colors, EDGE, Rgb, Role};

/// The colours of the series on light and on dark ground. The order is made so that also people who see
/// colours in another way can tell each from the one beside it.
const SERIES: [[[u8; 3]; 8]; 2] = [
    [
        [0x25, 0x7d, 0xe0],
        [0xf4, 0x72, 0x30],
        [0x00, 0xb8, 0x94],
        [0xf2, 0xa6, 0x00],
        [0xee, 0x7f, 0xac],
        [0x00, 0x8a, 0x17],
        [0x6a, 0x4c, 0xe2],
        [0xec, 0x46, 0x47],
    ],
    [
        [0x33, 0x8c, 0xed],
        [0xe7, 0x66, 0x24],
        [0x00, 0xa8, 0x88],
        [0xd2, 0x8e, 0x05],
        [0xe2, 0x4d, 0x8b],
        [0x0a, 0xac, 0x23],
        [0x98, 0x87, 0xef],
        [0xeb, 0x62, 0x63],
    ],
];
/// How far a sign goes from its middle, and with its ring.
const SIGN: f32 = 4.5;
pub(super) const ROUND: f32 = 7.0;
/// How far a line without signs goes beyond its values.
pub(super) const THIN: f32 = 2.0;
/// About so far it is from one sign on a line to the next.
const APART: f64 = 72.0;
/// A bar is no wider, and between bars that touch is a gap.
const BAR: f32 = 24.0;
const GAP: f32 = 2.0;
/// How much of its colour an area has.
const TINT: f32 = 0.15;
/// A line that goes up and down so many dots in each column is painted in strips.
const ROUGH: f32 = 8.0;

/// The colour of a series, as it can be seen on the ground.
pub(super) fn color(look: &look::Chart, theme: &Theme, number: usize, own: Option<Rgb>) -> Rgb {
    let ground = look.paint.style(theme, ()).ground;
    let color = own.unwrap_or_else(|| match &look.colors {
        Some(colors) => colors[number % colors.len()],
        // fixed-colour: a theme has none to tell series apart, and they are made to be seen on its ground
        None => Rgb(SERIES[usize::from(ground.is_dark())][number % SERIES[0].len()]),
    });
    color.readable(&[ground], EDGE)
}

/// A line for what is chosen by the pointer or the keyboard, or for a sign on its own.
pub(super) fn thick<'a>(color: Color, width: f32) -> Stroke<'a> {
    Stroke::default()
        .with_color(color)
        .with_width(width)
        .with_line_cap(LineCap::Round)
        .with_line_join(LineJoin::Round)
}

/// The sign of a series, with a ring in the colour of the ground.
pub(super) fn sign<R: geometry::Renderer>(
    frame: &mut Frame<R>,
    at: Point,
    number: usize,
    color: Color,
    ground: Color,
) {
    let corners = |corners: &[(f32, f32)]| {
        Path::new(|path| {
            for (nth, (x, y)) in corners.iter().enumerate() {
                let to = Point::new(at.x + x * SIGN, at.y + y * SIGN);
                if nth == 0 {
                    path.move_to(to);
                } else {
                    path.line_to(to);
                }
            }
            path.close();
        })
    };
    let cross = |ends: [(f32, f32); 4]| {
        Path::new(|path| {
            for pair in ends.chunks(2) {
                path.move_to(Point::new(at.x + pair[0].0 * SIGN, at.y + pair[0].1 * SIGN));
                path.line_to(Point::new(at.x + pair[1].0 * SIGN, at.y + pair[1].1 * SIGN));
            }
        })
    };
    let (shape, open) = match number % 8 {
        0 => (Path::circle(at, SIGN * 0.95), false),
        1 => (
            corners(&[(-0.85, -0.85), (0.85, -0.85), (0.85, 0.85), (-0.85, 0.85)]),
            false,
        ),
        2 => (corners(&[(0.0, -1.1), (1.05, 0.8), (-1.05, 0.8)]), false),
        3 => (
            corners(&[(0.0, -1.2), (1.2, 0.0), (0.0, 1.2), (-1.2, 0.0)]),
            false,
        ),
        4 => (
            cross([(-0.8, -0.8), (0.8, 0.8), (-0.8, 0.8), (0.8, -0.8)]),
            true,
        ),
        5 => (corners(&[(0.0, 1.1), (1.05, -0.8), (-1.05, -0.8)]), false),
        6 => (
            cross([(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)]),
            true,
        ),
        _ => {
            let ring = Path::circle(at, SIGN * 0.75);
            frame.fill(&Path::circle(at, SIGN + 1.5), ground);
            frame.fill(&ring, ground);
            frame.stroke(&ring, thick(color, 2.0));
            return;
        }
    };
    if open {
        frame.stroke(&shape, thick(ground, 6.0));
        frame.stroke(&shape, thick(color, 2.5));
    } else {
        frame.stroke(&shape, thick(ground, 3.0));
        frame.fill(&shape, color);
    }
}

/// Which corners of a bar are round: those at its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum End {
    Above,
    Below,
    None,
}

/// A bar, with the hatching of its series.
pub(super) fn bar<R: geometry::Renderer>(
    frame: &mut Frame<R>,
    bounds: Rectangle,
    end: End,
    (number, color, ground): (usize, Color, Color),
) {
    let round = 4.0_f32.min(bounds.width / 2.0).min(bounds.height);
    let round = match end {
        _ if bounds.width < 6.0 => border::Radius::default(),
        End::Above => border::top(round),
        End::Below => border::bottom(round),
        End::None => border::Radius::default(),
    };
    let shape = Path::rounded_rectangle(bounds.position(), bounds.size(), round);
    frame.fill(&shape, color);
    if bounds.width < 6.0 {
        return;
    }
    let lines = Path::new(|path| {
        let inside = bounds.shrink(1.0);
        match number % 8 {
            1 => slanted(path, inside, 7.0, false),
            2 => slanted(path, inside, 7.0, true),
            3 => level(path, inside, 6.0),
            4 => upright(path, inside, 6.0),
            5 => {
                slanted(path, inside, 9.0, false);
                slanted(path, inside, 9.0, true);
            }
            6 => {
                level(path, inside, 8.0);
                upright(path, inside, 8.0);
            }
            7 => level(path, inside, 12.0),
            _ => {}
        }
    });
    if number % 8 > 0 {
        frame.stroke(&lines, Stroke::default().with_color(ground).with_width(1.5));
    }
}

fn line(path: &mut Builder, from: (f32, f32), to: (f32, f32)) {
    path.move_to(from.into());
    path.line_to(to.into());
}

/// They count from the lower edge, where the bar begins, so that they stay when it grows.
fn level(path: &mut Builder, bounds: Rectangle, apart: f32) {
    let mut y = bounds.y + bounds.height - apart / 2.0;
    while y > bounds.y {
        line(path, (bounds.x, y), (bounds.x + bounds.width, y));
        y -= apart;
    }
}

fn upright(path: &mut Builder, bounds: Rectangle, apart: f32) {
    let mut x = bounds.x + apart / 2.0;
    while x < bounds.x + bounds.width {
        line(path, (x, bounds.y), (x, bounds.y + bounds.height));
        x += apart;
    }
}

fn slanted(path: &mut Builder, bounds: Rectangle, apart: f32, falls: bool) {
    let (width, height) = (bounds.width, bounds.height);
    let mut at = apart / 2.0;
    while at < width + height {
        // From the lower or right edge to the left or upper one, cut at the edges.
        let from = (at.min(width), (at - width).max(0.0));
        let to = ((at - height).max(0.0), at.min(height));
        let place = |(x, y): (f32, f32)| {
            let x = if falls { width - x } else { x };
            (bounds.x + x, bounds.y + height - y)
        };
        line(path, place(from), place(to));
        at += apart;
    }
}

/// What the painted parts depend on.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Seen {
    /// Which numbers they are, and the colours of the series, `None` for one that is not shown.
    pub series: Vec<(u64, Option<Color>)>,
    pub ground: Color,
    pub form: Form,
    pub scale: Scale,
    /// How far it is from one value to the next, and where the first one is.
    pub step: f64,
    pub off: f64,
    pub height: f32,
    /// The room at each side of the lines and bars.
    pub pad: f32,
    pub bare: bool,
}

/// One part of the chart: what lies from `from` on, as wide as the frame.
pub(super) struct Part<'p, 'a, R: geometry::Renderer> {
    pub frame: &'p mut Frame<R>,
    pub seen: &'p Seen,
    pub values: &'p [&'a Values],
    pub from: f64,
}

impl<R: geometry::Renderer> Part<'_, '_, R> {
    fn x(&self, number: usize) -> f32 {
        (number as f64 * self.seen.step + self.seen.off - self.from) as f32
    }

    fn y(&self, value: f64) -> f32 {
        let inside = self.seen.height - 2.0 * self.seen.pad;
        // What lies far beyond the ends is cut anyway.
        let below = self.seen.scale.below(value).clamp(-10.0, 11.0);
        self.seen.pad + inside * below
    }

    /// The numbers that this part shows, and a little more at both sides.
    fn numbers(&self) -> (usize, usize) {
        let near = f64::from(2.0 * ROUND);
        let at = |x: f64| ((x - self.seen.off) / self.seen.step).max(0.0) as usize;
        let from = at(self.from - near).saturating_sub(1);
        let to = at(self.from + f64::from(self.frame.width()) + near);
        (from, to.saturating_add(2))
    }

    /// Between which numbers a column of one dot lies.
    fn column(&self, column: f32) -> (usize, usize) {
        let at = |x: f32| {
            let at = (self.from + f64::from(x) - self.seen.off) / self.seen.step;
            at.ceil().max(0.0) as usize
        };
        (at(column), at(column + 1.0))
    }

    /// The lines between the values that this part shows, one for each part without a gap.
    fn runs(&self, values: &Values) -> Vec<Vec<Point>> {
        let mut runs = vec![Vec::new()];
        let mut add = |point: Option<Point>| match (point, runs.last_mut()) {
            (Some(point), Some(run)) => run.push(point),
            (None, Some(run)) if !run.is_empty() => runs.push(Vec::new()),
            _ => {}
        };
        let (from, to) = self.numbers();
        let to = to.min(values.end());
        if self.seen.step >= 1.0 {
            for number in from..to {
                let value = values.get(number);
                add(value.map(|value| Point::new(self.x(number), self.y(value))));
            }
        } else {
            for column in -2..self.frame.width() as i32 + 2 {
                let (from, to) = self.column(column as f32);
                let x = column as f32 + 0.5;
                let to = to.min(values.end());
                let ends = values.ends(from, to);
                let Some((low, high)) = ends else {
                    add(None);
                    continue;
                };
                // In the order in which they come, or a slope gets teeth.
                let first = (from..to).find_map(|number| values.get(number));
                let rises = first.is_some_and(|first| first - low < high - first);
                let pair = if rises { [low, high] } else { [high, low] };
                for value in pair {
                    add(Some(Point::new(x, self.y(value))));
                }
            }
        }
        runs
    }

    /// Each column as one strip from its least to its greatest value. For a line that goes up and down
    /// so much that nobody sees the difference, a processor without a graphics card needs much less time.
    fn strips(&mut self, runs: &[Vec<Point>], color: Color, zero: Option<f32>) {
        for run in runs {
            let mut before: Option<(f32, f32)> = None;
            for pair in run.chunks(2) {
                let ends = |points: &[Point]| {
                    let ys = points.iter().map(|point| point.y);
                    ys.fold((f32::INFINITY, f32::NEG_INFINITY), |(top, low), y| {
                        (top.min(y), low.max(y))
                    })
                };
                let (top, low) = ends(pair);
                // Up to where the column before it ended, or a steep line has holes.
                let (high, deep) = before.map_or((top, low), |(above, below)| {
                    (top.min(below), low.max(above))
                });
                before = Some((top, low));
                let x = pair[0].x - 0.5;
                let mut fill = |from: f32, to: f32, color| {
                    let size = Size::new(1.0, (to - from).max(0.0));
                    self.frame.fill_rectangle(Point::new(x, from), size, color);
                };
                if let Some(zero) = zero {
                    fill(top.min(zero), low.max(zero), color.scale_alpha(TINT));
                }
                fill(high - 1.0, deep + 1.0, color);
            }
        }
    }

    fn line(&mut self, number: usize, color: Color, fills: bool) {
        let runs = self.runs(self.values[number]);
        let zero = self.y(0.0_f64.clamp(self.seen.scale.low, self.seen.scale.high));
        let ways = runs.iter().flat_map(|run| run.windows(2));
        let way: f32 = ways.map(|pair| (pair[1].y - pair[0].y).abs()).sum();
        if self.seen.step < 1.0 && way > ROUGH * self.frame.width() {
            self.strips(&runs, color, fills.then_some(zero));
            return;
        }
        for run in &runs {
            let (Some(first), Some(last)) = (run.first(), run.last()) else {
                continue;
            };
            if run.len() == 1 {
                self.frame.fill(&Path::circle(*first, 2.0), color);
                continue;
            }
            let along = |path: &mut Builder| {
                path.move_to(*first);
                for point in &run[1..] {
                    path.line_to(*point);
                }
            };
            if fills {
                let area = Path::new(|path| {
                    along(path);
                    path.line_to(Point::new(last.x, zero));
                    path.line_to(Point::new(first.x, zero));
                    path.close();
                });
                self.frame.fill(&area, color.scale_alpha(TINT));
            }
            self.frame.stroke(&Path::new(along), thick(color, 2.0));
        }
    }

    /// The signs of a series. They stay at their values when those run.
    fn signs(&mut self, number: usize, color: Color) {
        let each = if self.seen.step >= 24.0 {
            1
        } else {
            (APART / self.seen.step).ceil() as usize
        };
        let count = self.values.len();
        let first = each * (number % count) / count;
        let (from, to) = self.numbers();
        let mut at = from.saturating_sub(first).div_ceil(each) * each + first;
        while at < to {
            if let Some(value) = self.values[number].get(at) {
                let place = Point::new(self.x(at), self.y(value));
                sign(self.frame, place, number, color, self.seen.ground);
            }
            at += each;
        }
    }

    /// From one value to another, as a rectangle whose sides are given.
    fn upright(&self, x: f32, width: f32, from: f64, to: f64) -> Rectangle {
        let (one, two) = (self.y(from), self.y(to));
        Rectangle::new(
            Point::new(x, one.min(two)),
            Size::new(width, (one - two).abs()),
        )
    }

    fn bars(&mut self, shown: &[(usize, Color)]) {
        let zero = 0.0_f64.clamp(self.seen.scale.low, self.seen.scale.high);
        let step = self.seen.step as f32;
        let beside = if self.seen.form == Form::Bars {
            shown.len()
        } else {
            1
        } as f32;
        let gap = if step * 0.8 > beside * 3.0 * GAP {
            GAP
        } else {
            0.0
        };
        let wide = ((step * 0.8 - gap * (beside - 1.0)) / beside).clamp(1.0, BAR);
        let all = wide * beside + gap * (beside - 1.0);
        let (from, to) = self.numbers();
        for number in from..to {
            let left = self.x(number) - all / 2.0;
            let (mut up, mut down) = (zero, zero);
            // The last part at each side has the round end.
            let last = |above: bool| {
                let mut parts = shown.iter().rev();
                let found = parts.find(|(at, _)| {
                    let value = self.values[*at].get(number);
                    value.is_some_and(|value| value != 0.0 && (value > 0.0) == above)
                });
                found.map(|(at, _)| *at)
            };
            let ends = [last(true), last(false)];
            for (nth, (at, color)) in shown.iter().enumerate() {
                let Some(value) = self.values[*at].get(number) else {
                    continue;
                };
                let above = value >= 0.0;
                let end = if above { End::Above } else { End::Below };
                let (bounds, end) = if self.seen.form == Form::Bars {
                    let x = left + nth as f32 * (wide + gap);
                    (self.upright(x, wide, zero, value), end)
                } else {
                    let from = if above { &mut up } else { &mut down };
                    let to = *from + value;
                    let mut bounds = self.upright(left, wide, *from, to);
                    let begins = *from == zero;
                    *from = to;
                    if !begins && bounds.height > 2.0 * GAP {
                        bounds.height -= GAP;
                        if !above {
                            bounds.y += GAP;
                        }
                    }
                    let is_last = ends[usize::from(!above)] == Some(*at);
                    (bounds, if is_last { end } else { End::None })
                };
                bar(self.frame, bounds, end, (*at, *color, self.seen.ground));
            }
        }
    }

    /// Bars that are closer than two dots: each column has the largest there.
    fn dense(&mut self, shown: &[(usize, Color)]) {
        let zero = 0.0_f64.clamp(self.seen.scale.low, self.seen.scale.high);
        for column in 0..self.frame.width() as u32 {
            let (from, to) = self.column(column as f32);
            let ends = |at: usize| {
                let values = self.values[at];
                values.ends(from, to.min(values.end()))
            };
            let mut parts: Vec<_> = shown
                .iter()
                .filter_map(|(at, color)| Some((ends(*at)?, *color)))
                .map(|((low, high), color)| (low.min(0.0), high.max(0.0), color))
                .collect();
            if self.seen.form == Form::Stacked {
                let (mut up, mut down) = (0.0, 0.0);
                for (low, high, _) in &mut parts {
                    (up, down) = (up + *high, down + *low);
                    (*low, *high) = (down, up);
                }
            }
            // The longest behind, so that each one shows.
            parts.sort_by(|one, two| (two.1 - two.0).total_cmp(&(one.1 - one.0)));
            for (low, high, color) in parts {
                let bounds = self.upright(column as f32, 1.0, low + zero, high.max(zero));
                self.frame
                    .fill_rectangle(bounds.position(), bounds.size(), color);
            }
        }
    }

    pub fn paint(mut self) {
        let shown = self.seen.series.iter().enumerate();
        let shown: Vec<_> = shown
            .filter_map(|(number, (_, color))| Some((number, (*color)?)))
            .collect();
        if self.seen.form.has_bars() {
            if self.seen.step < 2.0 {
                self.dense(&shown);
            } else {
                self.bars(&shown);
            }
            return;
        }
        for (number, color) in &shown {
            self.line(*number, *color, self.seen.form == Form::Areas);
        }
        if self.values.len() > 1 && !self.seen.bare {
            for (number, color) in &shown {
                self.signs(*number, *color);
            }
        }
    }
}

/// What a legend shows before a name: a line with its sign or a part of a bar.
pub(super) fn swatch<R: geometry::Renderer>(
    frame: &mut Frame<R>,
    form: Form,
    look: (usize, Color, Color),
    shown: bool,
) {
    let (number, color, ground) = look;
    let size = frame.size();
    let middle = frame.center();
    if form.has_bars() {
        let bounds = Rectangle::with_size(size).shrink(1.0);
        if shown {
            bar(frame, bounds, End::None, look);
        } else {
            let shape = Path::rectangle(bounds.position(), bounds.size());
            frame.stroke(&shape, thick(color, 1.5));
        }
        return;
    }
    if shown {
        let ends = [1.5, size.width - 1.5].map(|x| Point::new(x, middle.y));
        frame.stroke(&Path::line(ends[0], ends[1]), thick(color, 2.0));
        sign(frame, middle, number, color, ground);
    } else {
        // Only a thin sign without its line.
        frame.stroke(&Path::circle(middle, SIGN), thick(color, 1.0));
    }
}

/// The words of the card and the axes have the colour of words, never that of a series.
pub(super) fn ink(theme: &Theme, card: &iced_widget::container::Style) -> Color {
    let usual = Color::from(Colors::of(theme).get(Role::Text));
    card.text_color.unwrap_or(usual)
}

//! How a board looks.

use std::collections::HashMap;
use std::hash::Hash;

use iced_core::alignment::Vertical;
use iced_core::text::{self, Alignment, LineHeight, Paragraph as _, Shaping, Text, Wrapping};
use iced_core::{Border, Color, Font, Pixels, Point, Rectangle, Size, Theme, Vector, renderer};
use iced_widget::canvas::{Frame, LineCap, LineJoin, Path, Stroke};
use iced_widget::graphics::geometry;

use super::hand::{Hand, Hold, between};
use super::map::Map;
use super::widget::Surface;
use super::{Deed, Fill, Item, Part, Placed, Plan, Shape};
use crate::float::paint::fill;
use crate::focus::key;
use crate::look::{BoardStyle, Focus};
use crate::text::{Cut, shorten};
use crate::theme::{EDGE, Rgb};

/// Names that would be smaller are not written.
const READ: f32 = 7.0;
/// Items that are seen smaller are only a spot of colour.
const TINY: f32 = 8.0;
/// Between the edge of an item and its name, and between its sign and its name, at 100 percent.
const ROOM: f32 = 8.0;
const GAP: f32 = 4.0;
/// More layers of items that cover each other lose the names of the lowest.
const LAYERS: usize = 24;
/// Lines of the grid are no closer than this.
const LINES: f32 = 16.0;
/// The head of an arrow is so long at least.
const HEAD: f32 = 12.0;
/// How large a grip is seen.
const GRIP: f32 = 9.0;
/// So many names are remembered as they fit.
const NAMES: usize = 4000;
/// With more items the overview shows only which of its dots are covered, and by what.
const MANY: usize = 500;
/// How large such a dot is.
const DOT: f32 = 2.0;

/// What everything that is painted needs.
pub(super) struct Brush<'b> {
    pub theme: &'b Theme,
    pub plan: &'b Plan,
    pub style: BoardStyle,
    pub font: Font,
    /// How large a name is at 100 percent.
    pub size: f32,
    /// Where the board is in the window.
    pub corner: Vector,
}

fn rgb(color: Color) -> Rgb {
    let [red, green, blue, _] = color.into_rgba8();
    // fixed-colour: the same one, to reckon with
    Rgb([red, green, blue])
}

/// An item as it is seen.
struct Seen<'s, 'a, K> {
    item: &'s Item<'a, K>,
    place: Rectangle,
    /// Those of a line.
    points: Vec<Point>,
    layer: usize,
}

impl<K> Seen<'_, '_, K> {
    /// Too small for more than its colour. A line is never.
    fn is_tiny(&self) -> bool {
        self.points.is_empty() && (self.place.width < TINY || self.place.height < TINY)
    }

    /// Whether iced can paint it without a path. That is much faster.
    fn is_quad(&self) -> bool {
        let Size { width, height } = self.place.size();
        self.is_tiny()
            || self.points.is_empty()
                && match self.item.shape {
                    Shape::Round => (width - height).abs() < 0.5 || width.min(height) < 12.0,
                    Shape::Diamond => false,
                    Shape::Box | Shape::Line | Shape::Arrow => true,
                }
    }
}

/// Which places of the screen are covered up to which layer.
struct Cells {
    /// Those that lie in each cell, with their place and the first layer above them.
    all: HashMap<(i32, i32), Vec<(Rectangle, usize)>>,
}

impl Cells {
    const SIZE: f32 = 96.0;

    /// The layer in which something is above all that it covers. Afterwards it is there itself.
    fn put(&mut self, place: Rectangle, has_marks: bool) -> usize {
        let of = |at: f32| (at / Self::SIZE).floor() as i32;
        let cells = || {
            let (left, right) = (of(place.x), of(place.x + place.width));
            let (top, low) = (of(place.y), of(place.y + place.height));
            (left..=right).flat_map(move |x| (top..=low).map(move |y| (x, y)))
        };
        let below = cells().filter_map(|cell| self.all.get(&cell)).flatten();
        let below = below.filter(|(other, _)| other.intersects(&place));
        let layer = below.map(|(_, next)| *next).max().unwrap_or(0);
        let next = layer + usize::from(has_marks);
        for cell in cells() {
            self.all.entry(cell).or_default().push((place, next));
        }
        layer
    }
}

impl<K, Message, R> Surface<'_, K, Message, R>
where
    K: Clone + Eq + Hash + 'static,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    /// Something that is painted with paths, on its place in the window.
    fn paths(
        brush: &Brush<'_>,
        area: Rectangle,
        renderer: &mut R,
        paint: impl FnOnce(&mut Frame<R>),
    ) {
        let mut frame = Frame::with_bounds(renderer, area);
        paint(&mut frame);
        let painted = frame.into_geometry();
        renderer.with_translation(brush.corner, |renderer| renderer.draw_geometry(painted));
    }

    /// The colour of the edge and that of the ground.
    fn colors(item: &Item<'_, K>, style: &BoardStyle) -> [Color; 2] {
        let own = item.color.unwrap_or(rgb(style.edge));
        match item.fill {
            Fill::Full => return [own.into(), own.into()],
            Fill::Clear => return [own.into(), Color::TRANSPARENT],
            Fill::Tint if item.color.is_none() || !item.points.is_empty() => {
                return [own.into(), style.item];
            }
            Fill::Tint => {}
        }
        let ground = rgb(style.item).mix(own, (style.share * 100.0) as u16);
        let edge = if style.readable {
            own.readable(&[rgb(style.ground), ground], EDGE)
        } else {
            own
        };
        [edge.into(), ground.into()]
    }

    /// An item as it is seen in its own place or in a new one, or none when it is out of sight.
    fn seen<'s, 'a>(
        item: &'s Item<'a, K>,
        to: Option<&Placed<K>>,
        plan: &Plan,
    ) -> Option<(Seen<'s, 'a, K>, Rectangle)> {
        let place = plan.place(to.map_or(item.place, |to| to.place));
        let points = to.map_or(&item.points, |to| &to.points);
        // A line and its head stand out.
        let wide = 1.0 + item.line.unwrap_or(0.0) * plan.zoom;
        let beside = if points.is_empty() {
            wide
        } else {
            4.0 * wide + HEAD
        };
        let shown = place
            .expand(beside)
            .intersection(&Rectangle::with_size(plan.size))?;
        let seen = Seen {
            item,
            place,
            points: points.iter().map(|at| plan.point(*at)).collect(),
            layer: 0,
        };
        Some((seen, shown))
    }

    /// The items in sight from bottom to top, each in a layer above all that it covers. In one layer
    /// iced paints all names above all grounds.
    fn in_sight<'s>(&'s self, hand: &Hand<K>, brush: &Brush<'_>) -> Vec<Seen<'s, 's, K>> {
        let plan = brush.plan;
        let trial = hand.trial.iter().flat_map(|trial| &trial.change.items);
        let trial: HashMap<_, _> = trial.map(|placed| (&placed.item, placed)).collect();
        let mut cells = Cells {
            all: HashMap::new(),
        };
        let mut all = Vec::new();
        for item in &self.own.items {
            let to = trial.get(&item.key).copied();
            let Some((mut seen, shown)) = Self::seen(item, to, plan) else {
                continue;
            };
            let has_name = item.shows_name && brush.size * plan.zoom >= READ;
            let is_plain = seen.is_quad() && !has_name && self.own.paint.is_none();
            seen.layer = cells.put(shown, !seen.is_tiny() && !is_plain);
            all.push(seen);
        }
        all
    }

    pub(super) fn grid(&self, brush: &Brush<'_>, renderer: &mut R) {
        let (plan, style) = (brush.plan, &brush.style);
        let area = Rectangle::with_size(plan.size) + brush.corner;
        fill(renderer, area, 0.0, style.ground);
        let mut apart = self.own.grid * plan.zoom;
        if !self.own.shows_grid || apart <= 0.0 {
            return;
        }
        while apart < LINES {
            apart *= 2.0;
        }
        let start = plan.point(Point::ORIGIN);
        let mut line = |bounds: Rectangle| fill(renderer, bounds + brush.corner, 0.0, style.grid);
        let mut x = start.x.rem_euclid(apart);
        while x < plan.size.width {
            line(Rectangle::new(
                Point::new(x.round(), 0.0),
                Size::new(1.0, plan.size.height),
            ));
            x += apart;
        }
        let mut y = start.y.rem_euclid(apart);
        while y < plan.size.height {
            line(Rectangle::new(
                Point::new(0.0, y.round()),
                Size::new(plan.size.width, 1.0),
            ));
            y += apart;
        }
    }

    /// What the program paints itself, over the whole board.
    pub(super) fn own(&self, part: Part<'_, K>, brush: &Brush<'_>, renderer: &mut R) {
        if let Some(paint) = &self.own.paint {
            let area = Rectangle::with_size(brush.plan.size);
            Self::paths(brush, area, renderer, |frame| {
                paint(part, frame, brush.theme, brush.plan);
            });
        }
    }

    pub(super) fn items(
        &self,
        hand: &Hand<K>,
        brush: &Brush<'_>,
        clip: Rectangle,
        renderer: &mut R,
    ) {
        let mut seen = self.in_sight(hand, brush);
        let layers = seen.iter().map(|one| one.layer + 1).max().unwrap_or(0);
        let lost = layers.saturating_sub(LAYERS);
        // It keeps the order within a layer.
        seen.sort_by_key(|one| one.layer.saturating_sub(lost));
        for layer in seen.chunk_by(|one, other| {
            one.layer.saturating_sub(lost) == other.layer.saturating_sub(lost)
        }) {
            renderer.with_layer(clip, |renderer| {
                for one in layer {
                    self.body(one, hand, brush, renderer);
                }
                let is_drawn = |one: &&Seen<'_, '_, K>| !one.is_quad();
                if layer.iter().any(|one| is_drawn(&one)) {
                    let area = Rectangle::with_size(brush.plan.size);
                    Self::paths(brush, area, renderer, |frame| {
                        for one in layer.iter().filter(is_drawn) {
                            Self::drawn(one, hand, brush, frame);
                        }
                    });
                }
                // On a page that scrolls, a part of the board is out of sight.
                let is_in_sight =
                    |one: &&Seen<'_, '_, K>| (one.place + brush.corner).intersects(&clip);
                let named = layer.iter().filter(|one| one.layer >= lost);
                for one in named.filter(is_in_sight) {
                    self.marks(one, hand, brush, renderer);
                }
            });
        }
    }

    /// The colour of the edge and its width, and the colour of the ground.
    fn dress(one: &Seen<'_, '_, K>, hand: &Hand<K>, brush: &Brush<'_>) -> (Color, f32, Color) {
        let item = one.item;
        let [edge, ground] = Self::colors(item, &brush.style);
        let own = item.line.map(|line| (line * brush.plan.zoom).max(1.0));
        // With a colour of its own all over, or none, the grips and a frame say that it is chosen.
        let marks_edge = item.fill == Fill::Tint && item.points.is_empty();
        if marks_edge && hand.chosen.contains(&item.key) {
            (brush.style.text, own.unwrap_or(2.0).max(2.0), ground)
        } else {
            (edge, own.unwrap_or(1.0), ground)
        }
    }

    fn body(&self, one: &Seen<'_, '_, K>, hand: &Hand<K>, brush: &Brush<'_>, renderer: &mut R) {
        if !one.is_quad() {
            return;
        }
        let (edge, wide, ground) = Self::dress(one, hand, brush);
        let place = one.place;
        if one.is_tiny() {
            let size = Size::new(place.width.max(1.5), place.height.max(1.5));
            let spot = Rectangle::new(place.position(), size) + brush.corner;
            fill(renderer, spot, 0.0, edge);
            return;
        }
        let short = place.width.min(place.height);
        let round = if one.item.shape == Shape::Round {
            short / 2.0
        } else {
            (self.own.look.radius * brush.plan.zoom).min(short / 2.0)
        };
        let quad = renderer::Quad {
            bounds: place + brush.corner,
            border: Border {
                color: edge,
                width: wide,
                radius: round.into(),
            },
            ..renderer::Quad::default()
        };
        renderer.fill_quad(quad, ground);
    }

    fn drawn(one: &Seen<'_, '_, K>, hand: &Hand<K>, brush: &Brush<'_>, frame: &mut Frame<R>) {
        let (edge, wide, ground) = Self::dress(one, hand, brush);
        let stroke = Stroke::default()
            .with_color(edge)
            .with_width(wide)
            .with_line_cap(LineCap::Round)
            .with_line_join(LineJoin::Round);
        if !one.points.is_empty() {
            line(
                &one.points,
                one.item.shape == Shape::Arrow,
                wide,
                edge,
                stroke,
                frame,
            );
            return;
        }
        let shape = shape(one.item.shape, one.place.shrink(wide / 2.0));
        frame.fill(&shape, ground);
        frame.stroke(&shape, stroke);
    }

    fn marks(&self, one: &Seen<'_, '_, K>, hand: &Hand<K>, brush: &Brush<'_>, renderer: &mut R) {
        let item = one.item;
        let place = one.place;
        if one.is_tiny() {
            return;
        }
        let area = Rectangle::with_size(brush.plan.size);
        if let Some(paint) = &self.own.paint
            && let Some(area) = place.intersection(&area)
        {
            Self::paths(brush, area, renderer, |frame| {
                paint(Part::Item(&item.key, place), frame, brush.theme, brush.plan);
            });
        }
        let zoom = brush.plan.zoom;
        let size = brush.size * zoom;
        if size < READ || !item.shows_name {
            return;
        }
        // What lies in a circle or on a corner has less room.
        let share = match item.shape {
            Shape::Box | Shape::Line | Shape::Arrow => 1.0,
            Shape::Round => std::f32::consts::FRAC_1_SQRT_2,
            Shape::Diamond => 0.5,
        };
        let beside = if item.shape == Shape::Box { ROOM } else { 0.0 };
        // The box within a circle or between corners is away from the edge already.
        let above = if share < 1.0 { 0.0 } else { ROOM };
        let room = Size::new(
            place.width * share - 2.0 * beside * zoom,
            place.height * share - above * zoom,
        );
        if room.width < size || room.height < size {
            return;
        }
        let [_, ground] = Self::colors(item, &brush.style);
        let color = if item.fill == Fill::Full {
            rgb(ground).on().into()
        } else if brush.style.readable && item.fill == Fill::Tint {
            rgb(brush.style.text)
                .readable(&[rgb(ground)], crate::theme::TEXT)
                .into()
        } else {
            brush.style.text
        };
        let sign = item.icon.map_or(0.0, |_| (size * 1.5).min(room.height));
        let gap = if sign > 0.0 { GAP * zoom } else { 0.0 };
        let left = Size::new(room.width, room.height - sign - gap);
        let (words, high) = Self::fitted(hand, &item.name, left, size, brush);
        let all = if words.is_empty() {
            sign
        } else {
            sign + gap + high
        };
        let middle = place.center() + brush.corner;
        let clip = place + brush.corner;
        let mut write = |content: String, font: Font, size: f32, bounds: Size, y: f32| {
            let text = Text {
                content,
                bounds,
                size: Pixels(size),
                line_height: LineHeight::default(),
                font,
                align_x: Alignment::Center,
                align_y: Vertical::Center,
                shaping: Shaping::Advanced,
                wrapping: Wrapping::Word,
            };
            renderer.fill_text(text, Point::new(middle.x, y), color, clip);
        };
        let top = middle.y - all / 2.0;
        if let Some(icon) = item.icon {
            let bounds = Size::new(sign * 2.0, sign * 1.5);
            let y = top + sign / 2.0;
            write(icon.code.to_string(), icon.font, sign, bounds, y);
        }
        if !words.is_empty() {
            // A little more than measured, or a word breaks for a hair.
            let bounds = Size::new(left.width + 0.5, high + 1.0);
            write(
                words,
                brush.font,
                size,
                bounds,
                top + sign + gap + high / 2.0,
            );
        }
    }

    /// The name in as many lines as there is room for, and how high they are.
    fn fitted(
        hand: &Hand<K>,
        name: &str,
        room: Size,
        size: f32,
        brush: &Brush<'_>,
    ) -> (String, f32) {
        let line = size * 1.3;
        if name.is_empty() || room.height < line {
            return (String::new(), 0.0);
        }
        let known = &hand.fitted;
        let stamp = key((
            name,
            room.width.to_bits(),
            room.height.to_bits(),
            size.to_bits(),
        ));
        if let Some(fitted) = known.borrow().get(&stamp) {
            return fitted.clone();
        }
        let laid = |words: &str| {
            let text = Text {
                content: words,
                bounds: Size::new(room.width, f32::INFINITY),
                size: Pixels(size),
                line_height: LineHeight::default(),
                font: brush.font,
                align_x: Alignment::Center,
                align_y: Vertical::Top,
                shaping: Shaping::Advanced,
                wrapping: Wrapping::Word,
            };
            R::Paragraph::with_text(text).min_bounds()
        };
        let fits = |words: &str| {
            let size = laid(words);
            // A long word would stand out at both sides.
            size.height <= room.height + 0.5 && size.width <= room.width + 0.5
        };
        let words = shorten(name, Cut::End, fits).unwrap_or_else(|| name.to_owned());
        let fitted = (words.clone(), laid(&words).height);
        let mut known = known.borrow_mut();
        if known.len() >= NAMES {
            known.clear();
        }
        known.insert(stamp, fitted.clone());
        fitted
    }

    /// Where the items came from, what pulls, the grips and the frame that chooses.
    pub(super) fn front(&self, hand: &Hand<K>, brush: &Brush<'_>, renderer: &mut R) {
        let (plan, style) = (brush.plan, &brush.style);
        let mut outline = |place: Rectangle, color: Color, width: f32, ground: Color| {
            let quad = renderer::Quad {
                bounds: place + brush.corner,
                border: Border {
                    color,
                    width,
                    radius: 0.0.into(),
                },
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, ground);
        };
        let clear = Color::TRANSPARENT;
        let area = Rectangle::with_size(plan.size);
        if let Some(trial) = &hand.trial {
            // Only a few, or the board is full of frames.
            for placed in trial.change.items.iter().take(200) {
                if let Some(number) = self.number(&placed.item) {
                    let place = plan.place(self.own.items[number].place);
                    if place.intersects(&area) {
                        outline(place, style.edge, 1.0, clear);
                    }
                }
            }
            for guide in &trial.guides {
                let (one, other) = if guide.is_upright {
                    (
                        Point::new(guide.at, guide.from),
                        Point::new(guide.at, guide.to),
                    )
                } else {
                    (
                        Point::new(guide.from, guide.at),
                        Point::new(guide.to, guide.at),
                    )
                };
                let line = between(plan.point(one), plan.point(other));
                let line = Rectangle {
                    width: line.width.max(1.0),
                    height: line.height.max(1.0),
                    ..line
                };
                outline(line, style.guide, 0.0, style.guide);
            }
        }
        let frame = hand.drag.as_ref().filter(|drag| drag.moved);
        if let Some(Hold::Frame { at, .. }) = frame.map(|drag| &drag.hold) {
            let place = between(plan.point(*at), hand.at);
            outline(place, style.guide, 1.0, style.guide.scale_alpha(0.12));
        }
        if let Some(number) = self.gripped(hand) {
            let item = &self.own.items[number];
            let trial = hand.trial.as_ref();
            let trial = trial.and_then(|trial| {
                let mut items = trial.change.items.iter();
                items.find(|placed| placed.item == item.key)
            });
            let bent;
            let item = match trial {
                Some(placed) => {
                    bent = Item {
                        place: placed.place,
                        points: placed.points.clone(),
                        ..item.clone()
                    };
                    &bent
                }
                None => item,
            };
            let place = plan.place(item.place);
            let grips = Self::grips(item, place, plan);
            let has_edge = item.shape == Shape::Box && item.fill == Fill::Tint;
            if !has_edge && item.points.len() != 2 {
                outline(place, style.text, 1.0, clear);
            }
            for (_, at) in grips {
                let at = at - Vector::new(GRIP / 2.0, GRIP / 2.0);
                let place = Rectangle::new(at, Size::new(GRIP, GRIP));
                outline(place, style.text, 1.5, style.ground);
            }
        } else {
            // Those that have no edge of their own to show it.
            let items = self.own.items.iter();
            let chosen = items.filter(|item| hand.chosen.contains(&item.key));
            for item in chosen.filter(|item| item.fill != Fill::Tint || !item.points.is_empty()) {
                let place = plan.place(item.place).expand(3.0);
                if place.intersects(&area) {
                    outline(place, style.text, 1.0, clear);
                }
            }
        }
        // Where the keys are, when that is not the only one that is chosen.
        if hand.focused
            && hand.by_keys
            && matches!(self.own.look.focus, Focus::Ring(_))
            && let Some(number) = self.here(hand)
        {
            let item = &self.own.items[number];
            let place = plan.place(item.place);
            outline(place.expand(4.0), style.guide, 2.0, clear);
        }
    }

    /// What the pen has drawn so far, and how large it is or what is held.
    pub(super) fn sketched(&self, hand: &Hand<K>, brush: &Brush<'_>, renderer: &mut R) {
        let sketch = hand.drawn.as_ref().and_then(|drawn| self.sketch(drawn));
        if let Some(item) = &sketch
            && let Some((one, _)) = Self::seen(item, None, brush.plan)
        {
            self.body(&one, hand, brush, renderer);
            if !one.is_quad() {
                let area = Rectangle::with_size(brush.plan.size);
                Self::paths(brush, area, renderer, |frame| {
                    Self::drawn(&one, hand, brush, frame);
                });
            }
            self.marks(&one, hand, brush, renderer);
        }
        if !self.own.tells_size {
            return;
        }
        let trial = hand.trial.as_ref();
        let trial = trial.filter(|trial| matches!(trial.change.deed, Deed::Size(_)));
        let trial = trial.and_then(|trial| trial.change.items.first());
        let place = sketch
            .map(|item| item.place)
            .or(trial.map(|placed| placed.place));
        if let Some(place) = place {
            self.size_beside(place, brush, renderer);
        }
    }

    pub(super) fn overview(&self, map: &Map, hand: &Hand<K>, brush: &Brush<'_>, renderer: &mut R) {
        let style = &brush.style;
        let place = map.place + brush.corner;
        let quad = |color, width| renderer::Quad {
            border: Border {
                color,
                width,
                radius: 0.0.into(),
            },
            ..renderer::Quad::default()
        };
        renderer.fill_quad(
            renderer::Quad {
                bounds: place.expand(1.0),
                ..quad(style.edge, 1.0)
            },
            style.map,
        );
        renderer.with_layer(place, |renderer| {
            let spots = self.own.items.iter().map(|item| {
                let spot = map.place(item.place);
                let size = Size::new(spot.width.max(2.0), spot.height.max(2.0));
                let color = if hand.chosen.contains(&item.key) {
                    style.text
                } else {
                    Self::colors(item, style)[0]
                };
                (Rectangle::new(spot.position(), size), color)
            });
            if self.own.items.len() <= MANY {
                for (spot, color) in spots {
                    fill(renderer, spot + brush.corner, 0.0, color);
                }
            } else {
                for (spot, color) in merged(map.place, spots) {
                    fill(renderer, spot + brush.corner, 0.0, color);
                }
            }
            let seen = map.place(brush.plan.seen()) + brush.corner;
            renderer.fill_quad(
                renderer::Quad {
                    bounds: seen,
                    ..quad(style.guide, 2.0)
                },
                style.guide.scale_alpha(0.12),
            );
        });
    }
}

fn shape(shape: Shape, place: Rectangle) -> Path {
    let middle = place.center();
    Path::new(|path| match shape {
        Shape::Diamond => {
            path.move_to(Point::new(middle.x, place.y));
            path.line_to(Point::new(place.x + place.width, middle.y));
            path.line_to(Point::new(middle.x, place.y + place.height));
            path.line_to(Point::new(place.x, middle.y));
            path.close();
        }
        Shape::Box | Shape::Round | Shape::Line | Shape::Arrow => {
            path.ellipse(iced_widget::canvas::path::arc::Elliptical {
                center: middle,
                radii: Vector::new(place.width / 2.0, place.height / 2.0),
                rotation: iced_core::Radians(0.0),
                start_angle: iced_core::Radians(0.0),
                end_angle: iced_core::Radians(std::f32::consts::TAU),
            });
            path.close();
        }
    })
}

/// The same picture out of few rows of dots, however many spots there are.
pub(super) fn merged(
    area: Rectangle,
    spots: impl Iterator<Item = (Rectangle, Color)>,
) -> Vec<(Rectangle, Color)> {
    let count = |long: f32| (long / DOT).ceil().max(1.0) as usize;
    let (wide, high) = (count(area.width), count(area.height));
    let mut dots: Vec<Option<Color>> = vec![None; wide * high];
    for (spot, color) in spots {
        let from = |at: f32| (at / DOT).round().max(0.0) as usize;
        let to = |at: f32, from: usize, most: usize| {
            ((at / DOT).round().max(0.0) as usize)
                .max(from + 1)
                .min(most)
        };
        let (left, top) = (from(spot.x - area.x), from(spot.y - area.y));
        let right = to(spot.x + spot.width - area.x, left, wide);
        let low = to(spot.y + spot.height - area.y, top, high);
        for row in top..low {
            if left < right {
                dots[row * wide + left..row * wide + right].fill(Some(color));
            }
        }
    }
    let mut merged = Vec::new();
    for (row, dots) in dots.chunks(wide).enumerate() {
        let mut column = 0;
        for run in dots.chunk_by(|one, other| one == other) {
            if let Some(color) = run[0] {
                let at = Point::new(column as f32 * DOT, row as f32 * DOT);
                let size = Size::new(run.len() as f32 * DOT, DOT);
                let place = Rectangle::new(at, size) + Vector::new(area.x, area.y);
                merged.push((place, color));
            }
            column += run.len();
        }
    }
    merged
}

/// A line, with a head at its end or without.
fn line<R: geometry::Renderer>(
    points: &[Point],
    has_head: bool,
    wide: f32,
    color: Color,
    stroke: Stroke<'_>,
    frame: &mut Frame<R>,
) {
    let mut points = points.to_vec();
    let Some(end) = points.last().copied() else {
        return;
    };
    // The way at the end, from a little further back, or a trembling hand turns it anywhere.
    let long = HEAD.max(wide * 4.0);
    let mut before = points.iter().rev();
    let from = before
        .find(|at| at.distance(end) >= long)
        .or(points.first())
        .copied()
        .unwrap_or(end);
    if has_head && from != end {
        let way = (end - from) * (1.0 / from.distance(end));
        let aside = Vector::new(-way.y, way.x) * (long * 0.5);
        let foot = end - way * long;
        let head = Path::new(|path| {
            path.move_to(end);
            path.line_to(foot + aside);
            path.line_to(foot - aside);
            path.close();
        });
        frame.fill(&head, color);
        // The line ends within the head, or its round end stands out in front.
        while points.len() > 2 && points[points.len() - 2].distance(end) < long {
            points.remove(points.len() - 2);
        }
        if let Some(last) = points.last_mut() {
            *last = foot + way * (long * 0.3);
        }
    }
    if let [only] = points[..] {
        frame.fill(&Path::circle(only, wide / 2.0), color);
        return;
    }
    let path = Path::new(|path| {
        for (nth, at) in points.iter().enumerate() {
            if nth == 0 {
                path.move_to(*at);
            } else {
                path.line_to(*at);
            }
        }
    });
    frame.stroke(&path, stroke);
}

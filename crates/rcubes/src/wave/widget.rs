//! A waveform as iced sees it. The sound is painted in tiles that stay, and a running one only moves
//! them. What changes with each picture is a handful of lines.
//!
//! On a graphics card each layer with shapes, such as the sound, costs a turn over the whole window. So all
//! shapes go into the layer of the page, where those of all waves and discs take one turn together. Lines and
//! words are no shapes, and a layer of their own costs next to nothing.

use std::cell::RefCell;
use std::cmp::Reverse;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::layout::{self, Limits, Node};
use iced_core::mouse::{self, Button};
use iced_core::text;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Event, Font, Layout, Length, Pixels, Point as At, Rectangle, Shell, Size,
    Theme, Vector, Widget, border, renderer, touch,
};
use iced_widget::canvas::{Cache, Frame, Path};
use iced_widget::graphics::geometry;
use iced_widget::{Space, Text};

use super::{Beats, Form, Hold, Peaks, Pin, Point, Wave};
use crate::Element;
use crate::access;
use crate::focus::{Stop, has_focus};
use crate::input::{Grip, Held, Next, quietly};
use crate::notice::said;
use crate::text::Size as TextSize;
use crate::theme::{Colors, EDGE, Rgb, Role};

/// So many columns, each one point wide, make a tile.
const TILE: f32 = 256.0;
/// Lines closer to each other than this say nothing.
const CLOSE: f64 = 8.0;
/// How long the line of a beat is that begins no bar, at the upper and the lower edge.
const BEAT: f32 = 6.0;
/// Around the words of a flag.
const PAD: f32 = 4.0;
/// How wide and how high the triangle of a pin is.
const PIN: (f32, f32) = (12.0, 8.0);
/// How high the bar of a part is.
const PART: f32 = 5.0;
/// How long a dash is, and the gap after it.
const DASH: (f32, f32) = (5.0, 3.0);
/// A line is this wide at most.
const LINE: f32 = 4.0;
/// The mark of a whole one.
const SPOT: f32 = 6.0;
/// So many turns of the wheel show half as much, or twice.
const TURNS: f64 = 4.0;

pub(super) struct Picture<'a, Message, R> {
    wave: Wave<'a, Message>,
    /// The place. In a whole one it has the focus and draws the ring.
    content: Element<'a, (), R>,
    flags: Vec<Element<'a, (), R>>,
}

/// What all tiles depend on.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Seen {
    stamp: u64,
    /// Seconds in a column.
    column: f64,
    height: f32,
    colors: [Rgb; 4],
    plain: bool,
    mixed: bool,
    curve: Option<[u8; 256]>,
}

/// Each painted tile with its number.
type Tiles<R> = Vec<(i64, Cache<R>)>;

struct State<R: geometry::Renderer> {
    tiles: RefCell<(Option<Seen>, Tiles<R>)>,
    held: Option<Taken>,
}

/// What a hand holds.
#[derive(Clone, Copy)]
struct Taken {
    by: Held,
    /// Where that was last.
    last: At,
    key: u64,
}

/// How seconds and points go together.
#[derive(Clone, Copy)]
struct Plan {
    bounds: Rectangle,
    /// Seconds in a point.
    column: f64,
    /// The second at the left edge.
    left: f64,
}

impl Plan {
    fn x(self, second: f64) -> f32 {
        ((second - self.left) / self.column) as f32 + self.bounds.x
    }

    fn second(self, x: f32) -> f64 {
        self.left + f64::from(x - self.bounds.x) * self.column
    }
}

impl<'a, Message, R> Picture<'a, Message, R>
where
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    pub fn new(wave: Wave<'a, Message>) -> Self {
        let room = Space::new().width(Length::Fill).height(wave.height);
        let content = if wave.form == Form::Whole {
            Stop::choice(room, &wave.label, None, None)
                .role(access::Role::Slider)
                .value(&wave.words)
                .enabled(wave.on_seek.is_some())
                .into()
        } else {
            let words = (!wave.words.is_empty()).then(|| wave.words.clone());
            said(room, access::Role::Progress, &wave.label, None, words)
        };
        let flags = if wave.form == Form::Whole {
            Vec::new()
        } else {
            let words = wave.marks.iter().map(|mark| {
                let (own, ground) = (mark.color, wave.ground);
                Text::new(mark.words.clone())
                    .size(TextSize::Note.of(Pixels(16.0)))
                    .wrapping(text::Wrapping::None)
                    .style(move |theme: &Theme| iced_widget::text::Style {
                        color: Some(seen(own, ground_of(ground, theme)).on().into()),
                    })
                    .into()
            });
            words.collect()
        };
        Self {
            wave,
            content,
            flags,
        }
    }

    fn plan(&self, bounds: Rectangle) -> Plan {
        let width = f64::from(bounds.width.max(1.0));
        let (column, left) = match self.wave.form {
            Form::Running(view, place) => {
                let column = view / width;
                (column, self.wave.at - f64::from(place) * width * column)
            }
            Form::Whole => (self.wave.peaks.seconds().max(0.001) / width, 0.0),
        };
        Plan {
            bounds,
            column,
            left,
        }
    }

    /// The flag of a mark, with its words.
    fn flag(&self, plan: Plan, number: usize, words: Size) -> Rectangle {
        let mut corner = At::new(plan.x(self.wave.marks[number].at), plan.bounds.y);
        if self.wave.below {
            corner.y += plan.bounds.height - words.height;
        }
        Rectangle::new(corner, words.expand(Size::new(2.0 * PAD, 0.0)))
    }

    /// The flag under the pointer, the uppermost first.
    fn under(&self, plan: Plan, layout: Layout<'_>, at: At) -> Option<usize> {
        let words = layout.children().skip(1).map(|words| words.bounds().size());
        let flags: Vec<_> = words.enumerate().collect();
        let mut flags = flags.into_iter().rev();
        let found = flags.find(|(number, words)| self.flag(plan, *number, *words).contains(at));
        found.map(|(number, _)| number)
    }

    fn uses_hand(&self) -> bool {
        match self.wave.form {
            Form::Whole => self.wave.on_seek.is_some(),
            Form::Running(..) => self.wave.on_hold.is_some() || self.wave.on_hand.is_some(),
        }
    }

    fn seek(&self, second: f64, shell: &mut Shell<'_, Message>) {
        if let Some(on_seek) = &self.wave.on_seek {
            let second = second.clamp(0.0, self.wave.peaks.seconds());
            shell.publish(on_seek(second));
        }
    }

    fn hold(&self, taken: Taken, hold: Hold, shell: &mut Shell<'_, Message>) {
        if self.wave.form == Form::Whole {
            return;
        }
        if let Some(on_hand) = &self.wave.on_hand {
            shell.publish(on_hand((Grip::new(taken.by, taken.key), hold)));
        } else if let Some(on_hold) = &self.wave.on_hold {
            shell.publish(on_hold(hold));
        }
    }

    /// Where a key leads in a whole one.
    fn leads(&self, key: &Key, modifiers: Modifiers) -> Option<f64> {
        let Key::Named(key) = key else {
            return None;
        };
        if self.wave.form != Form::Whole || self.wave.on_seek.is_none() || !modifiers.is_empty() {
            return None;
        }
        let (near, far) = self.wave.steps;
        Some(match key {
            Named::ArrowRight | Named::ArrowUp => self.wave.at + near,
            Named::ArrowLeft | Named::ArrowDown => self.wave.at - near,
            Named::PageUp => self.wave.at + far,
            Named::PageDown => self.wave.at - far,
            Named::Home => 0.0,
            Named::End => self.wave.peaks.seconds(),
            _ => return None,
        })
    }

    /// The tiles in view. Only those that were not there before are painted.
    fn sound(&self, state: &State<R>, plan: Plan, colors: [Rgb; 4], renderer: &mut R) {
        let now = Seen {
            stamp: self.wave.peaks.stamp(),
            column: plan.column,
            height: plan.bounds.height,
            colors,
            plain: self.wave.plain,
            mixed: self.wave.mixed,
            curve: self.wave.curve,
        };
        let (seen, tiles) = &mut *state.tiles.borrow_mut();
        if *seen != Some(now) {
            tiles.clear();
            *seen = Some(now);
        }
        let start = plan.left / plan.column;
        let of = |column: f64| (column / f64::from(TILE)).floor() as i64;
        let (first, last) = (of(start), of(start + f64::from(plan.bounds.width)));
        // Beyond the ends there is nothing to paint.
        let end = of(self.wave.peaks.seconds() / plan.column);
        let shown = first.max(0)..=last.min(end);
        tiles.retain(|(tile, _)| shown.contains(tile));
        for tile in shown {
            let from = tile as f64 * f64::from(TILE);
            let size = Size::new(TILE, plan.bounds.height);
            let x = (from - start) as f32;
            let to = Vector::new(plan.bounds.x + x, plan.bounds.y);
            let seen = (-x).max(0.0)..(plan.bounds.width - x).min(TILE);
            if seen != (0.0..TILE) {
                // No layer cuts off what goes over the edge, so it is painted without that each time.
                let mut frame = Frame::new(renderer, size);
                paint(&mut frame, self.wave.peaks, from, seen, &now);
                let painted = frame.into_geometry();
                renderer.with_translation(to, |renderer| renderer.draw_geometry(painted));
                continue;
            }
            let at = tiles.iter().position(|(there, _)| *there == tile);
            let at = at.unwrap_or_else(|| {
                tiles.push((tile, Cache::new()));
                tiles.len() - 1
            });
            let painted = tiles[at].1.draw(renderer, size, |frame| {
                paint(frame, self.wave.peaks, from, 0.0..TILE, &now);
            });
            renderer.with_translation(to, |renderer| renderer.draw_geometry(painted));
        }
    }

    /// The times of the lines in view, and whether each is a long one.
    fn lines(&self, plan: Plan) -> Vec<(f64, bool)> {
        let right = plan.second(plan.bounds.x + plan.bounds.width);
        let close = CLOSE * plan.column;
        let given = self.wave.grid.as_ref().map(|grid| grid(plan.left..=right));
        let beats = given.as_deref().map(Beats::Each).or(self.wave.beats);
        match beats {
            Some(Beats::Even { first, long, bar })
                if long > 0.0 && long.is_finite() && first.is_finite() =>
            {
                let bar = i64::from(bar.max(1));
                // Beats, bars, then every second, fourth and eighth bar.
                let mut each = 1;
                while (each as f64) * long < close {
                    each = if each == 1 && bar > 1 { bar } else { each * 2 };
                }
                let from = (((plan.left - first) / (long * each as f64)).ceil() as i64).max(0);
                (from..)
                    .map(|number| number * each)
                    .map(|number| (first + number as f64 * long, number % bar == 0))
                    .take_while(|(at, _)| *at <= right)
                    .collect()
            }
            Some(Beats::Each(beats)) => {
                let from = beats.partition_point(|(at, _)| *at < plan.left);
                let to = beats.partition_point(|(at, _)| *at <= right);
                let shown = beats.get(from..to).unwrap_or_default();
                let room = |bars: bool| {
                    let count = shown.iter().filter(|(_, bar)| *bar || !bars).count();
                    count as f64 * CLOSE <= f64::from(plan.bounds.width)
                };
                let (all, bars) = (room(false), room(true));
                let shown = shown.iter().filter(|(_, bar)| all || *bar && bars);
                shown.copied().collect()
            }
            _ => Vec::new(),
        }
    }

    fn ground(&self, theme: &Theme) -> Rgb {
        ground_of(self.wave.ground, theme)
    }

    /// The colour of a mark as it can be seen on the ground.
    fn seen(&self, color: Rgb, theme: &Theme) -> Rgb {
        seen(color, self.ground(theme))
    }

    /// What was played of a whole one is paler.
    fn played(&self, plan: Plan, theme: &Theme, renderer: &mut R) {
        let long = (plan.x(self.wave.at) - plan.bounds.x).clamp(0.0, plan.bounds.width);
        if self.wave.form == Form::Whole && long > 0.0 {
            let size = Size::new(long, plan.bounds.height);
            let mut frame = Frame::new(renderer, size);
            let color = Color::from(self.ground(theme)).scale_alpha(0.6);
            frame.fill_rectangle(At::ORIGIN, size, color);
            let painted = frame.into_geometry();
            let to = plan.bounds.position() - At::ORIGIN;
            renderer.with_translation(to, |renderer| renderer.draw_geometry(painted));
        }
    }

    /// The small triangles that hang down, or those that stand.
    fn pins(&self, plan: Plan, hanging: bool, theme: &Theme, renderer: &mut R) {
        let bounds = plan.bounds;
        let (wide, high) = PIN;
        let mut frame = Frame::new(renderer, bounds.size());
        let mut any = false;
        for pin in self.all_pins().filter(|pin| pin.above == hanging) {
            let x = plan.x(pin.at) - bounds.x;
            // Where its foot begins and ends in sight.
            let from = (x - wide / 2.0).max(0.0);
            let to = (x + wide / 2.0).min(bounds.width);
            if from >= to {
                continue;
            }
            let (foot, tip) = if hanging {
                (0.0, high)
            } else {
                (bounds.height, bounds.height - high)
            };
            let side = |at: f32| foot + (tip - foot) * (1.0 - (at - x).abs() / (wide / 2.0));
            let shape = Path::new(|path| {
                path.move_to(At::new(from, foot));
                path.line_to(At::new(from, side(from)));
                if from < x && x < to {
                    path.line_to(At::new(x, tip));
                }
                path.line_to(At::new(to, side(to)));
                path.line_to(At::new(to, foot));
                path.close();
            });
            frame.fill(&shape, Color::from(self.seen(pin.color, theme)));
            any = true;
        }
        if any {
            let painted = frame.into_geometry();
            let to = bounds.position() - At::ORIGIN;
            renderer.with_translation(to, |renderer| renderer.draw_geometry(painted));
        }
    }

    /// Whether one of these pins is where the square of a mark is.
    fn meets_spot(&self, plan: Plan, hanging: bool) -> bool {
        let meets = |pin: Pin| {
            let x = plan.x(pin.at);
            let mut marks = self.wave.marks.iter().map(|mark| plan.x(mark.at));
            marks.any(|mark| mark < x + PIN.0 / 2.0 && x - PIN.0 / 2.0 < mark + SPOT)
        };
        let is_side = self.wave.form == Form::Whole && self.wave.below != hanging;
        is_side
            && self
                .all_pins()
                .any(|pin| pin.above == hanging && meets(pin))
    }

    fn all_pins(&self) -> impl Iterator<Item = Pin> + '_ {
        let pin = self.wave.pin.map(|(at, color)| Pin {
            at,
            color,
            above: false,
        });
        self.wave.pins.iter().copied().chain(pin)
    }

    /// Everything over the sound but the words of the flags. A line that meets a pin ends there.
    fn front(&self, plan: Plan, colors: &Colors, theme: &Theme, renderer: &mut R) {
        let Rectangle {
            x: left,
            y: top,
            width,
            height,
        } = plan.bounds;
        let text = Color::from(ink(colors, self.wave.ground));
        let ground = Color::from(self.ground(theme));
        let pins: Vec<_> = { self.all_pins() }
            .map(|pin| (plan.x(pin.at), pin.above))
            .collect();
        let bottom = top + height;
        let mut fill = |x: f32, y: f32, width: f32, height: f32, color: Color| {
            // Those that hang down lie over the bars of the parts, and are painted after them.
            let (mut y, mut height) = (y, height);
            for (pin, above) in pins.iter().filter(|_| width <= LINE) {
                let far = (x + width / 2.0 - pin).abs() / (PIN.0 / 2.0);
                let high = (PIN.1 * (1.0 - far)).max(0.0);
                if *above && y < top + high {
                    height -= top + high - y;
                    y = top + high;
                } else if !above {
                    height = height.min(bottom - high - y);
                }
            }
            if height <= 0.0 {
                return;
            }
            let quad = renderer::Quad {
                bounds: Rectangle {
                    x,
                    y,
                    width,
                    height,
                },
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, color);
        };
        let own = |color: Option<Rgb>| color.map_or(text, |own| self.seen(own, theme).into());
        let (beats, cursor) = (own(self.wave.beats_color), own(self.wave.cursor_color));
        let at = plan.x(self.wave.at);
        if self.wave.form != Form::Whole {
            for (second, bar) in self.lines(plan) {
                let x = plan.x(second) - 0.5;
                if bar {
                    fill(x, top, 1.0, height, beats.scale_alpha(0.6));
                } else {
                    fill(x, top, 1.0, BEAT, beats);
                    fill(x, top + height - BEAT, 1.0, BEAT, beats);
                }
            }
        }
        if let Some(span) = self.wave.span {
            let color = match self.wave.span_color {
                Some(own) => self.seen(own, theme),
                None => self.seen(colors.accent_text(), theme),
            };
            let color = Color::from(color);
            for x in [plan.x(span.from), plan.x(span.to) - 2.0] {
                fill(x, top, 2.0, height, color);
            }
        }
        for part in &self.wave.parts {
            let (from, to) = (
                plan.x(part.from).max(left),
                plan.x(part.to).min(left + width),
            );
            // One point stays free between two of them.
            let long = to - from - 1.0;
            if long > 0.0 {
                let high = if part.held { 2.0 * PART } else { PART };
                fill(
                    from,
                    top,
                    long,
                    high,
                    Color::from(self.seen(part.color, theme)),
                );
            }
        }
        for mark in &self.wave.marks {
            let color = Color::from(self.seen(mark.color, theme));
            let x = plan.x(mark.at);
            fill(x, top, 2.0, height, color);
            if self.wave.form == Form::Whole {
                let y = if self.wave.below { height - SPOT } else { 0.0 };
                fill(x, top + y, SPOT, SPOT, color);
            }
        }
        if let Some(also) = self.wave.also {
            let x = plan.x(also);
            let (dash, gap) = DASH;
            let mut y = 0.0;
            while y < height {
                let long = dash.min(height - y);
                fill(x - 2.0, top + y, 4.0, long, ground);
                fill(x - 1.0, top + y, 2.0, long, text);
                y += dash + gap;
            }
        }
        // Its own ground on both sides, so it can be seen on every sound.
        fill(at - 2.0, top, 4.0, height, ground);
        fill(at - 1.0, top, 2.0, height, cursor);
    }
}

/// What is behind the sound.
fn ground_of(own: Option<Rgb>, theme: &Theme) -> Rgb {
    own.unwrap_or_else(|| Colors::of(theme).get(Role::Surface))
}

/// The colour of a mark as it can be seen on this ground.
fn seen(color: Rgb, ground: Rgb) -> Rgb {
    color.readable(&[ground], EDGE)
}

/// The colour of texts, as it can be seen on the ground of the program.
fn ink(colors: &Colors, ground: Option<Rgb>) -> Rgb {
    let text = colors.get(Role::Text);
    ground.map_or(text, |ground| seen(text, ground))
}

/// The colours of the peak, and of what is low, middle and high.
fn shades(
    colors: &Colors,
    own: Option<Rgb>,
    tint: Option<Rgb>,
    bands: Option<[Rgb; 3]>,
) -> [Rgb; 4] {
    let ground = own.unwrap_or(colors.get(Role::Surface));
    if let Some(bands) = bands {
        let [low, middle, high] = bands.map(|band| band.readable(&[ground], EDGE));
        return [ground.mix(low, 45), low, middle, high];
    }
    let (low, high) = (
        tint.unwrap_or(colors.get(Role::Accent))
            .readable(&[ground], EDGE),
        ink(colors, own),
    );
    [ground.mix(low, 45), low, low.mix(high, 50), high]
}

/// The colours of what is low, middle and high, each with as much weight as it is loud.
fn mixed([_, low, middle, high]: [Rgb; 4], [_, much @ ..]: Point) -> Rgb {
    let all: u32 = much.iter().map(|loud| u32::from(*loud)).sum();
    if all == 0 {
        return low;
    }
    // fixed-colour: it is mixed from the three that the theme or the program gives
    Rgb(std::array::from_fn(|part| {
        let parts = [low, middle, high].into_iter().zip(much);
        let sum: u32 = parts
            .map(|(color, loud)| u32::from(color.0[part]) * u32::from(loud))
            .sum();
        ((sum + all / 2) / all) as u8
    }))
}

/// One tile, from this column on. One shape for each colour instead of so many rectangles takes a
/// processor without a graphics card twice as long.
///
/// Nothing is painted outside of `sight`, in points of the tile.
fn paint<R: geometry::Renderer>(
    frame: &mut Frame<R>,
    peaks: &Peaks,
    from: f64,
    sight: std::ops::Range<f32>,
    seen: &Seen,
) {
    let middle = seen.height / 2.0;
    for column in 0..TILE as u32 {
        let left = (column as f32).max(sight.start);
        let wide = (column as f32 + 1.0).min(sight.end) - left;
        if wide <= 0.0 {
            continue;
        }
        let at = (from + f64::from(column)) * seen.column;
        let point = peaks.between(at, at + seen.column);
        let mut bands: [(u8, usize); 4] = std::array::from_fn(|band| (point[band], band));
        let mut own = seen.colors;
        if seen.plain || seen.mixed {
            bands = [(point[0], 1), (0, 0), (0, 0), (0, 0)];
        }
        if seen.mixed && !seen.plain {
            own[1] = mixed(seen.colors, point);
        }
        if let Some(curve) = &seen.curve {
            for (loud, _) in &mut bands {
                *loud = curve[usize::from(*loud)];
            }
        }
        // The longest behind, so that each one shows.
        bands.sort_by_key(|(loud, _)| Reverse(*loud));
        for (nth, (loud, band)) in bands.into_iter().enumerate() {
            let covered = bands.get(nth + 1).is_some_and(|(next, _)| *next == loud);
            if loud > 0 && !covered {
                let half = (f32::from(loud) / 255.0 * middle).max(0.5);
                let corner = At::new(left, middle - half);
                let color = Color::from(own[band]);
                frame.fill_rectangle(corner, Size::new(wide, 2.0 * half), color);
            }
        }
    }
}

impl<Message, R> Widget<Message, Theme, R> for Picture<'_, Message, R>
where
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<R>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<R> {
            tiles: RefCell::default(),
            held: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        let all = std::iter::once(&self.content).chain(&self.flags);
        all.map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let all: Vec<_> = std::iter::once(&self.content).chain(&self.flags).collect();
        tree.diff_children(&all);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, self.wave.height)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let (first, others) = tree.children.split_first_mut().expect("the place");
        let content = self.content.as_widget_mut();
        let place = content.layout(first, renderer, limits);
        let size = place.size();
        let loose = layout::Limits::new(Size::ZERO, size);
        let flags = self.flags.iter_mut().zip(others);
        let flags = flags.map(|(flag, tree)| flag.as_widget_mut().layout(tree, renderer, &loose));
        Node::with_children(size, std::iter::once(place).chain(flags).collect())
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let plan = self.plan(layout.bounds());
        let mut parts = layout.children();
        let place = parts.next().expect("the place");
        for (number, words) in parts.enumerate() {
            let flag = self.flag(plan, number, words.bounds().size());
            if let Some(shown) = flag.intersection(&plan.bounds) {
                operation.text(None, shown, &self.wave.marks[number].words);
            }
        }
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], place, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        let bounds = layout.bounds();
        let plan = self.plan(bounds);
        let place = layout.children().next().expect("the place");
        let (child, content) = (&mut tree.children[0], self.content.as_widget_mut());
        quietly(shell, |shell| {
            content.update(
                child, event, place, cursor, renderer, clipboard, shell, viewport,
            );
        });
        let used = shell.is_event_captured();
        let state = tree.state.downcast_mut::<State<R>>();
        if let Some(taken) = state.held {
            let other = taken.key != self.wave.key;
            match taken.by.next(event, cursor) {
                _ if other || !self.uses_hand() => {
                    state.held = None;
                    self.hold(taken, Hold::End, shell);
                }
                Next::Moved(at) => {
                    self.drag(plan, taken, at, shell);
                    state.held = Some(Taken { last: at, ..taken });
                    shell.capture_event();
                }
                Next::Gone => {
                    state.held = None;
                    self.hold(taken, Hold::End, shell);
                }
                Next::Other => {}
            }
            // Another hand may take the new one with this very event.
            if !other {
                return;
            }
        }
        if used {
            return;
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                let Some(at) = cursor.position_over(bounds) else {
                    return;
                };
                if let Some(on_mark) = &self.wave.on_mark
                    && let Some(number) = self.under(plan, layout, at)
                {
                    shell.publish(on_mark(number));
                    shell.capture_event();
                } else if self.uses_hand() {
                    let taken = Held::from(event, at).map(|by| Taken {
                        by,
                        last: at,
                        key: self.wave.key,
                    });
                    state.held = taken;
                    if self.wave.form == Form::Whole {
                        self.seek(plan.second(at.x), shell);
                    } else if let Some(taken) = taken {
                        self.hold(taken, Hold::Start, shell);
                    }
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if cursor.is_over(bounds) => {
                if let (Form::Running(view, _), Some(on_view)) =
                    (self.wave.form, &self.wave.on_view)
                {
                    let turns = match *delta {
                        mouse::ScrollDelta::Lines { y, .. } => y,
                        mouse::ScrollDelta::Pixels { y, .. } => y / 20.0,
                    };
                    let (least, most) = (*self.wave.views.start(), *self.wave.views.end());
                    let wanted = view * 2.0_f64.powf(-f64::from(turns) / TURNS);
                    let wanted = wanted.min(most).max(least);
                    if wanted != view && wanted.is_finite() {
                        shell.publish(on_view(wanted));
                    }
                    shell.capture_event();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                if let Some(second) = self.leads(key, *modifiers)
                    && has_focus(&mut self.content, &mut tree.children[0], place, renderer)
                {
                    self.seek(second, shell);
                    shell.capture_event();
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &R,
    ) -> mouse::Interaction {
        let held = tree.state.downcast_ref::<State<R>>().held.is_some();
        let running = self.wave.form != Form::Whole;
        if held && running {
            return mouse::Interaction::Grabbing;
        }
        let Some(at) = cursor.position_over(layout.bounds()) else {
            return mouse::Interaction::default();
        };
        let plan = self.plan(layout.bounds());
        if self.wave.on_mark.is_some() && self.under(plan, layout, at).is_some() {
            mouse::Interaction::Pointer
        } else if !self.uses_hand() {
            mouse::Interaction::default()
        } else if running {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::Pointer
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let Some(shown) = bounds.intersection(viewport) else {
            return;
        };
        let (colors, plan) = (Colors::of(theme), self.plan(bounds));
        let state = tree.state.downcast_ref::<State<R>>();
        let ground = renderer::Quad {
            bounds,
            ..renderer::Quad::default()
        };
        renderer.fill_quad(ground, Color::from(self.ground(theme)));
        if let Some(span) = self.wave.span.filter(|span| span.on) {
            let (from, to) = (plan.x(span.from), plan.x(span.to));
            let from = from.max(bounds.x);
            let part = Rectangle {
                x: from,
                width: (to.min(bounds.x + bounds.width) - from).max(0.0),
                ..bounds
            };
            let part = renderer::Quad {
                bounds: part,
                ..renderer::Quad::default()
            };
            let ground = self.ground(theme);
            let color = match (self.wave.span_color, self.wave.ground) {
                (None, None) => colors.get(Role::Selection),
                (own, _) => ground.mix(seen(own.unwrap_or(colors.get(Role::Accent)), ground), 25),
            };
            renderer.fill_quad(part, Color::from(color));
        }
        let shades = shades(&colors, self.wave.ground, self.wave.tint, self.wave.bands);
        self.sound(state, plan, shades, renderer);
        self.played(plan, theme, renderer);
        if !self.meets_spot(plan, false) {
            self.pins(plan, false, theme, renderer);
        }
        // They hang over the bars of the parts, which are no shapes, and need a turn of their own then, as
        // where the square of a mark is at their place.
        let has_bars = !self.wave.parts.is_empty() && self.all_pins().any(|pin| pin.above);
        let over = has_bars || self.meets_spot(plan, true);
        let over_low = self.meets_spot(plan, false);
        if !over {
            self.pins(plan, true, theme, renderer);
        }
        renderer.with_layer(shown, |renderer| {
            self.front(plan, &colors, theme, renderer);
        });
        if over || over_low {
            renderer.with_layer(shown, |renderer| {
                for hanging in [false, true] {
                    if if hanging { over } else { over_low } {
                        self.pins(plan, hanging, theme, renderer);
                    }
                }
            });
        }
        let mut parts = layout.children();
        let place = parts.next().expect("the place");
        if !self.flags.is_empty() {
            renderer.with_layer(shown, |renderer| {
                for (number, words) in parts.enumerate() {
                    let flag = self.flag(plan, number, words.bounds().size());
                    if flag.intersection(&bounds).is_none() {
                        continue;
                    }
                    let quad = renderer::Quad {
                        bounds: flag,
                        border: border::rounded(border::right(2.0)),
                        ..renderer::Quad::default()
                    };
                    let color = self.seen(self.wave.marks[number].color, theme);
                    renderer.fill_quad(quad, Color::from(color));
                    let to = flag.position() + Vector::new(PAD, 0.0) - words.position();
                    renderer.with_translation(to, |renderer| {
                        let (tree, flag) = (&tree.children[number + 1], &self.flags[number]);
                        flag.as_widget().draw(
                            tree,
                            renderer,
                            theme,
                            style,
                            words,
                            cursor,
                            &(*viewport - to),
                        );
                    });
                }
            });
        }
        let content = self.content.as_widget();
        content.draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            place,
            cursor,
            viewport,
        );
    }
}

impl<Message, R> Picture<'_, Message, R>
where
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    fn drag(&self, plan: Plan, taken: Taken, at: At, shell: &mut Shell<'_, Message>) {
        let last = taken.last;
        if at.x == last.x {
            return;
        }
        if self.wave.form == Form::Whole {
            self.seek(plan.second(at.x), shell);
        } else {
            // The sound goes along with the hand, so to the right comes what was before.
            let by = f64::from(last.x - at.x) * plan.column;
            self.hold(taken, Hold::By(by), shell);
        }
    }
}

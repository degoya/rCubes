//! A chart as iced sees it. What is painted stays in tiles that are counted from the first value, so a
//! running chart moves them and paints only the last one again.

use std::cell::RefCell;
use std::rc::Rc;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::layout::{Limits, Node};
use iced_core::text::Shaping;
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Border, Clipboard, Color, Event, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, mouse, renderer, text, touch,
};
use iced_widget::canvas::{Cache, Frame};
use iced_widget::container;
use iced_widget::graphics::geometry;

use super::paint::{Part, ROUND, Seen, THIN, color, ink, sign, swatch};
use super::scale::{Scale, each};
use super::{Chart, Form, Values};
use crate::access::{self, Info, Role};
use crate::float::paint::{Set, fill, width, write};
use crate::look::{self, ChartStyle, Focus};
use crate::text::Size as TextSize;
use crate::theme::{self, Colors, Rgb, space};

/// So many dots make a tile.
const TILE: f64 = 256.0;
/// So far apart the numbers beside a chart are at least.
const LINES: f32 = 44.0;
/// Between two words below the chart.
const APART: f32 = 16.0;
/// How far Page Up and Page Down go.
const PAGE: usize = 10;

/// What a legend shows before a name.
pub(super) struct Swatch {
    pub look: Rc<look::Chart>,
    pub form: Form,
    pub number: usize,
    pub color: Option<Rgb>,
    pub shown: bool,
}

impl Swatch {
    const SIZE: Size = Size::new(24.0, 14.0);
}

impl<Message, R> Widget<Message, Theme, R> for Swatch
where
    R: geometry::Renderer,
{
    fn size(&self) -> Size<Length> {
        let Size { width, height } = Self::SIZE;
        Size::new(Length::Fixed(width), Length::Fixed(height))
    }

    fn layout(&mut self, _: &mut Tree, _: &R, _: &Limits) -> Node {
        Node::new(Self::SIZE)
    }

    fn draw(
        &self,
        _: &Tree,
        renderer: &mut R,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let ground = self.look.paint.style(theme, ()).ground.into();
        let color = color(&self.look, theme, self.number, self.color).into();
        let mut frame = Frame::new(renderer, Self::SIZE);
        swatch(
            &mut frame,
            self.form,
            (self.number, color, ground),
            self.shown,
        );
        let painted = frame.into_geometry();
        let to = layout.position() - Point::ORIGIN;
        renderer.with_translation(to, |renderer| renderer.draw_geometry(painted));
    }
}

/// A painted part, how far the values went then, and whether more of them change nothing in it.
struct Tile<R: geometry::Renderer> {
    number: i64,
    end: usize,
    whole: bool,
    cache: Cache<R>,
}

type Tiles<R> = (Option<Seen>, Vec<Tile<R>>);

struct State<R: geometry::Renderer> {
    tiles: RefCell<Tiles<R>>,
    focused: bool,
    /// The value that the keys chose, and the one at the pointer.
    chosen: Option<usize>,
    over: Option<usize>,
}

impl<R: geometry::Renderer> Focusable for State<R> {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
        self.chosen = None;
    }
}

/// How values and points go together.
#[derive(Debug, Clone, Copy)]
struct Plan {
    /// Where the lines and bars are.
    plot: Rectangle,
    /// The room at each side of it, for lines and signs at its edge.
    pad: f32,
    scale: Scale,
    step: f64,
    off: f64,
    /// What is at the left edge, counted from the first value that ever came.
    start: f64,
    /// The numbers of the values in view.
    from: usize,
    to: usize,
}

impl Plan {
    fn x(self, number: usize) -> f32 {
        self.plot.x + (number as f64 * self.step + self.off - self.start) as f32
    }

    fn y(self, value: f64) -> f32 {
        self.plot.y + self.plot.height * self.scale.below(value)
    }

    /// The value next to a place.
    fn number(self, x: f32) -> Option<usize> {
        let last = self.to.checked_sub(1).filter(|last| *last >= self.from)?;
        let at = (f64::from(x - self.plot.x) + self.start - self.off) / self.step;
        Some((at.round().max(0.0) as usize).clamp(self.from, last))
    }
}

pub(super) struct Plot<'a, Message> {
    chart: Chart<'a, Message>,
}

impl<'a, Message> Plot<'a, Message> {
    pub fn new(chart: Chart<'a, Message>) -> Self {
        Self { chart }
    }

    fn set<R: text::Renderer<Font = Font>>(&self, renderer: &R) -> Set<Font> {
        let usual = || TextSize::Note.of(renderer.default_size());
        (
            self.chart.look.text.unwrap_or_else(usual),
            self.chart
                .look
                .font
                .unwrap_or_else(|| renderer.default_font()),
            Shaping::Advanced,
        )
    }

    fn shown(&self) -> impl Iterator<Item = &Values> {
        let shown = self.chart.series.iter().filter(|series| series.shown);
        shown.map(|series| series.values)
    }

    /// The numbers of the values in view.
    fn view(&self) -> (usize, usize) {
        // Those that are not shown count, too, or the others would move.
        let all = || self.chart.series.iter().map(|series| series.values);
        let end = all().map(Values::end).max().unwrap_or(0);
        let first = all().map(Values::first).min().unwrap_or(0);
        let from = self.chart.last.map_or(0, |last| end.saturating_sub(last));
        (first.max(from), end)
    }

    /// The least and the greatest of what is shown in view.
    fn ends(&self) -> Option<(f64, f64)> {
        let (from, to) = self.view();
        if self.chart.form == Form::Stacked {
            let sums = (from..to).filter_map(|number| {
                let mut values = self
                    .shown()
                    .filter_map(|values| values.get(number))
                    .peekable();
                values.peek()?;
                Some(values.fold((0.0, 0.0), |(low, high): (f64, f64), value| {
                    (low + value.min(0.0), high + value.max(0.0))
                }))
            });
            return sums.reduce(|one, two| (one.0.min(two.0), one.1.max(two.1)));
        }
        let ends = self.shown().filter_map(|values| values.ends(from, to));
        ends.reduce(|one, two| (one.0.min(two.0), one.1.max(two.1)))
    }

    fn scale(&self, height: f32) -> Scale {
        let count = (height / LINES).floor().max(1.0) as usize;
        if let Some((low, high)) = self.chart.range {
            return Scale::exact(low, high, count);
        }
        let (mut low, mut high) = self.ends().unwrap_or((0.0, 1.0));
        if self.chart.form != Form::Lines {
            (low, high) = (low.min(0.0), high.max(0.0));
        }
        if self.chart.bare {
            Scale::exact(low, high, count)
        } else {
            Scale::round(low, high, count)
        }
    }

    fn words(&self, scale: Scale, value: f64) -> String {
        let words = self.chart.words.as_ref();
        words.map_or_else(|| scale.words(value), |words| words(value))
    }

    /// A value in the card, exactly and not as round as beside the chart.
    fn value(&self, value: f64) -> String {
        let words = self.chart.words.as_ref();
        words.map_or_else(
            || format!("{}", (value * 1e6).round() / 1e6),
            |words| words(value),
        )
    }

    fn name(&self, number: usize) -> String {
        let names = self.chart.names.as_ref();
        names.map_or_else(|| (number + 1).to_string(), |names| names(number))
    }

    fn plan<R: text::Renderer<Font = Font>>(&self, bounds: Rectangle, renderer: &R) -> Plan {
        let set = self.set(renderer);
        let pad = if self.chart.bare { THIN } else { ROUND };
        let line = f32::from(set.0) * 1.3;
        let (above, below) = if self.chart.bare {
            (0.0, 0.0)
        } else {
            (line / 2.0, line + space::TINY)
        };
        // The signs at the ends need some room, too.
        let height = (bounds.height - above - below - 2.0 * pad).max(1.0);
        let scale = self.scale(height);
        let left = if self.chart.bare {
            0.0
        } else {
            let words = scale.numbers().map(|number| self.words(scale, number));
            let wide = words
                .map(|words| width::<R>(&words, set))
                .fold(0.0, f32::max);
            (wide.ceil() + space::SMALL).min(bounds.width / 2.0)
        };
        let plot = Rectangle {
            x: bounds.x + left + pad,
            y: bounds.y + above + pad,
            width: (bounds.width - left - 2.0 * pad).max(1.0),
            height,
        };
        let (from, to) = self.view();
        let count = self.chart.last.unwrap_or(to - from).max(1) as f64;
        let wide = f64::from(plot.width);
        let (step, off) = if self.chart.form.has_bars() {
            (wide / count, wide / count / 2.0)
        } else if count < 2.0 {
            (wide, wide / 2.0)
        } else {
            (wide / (count - 1.0), 0.0)
        };
        // The last one is at the right edge, also while there are too few to fill the whole width.
        let first = if self.chart.last.is_some() {
            to as f64 - count
        } else {
            from as f64
        };
        Plan {
            plot,
            pad,
            scale,
            step,
            off,
            // Whole dots, or there would be thin gaps between two tiles.
            start: (first * step).round(),
            from,
            to,
        }
    }

    fn takes_keys(&self) -> bool {
        !self.chart.bare && !matches!(self.chart.look.focus, Focus::Program)
    }

    /// Where a key leads.
    fn leads(&self, key: &Key, now: Option<usize>) -> Option<Option<usize>> {
        let (from, to) = self.view();
        let last = to.checked_sub(1).filter(|last| *last >= from)?;
        let now = now.map(|now| now.clamp(from, last));
        let by = |by: usize, back: bool| match now {
            Some(now) if back => now.saturating_sub(by).max(from),
            Some(now) => now.saturating_add(by).min(last),
            None if back => last,
            None => from,
        };
        Some(match key {
            Key::Named(Named::ArrowRight) => Some(by(1, false)),
            Key::Named(Named::ArrowLeft) => Some(by(1, true)),
            Key::Named(Named::PageDown) => Some(by(PAGE, false)),
            Key::Named(Named::PageUp) => Some(by(PAGE, true)),
            Key::Named(Named::Home) => Some(from),
            Key::Named(Named::End) => Some(last),
            Key::Named(Named::Escape) if now.is_some() => None,
            _ => return None,
        })
    }

    fn info(&self, chosen: Option<usize>) -> Info {
        let mut info = Info::new(Role::Image, self.chart.label.clone());
        let (from, to) = self.view();
        let ends = self.ends();
        let range = ends.map(|(low, high)| format!("{} – {}", self.value(low), self.value(high)));
        let shown = self.chart.series.iter().filter(|series| series.shown);
        let names = shown.map(|series| series.name.clone());
        let about: Vec<_> = names
            .chain(range)
            .filter(|words| !words.is_empty())
            .collect();
        info.description = (!about.is_empty()).then(|| about.join(", "));
        // The newest one says most while none is chosen.
        let number = chosen.or(to.checked_sub(1).filter(|last| *last >= from));
        info.state.value = number.map(|number| {
            let values = self.at(number).map(|(at, value)| {
                let value = value.map_or_else(|| "–".to_owned(), |value| self.value(value));
                if self.chart.series.len() < 2 {
                    value
                } else {
                    format!("{} {value}", self.chart.series[at].name)
                }
            });
            let values: Vec<_> = values.collect();
            format!("{}: {}", self.name(number), values.join(", "))
        });
        info
    }

    /// What the series that show have there.
    fn at(&self, number: usize) -> impl Iterator<Item = (usize, Option<f64>)> {
        let shown = self.chart.series.iter().enumerate();
        let shown = shown.filter(|(_, series)| series.shown);
        shown.map(move |(at, series)| (at, series.values.get(number)))
    }
}

impl<Message> Plot<'_, Message> {
    fn color(&self, theme: &Theme, number: usize) -> Color {
        color(
            &self.chart.look,
            theme,
            number,
            self.chart.series[number].color,
        )
        .into()
    }

    /// The tiles in view. Only those that are new or got new values are painted.
    fn tiles<R>(&self, state: &State<R>, plan: Plan, theme: &Theme, renderer: &mut R)
    where
        R: geometry::Renderer,
    {
        let height = plan.plot.height + 2.0 * plan.pad;
        let series = self.chart.series.iter().enumerate();
        let series = series.map(|(number, series)| {
            let color = series.shown.then(|| self.color(theme, number));
            (series.values.stamp(), color)
        });
        let now = Seen {
            series: series.collect(),
            ground: self.chart.look.paint.style(theme, ()).ground.into(),
            form: self.chart.form,
            scale: plan.scale,
            step: plan.step,
            off: plan.off,
            height,
            pad: plan.pad,
            bare: self.chart.bare,
        };
        let (seen, tiles) = &mut *state.tiles.borrow_mut();
        if seen.as_ref() != Some(&now) {
            tiles.clear();
        }
        let now = &*seen.insert(now);
        let of = |x: f64| (x / TILE).floor() as i64;
        let wide = f64::from(plan.plot.width + plan.pad);
        let (first, last) = (of(plan.start - f64::from(plan.pad)), of(plan.start + wide));
        tiles.retain(|tile| (first..=last).contains(&tile.number));
        let values: Vec<_> = self
            .chart
            .series
            .iter()
            .map(|series| series.values)
            .collect();
        let least = values.iter().map(|values| values.end()).min().unwrap_or(0);
        // A value has a line to the next one and a sign round it.
        let done = least as f64 * plan.step - plan.step + plan.off - f64::from(2.0 * ROUND);
        for number in first..=last {
            let from = number as f64 * TILE;
            let whole = from + TILE < done;
            let ends = values.iter().map(|values| values.end()).sum();
            let at = tiles.iter().position(|tile| tile.number == number);
            let at = at.unwrap_or_else(|| {
                tiles.push(Tile {
                    number,
                    end: ends,
                    whole,
                    cache: Cache::new(),
                });
                tiles.len() - 1
            });
            let tile = &mut tiles[at];
            if !tile.whole && tile.end != ends {
                tile.cache.clear();
                (tile.end, tile.whole) = (ends, whole);
            }
            let size = Size::new(TILE as f32, height);
            let painted = tile.cache.draw(renderer, size, |frame| {
                #[cfg(test)]
                super::tests::PAINTED.with(|painted| painted.set(painted.get() + 1));
                let part = Part {
                    frame,
                    seen: now,
                    values: &values,
                    from,
                };
                part.paint();
            });
            let x = plan.plot.x + (from - plan.start) as f32;
            let to = Vector::new(x, plan.plot.y - plan.pad);
            renderer.with_translation(to, |renderer| renderer.draw_geometry(painted));
        }
    }

    /// The numbers beside the chart with their lines, and the words below it.
    fn axes<R>(&self, plan: Plan, style: &ChartStyle, bounds: Rectangle, renderer: &mut R)
    where
        R: text::Renderer<Font = Font>,
    {
        let set = self.set(renderer);
        let plot = plan.plot;
        let level = |y: f32| Rectangle {
            x: plot.x - ROUND,
            y: y.round(),
            width: plot.width + 2.0 * ROUND,
            height: 1.0,
        };
        for number in plan.scale.numbers() {
            let y = plan.y(number);
            let color = if number == 0.0 {
                style.line
            } else {
                style.grid
            };
            fill(renderer, level(y), 0.0, color);
            let words = self.words(plan.scale, number);
            let wide = width::<R>(&words, set);
            let x = (plot.x - ROUND - space::SMALL - wide).max(bounds.x);
            write(
                renderer,
                words,
                set,
                (Point::new(x, y), style.words),
                bounds,
            );
        }
        let wide = |each: usize| {
            let numbers = (plan.from.div_ceil(each)..).map(|at| at * each);
            let numbers = numbers.take_while(|number| *number < plan.to).take(40);
            let words = numbers.map(|number| width::<R>(&self.name(number), set));
            words.fold(0.0, f32::max) + APART
        };
        let each = each(plan.step, plan.to - plan.from, wide);
        let y = bounds.y + bounds.height - f32::from(set.0) * 0.65;
        let mut number = plan.from.div_ceil(each) * each;
        let mut free = bounds.x;
        while number < plan.to {
            let words = self.name(number);
            let wide = width::<R>(&words, set);
            // The first and the last one stay inside.
            let most = (bounds.x + bounds.width - wide).max(bounds.x);
            let x = (plan.x(number) - wide / 2.0).clamp(bounds.x, most);
            // It may have moved over the one before it.
            if x >= free {
                let at = (Point::new(x, y), style.words);
                write(renderer, words, set, at, bounds);
                free = x + wide + APART / 2.0;
            }
            number += each;
        }
    }

    /// The line at a value, the signs there and the card with what they are.
    fn card<R>(
        &self,
        number: usize,
        plan: Plan,
        (style, theme): (&ChartStyle, &Theme),
        bounds: Rectangle,
        renderer: &mut R,
    ) where
        R: text::Renderer<Font = Font> + geometry::Renderer,
    {
        let set = self.set(renderer);
        let x = plan.x(number);
        let upright = Rectangle {
            x: x.round(),
            y: plan.plot.y - ROUND,
            width: 1.0,
            height: plan.plot.height + 2.0 * ROUND,
        };
        fill(renderer, upright, 0.0, style.line);
        let is_line = !self.chart.form.has_bars();
        let values: Vec<_> = self.at(number).collect();
        if is_line {
            let mut frame = Frame::new(renderer, bounds.size());
            for (at, value) in &values {
                if let Some(value) = value {
                    let to = Point::new(x - bounds.x, plan.y(*value) - bounds.y);
                    sign(
                        &mut frame,
                        to,
                        *at,
                        self.color(theme, *at),
                        style.ground.into(),
                    );
                }
            }
            let painted = frame.into_geometry();
            let to = bounds.position() - Point::ORIGIN;
            renderer.with_translation(to, |renderer| renderer.draw_geometry(painted));
        }
        let line = f32::from(set.0) * 1.5;
        let several = self.chart.series.len() > 1;
        let rows: Vec<_> = values
            .iter()
            .map(|(at, value)| {
                let value = value.map_or_else(|| "–".to_owned(), |value| self.value(value));
                let name = &self.chart.series[*at].name;
                (*at, value, if several { name.as_str() } else { "" })
            })
            .collect();
        let head = self.name(number);
        let before = if several {
            Swatch::SIZE.width + space::SMALL
        } else {
            0.0
        };
        let column = |words: &str| width::<R>(words, set);
        let names = rows
            .iter()
            .map(|(_, _, name)| column(name))
            .fold(0.0, f32::max);
        let numbers = rows
            .iter()
            .map(|(_, value, _)| column(value))
            .fold(0.0, f32::max);
        let between = if several { space::MEDIUM } else { 0.0 };
        let wide = (before + names + between + numbers).max(column(&head));
        let size = Size::new(
            wide.ceil() + 2.0 * space::SMALL,
            line * (rows.len() + 1) as f32 + 2.0 * space::TINY,
        );
        // Beside the line, where there is room.
        let right = x + space::MEDIUM;
        let left = if right + size.width <= bounds.x + bounds.width {
            right
        } else {
            (x - space::MEDIUM - size.width).max(bounds.x)
        };
        let card = Rectangle::new(Point::new(left, plan.plot.y), size);
        let words = ink(theme, &style.card);
        let clip = card.expand(24.0);
        renderer.with_layer(clip, |renderer| {
            container::draw_background(renderer, &style.card, card);
            let mut at = Point::new(card.x + space::SMALL, card.y + space::TINY + line / 2.0);
            write(renderer, head, set, (at, words), card);
            for (number, value, name) in rows {
                at.y += line;
                if several {
                    let look = (number, self.color(theme, number), style.ground.into());
                    let mut frame = Frame::new(renderer, Swatch::SIZE);
                    swatch(&mut frame, self.chart.form, look, true);
                    let painted = frame.into_geometry();
                    let to = Vector::new(at.x, at.y - Swatch::SIZE.height / 2.0);
                    renderer.with_translation(to, |renderer| renderer.draw_geometry(painted));
                    let to = Point::new(at.x + before, at.y);
                    write(renderer, name.to_owned(), set, (to, words), card);
                }
                let wide = column(&value);
                let end = if several {
                    card.x + size.width - space::SMALL - wide
                } else {
                    at.x
                };
                write(renderer, value, set, (Point::new(end, at.y), words), card);
            }
        });
    }
}

impl<Message, R> Widget<Message, Theme, R> for Plot<'_, Message>
where
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<R>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<R> {
            tiles: RefCell::default(),
            focused: false,
            chosen: None,
            over: None,
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State<R>>();
        state.focused &= self.takes_keys();
        let (from, to) = self.view();
        // Values that ran out of view take the choice along.
        let is_there = |number: &usize| (from..to).contains(number);
        state.chosen = state.chosen.filter(is_there);
        state.over = state.over.filter(is_there);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, self.chart.height)
    }

    fn layout(&mut self, _: &mut Tree, _: &R, limits: &Limits) -> Node {
        Node::new(limits.resolve(Length::Fill, self.chart.height, Size::ZERO))
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &R,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State<R>>();
        let bounds = layout.bounds();
        if self.takes_keys() {
            crate::focus::no_text(operation, None, bounds, state);
        }
        let info = self.info(state.chosen);
        access::report(operation, None, bounds, &info, state.focused);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        if self.chart.bare {
            return;
        }
        let state = tree.state.downcast_mut::<State<R>>();
        let bounds = layout.bounds();
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft)
            | Event::Touch(touch::Event::FingerPressed { .. } | touch::Event::FingerMoved { .. }) =>
            {
                let at = cursor
                    .position_over(bounds)
                    .filter(|at| viewport.contains(*at));
                let over = at.and_then(|at| self.plan(bounds, renderer).number(at.x));
                if state.over != over {
                    state.over = over;
                    shell.request_redraw();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if state.focused && modifiers.is_empty() && !shell.is_event_captured() =>
            {
                if let Some(to) = self.leads(key, state.chosen) {
                    state.chosen = to;
                    // The keys say now what is looked at, until the pointer moves again.
                    state.over = None;
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let Some(shown) = bounds.intersection(viewport) else {
            return;
        };
        let state = tree.state.downcast_ref::<State<R>>();
        let style = self.chart.look.paint.style(theme, ());
        let plan = self.plan(bounds, renderer);
        if !self.chart.bare {
            renderer.with_layer(shown, |renderer| self.axes(plan, &style, bounds, renderer));
        }
        let plot = plan.plot.expand(plan.pad);
        if let Some(plot) = plot.intersection(&shown) {
            renderer.with_layer(plot, |renderer| self.tiles(state, plan, theme, renderer));
        }
        if let Some(number) = state.over.or(state.chosen) {
            renderer.with_layer(shown, |renderer| {
                self.card(number, plan, (&style, theme), bounds, renderer);
            });
        }
        if let Focus::Ring(ring) = self.chart.look.focus
            && state.focused
        {
            let text = || Colors::of(theme).get(theme::Role::Text).into();
            let quad = renderer::Quad {
                bounds: bounds.expand(ring.gap + ring.width),
                border: Border {
                    color: ring.color.map_or_else(text, |color| color(theme)),
                    width: ring.width,
                    radius: ring.radius.into(),
                },
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, Color::TRANSPARENT);
        }
    }
}

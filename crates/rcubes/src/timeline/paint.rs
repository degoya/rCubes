//! How a timeline looks.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::Hash;

use iced_core::alignment::{Horizontal, Vertical};
use iced_core::border::Radius;
use iced_core::text::{self, Paragraph as _};
use iced_core::{Color, Font, Pixels, Point, Rectangle, Size, Theme, font};
use iced_widget::canvas::{Frame, Path, Stroke, Text};
use iced_widget::graphics::geometry;

use super::change::Laid;
use super::hand::{Hand, Hold};
use super::ruler::Mark;
use super::widget::Board;
use super::{Deed, Part, Plan, Sign, Switch};
use crate::icon::Glyph;
use crate::look::{Focus, TimelineStyle};
use crate::text::{Cut, shorten};
use crate::theme::{self, Rgb};

const ROUND: f32 = 5.0;
/// Narrower blocks have no corners that could be seen. Many of them are painted faster like this.
const TINY: f32 = 4.0;
/// The names of blocks need this much room.
const NAMED: f32 = 26.0;

/// What everything that is painted needs.
pub(super) struct Brush<'b> {
    pub theme: &'b Theme,
    pub plan: &'b Plan,
    pub style: TimelineStyle,
    /// The usual font and the bold one.
    pub fonts: [Font; 2],
    /// How large a name is.
    pub size: f32,
}

fn mix(a: Color, b: Color, share: f32) -> Color {
    let part = |a: f32, b: f32| a + (b - a) * share;
    // fixed-colour: made of two of the look
    Color::from_rgb(part(a.r, b.r), part(a.g, b.g), part(a.b, b.b))
}

fn rgb(color: Color) -> Rgb {
    let [red, green, blue, _] = color.into_rgba8();
    // fixed-colour: the same one, to reckon with
    Rgb([red, green, blue])
}

/// The fonts of a program that says nothing else about them.
pub(super) fn fonts(usual: Font) -> [Font; 2] {
    let bold = Font {
        weight: font::Weight::Bold,
        ..usual
    };
    [usual, bold]
}

fn block<R: geometry::Renderer>(frame: &mut Frame<R>, place: Rectangle, color: Color) {
    if place.width < TINY {
        return frame.fill_rectangle(place.position(), place.size(), color);
    }
    let radius = Radius::new(ROUND.min(place.width / 2.0));
    let path = Path::rounded_rectangle(place.position(), place.size(), radius);
    frame.fill(&path, color);
}

fn border<R: geometry::Renderer>(frame: &mut Frame<R>, place: Rectangle, color: Color, width: f32) {
    if place.width < TINY {
        return;
    }
    let place = place.shrink(width / 2.0);
    let radius = Radius::new(ROUND.min(place.width / 2.0));
    let path = Path::rounded_rectangle(place.position(), place.size(), radius);
    let stroke = Stroke::default().with_width(width).with_color(color);
    frame.stroke(&path, stroke);
}

impl Brush<'_> {
    fn written(&self, content: impl Into<String>, position: Point, color: Color) -> Text {
        Text {
            content: content.into(),
            position,
            color,
            size: Pixels(self.size),
            font: self.fonts[0],
            align_y: Vertical::Center,
            ..Text::default()
        }
    }

    fn sign(&self, icon: Glyph, at: Point, size: f32, color: Color) -> Text {
        Text {
            font: icon.font,
            size: Pixels(size),
            ..self.written(icon.code, at, color)
        }
    }

    /// The colour of a block that is seen on a track.
    fn seen(&self, color: Color) -> Color {
        if self.style.readable {
            let grounds = [self.style.track, self.style.ground].map(rgb);
            rgb(color).readable(&grounds, theme::EDGE).into()
        } else {
            color
        }
    }
}

/// Which part of the timeline a layer shows. Nothing of it is seen outside of that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Layer {
    Rows,
    Ground,
    Blocks,
    Labels,
    Heads,
    Marks,
}

impl Layer {
    /// From below to above. A layer paints its texts over its pictures, so there are several.
    pub const ALL: [Self; 6] = [
        Self::Rows,
        Self::Ground,
        Self::Blocks,
        Self::Labels,
        Self::Heads,
        Self::Marks,
    ];

    pub fn area(self, plan: &Plan) -> Rectangle {
        let field = plan.field();
        match self {
            Self::Rows | Self::Blocks | Self::Labels => field,
            Self::Heads => Rectangle {
                x: 0.0,
                width: plan.names,
                ..field
            },
            Self::Ground | Self::Marks => Rectangle::with_size(plan.size),
        }
    }
}

impl<T, B, Message, R> Board<'_, T, B, Message, R>
where
    T: Clone + Eq + Hash + 'static,
    B: Clone + Eq + Hash + 'static,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    pub(super) fn paint(
        &self,
        layer: Layer,
        frame: &mut Frame<R>,
        brush: &Brush<'_>,
        hand: &Hand<T, B, R>,
        marks: &[Mark],
    ) {
        match layer {
            Layer::Rows => {
                for row in brush.plan.rows() {
                    frame.fill_rectangle(row.position(), row.size(), brush.style.track);
                }
            }
            Layer::Ground => self.ground(frame, brush),
            Layer::Blocks => self.bodies(frame, brush, hand),
            Layer::Labels => self.labels(frame, brush, hand),
            Layer::Heads => self.heads(frame, brush),
            Layer::Marks => {
                self.ruler(frame, brush, marks);
                self.around(frame, brush, hand);
            }
        }
    }

    fn own(&self, part: Part<'_, B>, frame: &mut Frame<R>, brush: &Brush<'_>) {
        if let Some((_, paint)) = &self.own.paint {
            paint(part, frame, brush.theme, brush.plan);
        }
    }

    fn ground(&self, frame: &mut Frame<R>, brush: &Brush<'_>) {
        let (plan, style) = (brush.plan, brush.style);
        let foot = plan.foot();
        if foot.height > 0.0 {
            frame.fill_rectangle(foot.position(), foot.size(), style.track);
        }
        self.own(Part::Ground, frame, brush);
        if let Some(end) = self.own.end {
            let end = plan.x(end).max(plan.names);
            if end < plan.size.width {
                let rest = Size::new(plan.size.width - end, plan.size.height - plan.ruler);
                let pale = style.ground.scale_alpha(0.55);
                frame.fill_rectangle(Point::new(end, plan.ruler), rest, pale);
            }
        }
    }

    /// The blocks in sight with their places.
    fn in_sight(&self, hand: &Hand<T, B, R>, plan: &Plan) -> Vec<(Laid, Rectangle)> {
        let (view, field) = (plan.view, plan.field());
        let rows: Vec<_> = plan.rows().collect();
        let laid = self.laid(hand).into_iter();
        let seen = laid.filter(|one| one.to > view.from && one.from < view.from + view.span);
        let placed = seen.map(|one| (one, plan.block(rows[one.row], one.from, one.to)));
        placed
            .filter(|(_, place)| {
                place.y < field.y + field.height && place.y + place.height > field.y
            })
            .collect()
    }

    fn color(&self, one: &Laid, brush: &Brush<'_>) -> Color {
        let own = self.own.blocks[one.block].color;
        let own = own.or(self.own.tracks[one.row].color);
        brush.seen(own.unwrap_or(brush.style.block))
    }

    fn is_chosen(&self, one: &Laid, hand: &Hand<T, B, R>) -> bool {
        let is_held = hand.change().is_some_and(|change| {
            change.deed == Deed::Move && change.blocks.iter().any(|placed| placed.copy)
        });
        // Copies are what the hand holds then, and not what they are made of.
        let key = &self.own.blocks[one.block].key;
        hand.chosen.contains(key) && one.copy == is_held || one.copy
    }

    /// The ground of a block.
    fn body(&self, one: &Laid, brush: &Brush<'_>, hand: &Hand<T, B, R>) -> Color {
        let [quiet, usual, chosen] = brush.style.shares;
        let share = match self.is_chosen(one, hand) {
            _ if self.own.tracks[one.row].quiet => quiet,
            true => chosen,
            false => usual,
        };
        mix(brush.style.ground, self.color(one, brush), share)
    }

    /// Bodies and pictures of the blocks.
    fn bodies(&self, frame: &mut Frame<R>, brush: &Brush<'_>, hand: &Hand<T, B, R>) {
        let style = brush.style;
        for (one, place) in self.in_sight(hand, brush.plan) {
            let own = &self.own.blocks[one.block];
            block(frame, place, self.body(&one, brush, hand));
            self.own(Part::Block(&own.key, place), frame, brush);
            if own.tied {
                let line = Point::new(place.x + 3.0, place.y + place.height - 4.0);
                let wide = Size::new((place.width - 6.0).max(0.0), 2.0);
                frame.fill_rectangle(line, wide, style.text.scale_alpha(0.8));
            }
            if self.own.tracks[one.row].quiet {
                block(frame, place, style.ground.scale_alpha(0.65));
            }
        }
    }

    /// The edges and names of the blocks.
    fn labels(&self, frame: &mut Frame<R>, brush: &Brush<'_>, hand: &Hand<T, B, R>) {
        let ink = brush.style.text;
        let seen = self.in_sight(hand, brush.plan);
        for (one, place) in &seen {
            let color = self.color(one, brush);
            let quiet = self.own.tracks[one.row].quiet;
            let color = if quiet && !brush.style.readable {
                color.scale_alpha(0.45)
            } else {
                color
            };
            let key = &self.own.blocks[one.block].key;
            self.own(Part::Edge(key, *place), frame, brush);
            if !self.is_chosen(one, hand) {
                border(frame, *place, color, 1.0);
                continue;
            }
            border(frame, *place, ink, 2.0);
            if place.width > 26.0 {
                // The ends can be held here.
                for x in [place.x + 4.0, place.x + place.width - 7.0] {
                    let tall = (place.height * 0.45).min(16.0);
                    let at = Point::new(x, place.center_y() - tall / 2.0);
                    let path = Path::rounded_rectangle(at, Size::new(3.0, tall), 1.5.into());
                    frame.fill(&path, ink);
                }
            }
        }
        for (one, place) in &seen {
            self.label(frame, brush, hand, one, *place);
        }
    }

    fn label(
        &self,
        frame: &mut Frame<R>,
        brush: &Brush<'_>,
        hand: &Hand<T, B, R>,
        one: &Laid,
        place: Rectangle,
    ) {
        let (plan, style, own) = (brush.plan, brush.style, &self.own.blocks[one.block]);
        // The name stays in sight while its block begins further left.
        let left = place.x.max(plan.names);
        let right = (place.x + place.width).min(plan.size.width);
        let room = right - left - 14.0;
        if room < NAMED || own.name.is_empty() {
            return;
        }
        let quiet = self.own.tracks[one.row].quiet;
        let bold = brush.fonts[1];
        let name = cut::<R>(&own.name, bold, brush.size, room);
        let y = if own.pictured {
            let y = place.y + place.height - brush.size + 1.0;
            let wide = width::<R>(&name, bold, brush.size) + 8.0;
            let high = brush.size + 4.0;
            let at = Point::new(left + 5.0, y - high / 2.0);
            let path = Path::rounded_rectangle(at, Size::new(wide, high), 3.0.into());
            frame.fill(&path, style.over[1].scale_alpha(0.62));
            y
        } else {
            place.center_y()
        };
        let ink = match (own.pictured, quiet) {
            (true, true) => style.over[0].scale_alpha(style.quiet[1].a),
            (true, false) => style.over[0],
            (false, true) => style.quiet[1],
            (false, false) if style.readable => {
                let ground = rgb(self.body(one, brush, hand));
                rgb(style.text).readable(&[ground], theme::TEXT).into()
            }
            (false, false) => style.text,
        };
        let text = brush.written(name, Point::new(left + 9.0, y), ink);
        frame.fill_text(Text { font: bold, ..text });
    }

    fn ruler(&self, frame: &mut Frame<R>, brush: &Brush<'_>, marks: &[Mark]) {
        let (plan, style) = (brush.plan, brush.style);
        for mark in marks {
            let x = plan.x(mark.at).round();
            let (tall, color) = match mark.name {
                Some(_) => (9.0, style.marks[0]),
                None => (4.0, style.marks[1]),
            };
            let at = Point::new(x, plan.ruler - tall);
            frame.fill_rectangle(at, Size::new(1.0, tall), color);
            if let Some(name) = &mark.name
                && x < plan.size.width - 30.0
            {
                let at = Point::new(x + 4.0, self.own.look.strip + 9.0);
                frame.fill_text(brush.written(name, at, style.ruler));
            }
        }
    }

    /// The bar beside the tracks, the button above the names, and the name of the part below.
    fn around(&self, frame: &mut Frame<R>, brush: &Brush<'_>, hand: &Hand<T, B, R>) {
        let (plan, ink) = (brush.plan, brush.style.text);
        let wide = plan.is_wide();
        if let Some(bar) = plan.bar() {
            let held = hand.drag.as_ref().map(|drag| &drag.hold);
            let held = matches!(held, Some(Hold::Bar(_)));
            let ink = ink.scale_alpha(if held { 0.7 } else { 0.4 });
            block(frame, bar.shrink([0.0, 2.0]), ink);
        }
        if let Some((icon, name)) = &self.own.corner {
            let y = plan.ruler / 2.0;
            let x = if wide { 12.0 } else { plan.names / 2.0 };
            let sign = brush.sign(*icon, Point::new(x, y), 18.0, ink);
            frame.fill_text(Text {
                align_x: Horizontal::Center.into(),
                ..sign
            });
            if wide {
                let name = cut::<R>(name, brush.fonts[0], brush.size, plan.names - 30.0);
                frame.fill_text(brush.written(name, Point::new(26.0, y), ink));
            }
        }
        if let Some(foot) = self.own.foot.as_ref().filter(|_| wide) {
            let y = plan.foot().center_y();
            if let Some(icon) = foot.icon {
                frame.fill_text(brush.sign(icon, Point::new(8.0, y), 16.0, ink));
            }
            let x = if foot.icon.is_some() { 28.0 } else { 8.0 };
            let name = cut::<R>(&foot.name, brush.fonts[0], brush.size, plan.names - x - 4.0);
            frame.fill_text(brush.written(name, Point::new(x, y), ink));
        }
    }

    /// The names of the tracks with their colours and switches.
    fn heads(&self, frame: &mut Frame<R>, brush: &Brush<'_>) {
        let field = brush.plan.field();
        for (at, row) in brush.plan.rows().enumerate() {
            if row.y < field.y + field.height && row.y + row.height > field.y {
                self.head(frame, brush, at, row);
            }
        }
    }

    fn head(&self, frame: &mut Frame<R>, brush: &Brush<'_>, at: usize, row: Rectangle) {
        let (plan, style, track) = (brush.plan, brush.style, &self.own.tracks[at]);
        let (y, wide) = (row.center_y(), plan.is_wide());
        let own = brush.seen(track.color.unwrap_or(style.block));
        let place = Rectangle::new(
            Point::new(0.0, row.y),
            Size::new(plan.names - 2.0, row.height),
        );
        let ground = mix(style.ground, own, 0.35);
        if track.chosen {
            block(frame, place, ground);
        }
        let mark = Size::new(4.0, row.height.min(40.0) - 4.0);
        let mark = Rectangle::new(Point::new(1.0, y - mark.height / 2.0), mark);
        block(frame, mark, own);
        let of = track.of.as_ref().and_then(|of| self.own.rows.get(of));
        let inset = if track.of.is_some() { 10.0 } else { 0.0 };
        if let Some(end) = of.and_then(|of| plan.rows().nth(*of)).filter(|_| wide) {
            let line = Size::new(1.5, (end.y - y + 4.0).max(0.0));
            let ink = style.text.scale_alpha(0.35);
            block(frame, Rectangle::new(Point::new(9.0, y), line), ink);
            let across = Rectangle::new(Point::new(9.0, y), Size::new(7.0, 1.5));
            block(frame, across, ink);
        }
        let ink = match (track.quiet, track.chosen) {
            (true, _) => style.quiet[0],
            (false, true) if style.readable => {
                rgb(style.text).readable(&[rgb(ground)], theme::TEXT).into()
            }
            _ => style.text,
        };
        if !wide {
            let first = track.name.chars().next();
            let last = track.name.chars().last().filter(char::is_ascii_digit);
            let last = last.filter(|_| track.name.chars().nth(1).is_some());
            let name: String = first.into_iter().chain(last).collect();
            return frame.fill_text(brush.written(name, Point::new(10.0, y), ink));
        }
        let mut left = 8.0 + inset;
        if let Some(icon) = track.icon {
            let color = own.scale_alpha(ink.a);
            frame.fill_text(brush.sign(icon, Point::new(left, y), 16.0, color));
            left += 20.0;
        }
        let switches = plan.switches(row, track.switches.len());
        let right = switches.first().map_or(plan.names, |first| first.x);
        let name = cut::<R>(&track.name, brush.fonts[0], brush.size, right - left - 4.0);
        frame.fill_text(brush.written(name, Point::new(left, y), ink));
        for (switch, place) in track.switches.iter().zip(switches) {
            self.switch(frame, brush, switch, place, ink);
        }
    }

    fn switch(
        &self,
        frame: &mut Frame<R>,
        brush: &Brush<'_>,
        switch: &Switch,
        place: Rectangle,
        ink: Color,
    ) {
        let [ground, text] = if switch.warns {
            brush.style.warns
        } else {
            brush.style.on
        };
        if switch.on {
            block(frame, place, ground);
        } else if matches!(switch.sign, Sign::Letters(_)) {
            border(frame, place, ink.scale_alpha(0.3), 1.0);
        }
        let color = if switch.on { text } else { ink };
        match &switch.sign {
            Sign::Icon(icon) => {
                let at = Point::new(place.center_x() - 7.0, place.center_y());
                frame.fill_text(brush.sign(*icon, at, 14.0, color));
            }
            Sign::Letters(letters) => {
                let text = brush.written(letters, place.center(), color);
                frame.fill_text(Text {
                    align_x: Horizontal::Center.into(),
                    font: brush.fonts[1],
                    size: Pixels(brush.size - 1.0),
                    ..text
                });
            }
        }
    }

    /// What moves: the mark for now, the line of a magnet, the sign beside the hand, where the keys
    /// are.
    pub(super) fn front(&self, frame: &mut Frame<R>, brush: &Brush<'_>, hand: &Hand<T, B, R>) {
        let (plan, style) = (brush.plan, brush.style);
        self.own(Part::Over, frame, brush);
        if let Some(now) = hand.now {
            self.now(frame, brush, plan.x(now));
        }
        self.cursor(frame, brush, hand);
        let Some(drag) = hand.drag.as_ref().filter(|drag| drag.moved) else {
            return;
        };
        match &drag.hold {
            Hold::Frame { at, y, .. } => {
                let from = Point::new(plan.x(*at).max(plan.names), *y - plan.view.top);
                let to = hand.at;
                let corner = Point::new(from.x.min(to.x), from.y.min(to.y));
                let size = Size::new((from.x - to.x).abs(), (from.y - to.y).abs());
                frame.fill_rectangle(corner, size, style.now.scale_alpha(0.15));
                let stroke = Stroke::default().with_width(1.0).with_color(style.now);
                frame.stroke_rectangle(corner, size, stroke);
            }
            Hold::Now(_) => {
                if let Some(now) = hand.now {
                    let y = (self.own.look.strip + 9.0).max(11.0);
                    self.chip(frame, brush, plan.x(now), (self.own.words)(now, now), y);
                }
            }
            _ => {}
        }
        let Some(trial) = &hand.trial else {
            return;
        };
        if let Some(guide) = trial.guide {
            let x = plan.x(guide).round();
            let mut y = 0.0;
            while y < plan.size.height {
                frame.fill_rectangle(Point::new(x, y), Size::new(1.0, 5.0), style.text);
                y += 8.0;
            }
        }
        let change = &trial.change;
        let mut placed = change.blocks.iter();
        let mine = placed.find(|one| one.block == change.held && one.to > one.from);
        let Some(mine) = mine.or_else(|| change.blocks.iter().find(|one| one.to > one.from)) else {
            return;
        };
        let row = self.own.rows.get(&mine.track);
        if let Some(row) = row.and_then(|row| plan.rows().nth(*row)) {
            let place = plan.block(row, mine.from, mine.to);
            let words = (self.own.words)(mine.from, mine.to);
            let y = Self::beside(plan, place, 12.0);
            self.chip(frame, brush, place.x.max(plan.names), words, y);
        }
    }

    fn now(&self, frame: &mut Frame<R>, brush: &Brush<'_>, x: f32) {
        let (plan, color) = (brush.plan, brush.style.now);
        if x < plan.names - 1.0 || x > plan.size.width {
            return;
        }
        let top = self.own.look.strip + 8.0;
        let line = Size::new(2.0, plan.size.height - top - 4.0);
        frame.fill_rectangle(Point::new(x - 1.0, top + 4.0), line, color);
        let cap = Path::new(|path| {
            path.move_to(Point::new(x - 6.0, top));
            path.line_to(Point::new(x + 6.0, top));
            path.line_to(Point::new(x + 6.0, top + 7.0));
            path.line_to(Point::new(x, plan.ruler));
            path.line_to(Point::new(x - 6.0, top + 7.0));
            path.close();
        });
        frame.fill(&cap, color);
    }

    fn cursor(&self, frame: &mut Frame<R>, brush: &Brush<'_>, hand: &Hand<T, B, R>) {
        let Focus::Ring(ring) = self.own.look.focus else {
            return;
        };
        if !hand.focused || !hand.by_keys || hand.holds() {
            return;
        }
        let here = self.here(hand);
        let place = here.and_then(|at| self.place_of(brush.plan, &at));
        let all = Rectangle::with_size(brush.plan.size);
        let place = place.map(|place| place.expand(3.0));
        if let Some(place) = place.and_then(|place| place.intersection(&all)) {
            let color = ring
                .color
                .map_or(brush.style.now, |color| color(brush.theme));
            border(frame, place, color, 2.0);
        }
    }

    /// A small sign with words.
    fn chip(&self, frame: &mut Frame<R>, brush: &Brush<'_>, x: f32, words: String, y: f32) {
        let (style, bold) = (brush.style, brush.fonts[1]);
        let wide = match self.own.look.letter {
            Some(letter) => words.chars().count() as f32 * letter,
            None => width::<R>(&words, bold, brush.size),
        } + 12.0;
        let x = (x + 8.0).min(brush.plan.size.width - wide - 2.0).max(0.0);
        let size = Size::new(wide, 20.0);
        let path = Path::rounded_rectangle(Point::new(x, y - 10.0), size, 4.0.into());
        frame.fill(&path, style.text);
        let text = brush.written(words, Point::new(x + 6.0, y), style.ground);
        frame.fill_text(Text { font: bold, ..text });
    }
}

/// How wide a text is on one line. Each letter is measured once, for a timeline has many names.
fn width<R: text::Renderer<Font = Font>>(text: &str, font: Font, size: f32) -> f32 {
    thread_local! {
        static KNOWN: RefCell<HashMap<(char, Font), f32>> = RefCell::default();
    }
    // Large, so that rounding does not matter.
    const LARGE: f32 = 100.0;
    let measure = |letter: char| {
        let letters = R::Paragraph::with_text(text::Text {
            content: letter.encode_utf8(&mut [0; 4]),
            bounds: Size::INFINITE,
            size: LARGE.into(),
            line_height: text::LineHeight::default(),
            font,
            align_x: text::Alignment::default(),
            align_y: Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::None,
        });
        letters.min_width() / LARGE
    };
    KNOWN.with_borrow_mut(|known| {
        let all = text.chars();
        let all = all.map(|c| *known.entry((c, font)).or_insert_with(|| measure(c)));
        all.sum::<f32>() * size
    })
}

/// A name as far as it has room.
fn cut<R: text::Renderer<Font = Font>>(name: &str, font: Font, size: f32, room: f32) -> String {
    let fits = |text: &str| width::<R>(text, font, size) <= room;
    if fits(name) {
        return name.to_owned();
    }
    shorten(name, Cut::End, fits).unwrap_or_default()
}

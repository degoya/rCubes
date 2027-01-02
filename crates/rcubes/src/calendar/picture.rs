//! A picture as iced sees it: drawn as far as it is in sight, and what the pointer and a finger do on
//! it. Words that are too long for their place are shortened once and remembered.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use iced_core::layout::{self, Limits, Node};
use iced_core::mouse::{self, Button};
use iced_core::renderer::{self, Quad};
use iced_core::text::{Alignment, LineHeight, Paragraph as _, Renderer, Shaping, Text, Wrapping};
use iced_core::time::Instant;
use iced_core::touch::{self, Finger};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Background, Border, Clipboard, Color, Event, Font, Layout, Length, Pixels, Point, Rectangle,
    Shell, Size, Theme, Vector, Widget, alignment, font, window,
};

use super::lines::broken;
use super::page::Sizes;
use super::scene::{Face, Hit, Room, Scene, Shade, Shape, Spot, Step, Tint, Words, rect};
use crate::access::{self, Info};
use crate::clock::{self, Click};
use crate::list::Scrolled;
use crate::look;
use crate::text::{Cut, shorten};

/// How many shortened words are remembered before all are forgotten.
const REMEMBERED: usize = 4000;
/// No place has room for more letters, so the others are not measured.
const MOST: usize = 300;
/// A finger that rests so long takes what is below it.
const REST: Duration = Duration::from_millis(500);
/// A finger that goes so far before that scrolls.
const FAR: f32 = 10.0;

/// What the pointer or a finger did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Pointer {
    Press(Hit),
    /// With the button down, over another place than before.
    Drag(Hit),
    Release,
    /// The press ended without an end, such as with the window.
    Lost,
    /// With the button down it went beyond the last day (`true`) or before the first, or came back.
    Edge(Option<bool>),
    Double(Hit),
    Menu(Hit),
    /// What scrolls round the picture went to another place.
    Scrolled(Scrolled),
}

/// The same, with where it was.
#[derive(Debug, Clone, Copy)]
pub(super) struct Told {
    pub what: Pointer,
    /// The pointer, and the place of the picture, as far as its content is not scrolled.
    pub at: Point,
    pub corner: Vector,
    /// What is in sight of it, by the same measure.
    pub sight: Rectangle,
}

/// What a part of the picture is, for whoever cannot see it, and whether it has the keys.
pub(super) type Report = (Info, Rectangle, bool);

pub(super) struct Picture {
    pub size: Size,
    pub scene: Rc<Scene>,
    pub look: look::Calendar,
    pub sizes: Sizes,
    /// Whether it takes a press at all.
    pub enabled: bool,
    pub reports: Rc<RefCell<Vec<Report>>>,
}

/// What shortened words were made of: the words, the width, the lines, the size, the font, and which
/// end goes.
type Key = (String, u32, u32, u32, Font, Room);

struct Touch {
    finger: Finger,
    /// Where it went down, in the window.
    from: Point,
    hit: Hit,
    at: Point,
    rests: Instant,
    /// It took what is below it.
    holds: bool,
    moved: bool,
}

#[derive(Default)]
struct State {
    click: Option<Click>,
    /// Where the pointer was last told of, while the button is down.
    held: Option<Hit>,
    /// The side it is beyond meanwhile: `true` right of the days, `false` left of them.
    edge: Option<bool>,
    touch: Option<Touch>,
    cuts: RefCell<HashMap<Key, String>>,
}

impl State {
    /// `words` shortened to `rows` lines of `width`, worked out once.
    fn shortened<R: Renderer<Font = Font>>(
        &self,
        words: &Words,
        (font, size): (Font, f32),
        width: f32,
        rows: f32,
    ) -> String {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a width on the screen"
        )]
        let key = (
            words.text.clone(),
            width as u32,
            rows as u32,
            size.to_bits(),
            font,
            words.room,
        );
        let mut cuts = self.cuts.borrow_mut();
        if cuts.len() > REMEMBERED {
            cuts.clear();
        }
        let make = || {
            let measure = |part: &str| measured::<R>(part, font, size);
            if words.room == Room::End {
                return tail(&words.text, width, measure);
            }
            let text: String = words.text.chars().take(MOST).collect();
            let cut = if rows > 1.0 {
                broken(&text, width, key_rows(rows), measure)
            } else {
                shorten(&text, Cut::End, |part| measure(part) <= width).unwrap_or(text)
            };
            // Not even a sign has room: a part of one says nothing.
            if cut.lines().any(|line| measure(line) > width + 0.5) {
                return String::new();
            }
            cut
        };
        cuts.entry(key).or_insert_with(make).clone()
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a few lines"
)]
fn key_rows(rows: f32) -> usize {
    rows as usize
}

fn measured<R: Renderer<Font = Font>>(words: &str, font: Font, size: f32) -> f32 {
    R::Paragraph::with_text(Text {
        content: words,
        bounds: Size::INFINITE,
        size: Pixels(size),
        line_height: LineHeight::default(),
        font,
        align_x: Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: Shaping::Advanced,
        wrapping: Wrapping::None,
    })
    .min_width()
}

/// The longest end of `words` that fits.
fn tail(words: &str, width: f32, measure: impl Fn(&str) -> f32) -> String {
    let starts: Vec<usize> = words.char_indices().map(|(at, _)| at).collect();
    let fits = starts.partition_point(|at| measure(&words[*at..]) > width);
    let from = starts.get(fits).or(starts.last()).copied().unwrap_or(0);
    words[from..].to_owned()
}

impl<R: Renderer<Font = Font>> Widget<Told, Theme, R> for Picture {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.size.height))
    }

    fn layout(&mut self, _: &mut Tree, _: &R, _: &Limits) -> Node {
        layout::Node::new(self.size)
    }

    fn operate(&mut self, _: &mut Tree, layout: Layout<'_>, _: &R, operation: &mut dyn Operation) {
        let by = layout.position() - Point::ORIGIN;
        for (info, at, focused) in self.reports.borrow_mut().drain(..) {
            access::report(operation, None, at + by, &info, focused);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &R,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Told>,
        viewport: &Rectangle,
    ) {
        if !self.enabled {
            return;
        }
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        let at = cursor.position_in(bounds);
        let hit = at.and_then(|at| self.scene.hit(at));
        let mut tell = |what| {
            shell.publish(Told {
                what,
                at: cursor.position().unwrap_or(bounds.center()),
                corner: bounds.position() - Point::ORIGIN,
                sight: *viewport,
            });
        };
        // A finger or the pointer goes over the days with something.
        let drag = |held: &mut Hit, edge: &mut Option<bool>, tell: &mut dyn FnMut(Pointer)| {
            let beyond = cursor.position().or(cursor.land().position());
            let beyond = beyond.and_then(|at| self.scene.beyond(at.x - bounds.x));
            if beyond != *edge {
                *edge = beyond;
                tell(Pointer::Edge(beyond));
            }
            if let Some(hit) = hit.filter(|hit| held.differs(hit)) {
                *held = hit;
                tell(Pointer::Drag(hit));
            }
        };
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => {
                let (Some(at), Some(hit)) = (at, hit) else {
                    return;
                };
                let click = Click::new(at, Button::Left, state.click);
                state.click = Some(click);
                if click.is_double {
                    state.held = None;
                    tell(Pointer::Double(hit));
                } else {
                    (state.held, state.edge) = (Some(hit), None);
                    tell(Pointer::Press(hit));
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonPressed(Button::Right)) => {
                if let Some(hit) = hit {
                    state.held = None;
                    // A menu of the program round it has to hear of it, too.
                    tell(Pointer::Menu(hit));
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(held) = &mut state.held {
                    drag(held, &mut state.edge, &mut tell);
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left))
                if state.held.take().is_some() =>
            {
                tell(Pointer::Release);
            }
            Event::Touch(touch::Event::FingerPressed { id, position }) => {
                if state
                    .touch
                    .as_ref()
                    .is_some_and(|touch| touch.finger != *id)
                {
                    // A second one is none for a day.
                    return;
                }
                state.touch = at.zip(hit).map(|(at, hit)| Touch {
                    finger: *id,
                    from: *position,
                    hit,
                    at,
                    rests: clock::now() + REST,
                    holds: false,
                    moved: false,
                });
                shell.request_redraw_at(window::RedrawRequest::At(clock::now() + REST));
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let Some(touch) = state.touch.as_mut().filter(|touch| !touch.holds) else {
                    return;
                };
                if *now < touch.rests {
                    shell.request_redraw_at(window::RedrawRequest::At(touch.rests));
                    return;
                }
                touch.holds = true;
                state.edge = None;
                tell(Pointer::Press(touch.hit));
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) => {
                let Some(touch) = state.touch.as_mut().filter(|touch| touch.finger == *id) else {
                    return;
                };
                if touch.holds {
                    let far = touch.from.distance(*position) > FAR;
                    if far || touch.moved {
                        touch.moved = true;
                        drag(&mut touch.hit, &mut state.edge, &mut tell);
                    }
                    shell.capture_event();
                } else if touch.from.distance(*position) > FAR {
                    state.touch = None;
                }
            }
            Event::Touch(touch::Event::FingerLifted { id, .. }) => {
                let Some(touch) = state.touch.take_if(|touch| touch.finger == *id) else {
                    return;
                };
                if touch.holds {
                    tell(if touch.moved {
                        Pointer::Release
                    } else {
                        Pointer::Menu(touch.hit)
                    });
                } else {
                    let click = Click::new(touch.at, Button::Left, state.click);
                    state.click = Some(click);
                    if click.is_double {
                        tell(Pointer::Double(touch.hit));
                    } else {
                        tell(Pointer::Press(touch.hit));
                        tell(Pointer::Release);
                    }
                }
                shell.capture_event();
            }
            Event::Touch(touch::Event::FingerLost { id, .. }) => {
                let lost = state.touch.take_if(|touch| touch.finger == *id);
                if lost.is_some_and(|touch| touch.holds) {
                    tell(Pointer::Lost);
                }
            }
            Event::Window(window::Event::Unfocused) => {
                state.touch = None;
                if state.held.take().is_some() {
                    tell(Pointer::Lost);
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
        let at = cursor.position_in(layout.bounds());
        let hit = at.filter(|_| self.enabled);
        let hit = hit.and_then(|at| self.scene.hit(at));
        let held = tree.state.downcast_ref::<State>().held.is_some();
        match hit.map(|hit| hit.spot) {
            Some(Spot::Start(_) | Spot::End(_)) if self.scene.along => {
                mouse::Interaction::ResizingHorizontally
            }
            Some(Spot::Start(_) | Spot::End(_)) => mouse::Interaction::ResizingVertically,
            Some(Spot::Event(_) | Spot::Name(_) | Spot::Rest(_)) if !held => {
                mouse::Interaction::Pointer
            }
            _ => mouse::Interaction::default(),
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
        let Some(seen) = bounds.intersection(viewport) else {
            return;
        };
        let state = tree.state.downcast_ref::<State>();
        let by = bounds.position() - Point::ORIGIN;
        let paints = Paints::new(&self.look, theme);
        let shapes = self.scene.shapes.iter();
        let shapes: Vec<&Shape> = shapes
            .filter(|shape| (shape.at + by).intersects(&seen))
            .collect();
        // Words of an earlier shape would stand over the fill of a later one: iced draws all quads of a
        // layer before its words. A layer of its own where that may happen.
        let mut over = shapes.as_slice();
        while !over.is_empty() {
            let hides = |tint| paints.color(tint).a > 0.99;
            let (now, later) = over.split_at(together(over, hides));
            renderer.with_layer(seen, |renderer| {
                for shape in now {
                    self.draw_shape(renderer, state, &paints, shape, (shape.at + by, seen));
                }
            });
            over = later;
        }
    }
}

/// How many of these shapes go into one layer: up to the first whose fill hides words before it.
fn together(shapes: &[&Shape], hides: impl Fn(Tint) -> bool) -> usize {
    let mut worded: Vec<Rectangle> = Vec::new();
    let split = shapes.iter().position(|shape| {
        let over = shape.fill.is_some_and(&hides);
        let over = over && worded.iter().any(|one| one.intersects(&shape.at));
        if let Some(words) = &shape.words {
            worded.push(shape.at);
            worded.extend(words.beside.filter(|beside| beside.width > 0.0));
        }
        over
    });
    split.unwrap_or(shapes.len())
}

/// The colours of one theme.
struct Paints<'a> {
    look: &'a look::Calendar,
    theme: &'a Theme,
    style: look::CalendarStyle,
}

impl<'a> Paints<'a> {
    fn new(look: &'a look::Calendar, theme: &'a Theme) -> Self {
        let style = look.style.style(theme, ());
        Self { look, theme, style }
    }

    fn color(&self, tint: Tint) -> Color {
        let style = &self.style;
        let event = |shade| {
            let color = match shade {
                Shade::Usual => None,
                Shade::Own(color) => Some(color),
                Shade::Quiet => Some(crate::theme::rgb(style.quiet)),
            };
            self.look.event.style(self.theme, color)
        };
        match tint {
            Tint::Ground => style.ground,
            Tint::Off => style.off,
            Tint::Line => style.line,
            Tint::Faint => style.faint,
            Tint::Text => style.text,
            Tint::Quiet => style.quiet,
            Tint::Accent => style.accent,
            Tint::Taken => style.chosen,
            Tint::Today => style.today,
            Tint::Now => style.now[0],
            Tint::NowFaint => style.now[1],
            Tint::Fill(shade) => event(shade).ground,
            Tint::Edge(shade) => event(shade).edge,
            Tint::Ink(shade) => event(shade).text,
        }
    }
}

impl Picture {
    fn draw_shape<R: Renderer<Font = Font>>(
        &self,
        renderer: &mut R,
        state: &State,
        paints: &Paints<'_>,
        shape: &Shape,
        (at, seen): (Rectangle, Rectangle),
    ) {
        if shape.fill.is_some() || shape.border.is_some() {
            let mut border = Border::default().rounded(shape.radius);
            if let Some((tint, width)) = shape.border {
                border = border.color(paints.color(tint)).width(width);
            }
            let quad = Quad {
                bounds: at,
                border,
                ..Quad::default()
            };
            let fill = shape.fill.map(|tint| paints.color(tint));
            let fill = fill.unwrap_or(Color::TRANSPARENT);
            renderer.fill_quad(quad, Background::Color(fill));
        }
        let Some(words) = &shape.words else { return };
        if words.text.is_empty() || at.width < 4.0 {
            return;
        }
        let size = match words.step {
            Step::Small => self.sizes.small,
            Step::Text => self.sizes.text,
            Step::Title => self.sizes.title,
        };
        let usual = self.look.font.unwrap_or_else(|| renderer.default_font());
        let font = match words.face {
            Face::Usual => usual,
            Face::Strong => self.look.strong.unwrap_or(Font {
                weight: font::Weight::Semibold,
                ..usual
            }),
            Face::Sign(font) => font,
        };
        let line = LineHeight::default().to_absolute(Pixels(size)).0;
        let rows = (at.height / line + 0.1).floor().max(1.0);
        let wraps = words.room == Room::Lines;
        let several = wraps && rows >= 2.0;
        let content = if matches!(words.face, Face::Sign(_)) {
            words.text.clone()
        } else {
            let rows = if several { rows } else { 1.0 };
            let short = state.shortened::<R>(words, (font, size), at.width, rows);
            let beside = words.beside.filter(|beside| {
                let wider = beside.width > at.width.max(2.0 * size);
                wider && short != words.text
            });
            if let Some(beside) = beside {
                // It stands on the days then, and not on the block.
                let tint = match words.tint {
                    Tint::Ink(_) => Tint::Text,
                    tint => tint,
                };
                let words = Words {
                    beside: None,
                    tint,
                    ..words.clone()
                };
                let by = at.position() - shape.at.position();
                let shape = Shape::words(beside, words);
                return self.draw_shape(renderer, state, paints, &shape, (beside + by, seen));
            }
            short
        };
        // Whole lines only, and an icon as high as its line.
        let height = if several { rows * line } else { at.height };
        let (x, align_x) = match words.align {
            alignment::Horizontal::Left => (at.x, Alignment::Left),
            alignment::Horizontal::Center => (at.center_x(), Alignment::Center),
            alignment::Horizontal::Right => (at.x + at.width, Alignment::Right),
        };
        let (y, align_y) = if wraps {
            (at.y, alignment::Vertical::Top)
        } else {
            (at.center_y(), alignment::Vertical::Center)
        };
        // The layer ends at what is in sight. The words' own place is not narrowed to that: the software
        // renderer does not clip words whose place lies within the layer, and then drew what hangs out
        // of it over the window. Only as high as its lines: that clipping costs, and few words need it.
        let lines = content.split('\n').fold(0.0, |all, _| all + line);
        let top = if wraps { y } else { y - lines / 2.0 };
        let room = rect(at.x, top, at.width, lines);
        if !room.intersects(&seen) {
            return;
        }
        let text = Text {
            content,
            bounds: if several {
                Size::new(at.width, height)
            } else {
                Size::new(f32::INFINITY, line)
            },
            size: Pixels(size),
            line_height: LineHeight::default(),
            font,
            align_x,
            align_y,
            shaping: Shaping::Advanced,
            // The lines are broken already.
            wrapping: Wrapping::None,
        };
        renderer.fill_text(text, Point::new(x, y), paints.color(words.tint), room);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A title that stands beside its event is hidden by a fill over it, like any other.
    #[test]
    fn a_fill_over_a_title_beside_its_event_begins_a_layer() {
        let words = |beside| {
            let mut words = Words::small("A long title", Tint::Text);
            words.beside = Some(beside);
            Shape::words(rect(0.0, 0.0, 18.0, 20.0), words)
        };
        let fill = Shape::fill(rect(60.0, 0.0, 160.0, 20.0), Tint::Line);
        let layers = |beside| together(&[&words(beside), &fill], |_| true);
        assert_eq!(layers(rect(22.0, 0.0, 100.0, 20.0)), 1);
        assert_eq!(layers(rect(22.0, 0.0, 30.0, 20.0)), 2);
        assert_eq!(layers(rect(222.0, 0.0, -150.0, 20.0)), 2);
    }
}

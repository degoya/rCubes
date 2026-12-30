//! A ring that shows how far something is, and one that turns while it runs.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;

use iced_core::widget::{Tree, tree};
use iced_core::{
    Alignment, Clipboard, Event, Font, Layout, Length, Point, Radians, Rectangle, Shell, Size,
    Theme, Vector, Widget, layout, mouse, renderer, text, window,
};
use iced_widget::Row;
use iced_widget::canvas::path::Arc;
use iced_widget::canvas::{Frame, LineCap, LineJoin, Path, Stroke};
use iced_widget::graphics::geometry;

use super::progress::{Amount, Clock, STEP};
use super::said::said;
use crate::look::{self, SpinnerStyle};
use crate::text::{muted, shortened};
use crate::theme::space;
use crate::{Element, access};

/// Once round.
const TURN: Duration = Duration::from_secs(1);
/// How much of the ring turns.
const ARC: f32 = 0.75;
/// The dots of one that stands still, the largest first.
const DOTS: u8 = 8;

/// How far something is, in a ring beside its words, made by [`ring`] or [`spinner`]. It needs the
/// feature `ring`.
#[derive(Debug, Clone)]
pub struct Ring {
    name: String,
    amount: Amount,
    words: Option<String>,
    alone: bool,
    still: bool,
    size: f32,
    look: Option<look::Spinner>,
}

/// A ring that fills. The name says what is being done, such as "Saving video". Where there is room
/// for a line of its own, [`Progress`](super::Progress) says more.
pub fn ring(name: impl Into<String>, amount: Amount) -> Ring {
    Ring {
        name: name.into(),
        amount,
        words: None,
        alone: false,
        still: false,
        size: 14.0,
        look: None,
    }
}

/// An arc that turns once a second while something runs, beside the words that say what. It is a
/// [`ring`] with an [unknown](Amount::Unknown) amount.
///
/// Only while it is in sight the window is drawn again and again.
pub fn spinner(words: impl Into<String>) -> Ring {
    ring(words, Amount::Unknown)
}

impl Ring {
    /// What more there is to say, such as "45 %". It stands behind the name.
    #[must_use]
    pub fn words(mut self, words: impl Into<String>) -> Self {
        self.words = Some(words.into());
        self
    }

    /// Shows only the ring. The name and the words are still told to whoever cannot see it.
    #[must_use]
    pub fn alone(mut self) -> Self {
        self.alone = true;
        self
    }

    /// For people who want no motion: a ring of dots stands there in place of the arc that turns,
    /// and the window rests. The program knows who wants that, the library does not ask the system.
    #[must_use]
    pub fn still(mut self, still: bool) -> Self {
        self.still = still;
        self
    }

    /// How wide the ring is, 14 without a call. Its line gets thicker with it.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Draws only the ring, as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Spinner) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<Ring> for Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'a,
{
    fn from(ring: Ring) -> Self {
        let alone = ring.alone || ring.look.is_some();
        let look = ring.look.unwrap_or_else(|| {
            look::Spinner::new(SpinnerStyle::of).size(ring.size, ring.size / 7.0)
        });
        let sign = Self::new(Sign {
            amount: ring.amount,
            still: ring.still,
            look,
        });
        let role = access::Role::Progress;
        if alone {
            return said(sign, role, ring.name, None, ring.words);
        }
        let words = ring.words.clone();
        let words = words.map(|words| shortened(words).style(muted));
        let all = Row::new()
            .push(sign)
            .push(shortened(ring.name.clone()))
            .push(words)
            .spacing(space::SMALL)
            .align_y(Alignment::Center);
        said(all, role, ring.name, None, ring.words)
    }
}

/// The ring alone.
struct Sign {
    amount: Amount,
    still: bool,
    look: look::Spinner,
}

impl<Message, R: geometry::Renderer> Widget<Message, Theme, R> for Sign {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Clock>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Clock::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.look.size.into(), self.look.size.into())
    }

    fn layout(&mut self, _: &mut Tree, _: &R, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, self.look.size, self.look.size)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &R,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if self.amount == Amount::Unknown
            && !self.still
            && let Event::Window(window::Event::RedrawRequested(now)) = event
            && layout.bounds().intersects(viewport)
        {
            tree.state.downcast_mut::<Clock>().run(*now, TURN);
            shell.request_redraw_at(*now + STEP);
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
        if bounds.width < 1.0 || bounds.height < 1.0 || !bounds.intersects(viewport) {
            return;
        }
        let mut frame = Frame::new(renderer, bounds.size());
        let clock = tree.state.downcast_ref::<Clock>();
        self.face(&mut frame, theme, clock.now);
        let drawn = frame.into_geometry();
        renderer.with_translation(bounds.position() - Point::ORIGIN, |renderer| {
            renderer.draw_geometry(drawn);
        });
    }
}

impl Sign {
    fn face<R: geometry::Renderer>(&self, frame: &mut Frame<R>, theme: &Theme, now: Duration) {
        let style = self.look.paint.style(theme, ());
        let (size, thick) = (frame.width().min(frame.height()), self.look.thick);
        let (middle, radius) = (frame.center(), (size - thick) / 2.0);
        let line = |color, width| {
            let line = Stroke::default().with_color(color).with_width(width);
            line.with_line_cap(LineCap::Round)
                .with_line_join(LineJoin::Round)
        };
        // From the top, as a clock goes.
        let arc = |from: f32, share: f32| {
            Path::new(|path| {
                path.arc(Arc {
                    center: middle,
                    radius,
                    start_angle: Radians(from * TAU - FRAC_PI_2),
                    end_angle: Radians((from + share) * TAU - FRAC_PI_2),
                });
            })
        };
        let whole = Path::circle(middle, radius);
        match self.amount {
            Amount::Unknown if self.still => {
                for dot in 0..DOTS {
                    let part = f32::from(dot) / f32::from(DOTS);
                    let at = -part * TAU - FRAC_PI_2;
                    let at = middle + Vector::new(at.cos(), at.sin()) * radius;
                    let dot = Path::circle(at, thick * (0.75 - 0.5 * part));
                    frame.fill(&dot, style.arc);
                }
            }
            Amount::Unknown => {
                // It begins at the right.
                let from = 0.25 + now.as_secs_f32() / TURN.as_secs_f32();
                frame.stroke(&arc(from, ARC), line(style.arc, thick));
            }
            Amount::Part(part) => {
                // Thinner, so that the share is not told by its colour alone.
                frame.stroke(&whole, line(style.track, thick / 2.0));
                if part >= 1.0 {
                    frame.stroke(&whole, line(style.arc, thick));
                } else if part > 0.0 {
                    // Not for what is no number either.
                    frame.stroke(&arc(0.0, part), line(style.arc, thick));
                }
            }
            Amount::Done => {
                frame.stroke(&whole, line(style.done, thick));
                let on = |x: f32, y: f32| middle + Vector::new(x, y) * size;
                let tick = Path::new(|path| {
                    path.move_to(on(-0.18, 0.02));
                    path.line_to(on(-0.05, 0.15));
                    path.line_to(on(0.19, -0.13));
                });
                frame.stroke(&tick, line(style.done, thick * 0.75));
            }
        }
    }
}

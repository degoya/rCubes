//! How far something is.

use std::time::Duration;

use iced_core::time::Instant;
use iced_core::widget::{Tree, tree};
use iced_core::{
    Alignment, Clipboard, Color, Event, Font, Layout, Length, Rectangle, Shell, Size, Theme,
    Widget, layout, mouse, renderer, text, window,
};
use iced_widget::{Column, Row};

use super::said::said;
use super::{ICON, Kind};
use crate::focus::Marked;
use crate::icon::icon;
use crate::input;
use crate::look;
use crate::text::{Size as TextSize, muted, shortened};
use crate::theme::{Colors, Density, Role, space};
use crate::{Element, access};

/// The height of the bar.
const GIRTH: f32 = 8.0;
/// The part that runs to and fro when the length is not known.
const RUNNER: f32 = 0.3;
/// From one dot to the next where nothing may move, at least.
const DOTS: f32 = 12.0;
const DOT: f32 = 4.0;
/// Once to and fro.
const TURN: Duration = Duration::from_secs(3);
/// Between two pictures of it.
pub(super) const STEP: Duration = Duration::from_millis(33);

/// How much of it is done.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Amount {
    /// From 0 to 1.
    Part(f32),
    /// It runs, and nobody knows for how long. Only this one moves, and only while it is in sight.
    Unknown,
    /// All of it. It stays until the program takes it away.
    Done,
}

/// The name of a work, its bar, words such as the time that is left, and one button.
pub struct Progress<Message> {
    name: String,
    amount: Amount,
    words: Option<String>,
    button: Option<(Marked, Message)>,
    density: Density,
    still: bool,
    look: Option<look::Progress>,
}

impl<Message> Progress<Message> {
    /// The name says what is being done, such as "Saving video".
    pub fn new(name: impl Into<String>, amount: Amount) -> Self {
        Self {
            name: name.into(),
            amount,
            words: None,
            button: None,
            density: Density::default(),
            still: false,
            look: None,
        }
    }

    /// What more there is to say: how far it is in numbers, the time that is left, how it ended.
    /// Who cannot see the bar has only these words.
    #[must_use]
    pub fn words(mut self, words: impl Into<String>) -> Self {
        self.words = Some(words.into());
        self
    }

    /// Its button: "Cancel" while it runs, "Close" at the end.
    #[must_use]
    pub fn button(mut self, words: Marked, message: Message) -> Self {
        self.button = Some((words, message));
        self
    }

    /// How much room its button takes.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// For people who want no motion: with an [unknown](Amount::Unknown) amount a row of dots stands there
    /// in place of the part that runs to and fro, and the window rests.
    #[must_use]
    pub fn still(mut self, still: bool) -> Self {
        self.still = still;
        self
    }

    /// Draws only the bar, as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Progress) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<Progress<Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(progress: Progress<Message>) -> Self {
        if let Some(look) = progress.look {
            let part = match progress.amount {
                Amount::Part(part) => part,
                Amount::Unknown => 0.0,
                Amount::Done => 1.0,
            };
            let bar = iced_widget::progress_bar(0.0..=1.0, part)
                .girth(look.girth)
                .length(look.length)
                .style(move |theme| look.paint.style(theme, ()));
            let role = access::Role::Progress;
            return said(bar, role, progress.name, None, progress.words);
        }
        let done = (progress.amount == Amount::Done).then(|| {
            icon(Kind::Success.icon(), ICON).style(|theme: &Theme| iced_widget::text::Style {
                color: Some(Colors::of(theme).get(Role::Success).into()),
            })
        });
        let name = shortened(progress.name.clone()).width(Length::Fill);
        let head = Row::new().push(name).push(done).spacing(space::SMALL);
        let words = progress.words.clone();
        let words = words.map(|words| shortened(words).size(TextSize::Note).style(muted));
        let track = Element::new(Track {
            amount: progress.amount,
            still: progress.still,
        });
        let all = Column::new().push(head).push(track).push(words);
        let button = progress
            .button
            .map(|(words, message)| input::button(words, Some(message)).density(progress.density));
        let all = Row::new()
            .push(all.spacing(space::TINY).width(Length::Fill))
            .push(button)
            .spacing(space::MEDIUM)
            .align_y(Alignment::Center);
        said(
            all,
            access::Role::Progress,
            progress.name,
            None,
            progress.words,
        )
    }
}

/// The bar alone. That of iced knows neither an edge nor an unknown length.
struct Track {
    amount: Amount,
    still: bool,
}

/// The clock of what runs.
#[derive(Default)]
pub(super) struct Clock {
    start: Option<Instant>,
    /// Since the last turn began.
    pub now: Duration,
}

impl Clock {
    pub(super) fn run(&mut self, now: Instant, turn: Duration) {
        let start = *self.start.get_or_insert(now);
        // Within one turn, so that the number stays exact after hours.
        let after = now.saturating_duration_since(start).as_millis() % turn.as_millis();
        self.now = Duration::from_millis(after.try_into().unwrap_or(0));
    }
}

/// Where the runner begins, from 0 to 1 of the way, slower at both ends.
fn way(after: Duration) -> f32 {
    let turn = after.as_secs_f32() / TURN.as_secs_f32();
    0.5 - 0.5 * (turn * std::f32::consts::TAU).cos()
}

impl<Message, R: iced_core::Renderer> Widget<Message, Theme, R> for Track {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Clock>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Clock::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(GIRTH))
    }

    fn layout(&mut self, _: &mut Tree, _: &R, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, Length::Fill, GIRTH)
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
        _: &Rectangle,
    ) {
        let (colors, bounds) = (Colors::of(theme), layout.bounds());
        let round = iced_core::border::rounded(GIRTH / 2.0);
        let mut fill = |bounds, border, color: Color| {
            let quad = renderer::Quad {
                bounds,
                border,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, color);
        };
        let edge = round.width(1.0).color(colors.field_border());
        fill(bounds, edge, colors.get(Role::Surface).into());
        if self.amount == Amount::Unknown && self.still {
            let count = (bounds.width / DOTS).floor();
            // The same room at both ends.
            let room = bounds.width / count.max(1.0);
            let dots = std::iter::successors(Some(0.5), |at| Some(at + 1.0));
            for at in dots.take_while(|at| *at < count) {
                let dot = Rectangle {
                    x: bounds.x + at * room - DOT / 2.0,
                    y: bounds.y + (bounds.height - DOT) / 2.0,
                    width: DOT,
                    height: DOT,
                };
                let round = iced_core::border::rounded(DOT / 2.0);
                fill(dot, round, colors.accent_text().into());
            }
            return;
        }
        let (start, length) = match self.amount {
            Amount::Part(part) => (0.0, part.clamp(0.0, 1.0)),
            Amount::Done => (0.0, 1.0),
            Amount::Unknown => {
                let clock = tree.state.downcast_ref::<Clock>();
                (way(clock.now) * (1.0 - RUNNER), RUNNER)
            }
        };
        // Not for what is no number either.
        if length > 0.0 {
            let bounds = Rectangle {
                x: bounds.x + start * bounds.width,
                width: (length * bounds.width).max(GIRTH),
                ..bounds
            };
            fill(bounds, round, colors.accent_text().into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_runner_goes_to_and_fro() {
        assert!(way(Duration::ZERO) < 0.01);
        assert!((way(TURN / 4) - 0.5).abs() < 0.01);
        assert!(way(TURN / 2) > 0.99);
        assert!(way(TURN) < 0.01);
    }
}

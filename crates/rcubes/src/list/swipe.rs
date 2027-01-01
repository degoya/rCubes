//! Rows that a finger swipes to the left or to the right.

use std::rc::Rc;

use iced_core::text::{self, Paragraph};
use iced_core::{Color, Font, Layout, Point, Rectangle, Shell, Theme, Vector, renderer};

use super::hand::{Slot, State, Touch, Under};
use super::sort::one_line;
use super::{Event, List};
use crate::icon::Glyph;
use crate::look::SwipeStatus;

/// Where a finger goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    /// To the left.
    Left,
    /// To the right.
    Right,
}

/// What swiping a row to a side does, as the row shows it below the finger. See
/// [`List::swipes`](super::List::swipes).
#[derive(Debug, Clone, PartialEq)]
pub struct Swipe {
    icon: Glyph,
    words: String,
    danger: bool,
    color: Option<Color>,
}

impl Swipe {
    /// A sign and a word or two for what it does: "Archive".
    pub fn new(icon: impl Into<Glyph>, words: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            words: words.into(),
            danger: false,
            color: None,
        }
    }

    /// It takes something away, and has the colour for that.
    #[must_use]
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// A colour of its own instead of the accent. The words on it are black or white, whichever reads better.
    #[must_use]
    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }
}

pub(crate) type Swipes<'a> = Rc<dyn Fn(usize, Side) -> Option<Swipe> + 'a>;

/// What a finger does that is no tap any more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Goes {
    /// It scrolls.
    Along,
    /// It moves the columns of a wide table.
    Across,
    /// It swipes the row that it went down on.
    Swipes(Side),
    /// Whatever it does now means nothing.
    Nowhere,
}

/// Twice as far sideways as up or down: anything less is no swipe.
fn is_sideways(way: Vector) -> bool {
    way.x.abs() >= 2.0 * way.y.abs()
}

/// How far a finger is on its way to a side.
fn far(side: Side, way: Vector, width: f32) -> f32 {
    let far = match side {
        Side::Left => -way.x,
        Side::Right => way.x,
    };
    far.clamp(0.0, width.max(0.0))
}

impl<Key, Message, R> List<'_, Key, Message, R>
where
    Key: Ord + Clone + 'static,
    R: iced_core::Renderer,
{
    /// What a finger does that has gone so far from where it went down.
    pub(super) fn goes(&self, on: Option<&Slot<Key>>, way: Vector) -> Goes {
        let across = self.across.as_ref();
        if across.is_some_and(|across| across.scrolls()) && way.x.abs() > way.y.abs() {
            return Goes::Across;
        }
        let swipes = self
            .ways
            .swipes
            .as_ref()
            .filter(|_| self.on_event.is_some());
        let Some(swipes) = swipes.filter(|_| is_sideways(way)) else {
            return Goes::Along;
        };
        let side = if way.x < 0.0 { Side::Left } else { Side::Right };
        let does = match on {
            Some(Slot::Row(row, _)) if *row < self.keys.len() => swipes(*row, side).is_some(),
            _ => false,
        };
        if does {
            Goes::Swipes(side)
        } else {
            Goes::Nowhere
        }
    }

    /// The row that a finger went down on, wherever it is now: its number and its place.
    fn row_of(
        &self,
        state: &State<Key>,
        on: &Under<Key>,
        layout: Layout<'_>,
    ) -> Option<(usize, Rectangle)> {
        let on = on.as_ref()?;
        let mut slots = state.slots.iter().zip(layout.children());
        let (slot, place) = slots.find(|(slot, _)| slot.is(on))?;
        let Slot::Row(row, _) = slot else {
            return None;
        };
        let bounds = place.bounds();
        let height = (bounds.height - self.look.below()).max(0.0);
        Some((*row, Rectangle { height, ..bounds }))
    }

    /// The finger was lifted. Tells the swipe if it went far enough.
    pub(super) fn swiped(
        &self,
        state: &State<Key>,
        touch: &Touch<Key>,
        (side, way): (Side, Vector),
        layout: Layout<'_>,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some((row, place)) = self.row_of(state, &touch.on, layout) else {
            return;
        };
        let does = self.ways.swipes.as_ref();
        let does = does.is_some_and(|swipes| swipes(row, side).is_some());
        if does
            && self.is_ready(side, way, place.width)
            && let Some(key) = self.keys.get(row)
        {
            self.tell(Event::Swiped { key, side }, shell);
        }
    }

    /// Whether lifting the finger does it.
    fn is_ready(&self, side: Side, way: Vector, width: f32) -> bool {
        is_sideways(way) && far(side, way, width) >= self.look.swipe.threshold(width)
    }
}

impl<Key, Message, R> List<'_, Key, Message, R>
where
    Key: Ord + Clone + 'static,
    R: text::Renderer<Font = Font>,
{
    /// The strip that grows from the edge of the row, with what lifting the finger does.
    pub(super) fn draw_swipe(
        &self,
        state: &State<Key>,
        renderer: &mut R,
        theme: &Theme,
        layout: Layout<'_>,
        seen: Rectangle,
    ) {
        let Some(touch) = &state.touch else {
            return;
        };
        let (Goes::Swipes(side), Some(swipes)) = (touch.goes, &self.ways.swipes) else {
            return;
        };
        let Some((row, place)) = self.row_of(state, &touch.on, layout) else {
            return;
        };
        let Some(swipe) = swipes(row, side) else {
            return;
        };
        let (look, way) = (&self.look.swipe, touch.last - touch.from);
        let width = far(side, way, place.width);
        let strip = Rectangle {
            x: match side {
                Side::Left => place.x + place.width - width,
                Side::Right => place.x,
            },
            width,
            ..place
        };
        let Some(clip) = strip.intersection(&seen) else {
            return;
        };
        let status = SwipeStatus {
            ready: self.is_ready(side, way, place.width),
            danger: swipe.danger,
            color: swipe.color,
        };
        let style = look.paint.style(theme, status);
        let size = look.text.unwrap_or_else(|| renderer.default_size());
        let font = look.font.unwrap_or_else(|| renderer.default_font());
        let words = one_line(&*swipe.words, place.height, size, font);
        let wide = R::Paragraph::with_text(words).min_width().ceil();
        let (icon_x, words_x) = match side {
            Side::Left => {
                let at = place.x + place.width - look.sides - look.icon;
                (at, at - look.gap - wide)
            }
            Side::Right => {
                let at = place.x + look.sides;
                (at, at + look.icon + look.gap)
            }
        };
        let middle = place.center_y();
        renderer.with_layer(clip, |renderer| {
            let quad = renderer::Quad {
                bounds: strip,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, style.ground);
            // Not narrowed to the strip: the software renderer does not clip words whose place lies within
            // the layer.
            let room = |x, width| Rectangle { x, width, ..place };
            let sign = one_line(
                swipe.icon.code.to_string(),
                place.height,
                look.icon.into(),
                swipe.icon.font,
            );
            let at = Point::new(icon_x, middle);
            renderer.fill_text(sign, at, style.sign, room(icon_x, look.icon));
            let words = one_line(swipe.words, place.height, size, font);
            let at = Point::new(words_x, middle);
            renderer.fill_text(words, at, style.words, room(words_x, wide));
        });
    }
}

#[cfg(test)]
mod tests;

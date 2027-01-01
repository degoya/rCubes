//! How far the columns of a wide table are moved to the side.

use std::cell::Cell;

use iced_core::widget::Operation;
use iced_core::widget::operation::Scrollable;
use iced_core::widget::operation::scrollable::{AbsoluteOffset, RelativeOffset};
use iced_core::{Layout, Rectangle, Theme, Vector, renderer};

use super::List;
use super::hand::{Slot, State};
use super::widget::Moved;

/// The columns of a table of which the first stay and the others scroll to the side. The head, the rows and
/// what is around them have the same one. All places are measured from where the content of a row begins.
#[derive(Debug)]
pub(crate) struct Across {
    /// Where each column begins and how wide it is while nothing is scrolled.
    places: Vec<(f32, f32)>,
    /// How many of them stay.
    stays: usize,
    gap: f32,
    /// Where the room for the columns ends.
    end: f32,
    /// How far they are moved in the view that is laid out.
    now: Cell<f32>,
    /// Where somebody wants them. Parts of a dot add up here.
    wanted: Cell<f32>,
}

impl Across {
    pub fn new(places: Vec<(f32, f32)>, stays: usize, gap: f32, end: f32) -> Self {
        Self {
            stays: stays.min(places.len()),
            places,
            gap,
            end,
            now: Cell::new(0.0),
            wanted: Cell::new(0.0),
        }
    }

    /// Where the columns that scroll begin.
    pub fn edge(&self) -> f32 {
        let last = self.places.last().map(|(left, width)| left + width);
        let edge = self.places.get(self.stays).map(|(left, _)| *left);
        edge.or(last).unwrap_or(0.0)
    }

    /// How much of them is in sight.
    pub fn page(&self) -> f32 {
        (self.end - self.edge()).max(0.0)
    }

    /// How wide they are together.
    pub fn total(&self) -> f32 {
        let last = self.places.last().map(|(left, width)| left + width);
        (last.unwrap_or(0.0) - self.edge()).max(0.0)
    }

    pub fn farthest(&self) -> f32 {
        (self.total() - self.page()).max(0.0)
    }

    pub fn scrolls(&self) -> bool {
        self.farthest() > 0.5
    }

    pub fn now(&self) -> f32 {
        self.now.get()
    }

    pub fn wanted(&self) -> f32 {
        self.wanted.get()
    }

    /// The view is laid out so far to the side.
    pub fn lay(&self, now: f32, wanted: f32) {
        self.now.set(now);
        self.wanted.set(wanted);
    }

    pub fn go(&self, to: f32) {
        if to.is_finite() {
            self.wanted.set(to.clamp(0.0, self.farthest()));
        }
    }

    pub fn by(&self, by: f32) {
        self.go(self.wanted.get() + by);
    }

    /// Where it has to be so that all of a column is in sight, or as much as there is room for.
    pub fn to_show(&self, column: usize, from: f32) -> f32 {
        let place = self.places.get(column);
        let Some((left, width)) = place.filter(|_| column >= self.stays) else {
            return from;
        };
        let (begin, page) = (left - self.edge(), self.page());
        let (end, width) = (begin + width, *width);
        let to = if width > page {
            from.clamp(begin, end - page)
        } else if begin < from {
            begin
        } else {
            from.max(end - page)
        };
        to.clamp(0.0, self.farthest())
    }

    pub fn show(&self, column: usize) {
        self.go(self.to_show(column, self.wanted.get()));
    }

    /// How far a column is moved to the left now.
    pub fn moved(&self, column: usize) -> f32 {
        if column < self.stays {
            0.0
        } else {
            self.now.get()
        }
    }

    /// How far those that scroll will be moved with the next layout.
    pub fn next(&self) -> f32 {
        self.wanted.get().round()
    }

    /// Whether this column scrolls.
    pub fn is_loose(&self, column: usize) -> bool {
        column >= self.stays && self.scrolls()
    }

    /// The column that begins at or before this place while nothing is scrolled.
    pub fn column_from(&self, left: f32) -> usize {
        let before = self
            .places
            .iter()
            .take_while(|(begin, _)| *begin <= left + 0.5);
        before.count().saturating_sub(1)
    }

    /// Tells an operation what is in the columns that scroll as iced has it: where that would stand, and how
    /// far it is moved. So whoever gives the keyboard to a control in them brings it into sight.
    pub fn report(
        &self,
        window: Rectangle,
        operation: &mut dyn Operation,
        inside: &mut dyn FnMut(&mut dyn Operation),
    ) {
        let content = Rectangle {
            width: window.width + self.farthest(),
            ..window
        };
        // Who has just scrolled them asks at once whether it helped.
        let next = Vector::new(self.next(), 0.0);
        operation.scrollable(None, window, content, next, &mut Shifts(self));
        let now = Vector::new(self.now(), 0.0);
        operation.traverse(&mut |operation| inside(&mut Moved(operation, now)));
    }

    pub fn stays(&self) -> usize {
        self.stays
    }

    /// Where the columns that scroll are to be seen, half of the gaps beside them included. It begins at the
    /// left edge of the content of a row.
    pub fn window(&self) -> (f32, f32) {
        let half = self.gap / 2.0;
        let begin = self.edge() - half;
        (begin, (self.page() + 2.0 * half).max(0.0))
    }

    /// That part of a row whose content begins at `left`.
    pub fn window_in(&self, left: f32, row: Rectangle) -> Rectangle {
        let (begin, width) = self.window();
        Rectangle {
            x: left + begin,
            width,
            ..row
        }
    }
}

/// Scrolls the columns for an operation that brings something in them into sight.
struct Shifts<'s>(&'s Across);

impl Scrollable for Shifts<'_> {
    fn snap_to(&mut self, _: RelativeOffset<Option<f32>>) {}

    fn scroll_to(&mut self, _: AbsoluteOffset<Option<f32>>) {}

    fn scroll_by(&mut self, by: AbsoluteOffset, _: Rectangle, _: Rectangle) {
        self.0.by(by.x);
    }
}

/// A list with columns that scroll, as an operation of iced sees it.
pub(super) struct Both<'s, Key>(pub &'s mut State<Key>, pub &'s Across);

impl<Key> Scrollable for Both<'_, Key> {
    fn snap_to(&mut self, to: RelativeOffset<Option<f32>>) {
        if let Some(x) = to.x {
            self.1.go(x * self.1.farthest());
        }
        self.0.snap_to(to);
    }

    fn scroll_to(&mut self, to: AbsoluteOffset<Option<f32>>) {
        if let Some(x) = to.x {
            self.1.go(x);
        }
        self.0.scroll_to(to);
    }

    fn scroll_by(&mut self, by: AbsoluteOffset, bounds: Rectangle, content: Rectangle) {
        if by.x != 0.0 {
            self.1.by(by.x);
        }
        self.0.scroll_by(by, bounds, content);
    }
}

impl<Key, Message, R> List<'_, Key, Message, R>
where
    R: iced_core::Renderer,
{
    /// The line beside the columns that stay, while something is hidden behind them. It runs beside rows, not
    /// through headings and other words.
    pub(super) fn draw_beside(
        &self,
        state: &State<Key>,
        renderer: &mut R,
        theme: &Theme,
        layout: Layout<'_>,
        (rows, seen): (Rectangle, Rectangle),
    ) {
        let across = self.across.as_ref();
        let across = across.filter(|one| one.scrolls() && one.now() > 0.0 && one.stays() > 0);
        let Some((across, head)) = across.zip(self.beside.as_ref()) else {
            return;
        };
        let mut lines: Vec<Rectangle> = Vec::new();
        for (slot, place) in state.slots.iter().zip(layout.children()) {
            let place = place.bounds();
            if !matches!(slot, Slot::Row(..) | Slot::Draft(_)) {
                continue;
            }
            match lines.last_mut() {
                Some(line) if (line.y + line.height - place.y).abs() < 0.5 => {
                    line.height = place.y + place.height - line.y;
                }
                _ => lines.push(Rectangle {
                    x: (rows.x + self.look.sides + across.window().0).round(),
                    width: 1.0,
                    ..place
                }),
            }
        }
        let color = head.paint.style(theme, ()).line;
        renderer.with_layer(seen, |renderer| {
            for bounds in lines {
                let quad = renderer::Quad {
                    bounds,
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(quad, color);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 100 that stay, then four of 100, with gaps of 10, in a room of 320.
    fn across() -> Across {
        let places = (0..5).map(|at| (at as f32 * 110.0, 100.0)).collect();
        Across::new(places, 1, 10.0, 320.0)
    }

    #[test]
    fn it_goes_as_far_as_the_last_column() {
        let across = across();
        assert_eq!((across.edge(), across.page()), (110.0, 210.0));
        assert_eq!((across.total(), across.farthest()), (430.0, 220.0));
        assert!(across.scrolls());
        across.go(999.0);
        assert_eq!(across.wanted(), 220.0);
        across.by(-20.5);
        across.by(f32::NAN);
        assert_eq!(across.wanted(), 199.5);
        assert_eq!(across.now(), 0.0, "only the layout moves it");
    }

    #[test]
    fn a_column_comes_into_sight_by_the_shortest_way() {
        let across = across();
        assert_eq!(across.to_show(0, 50.0), 50.0, "it is always there");
        assert_eq!(across.to_show(1, 50.0), 0.0);
        assert_eq!(across.to_show(2, 50.0), 50.0);
        assert_eq!(across.to_show(3, 0.0), 110.0);
        assert_eq!(across.to_show(4, 0.0), 220.0);
        // Wider than the room: from its beginning on, and it stays where nothing else is in sight.
        let wide = Across::new(vec![(0.0, 100.0), (110.0, 900.0)], 1, 10.0, 320.0);
        assert_eq!(wide.to_show(1, 0.0), 0.0);
        assert_eq!(wide.to_show(1, 300.0), 300.0);
        assert_eq!(wide.column_from(130.0), 1);
        assert_eq!(wide.column_from(0.0), 0);
    }
}

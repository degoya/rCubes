//! A block with pictures on the page: what is drawn where, and what a point means.

use iced_core::Point;
use iced_core::Rectangle;
use iced_widget::graphics::text::Paragraph;

use super::{
    super::{Piece, Row, Screen, View, place::pieces, raised::Raised},
    Flow,
};

/// The paragraphs of `raised`, seen from `corner`.
fn raised_at(raised: &[Raised], corner: Point) -> impl Iterator<Item = (Point, &Paragraph)> {
    let at = move |one: &Raised| Point::new(corner.x + one.at.x, corner.y + one.at.y);
    raised.iter().map(move |one| (at(one), &one.paragraph))
}

impl Row {
    /// The text's corner on the page.
    fn corner(&self) -> Point {
        Point::new(self.left, self.top + self.head)
    }

    fn on_page(&self, place: Rectangle) -> Rectangle {
        let corner = self.corner();
        Rectangle {
            x: place.x + corner.x,
            y: place.y + corner.y,
            ..place
        }
    }

    /// The pictures of the block: the byte each stands at, and where it is drawn.
    pub fn pictures(&self) -> impl Iterator<Item = (usize, Rectangle)> {
        let parts = self.flow.iter().flat_map(|flow| &flow.parts);
        parts.filter_map(|part| Some((part.from, self.on_page(part.picture()?))))
    }

    /// The paragraphs of the block, and the corner each is drawn at.
    pub fn paragraphs(&self) -> impl Iterator<Item = (Point, &Paragraph)> {
        let whole = self
            .flow
            .is_none()
            .then(|| (self.corner(), &self.paragraph));
        let parts = self.flow.iter().flat_map(|flow| &flow.parts);
        let parts = parts.flat_map(|part| {
            let corner = self.corner();
            let at = Point::new(corner.x + part.x, corner.y + part.top);
            let words = part.words.iter().map(move |words| (at, words));
            words.chain(raised_at(&part.raised, at))
        });
        let raised = raised_at(&self.raised, self.corner());
        whole.into_iter().chain(raised).chain(parts)
    }

    /// The caret in a block with pictures.
    pub(in crate::rich::view) fn caret_in_flow(
        &self,
        offset: usize,
        upstream: bool,
    ) -> Option<Rectangle> {
        let caret = self.flow.as_ref()?.caret(offset, upstream)?;
        Some(self.on_page(caret))
    }

    /// The place nearest to `point` in a block with pictures.
    pub(in crate::rich::view) fn hit_in_flow(&self, point: Screen) -> Option<(usize, bool)> {
        let corner = self.corner();
        let point = Point::new(point.x - corner.x, point.y - corner.y);
        self.flow.as_ref()?.hit(point)
    }

    /// [`Row::pieces`] of a block with pictures: of its words, a picture is none.
    pub(in crate::rich::view) fn pieces_in_flow(
        &self,
        flow: &Flow,
        (from, to): (usize, usize),
        (first, last): (f32, f32),
    ) -> Vec<Piece> {
        let corner = self.corner();
        let mut found = Vec::new();
        for part in &flow.parts {
            let Some(words) = &part.words else { continue };
            let top = corner.y + part.top;
            let is_out = top + part.height() < first || top > last;
            if is_out || part.to <= from || part.from >= to {
                continue;
            }
            let (from, to) = (from.saturating_sub(part.from), to - part.from);
            for run in words.buffer().layout_runs() {
                let own = pieces(&run, from, to).into_iter();
                found.extend(own.map(|(x, width)| Piece {
                    bounds: Rectangle {
                        x: corner.x + part.x + x,
                        y: top,
                        width,
                        height: part.height(),
                    },
                    baseline: top + part.above,
                }));
            }
        }
        found
    }
}

impl View {
    /// The picture under `point`: its block and the byte it stands at.
    #[must_use]
    pub fn picture_at(&self, point: Screen) -> Option<(usize, usize)> {
        self.rows.iter().enumerate().find_map(|(at, row)| {
            let mut pictures = row.pictures();
            let under = pictures.find(|(_, place)| place.contains(point));
            under.map(|(offset, _)| (at, offset))
        })
    }

    /// Where the line of the screen with the place `offset` of the block `at` starts and ends,
    /// from above, in a block with pictures: it is higher than the caret beside one.
    pub(in crate::rich::view) fn line_box(&self, at: usize, offset: usize) -> Option<(f32, f32)> {
        let row = self.rows.get(at)?;
        let line = row.flow.as_ref()?.line(offset, self.upstream)?;
        let top = row.corner().y + line.top;
        Some((top, top + line.height))
    }
}

//! What stands beside the link under the pointer: where it goes, and what is wrong with it.

use iced_core::text::{Paragraph as _, Renderer};
use iced_core::{Border, Color, Font, Pixels, Point, Rectangle, Size, alignment, renderer, text};
use iced_widget::graphics::text::Paragraph;

use super::Pane;
use crate::look::RichStyle;

/// The most it is wide, and the room around its words.
const WIDTH: f32 = 420.0;
const PAD: f32 = 8.0;
/// Between the link and it.
const GAP: f32 = 4.0;
const SIZE: f32 = 12.0;

impl<Message, R> Pane<'_, Message, R>
where
    R: Renderer<Font = Font, Paragraph = Paragraph>,
{
    /// Draws the words beside the link under `at`. `danger` is the colour of a warning.
    pub(super) fn paint_hint(
        &self,
        renderer: &mut R,
        style: &RichStyle,
        danger: Color,
        bounds: Rectangle,
        at: Point,
    ) {
        let (Some(hint), Some(link)) = (&self.editor.hint, self.link_under(bounds, at)) else {
            return;
        };
        let words = crate::rich::Link {
            text: link.words,
            target: link.target.to_string(),
        };
        let room = (bounds.width - 2.0 * PAD).clamp(1.0, WIDTH) - 2.0 * PAD;
        let font = self.editor.look.font;
        let endless = Size::new(room, f32::INFINITY);
        let lines: Vec<(String, bool, Size)> = hint(&words)
            .into_iter()
            .map(|(words, warns)| {
                let size = Paragraph::with_text(line(words.as_str(), font, endless)).min_bounds();
                (words, warns, size)
            })
            .collect();
        if lines.is_empty() {
            return;
        }
        let taken = lines.iter().map(|(_, _, size)| *size);
        let (width, height) = taken.fold((0.0_f32, 0.0), |(width, height), line| {
            (width.max(line.width), height + line.height)
        });
        let (width, height) = (width + 2.0 * PAD, height + 2.0 * PAD);
        let piece = self.on_screen(link.piece, bounds);
        // Under the link, over it where the sheet ends.
        let below = piece.y + piece.height + GAP;
        let y = if below + height > bounds.y + bounds.height {
            (piece.y - GAP - height).max(bounds.y)
        } else {
            below
        };
        let last = (bounds.x + bounds.width - width - PAD).max(bounds.x);
        let card = Rectangle {
            x: piece.x.min(last),
            y,
            width,
            height,
        };
        renderer.with_layer(bounds, |renderer| {
            let quad = renderer::Quad {
                bounds: card,
                border: Border {
                    width: 1.0,
                    ..style.border
                },
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, style.ground);
            let mut top = card.y + PAD;
            for (words, warns, size) in lines {
                let color = if warns { danger } else { style.text };
                let at = Point::new(card.x + PAD, top);
                // As wide as it was measured with, or its last word may break once more.
                let bounds = Size::new(room, size.height);
                renderer.fill_text(line(words, font, bounds), at, color, card);
                top += size.height;
            }
        });
    }
}

fn line<T>(content: T, font: Font, bounds: Size) -> text::Text<T> {
    text::Text {
        content,
        bounds,
        size: Pixels(SIZE),
        line_height: text::LineHeight::default(),
        font,
        align_x: text::Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::WordOrGlyph,
    }
}

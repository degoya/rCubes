//! A block's text as iced sets it: its letters in their formats, its lines as high as they are
//! chosen to be.

use std::ops::Range;

use iced_core::Color;
use iced_core::Font;
use iced_core::Pixels;
use iced_core::Size;
use iced_core::alignment;
use iced_core::text;
use iced_core::text::Paragraph as _;
use iced_widget::graphics::text::Paragraph;

use super::{LINE_HEIGHT, Look, letters::span, raised};
use crate::rich::doc::{self, Block, DEFAULT_SIZE};

/// The text of `block` as a paragraph of a width, an alignment and a way to break its lines;
/// `behind`: what the block is painted with.
pub(super) fn set(
    block: &Block,
    behind: Option<doc::Color>,
    look: &Look,
    way: (f32, text::Alignment, text::Wrapping),
) -> Paragraph {
    let raised = raised::runs(block);
    let is_raised = |run: &Range<usize>| {
        raised
            .binary_search_by_key(&run.start, |(one, _)| one.start)
            .is_ok()
    };
    let runs = block.runs();
    let spans: Vec<text::Span<'_, (), Font>> = runs
        .map(|(run, format)| {
            let hidden = is_raised(&run);
            let span = span(&block.text()[run], format, behind, look);
            if hidden {
                // It keeps its room; `raised` draws it.
                span.color(Color::TRANSPARENT)
            } else {
                span
            }
        })
        .collect();
    let para = &block.shape.para;
    // An empty heading is as high as its first letter will be.
    let own = para.style.look().filter(|_| block.is_empty());
    let size = own.map_or(DEFAULT_SIZE, |own| own.size);
    let high = f32::from(para.line.unwrap_or(100)) / 100.0;
    lay_out(&spans, way, (size, high, look.font))
}

/// `spans` as a paragraph of a width, an alignment and a way to break its lines; `size` of a line
/// without letters, and how `high` a line is over the usual.
pub(super) fn lay_out(
    spans: &[text::Span<'_, (), Font>],
    (width, align_x, wrapping): (f32, text::Alignment, text::Wrapping),
    (size, high, font): (u16, f32, Font),
) -> Paragraph {
    Paragraph::with_spans(text::Text {
        content: spans,
        bounds: Size::new(width, f32::INFINITY),
        size: Pixels(f32::from(size)),
        line_height: text::LineHeight::Relative(LINE_HEIGHT * high),
        font,
        align_x,
        align_y: alignment::Vertical::Top,
        shaping: text::Shaping::Advanced,
        wrapping,
    })
}

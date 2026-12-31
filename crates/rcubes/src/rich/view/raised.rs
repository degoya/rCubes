//! Superscript and subscript on the screen. iced sets all letters of a line on one
//! baseline, so the raised ones are laid out twice: small in their line, where they take their
//! room but are not seen, and once more by themselves, drawn above or below the line. Everything
//! else - the caret, the selection, a click - goes by the first of the two.

use std::ops::Range;

use iced_core::Font;
use iced_core::Point;
use iced_core::text;
use iced_widget::graphics::text::Paragraph;
use iced_widget::graphics::text::cosmic_text::LayoutRun;

use super::{
    Look, lay_out,
    letters::span,
    place::{bytes, pieces},
};
use crate::rich::doc::{Align, Block, Color, DEFAULT_SIZE, Format, Script, picture};

/// The size of raised letters over that of the text around them.
pub const SMALLER: f32 = Script::SMALLER;

/// The most pieces of a text that are raised; with more of them all stand on the line.
pub const MAX_PIECES: usize = 500;

/// Raised letters laid out; their place is seen from the paragraph's corner.
#[derive(Debug, Clone)]
pub struct Raised {
    pub at: Point,
    pub paragraph: Paragraph,
}

/// How far letters in `format` are drawn above the line; below it is less than nothing.
#[must_use]
pub fn rise(format: &Format) -> f32 {
    let size = f32::from(format.size.unwrap_or(DEFAULT_SIZE));
    format.script.map_or(0.0, |script| size * script.rise())
}

/// Whether `c` may be drawn in colours of its own: it would be seen in both places.
#[must_use]
pub fn is_coloured(c: char) -> bool {
    matches!(
        c,
        '\u{2190}'..='\u{2bff}' | '\u{3030}' | '\u{303d}' | '\u{3297}' | '\u{3299}'
    ) || matches!(
        c,
        '\u{fe0f}' | '\u{20e3}' | '\u{a9}' | '\u{ae}' | '\u{1f000}'..='\u{1faff}'
    ) || c == picture::MARK
}

/// Whether the run `words` in `format` is drawn above or below its line.
#[must_use]
pub fn is_raised(words: &str, format: &Format) -> bool {
    format.script.is_some() && !words.contains(is_coloured)
}

/// How many pieces `words` are laid out in: the blanks of a justified line are wider, so there
/// each word stands for itself.
#[must_use]
pub fn pieces_of(words: &str, justified: bool) -> usize {
    if justified {
        words.split_whitespace().count()
    } else {
        1
    }
}

/// The raised runs of `block`; none when there are too many.
pub(super) fn runs(block: &Block) -> Vec<(Range<usize>, &Format)> {
    let text = block.text();
    let raised = block.runs();
    let raised = raised.filter(|(run, format)| is_raised(&text[run.clone()], format));
    let raised: Vec<_> = raised.collect();
    let justified = block.shape.align == Align::Justify;
    let pieces = |(run, _): &(Range<usize>, _)| pieces_of(&text[run.clone()], justified);
    let count: usize = raised.iter().map(pieces).sum();
    if count > MAX_PIECES {
        return Vec::new();
    }
    raised
}

/// The raised letters of `block`, which `laid` shows; `lines`: where each line of its text
/// starts.
pub(super) fn over(
    block: &Block,
    laid: &Paragraph,
    lines: &[usize],
    (behind, look): (Option<Color>, &Look),
) -> Vec<Raised> {
    let raised = runs(block);
    let places: Vec<_> = raised
        .iter()
        .map(|(run, format)| (run.clone(), rise(format)))
        .collect();
    let justified = block.shape.align == Align::Justify;
    lift(laid, (lines, justified, look.font), &places, |at, words| {
        span(words, raised[at].1, behind, look)
    })
}

/// The runs `raised` of the text `laid` shows by themselves, each with how far it stands above
/// its line; `lines`: where each line of the text starts, and whether they are justified;
/// `letters`: how words of the run at a place look.
pub fn lift<F>(
    laid: &Paragraph,
    (lines, justified, font): (&[usize], bool, Font),
    raised: &[(Range<usize>, f32)],
    letters: F,
) -> Vec<Raised>
where
    F: for<'a> Fn(usize, &'a str) -> text::Span<'a, (), Font>,
{
    let mut found = Vec::new();
    if raised.is_empty() {
        return found;
    }
    for line in laid.buffer().layout_runs() {
        let start = lines.get(line.line_i).copied().unwrap_or_default();
        let (from, to) = bytes(&line);
        if from >= to {
            continue;
        }
        let (from, to) = (start + from, start + to);
        let first = raised.partition_point(|(run, _)| run.end <= from);
        let here = raised.iter().enumerate().skip(first);
        for (at, (run, rise)) in here.take_while(|(_, (run, _))| run.start < to) {
            let here = run.start.max(from) - start..run.end.min(to) - start;
            let Some(words) = line.text.get(here.clone()) else {
                continue;
            };
            let parts: Vec<&str> = if justified {
                words.split_whitespace().collect()
            } else {
                vec![words]
            };
            for part in parts {
                let from = here.start + (part.as_ptr() as usize - words.as_ptr() as usize);
                let within = from..from + part.len();
                found.extend(stand(&line, within, letters(at, part), (*rise, font)));
            }
        }
    }
    found
}

/// The letters `within` of `line` by themselves, `rise` above where they stand.
fn stand(
    line: &LayoutRun<'_>,
    within: Range<usize>,
    one: text::Span<'_, (), Font>,
    (rise, font): (f32, Font),
) -> Option<Raised> {
    let places = pieces(line, within.start, within.end);
    let x = places.iter().map(|(x, _)| *x).reduce(f32::min)?;
    let way = (
        f32::INFINITY,
        text::Alignment::Default,
        text::Wrapping::None,
    );
    let paragraph = lay_out(&[one], way, (DEFAULT_SIZE, 1.0, font));
    let own = paragraph.buffer().layout_runs().next()?.line_y;
    Some(Raised {
        at: Point::new(x, line.line_y - own - rise),
        paragraph,
    })
}

#[cfg(test)]
#[path = "../raised_tests.rs"]
mod tests;

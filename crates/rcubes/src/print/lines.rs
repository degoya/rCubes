//! Where the lines of a text end on paper.

use std::collections::HashMap;

use iced_core::text::{Renderer, Shaping};
use iced_core::{Font, Pixels};

use crate::float::paint;

/// The lines of a text on paper, each no wider than `width`, in points. A new line of the text begins
/// a new one here.
///
/// The program calls it once, to know how many pages there are, and then paints each line by itself.
/// So the lines end at the same words at each zoom, and in the file for the printer, too. A canvas
/// that breaks the text itself may end them elsewhere when it is enlarged.
///
/// `R` is the renderer of the program, mostly `iced::Renderer`.
pub fn lines<R: Renderer<Font = Font>>(
    text: &str,
    width: f32,
    size: impl Into<Pixels>,
    font: Font,
) -> Vec<String> {
    let set = (sane(size), font, Shaping::Advanced);
    broken(text, width, |word| paint::width::<R>(word, set))
}

/// The text engine stops the program at a size of 0.
pub(super) fn sane(size: impl Into<Pixels>) -> Pixels {
    let size = size.into().0;
    Pixels(if size.is_finite() {
        size.clamp(0.1, 10_000.0)
    } else {
        1.0
    })
}

/// The lines of a text, with what says how wide some words are.
pub(super) fn broken(text: &str, width: f32, measure: impl Fn(&str) -> f32) -> Vec<String> {
    // Many words come again and again.
    let mut known: HashMap<&str, f32> = HashMap::new();
    let mut wide = |word| *known.entry(word).or_insert_with(|| measure(word));
    // A space at the end of a line has no width, so it is measured between two letters.
    let space = measure("n n") - measure("nn");
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        let mut used = 0.0;
        for (nth, word) in paragraph.split(' ').enumerate() {
            let own = wide(word);
            let before = if nth == 0 { 0.0 } else { space };
            if used + before + own <= width {
                if nth > 0 {
                    line.push(' ');
                }
                line.push_str(word);
                used += before + own;
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            if own <= width {
                line.push_str(word);
                used = own;
                continue;
            }
            // A word longer than a line ends anywhere.
            used = 0.0;
            for (at, letter) in word.char_indices() {
                let own = wide(&word[at..at + letter.len_utf8()]);
                if used + own > width && !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                    used = 0.0;
                }
                line.push(letter);
                used += own;
            }
        }
        lines.push(line);
    }
    lines
}

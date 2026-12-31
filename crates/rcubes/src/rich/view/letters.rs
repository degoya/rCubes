//! How the letters of a run look on the screen: its font, and its colour as far as it reads there.

use std::cell::Cell;

use iced_core::Color;
use iced_core::Font;
use iced_core::Pixels;
use iced_core::font::Family;
use iced_core::font::Style;
use iced_core::font::Weight;
use iced_core::text;

use super::{LINE_HEIGHT, Look, raised::SMALLER, shade};
use crate::rich::doc::{self, DEFAULT_SIZE, Format};

/// How far apart the parts of a colour are at least, for it to be more than a grey.
const HUE: u8 = 24;

/// The least contrast a colour of the text is drawn with; below it a lighter or darker shade of
/// it is, and for a grey the page's own colour.
const LEGIBLE: f32 = 3.0;

/// A colour of the document as iced's.
#[must_use]
pub fn colour(color: doc::Color) -> Color {
    // fixed-colour: that of the document
    Color::from_rgb8(color.r, color.g, color.b)
}

/// `color` as it is drawn on `ground`. One that would not be read there is drawn in a shade of it
/// that is, so dark red chosen on the dark page still shows as red; a grey - black
/// text pasted into the dark page - is none: it takes the page's text colour. The document keeps
/// the colour.
pub(super) fn legible(color: doc::Color, ground: Color) -> Option<Color> {
    let drawn = colour(color);
    if shade::reads(drawn, ground) >= LEGIBLE {
        return Some(drawn);
    }
    let sides = [color.r, color.g, color.b];
    let grey = sides.iter().max().zip(sides.iter().min());
    let grey = grey.is_some_and(|(most, least)| most - least < HUE);
    (!grey).then(|| shade::legible(drawn, ground, LEGIBLE))
}

/// The theme's colour of links, where it reads on `ground`.
fn link_on(link: Color, ground: Color) -> Option<Color> {
    let [r, g, b, _] = link.into_rgba8();
    legible(doc::Color { r, g, b }, ground)
}

pub(super) fn font(format: &Format, own: Font) -> Font {
    let family = format
        .face
        .map_or(own.family, |face| Family::Name(face.name()));
    Font {
        weight: if format.bold {
            Weight::Bold
        } else {
            Weight::Normal
        },
        style: if format.italic && has_italics() {
            Style::Italic
        } else {
            Style::Normal
        },
        // A face without an italic of its own would stand upright.
        family: if format.italic {
            slanted(family)
        } else {
            family
        },
        ..own
    }
}

/// Whether there is an italic font at all. Where none is, iced ends the program as soon as it is
/// asked for one, so the letters stay upright then.
fn has_italics() -> bool {
    use iced_widget::graphics::text::{Version, cosmic_text::fontdb, font_system};

    thread_local! {
        static KNOWN: Cell<Option<(Version, bool)>> = const { Cell::new(None) };
    }
    let Ok(mut fonts) = font_system().write() else {
        return false;
    };
    let version = fonts.version();
    if let Some((known, has)) = KNOWN.get()
        && known == version
    {
        return has;
    }
    let is_italic = |face: &fontdb::FaceInfo| {
        face.style == fontdb::Style::Italic && face.stretch == fontdb::Stretch::Normal
    };
    let has = fonts.raw().db().faces().any(is_italic);
    KNOWN.set(Some((version, has)));
    has
}

/// Fonts without an italic of their own, and the one that has it for them: a renderer finds no
/// slanted letters in them and draws upright ones.
fn slanted(family: Family) -> Family {
    match family {
        Family::Name(name) if name.eq_ignore_ascii_case("Segoe UI Variable") => {
            Family::Name("Segoe UI")
        }
        _ => family,
    }
}

/// The page's text on a colour of the document: black or white, what reads.
#[must_use]
pub fn ink_on(ground: doc::Color) -> Color {
    // fixed-colour: on a colour of the document, which no theme knows
    let black = doc::Color { r: 0, g: 0, b: 0 };
    legible(black, colour(ground)).unwrap_or(Color::WHITE) // fixed-colour: the same
}

/// The colour letters in `format` are drawn in, none for the page's; `behind`: what the block is
/// painted with.
pub(super) fn ink(format: &Format, behind: Option<doc::Color>, look: &Look) -> Option<Color> {
    let mark = format.highlight.or(behind);
    let ground = mark.map_or(look.surface, colour);
    let color = match (format.color, &format.link) {
        (Some(color), _) => legible(color, ground),
        (None, Some(_)) => link_on(look.link, ground),
        (None, None) => None,
    };
    color.or(mark.map(ink_on))
}

/// `behind`: what the block is painted with.
pub(super) fn span<'a>(
    text: &'a str,
    format: &Format,
    behind: Option<doc::Color>,
    look: &Look,
) -> text::Span<'a, (), Font> {
    let mut span = text::Span::new(text)
        .font(font(format, look.font))
        .color_maybe(ink(format, behind, look));
    if format.script.is_some() {
        // Smaller letters in a line as high as it was.
        let size = f32::from(format.size.unwrap_or(DEFAULT_SIZE));
        let line = text::LineHeight::Absolute(Pixels(size * LINE_HEIGHT));
        span = span.size(size * SMALLER).line_height(line);
    } else if let Some(size) = format.size {
        span = span.size(f32::from(size));
    }
    span
}

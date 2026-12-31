//! Where a style puts an element: margins, padding, line height, the first line's
//! indent, the size of the text with all its units, the fonts in their order, a border's width
//! and colour. What a page laid out as its sender meant needs beyond the look of
//! [`Style`](crate::rich::html::css::Style). Read from the same checked declarations, each value bounded.

use std::sync::Arc;

use crate::rich::doc::Color;
use crate::rich::html::css::{self, Length};
use crate::rich::html::{Element, Tag};

/// Hundredths of a pixel.
pub type Cents = i32;

/// A pixel.
pub const PX: Cents = 100;

/// The furthest any distance goes, either way: 1 000 pixels. What is drawn is bounded again by
/// the page (`page`).
const MAX_SPACE: f64 = 100_000.0;

/// The longest list of fonts kept, in bytes.
const MAX_FONTS: usize = 256;

/// A distance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Space {
    Px(Cents),
    /// Hundredths of the text's size.
    Em(Cents),
    /// Hundredths of a percent of the room there is.
    Percent(Cents),
    Auto,
}

/// How high a line is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LineHeight {
    /// As the font says.
    #[default]
    Normal,
    /// Hundredths of the text's size.
    Times(Cents),
    Px(Cents),
}

/// The size of text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSize {
    Px(Cents),
    /// Hundredths of the size around it.
    Em(Cents),
}

/// The mark of a list's items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListStyle {
    None,
    Disc,
    Circle,
    Square,
    Decimal,
    Alpha,
    UpperAlpha,
    Roman,
    UpperRoman,
}

/// How an element stands among the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    Inline,
    InlineBlock,
    Block,
}

/// What a style says about places; `None` is "nothing said". Sides are top, right, bottom, left.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[expect(clippy::struct_excessive_bools, reason = "independent switches")]
pub struct Layout {
    pub margin: [Option<Space>; 4],
    pub padding: [Option<Space>; 4],
    /// The width of each side's line in pixels, and its colour.
    pub line: [Option<u8>; 4],
    pub line_color: [Option<Color>; 4],
    pub line_height: Option<LineHeight>,
    /// `text-indent`; less than nothing hangs the first line out.
    pub indent: Option<Space>,
    pub size: Option<TextSize>,
    /// The fonts named, in their order, parted by commas, in lower case.
    pub fonts: Option<Arc<str>>,
    pub width: Option<Length>,
    pub height: Option<Length>,
    pub max_width: Option<Length>,
    pub nowrap: bool,
    pub list: Option<ListStyle>,
    pub display: Option<Display>,
    /// `border-collapse: collapse`.
    pub collapse: bool,
    /// `text-decoration: none`, on a link.
    pub plain: bool,
    /// A table's `cellspacing` and `cellpadding`.
    pub cell_spacing: Option<u8>,
    pub cell_padding: Option<u8>,
    /// A table's `border` attribute: its cells have a line each.
    pub cell_lines: bool,
    /// An `align` attribute, which also moves the tables and blocks inside.
    pub centred: bool,
    /// The number an ordered list starts with.
    pub start: Option<u16>,
}

/// A number and the unit behind it.
fn number(value: &str) -> Option<(f64, &str)> {
    let end = value
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+')))
        .unwrap_or(value.len());
    let number: f64 = value[..end].parse().ok()?;
    number.is_finite().then(|| (number, value[end..].trim()))
}

fn cents(value: f64) -> Cents {
    (value * 100.0).round().clamp(-MAX_SPACE, MAX_SPACE) as Cents
}

/// The pixels of a unit that is the same everywhere.
fn pixels(unit: &str) -> Option<f64> {
    Some(match unit {
        "px" | "" => 1.0,
        "pt" => 4.0 / 3.0,
        "pc" | "rem" => 16.0,
        "in" => 96.0,
        "cm" => 96.0 / 2.54,
        "mm" => 96.0 / 25.4,
        _ => return None,
    })
}

/// A distance of CSS, `auto` included; a number alone is pixels.
#[must_use]
pub fn space(value: &str) -> Option<Space> {
    let value = value.trim();
    if value == "auto" {
        return Some(Space::Auto);
    }
    let (number, unit) = number(value)?;
    match unit {
        "em" => Some(Space::Em(cents(number))),
        "ex" | "ch" => Some(Space::Em(cents(number / 2.0))),
        "%" => Some(Space::Percent(cents(number))),
        unit => Some(Space::Px(cents(number * pixels(unit)?))),
    }
}

/// A distance that is not less than nothing.
fn room(value: &str) -> Option<Space> {
    match space(value)? {
        Space::Px(n) | Space::Em(n) | Space::Percent(n) if n < 0 => None,
        Space::Auto => None,
        room => Some(room),
    }
}

/// One to four values, as CSS spreads them over the sides.
fn sides<T: Copy>(value: &str, read: impl Fn(&str) -> Option<T>) -> Option<[T; 4]> {
    let mut found = [None; 4];
    for (count, word) in value.split_whitespace().enumerate() {
        *found.get_mut(count)? = Some(read(word)?);
    }
    let [a, b, c, d] = found;
    let a = a?;
    let b = b.unwrap_or(a);
    let c = c.unwrap_or(a);
    Some([a, b, c, d.unwrap_or(b)])
}

/// The size of text: a length, a share of the size around, or a word.
#[must_use]
pub fn text_size(value: &str) -> Option<TextSize> {
    let px = |px| Some(TextSize::Px(px * PX));
    match value {
        "xx-small" => return px(9),
        "x-small" => return px(10),
        "small" => return px(13),
        "medium" => return px(16),
        "large" => return px(18),
        "x-large" => return px(24),
        "xx-large" => return px(32),
        "smaller" => return Some(TextSize::Em(83)),
        "larger" => return Some(TextSize::Em(120)),
        _ => {}
    }
    match room(value)? {
        Space::Px(px) => Some(TextSize::Px(px)),
        Space::Em(em) => Some(TextSize::Em(em)),
        Space::Percent(percent) => Some(TextSize::Em(percent / 100)),
        Space::Auto => None,
    }
}

fn line_height(value: &str) -> Option<LineHeight> {
    if value == "normal" {
        return Some(LineHeight::Normal);
    }
    if let Ok(times) = value.parse::<f64>() {
        return (times.is_finite() && times >= 0.0).then(|| LineHeight::Times(cents(times)));
    }
    Some(match room(value)? {
        Space::Px(px) => LineHeight::Px(px),
        Space::Em(em) => LineHeight::Times(em),
        Space::Percent(percent) => LineHeight::Times(percent / 100),
        Space::Auto => return None,
    })
}

/// The fonts of a `font-family` in their order: plain names only.
#[must_use]
pub fn fonts(value: &str) -> Option<Arc<str>> {
    let mut out = String::new();
    for name in value.split(',') {
        let name = name.trim().trim_matches(['"', '\'']).trim();
        let plain = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'));
        if plain && out.len() + name.len() < MAX_FONTS {
            if !out.is_empty() {
                out.push(',');
            }
            out.extend(name.chars().flat_map(char::to_lowercase));
        }
    }
    (!out.is_empty()).then(|| out.into())
}

/// The mark a list's `type` or `list-style` names.
#[must_use]
pub fn list_style(value: &str) -> Option<ListStyle> {
    value.split_whitespace().find_map(|word| {
        Some(match word {
            "none" => ListStyle::None,
            "disc" => ListStyle::Disc,
            "circle" => ListStyle::Circle,
            "square" => ListStyle::Square,
            "decimal" | "1" => ListStyle::Decimal,
            "lower-alpha" | "lower-latin" | "a" => ListStyle::Alpha,
            "upper-alpha" | "upper-latin" | "A" => ListStyle::UpperAlpha,
            "lower-roman" | "i" => ListStyle::Roman,
            "upper-roman" | "I" => ListStyle::UpperRoman,
            _ => return None,
        })
    })
}

/// The width of a border's line, at most 20 pixels.
fn thickness(word: &str) -> Option<u8> {
    match word {
        "thin" => return Some(1),
        "medium" => return Some(3),
        "thick" => return Some(5),
        _ => {}
    }
    match room(word)? {
        Space::Px(0) => Some(0),
        // A hairline is a line all the same.
        Space::Px(px) => Some((px + PX / 2).div_euclid(PX).clamp(1, 20) as u8),
        _ => None,
    }
}

/// The width and the colour of `border: 1px solid red`, in any order.
fn line(layout: &mut Layout, sides: &[usize], value: &str) {
    let mut color = None;
    let mut width = None;
    for word in words(value) {
        width = width.or_else(|| thickness(word));
        color = color.or_else(|| css::color(word));
    }
    for &side in sides {
        // Without a width a line is as wide as `medium`; mail means a thin one.
        layout.line[side] = Some(width.unwrap_or(1));
        layout.line_color[side] = color;
    }
}

/// The words of a value; what stands in brackets is one.
fn words(value: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0_i32;
    value
        .split(move |c: char| {
            depth += i32::from(c == '(') - i32::from(c == ')');
            depth == 0 && c.is_whitespace()
        })
        .filter(|word| !word.is_empty())
}

/// `font: italic bold 11pt/1.5 Arial, sans-serif`: its size, line height and fonts.
fn font(layout: &mut Layout, value: &str) {
    let mut rest = value;
    while let Some(word) = rest.split_whitespace().next() {
        let at = rest.find(word).unwrap_or(0) + word.len();
        rest = &rest[at..];
        let (size, height) = word.split_once('/').unwrap_or((word, ""));
        let numeric = size.starts_with(|c: char| c.is_ascii_digit() || c == '.');
        // `font: 700 12px ...`: a weight has no unit.
        if numeric && size.parse::<f64>().is_ok() {
            continue;
        }
        if let Some(size) = text_size(size) {
            layout.size = Some(size);
            layout.line_height = line_height(height).or(Some(LineHeight::Normal));
            layout.fonts = fonts(rest).or(layout.fonts.take());
            return;
        }
    }
}

const ALL: [usize; 4] = [0, 1, 2, 3];

/// The side a `...-top` or so names.
fn side(name: &str) -> Option<usize> {
    ["top", "right", "bottom", "left"]
        .iter()
        .position(|side| *side == name)
}

/// The first colour among the words of a `background`.
pub(crate) fn background(value: &str) -> Option<Color> {
    words(value).find_map(css::color)
}

/// One declaration, its value in lower case and checked (`css::checked`).
pub(crate) fn apply(layout: &mut Option<Box<Layout>>, name: &str, value: &str) {
    let known = name.starts_with("margin")
        || name.starts_with("padding")
        || name.starts_with("border")
        || name.starts_with("list-style")
        || name.starts_with("text-decoration")
        || matches!(
            name,
            "line-height"
                | "text-indent"
                | "font-size"
                | "font-family"
                | "font"
                | "width"
                | "height"
                | "max-width"
                | "white-space"
                | "display"
        );
    if !known {
        return;
    }
    let layout = layout.get_or_insert_default();
    match name {
        "margin" => {
            if let Some(all) = sides(value, space) {
                layout.margin = all.map(Some);
            }
        }
        "padding" => {
            if let Some(all) = sides(value, room) {
                layout.padding = all.map(Some);
            }
        }
        "line-height" => layout.line_height = line_height(value).or(layout.line_height),
        "text-indent" => {
            layout.indent = space(value)
                .filter(|one| *one != Space::Auto)
                .or(layout.indent);
        }
        "font-size" => layout.size = text_size(value).or(layout.size),
        "font-family" => layout.fonts = fonts(value).or(layout.fonts.take()),
        "font" => font(layout, value),
        "width" => layout.width = css::length(value),
        "height" => layout.height = css::length(value),
        "max-width" => layout.max_width = css::length(value),
        "white-space" => layout.nowrap = value == "nowrap",
        "display" => {
            layout.display = match value {
                "inline" => Some(Display::Inline),
                "inline-block" => Some(Display::InlineBlock),
                "block" => Some(Display::Block),
                _ => None,
            };
        }
        "list-style" | "list-style-type" => layout.list = list_style(value).or(layout.list),
        "text-decoration" | "text-decoration-line" => layout.plain = value.contains("none"),
        "border" => line(layout, &ALL, value),
        "border-collapse" => layout.collapse = value == "collapse",
        "border-spacing" => {
            layout.cell_spacing = value.split_whitespace().next().and_then(thickness);
        }
        "border-width" => {
            if let Some(all) = sides(value, thickness) {
                layout.line = all.map(Some);
            }
        }
        "border-color" => {
            if let Some(all) = sides(value, css::color) {
                layout.line_color = all.map(Some);
            }
        }
        _ => {
            if let Some(at) = name.strip_prefix("margin-").and_then(side) {
                layout.margin[at] = space(value).or(layout.margin[at]);
            } else if let Some(at) = name.strip_prefix("padding-").and_then(side) {
                layout.padding[at] = room(value).or(layout.padding[at]);
            } else if let Some(rest) = name.strip_prefix("border-") {
                let (at, what) = rest.split_once('-').unwrap_or((rest, ""));
                let Some(at) = side(at) else { return };
                match what {
                    "" => line(layout, &[at], value),
                    "width" => layout.line[at] = thickness(value),
                    "color" => layout.line_color[at] = css::color(value),
                    _ => {}
                }
            }
        }
    }
}

/// The room a percentage of a margin is taken of.
const NOMINAL: i64 = 600;

/// `space` for text of `size`, none for `auto`.
fn resolve(space: Space, size: Cents) -> Cents {
    let wide = |n: Cents, of: i64| (i64::from(n) * of / 100) as Cents;
    match space {
        Space::Px(px) => px,
        Space::Em(em) => wide(em, i64::from(size)),
        Space::Percent(percent) => wide(percent, NOMINAL),
        Space::Auto => 0,
    }
}

/// The margins of an element that names none, in hundredths of its text's size; left, right in
/// cents.
fn customary(tag: Tag, lists: usize) -> [Cents; 4] {
    let (above, side) = match tag {
        Tag::P | Tag::Pre | Tag::Dl | Tag::Heading(4) => (100, 0),
        Tag::Ul | Tag::Ol if lists == 0 => (100, 0),
        Tag::Blockquote => (100, 40 * PX),
        Tag::Heading(1) => (67, 0),
        Tag::Heading(2) => (83, 0),
        Tag::Heading(3) => (100, 0),
        Tag::Heading(5) => (167, 0),
        Tag::Heading(_) => (233, 0),
        Tag::Hr => (50, 0),
        _ => (0, 0),
    };
    [above, side, above, side]
}

/// Whether a reader sees an empty line's room above and below `element`: half the text's size or
/// more, as a browser gives a paragraph unless its style takes it away.
#[must_use]
pub fn room_around(element: &Element) -> (bool, bool) {
    const SIZE: Cents = 16 * PX;
    let usual = customary(element.tag, 0);
    let margin = element.attrs.style.layout.as_deref().map(|one| one.margin);
    let wide = |side: usize| {
        let named = margin.and_then(|margin| margin[side]);
        let room = named.map_or(usual[side] * SIZE / 100, |space| resolve(space, SIZE));
        room >= SIZE / 2
    };
    (wide(0), wide(2))
}

#[cfg(all(test, feature = "html"))]
#[path = "flow_tests.rs"]
mod tests;

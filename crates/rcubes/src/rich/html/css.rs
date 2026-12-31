//! Styles: the few CSS declarations and legacy attributes a text's look needs -
//! colours, weight, slant, lines, alignment, size, font, width, hidden - read into a closed
//! [`Style`]. Everything else is dropped. A declaration that holds `url(`, `image-set(`,
//! `expression`, an escape (`\`) or markup is never applied.
//! The rules of style sheets (`<style>`) on elements and classes are applied through the same declarations (`sheet`).

use crate::rich::doc::{Color, Edges, Script};
use crate::rich::html::{
    css_names::NAMES,
    flow::{self, Layout},
};

/// `css` without its comments.
pub(crate) fn without_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = rest[start + 2..]
            .find("*/")
            .map_or("", |end| &rest[start + 2 + end + 2..]);
    }
    out.push_str(rest);
    out
}

/// A length: pixels (pt, em and rem converted at 16 px to the em) or a percentage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Length {
    /// At most [`MAX_PX`].
    Px(u16),
    /// At most 100.
    Percent(u8),
}

/// The longest value of a declaration applied, in bytes; a longer one is passed over. The longest
/// of real pages are lists of fonts and gradients, some 200 to 500 bytes.
const MAX_VALUE: usize = 1024;

/// The largest length kept, in pixels.
pub const MAX_PX: u16 = 10_000;

/// Horizontal alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
    Justify,
}

/// Vertical alignment in a table cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VAlign {
    Top,
    Middle,
    Bottom,
}

/// What an element's style may say; `None`/`false` is "as the parent".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Style {
    pub color: Option<Color>,
    pub background: Option<Color>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub align: Option<Align>,
    pub valign: Option<VAlign>,
    /// `vertical-align: super` or `sub`: what `<sup>` and `<sub>` say.
    pub script: Option<Script>,
    pub font_size: Option<Length>,
    /// The first family named, letters, digits, blanks and dashes only, at most 64 characters.
    /// Used only when installed; never fetched.
    pub font_family: Option<String>,
    pub width: Option<Length>,
    pub height: Option<Length>,
    /// `display: none` or `visibility: hidden`, and what hides a preheader as Outlook does:
    /// `mso-hide: all`, `opacity: 0`, no height or width with `overflow: hidden`.
    /// Neither drawn nor in the text view.
    pub hidden: bool,
    /// `overflow: hidden`: with no height or width the element is hidden.
    pub clipped: bool,
    /// `height`, `max-height`, `width` or `max-width` of nought.
    pub flat: bool,
    /// `white-space: pre`: line breaks kept.
    pub pre: bool,
    /// Where a line is drawn around it (`border`, a table's attribute of that name).
    pub edges: Edges,
    /// `mso-ignore: colspan`: a spreadsheet's cell that only lies over empty ones, not merged.
    pub unmerged: bool,
    /// `font-weight: normal` said on purpose: inside `<b>`, as Google Docs wraps what it copies.
    pub unbold: bool,
    /// A word processor's list item (`mso-list: ... level2 ...`): its level, the first is 1. It
    /// has no `li`; its mark stands in its text, inside an element of [`Style::list_mark`].
    pub list_level: Option<u8>,
    /// `mso-list: Ignore`: the element is the mark of a word processor's list item.
    pub list_mark: bool,
    /// Where it stands and how much room it takes (`flow`).
    pub layout: Option<Box<Layout>>,
}

const NAMED: [(&str, Color); 18] = [
    ("black", rgb(0, 0, 0)),
    ("white", rgb(255, 255, 255)),
    ("red", rgb(255, 0, 0)),
    ("green", rgb(0, 128, 0)),
    ("blue", rgb(0, 0, 255)),
    ("gray", rgb(128, 128, 128)),
    ("grey", rgb(128, 128, 128)),
    ("silver", rgb(192, 192, 192)),
    ("maroon", rgb(128, 0, 0)),
    ("purple", rgb(128, 0, 128)),
    ("fuchsia", rgb(255, 0, 255)),
    ("lime", rgb(0, 255, 0)),
    ("olive", rgb(128, 128, 0)),
    ("yellow", rgb(255, 255, 0)),
    ("navy", rgb(0, 0, 128)),
    ("teal", rgb(0, 128, 128)),
    ("aqua", rgb(0, 255, 255)),
    ("orange", rgb(255, 165, 0)),
];

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b }
}

/// A CSS or legacy colour: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`/`rgba()` with
/// numbers or percentages, or one of the basic names.
pub fn color(value: &str) -> Option<Color> {
    let value = value.trim().to_ascii_lowercase();
    if let Some(hex) = value.strip_prefix('#') {
        if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let digit = |at: usize, len: usize| u8::from_str_radix(hex.get(at..at + len)?, 16).ok();
        return match hex.len() {
            4 if digit(3, 1)? == 0 => None,
            8 if digit(6, 2)? == 0 => None,
            3 | 4 => Some(rgb(digit(0, 1)? * 17, digit(1, 1)? * 17, digit(2, 1)? * 17)),
            6 | 8 => Some(rgb(digit(0, 2)?, digit(2, 2)?, digit(4, 2)?)),
            _ => None,
        };
    }
    if let Some(inner) = value
        .strip_prefix("rgba(")
        .or_else(|| value.strip_prefix("rgb("))
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let mut parts = inner.split([',', ' ', '/']).filter(|part| !part.is_empty());
        let mut next = || channel(parts.next()?);
        let color = rgb(next()?, next()?, next()?);
        // Wholly transparent is no colour: `rgba(0, 0, 0, 0)` is no black.
        let alpha = parts.next().map(|part| part.trim_end_matches('%').parse());
        return (alpha != Some(Ok(0.0_f32))).then_some(color);
    }
    NAMED
        .iter()
        .find(|(name, _)| *name == value)
        .map(|(_, color)| *color)
        .or_else(|| {
            let (_, hex) = NAMES.iter().find(|(name, _)| *name == value)?;
            let [_, r, g, b] = hex.to_be_bytes();
            Some(rgb(r, g, b))
        })
}

/// One channel of `rgb()`: 0 to 255, or a percentage.
fn channel(part: &str) -> Option<u8> {
    let (number, scale) = match part.strip_suffix('%') {
        Some(percent) => (percent, 2.55),
        None => (part, 1.0),
    };
    let value: f64 = number.parse().ok()?;
    value
        .is_finite()
        .then(|| (value * scale).round().clamp(0.0, 255.0) as u8)
}

/// A CSS length (`px`, `pt`, `em`, `rem`, `%`) or, as in a legacy attribute, a bare number of
/// pixels. Negative and non-finite values are none.
pub fn length(value: &str) -> Option<Length> {
    let value = value.trim().to_ascii_lowercase();
    let (number, factor, percent) = if let Some(n) = value.strip_suffix('%') {
        (n, 1.0, true)
    } else if let Some(n) = value.strip_suffix("px") {
        (n, 1.0, false)
    } else if let Some(n) = value.strip_suffix("pt") {
        (n, 4.0 / 3.0, false)
    } else if let Some(n) = value.strip_suffix("cm") {
        (n, 96.0 / 2.54, false)
    } else if let Some(n) = value.strip_suffix("mm") {
        (n, 96.0 / 25.4, false)
    } else if let Some(n) = value.strip_suffix("in") {
        (n, 96.0, false)
    } else if let Some(n) = value
        .strip_suffix("rem")
        .or_else(|| value.strip_suffix("em"))
    {
        (n, 16.0, false)
    } else {
        (value.as_str(), 1.0, false)
    };
    let number: f64 = number.trim().parse().ok()?;
    if !number.is_finite() || number < 0.0 {
        return None;
    }
    let scaled = (number * factor).round();
    Some(if percent {
        Length::Percent(scaled.min(100.0) as u8)
    } else {
        Length::Px(scaled.min(f64::from(MAX_PX)) as u16)
    })
}

/// The legacy `<font size>` (1 to 7) in pixels.
pub fn font_size_attribute(value: &str) -> Option<Length> {
    const SIZES: [u16; 7] = [10, 13, 16, 18, 24, 32, 48];
    let size: usize = value.trim().trim_start_matches('+').parse().ok()?;
    SIZES.get(size.clamp(1, 7) - 1).map(|&px| Length::Px(px))
}

/// The first font family of a `font-family` or `face` value, when it is a plain name.
pub fn font_family(value: &str) -> Option<String> {
    let first = value
        .split(',')
        .next()?
        .trim()
        .trim_matches(['"', '\''])
        .trim();
    let plain = !first.is_empty()
        && first.chars().count() <= 64
        && first
            .chars()
            .all(|c| c.is_alphanumeric() || c == ' ' || c == '-');
    plain.then(|| first.to_owned())
}

/// Applies the declarations of a `style` attribute to `style`. Those that hold an address
/// are not applied.
pub fn declarations(style: &mut Style, css: &str) {
    for (name, value) in checked(css) {
        apply(style, &name, &value);
    }
}

/// The declarations of `css` that may be applied, names and values in lower case.
pub(crate) fn checked(css: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for declaration in without_comments(css).split(';') {
        let Some((name, value)) = declaration.split_once(':') else {
            continue;
        };
        let name = name.trim().to_ascii_lowercase();
        let lowered = value.trim().to_ascii_lowercase();
        let loads = lowered.contains("url(") || lowered.contains("image-set(");
        if loads || lowered.len() > MAX_VALUE {
            continue;
        }
        if lowered.contains(['\\', '<', '>', '@', '{', '}'])
            || lowered.contains("expression")
            || lowered.contains("script")
        {
            continue;
        }
        let value = lowered.trim_end_matches("!important").trim();
        out.push((name, value.to_owned()));
    }
    out
}

/// One declaration whose value is already lower case and checked.
pub(crate) fn apply(style: &mut Style, name: &str, value: &str) {
    flow::apply(&mut style.layout, name, value);
    match name {
        "color" => style.color = color(value).or(style.color),
        "background-color" | "background" => {
            style.background = flow::background(value).or(style.background);
        }
        "font-weight" => {
            style.bold = matches!(value, "bold" | "bolder" | "600" | "700" | "800" | "900");
            style.unbold = matches!(value, "normal" | "400" | "300" | "200" | "100");
        }
        "font-style" => style.italic = matches!(value, "italic" | "oblique"),
        "text-decoration" | "text-decoration-line" => {
            style.underline = value.contains("underline");
            style.strike = value.contains("line-through");
        }
        "text-align" => {
            style.align = match value {
                "left" | "start" => Some(Align::Left),
                "center" => Some(Align::Center),
                "right" | "end" => Some(Align::Right),
                "justify" => Some(Align::Justify),
                _ => style.align,
            };
        }
        "vertical-align" => {
            style.valign = valign(value).or(style.valign);
            style.script = match value {
                "super" => Some(Script::Super),
                "sub" => Some(Script::Sub),
                _ => None,
            };
        }
        "font-size" => style.font_size = length(value).or(style.font_size),
        "font-family" => style.font_family = font_family(value).or(style.font_family.take()),
        "width" | "max-width" => {
            style.width = length(value).or(style.width);
            style.flat |= is_nought(value);
        }
        "height" | "max-height" => {
            style.height = length(value).or(style.height);
            style.flat |= is_nought(value);
        }
        "display" => style.hidden |= value == "none",
        "visibility" => style.hidden |= value == "hidden",
        "mso-hide" => style.hidden |= value == "all",
        "opacity" => style.hidden |= value.parse::<f32>().is_ok_and(|opacity| opacity <= 0.01),
        "overflow" | "overflow-y" | "overflow-x" => style.clipped |= value == "hidden",
        "border" => style.edges = Edges::NONE.with(Edges::ALL, is_drawn(value)),
        "border-style" => style.edges = around(value),
        "border-top" | "border-top-style" => edge(style, Edges::TOP, value),
        "border-right" | "border-right-style" => edge(style, Edges::RIGHT, value),
        "border-bottom" | "border-bottom-style" => edge(style, Edges::BOTTOM, value),
        "border-left" | "border-left-style" => edge(style, Edges::LEFT, value),
        "mso-ignore" => style.unmerged |= value.contains("colspan"),
        "mso-list" if value == "ignore" => style.list_mark = true,
        "mso-list" => {
            let level = value.split_whitespace().find_map(|word| {
                let level: u8 = word.strip_prefix("level")?.parse().ok()?;
                (1..=9).contains(&level).then_some(level)
            });
            style.list_level = level;
        }
        "white-space" => style.pre = value.starts_with("pre"),
        _ => {}
    }
    style.hidden |= style.clipped && style.flat;
}

/// Whether a length is nought, in whatever unit.
fn is_nought(value: &str) -> bool {
    let number = value.trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%');
    number.trim().parse::<f32>() == Ok(0.0)
}

/// A legacy or CSS vertical alignment.
pub fn valign(value: &str) -> Option<VAlign> {
    match value.trim().to_ascii_lowercase().as_str() {
        "top" => Some(VAlign::Top),
        "middle" | "center" => Some(VAlign::Middle),
        "bottom" => Some(VAlign::Bottom),
        _ => None,
    }
}

/// A legacy horizontal alignment (`align`).
pub fn align(value: &str) -> Option<Align> {
    match value.trim().to_ascii_lowercase().as_str() {
        "left" => Some(Align::Left),
        "center" | "middle" => Some(Align::Center),
        "right" => Some(Align::Right),
        "justify" => Some(Align::Justify),
        _ => None,
    }
}

/// Whether a `border` of CSS draws a line: a style that does, not nought wide.
fn is_drawn(value: &str) -> bool {
    let mut words = value.split_whitespace();
    let styled = words.clone().any(|word| {
        matches!(
            word,
            "solid"
                | "dotted"
                | "dashed"
                | "double"
                | "groove"
                | "ridge"
                | "inset"
                | "outset"
                // A spreadsheet's own.
                | "hairline"
                | "dot-dash"
                | "dot-dot-dash"
                | "dot-dash-slanted"
        )
    });
    let nought = words.any(|word| {
        let number = word.trim_end_matches(|c: char| c.is_ascii_alphabetic());
        number.parse() == Ok(0.0_f32)
    });
    styled && !nought
}

fn edge(style: &mut Style, edge: Edges, value: &str) {
    style.edges = style.edges.with(edge, is_drawn(value));
}

/// The edges `border-style` with one to four styles draws, in the order of CSS.
fn around(value: &str) -> Edges {
    let drawn: Vec<bool> = value.split_whitespace().take(4).map(is_drawn).collect();
    let at = |edge: usize| match drawn.len() {
        0 => false,
        1 => drawn[0],
        2 => drawn[edge % 2],
        3 => drawn[if edge == 3 { 1 } else { edge }],
        _ => drawn[edge],
    };
    [Edges::TOP, Edges::RIGHT, Edges::BOTTOM, Edges::LEFT]
        .into_iter()
        .enumerate()
        .fold(Edges::NONE, |edges, (index, edge)| {
            edges.with(edge, at(index))
        })
}

#[cfg(all(test, feature = "html"))]
#[path = "css_tests.rs"]
mod tests;

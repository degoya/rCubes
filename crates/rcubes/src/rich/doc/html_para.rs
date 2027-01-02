//! A paragraph's look as a whole in HTML, written and read.
//!
//! Written is what the word processor behind Outlook writes itself, since that is what it reads
//! best and what the web mailers and Thunderbird keep: `h1` to `h3`, the class of a title, the
//! height of a line as `line-height`, room as a `margin`, and a frame or a shading as a `div`
//! around the paragraphs it holds - so neighbours share one frame at the other end too. Every
//! margin is said, that of nothing as well: a program that gives a paragraph room of its own
//! shows none that is not here.

use std::fmt::Write as _;

use crate::rich::html::{Element, Named, Node, Tag, css, flow::LineHeight};

use super::{
    Color, Edges, Mark, Shape,
    html_in::Around,
    html_out::{LINE, align_of, classes},
    para::{LINES, Para, ROOM, Style, is_paper},
};

const SIDES: [(Edges, &str); 4] = [
    (Edges::TOP, "top"),
    (Edges::RIGHT, "right"),
    (Edges::BOTTOM, "bottom"),
    (Edges::LEFT, "left"),
];

/// A frame's or a cell's lines.
pub(super) fn edges(out: &mut String, edges: Edges) {
    if edges == Edges::ALL {
        let _ = write!(out, "border:{LINE};");
        return;
    }
    for (_, name) in SIDES.iter().filter(|(edge, _)| edges.has(*edge)) {
        let _ = write!(out, "border-{name}:{LINE};");
    }
}

/// The height of a line: in percent, as word processors write it, then as a number, by which
/// larger words in it have higher lines.
pub(super) fn line(out: &mut String, line: Option<u16>) {
    if let Some(line) = line {
        let (whole, part) = (line / 100, line % 100);
        let _ = write!(out, "line-height:{line}%;line-height:{whole}.{part:02};");
    }
}

fn fill(out: &mut String, fill: Option<Color>) {
    if let Some(Color { r, g, b }) = fill {
        let _ = write!(out, "background-color:#{r:02x}{g:02x}{b:02x};");
    }
}

/// The start of the frame around the paragraphs of `para`.
pub(super) fn open_box(out: &mut String, para: &Para, mark: Option<Mark>) {
    let _ = write!(out, "<div{} style=\"", classes(mark, None));
    edges(out, para.edges);
    fill(out, para.fill);
    let side = if para.has_sides() { 6 } else { 0 };
    let _ = write!(out, "padding:2px {side}px\">");
}

/// The start of a paragraph of `shape`; answers its end. An ordinary one is a `div`: it has no
/// margins anywhere.
pub(super) fn open(out: &mut String, shape: &Shape, mark: Option<Mark>) -> &'static str {
    let para = &shape.para;
    let named = match para.style {
        Style::Title => Some(Named::Title),
        Style::Subtitle => Some(Named::Subtitle),
        Style::NoSpacing => Some(Named::NoSpacing),
        _ => None,
    };
    let (start, end) = match para.style.level() {
        Some(1) => ("<h1", "</h1>"),
        Some(2) => ("<h2", "</h2>"),
        Some(_) => ("<h3", "</h3>"),
        None if named.is_some() || para.line.is_some() || para.before || para.after => {
            ("<p", "</p>")
        }
        None => ("<div", "</div>"),
    };
    let mut style = String::new();
    if start != "<div" {
        let room = |on| if on { ROOM } else { 0 };
        let (before, after) = (room(para.before), room(para.after));
        let _ = write!(style, "margin:{before}px 0px {after}px 0px;");
    }
    if para.style.level().is_some() {
        // The words say their own size and weight.
        style.push_str("font-weight:normal;font-size:14px;");
    }
    line(&mut style, para.line);
    // Here too, for a program that paints paragraphs alone.
    fill(&mut style, para.fill);
    style.push_str(align_of(shape.align));
    out.push_str(start);
    out.push_str(&classes(mark, named));
    if !style.is_empty() {
        let _ = write!(out, " style=\"{}\"", style.trim_end_matches(';'));
    }
    out.push('>');
    end
}

/// The height of a line `style` names; `None`: it says nothing, `Some(None)`: the usual one.
pub(super) fn line_of(style: &css::Style) -> Option<Option<u16>> {
    match style.layout.as_deref()?.line_height? {
        LineHeight::Normal => Some(None),
        LineHeight::Times(times) => {
            let times = u16::try_from(times).unwrap_or(0);
            Some((times >= *LINES.start()).then(|| times.min(*LINES.end())))
        }
        LineHeight::Px(_) => None,
    }
}

/// Whether every outermost block in `nodes` `is`; a break is none.
fn blocks_in<'a>(nodes: &'a [Node], is: &mut dyn FnMut(&'a Element) -> bool) -> bool {
    nodes.iter().all(|node| match node {
        Node::Text(_) => true,
        Node::Element(element) if element.tag == Tag::Br => true,
        Node::Element(element) if element.tag.is_block() => is(element),
        Node::Element(element) => blocks_in(&element.children, is),
    })
}

/// Whether `element` is a paragraph: no block stands in it.
fn is_leaf(element: &Element) -> bool {
    is_box_tag(element.tag) && blocks_in(&element.children, &mut |_| false)
}

fn is_box_tag(tag: Tag) -> bool {
    use Tag::{Center, Div, Heading, Li, P, Pre};
    matches!(tag, Center | Div | Heading(_) | Li | P | Pre)
}

/// Whether `element` holds nothing but paragraphs, so its lines and its ground are theirs. A
/// page's frame, a quote or a table around more is none of the text's.
fn is_box(element: &Element) -> bool {
    is_box_tag(element.tag)
        && blocks_in(&element.children, &mut |inner| {
            inner.tag != Tag::Li && is_leaf(inner)
        })
}

/// Whether `element` says itself how much room there is above it, and below.
pub(super) fn says_room(element: &Element) -> (bool, bool) {
    let margin = element.attrs.style.layout.as_deref().map(|one| one.margin);
    margin.map_or((false, false), |margin| {
        (margin[0].is_some(), margin[2].is_some())
    })
}

impl Around {
    /// The same with what `element` says of its paragraphs.
    pub(super) fn paragraph(mut self, element: &Element) -> Self {
        let (tag, style) = (element.tag, &element.attrs.style);
        if !tag.is_block() || matches!(tag, Tag::Br | Tag::Td | Tag::Th) {
            return self;
        }
        let para = &mut self.para;
        if let Some(line) = line_of(style) {
            para.line = line;
        }
        (para.before, para.after) = (false, false);
        if !is_box_tag(tag) {
            (para.fill, para.edges) = (None, Edges::NONE);
            return self;
        }
        para.style = match (tag, element.attrs.named) {
            (Tag::Heading(1), _) => Style::Heading1,
            (Tag::Heading(2), _) => Style::Heading2,
            (Tag::Heading(3), _) => Style::Heading3,
            (_, Some(Named::Title)) => Style::Title,
            (_, Some(Named::Subtitle)) => Style::Subtitle,
            (_, Some(Named::NoSpacing)) => Style::NoSpacing,
            _ => para.style,
        };
        if is_leaf(element) {
            let (above, below) = crate::rich::html::flow::room_around(element);
            let (before, after) = says_room(element);
            (para.before, para.after) = (above && before, below && after);
        }
        let width = |side: usize| style.layout.as_deref().and_then(|one| one.line[side]);
        let lines = SIDES.iter().enumerate();
        let lines = lines.filter(|(at, (edge, _))| style.edges.has(*edge) && width(*at) != Some(0));
        let lines = lines.fold(Edges::NONE, |all, (_, (edge, _))| all.with(*edge, true));
        let ground = style.background.filter(|color| !is_paper(*color));
        if (lines.any() || ground.is_some()) && is_box(element) {
            para.fill = ground.or(para.fill);
            if lines.any() {
                para.edges = lines;
            }
        }
        self
    }
}

#[cfg(all(test, feature = "html"))]
#[path = "../html_para_tests.rs"]
mod tests;

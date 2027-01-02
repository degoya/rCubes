//! A start tag's attributes into the safe tree's [`Attrs`]: the legacy ones a mail
//! still uses (`bgcolor`, `color`, `face`, `size`, `align`, `valign`, `width`, `height`), a
//! `style` attribute over them, `title`, `dir`, cell spans, a link's checked target, an image's
//! source - `cid:` decoded, anything else blocked. Every other attribute is dropped.

use crate::rich::doc::{Edges, Mark, mentions::key_of};
use crate::rich::html::{
    ImageSource, css,
    flow::{self, Cents, Layout, TextSize},
    sheet::Sheet,
    tree::{Attrs, Dir, Image, MAX_COLS, Named, Tag},
};
use crate::rich::starts_with_ci;
use crate::rich::url::{self, MAX_TARGET_BYTES};

/// The longest `title` and `alt` kept, in characters.
const MAX_LABEL_CHARS: usize = 1_000;

/// The columns a `col` or `colgroup` stands for and their width in pixels, 0 for none.
pub(crate) fn column(start: &Start) -> (usize, u16) {
    let mut style = css::Style {
        width: start.get("width").and_then(css::length),
        ..css::Style::default()
    };
    if let Some(css) = start.get("style") {
        css::declarations(&mut style, css);
    }
    let span = start.get("span").and_then(|span| span.trim().parse().ok());
    let width = match style.width {
        Some(css::Length::Px(px)) => px,
        _ => 0,
    };
    (span.unwrap_or(1).clamp(1, MAX_COLS), width)
}

/// A start tag with lower-case attribute names.
pub(crate) struct Start {
    pub name: String,
    pub attrs: Vec<(String, String)>,
}

impl Start {
    pub(crate) fn get(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }
}

/// `text` cut to at most `bytes` bytes at a character boundary.
pub(crate) fn cut_at(text: &str, bytes: usize) -> &str {
    let mut end = bytes.min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// `%XX` escapes decoded (RFC 2392 `cid:` addresses); a broken escape stays as written.
pub(crate) fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = bytes
            .get(at + 1..at + 3)
            .and_then(|pair| std::str::from_utf8(pair).ok())
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match (bytes[at], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                at += 3;
            }
            (byte, _) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn label(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(MAX_LABEL_CHARS)
        .collect()
}

/// What the legacy attributes of `tag` say about places (`flow`).
fn places(tag: Tag, start: &Start, style: &mut css::Style) {
    let get = |key| start.get(key).map(str::trim);
    let small = |key| get(key)?.trim_end_matches("px").parse::<u16>().ok();
    let small = |key| small(key).map(|n| n.min(60) as u8);
    let found = Layout {
        size: get("size")
            .filter(|_| start.name == "font")
            .and_then(flow_size),
        fonts: get("face").and_then(flow::fonts),
        width: style.width,
        height: style.height,
        nowrap: start.get("nowrap").is_some(),
        list: get("type")
            .filter(|_| matches!(tag, Tag::Ol | Tag::Ul | Tag::Li))
            .and_then(flow::list_style),
        cell_spacing: small("cellspacing"),
        cell_padding: small("cellpadding"),
        cell_lines: tag == Tag::Table && style.edges.any(),
        centred: tag == Tag::Center || style.align == Some(css::Align::Center),
        start: get("start")
            .filter(|_| tag == Tag::Ol)
            .and_then(|start| start.parse().ok()),
        ..Layout::default()
    };
    if found != Layout::default() {
        style.layout = Some(Box::new(found));
    }
}

/// `<font size>`: 1 to 7, or steps from 3.
fn flow_size(value: &str) -> Option<TextSize> {
    const SIZES: [Cents; 7] = [1_000, 1_300, 1_600, 1_800, 2_400, 3_200, 4_800];
    let size: i32 = value.parse().ok()?;
    let size = if value.starts_with(['+', '-']) {
        size.saturating_add(3)
    } else {
        size
    };
    let at = usize::try_from(size.clamp(1, 7) - 1).ok()?;
    SIZES.get(at).map(|px| TextSize::Px(*px))
}

/// The attributes `tag` keeps: legacy ones first, over them the rules of `sheet`, over
/// those a `style` attribute.
pub(crate) fn attrs(tag: Tag, start: &Start, sheet: &Sheet) -> Attrs {
    let mut attrs = Attrs::default();
    let style = &mut attrs.style;
    let get = |key| start.get(key);
    style.background = get("bgcolor").and_then(css::color);
    style.color = get("color").and_then(css::color);
    style.font_family = get("face").and_then(css::font_family);
    if start.name == "font" {
        style.font_size = get("size").and_then(css::font_size_attribute);
    }
    style.align = get("align").and_then(css::align);
    style.valign = get("valign").and_then(css::valign);
    style.width = get("width").and_then(css::length);
    style.height = get("height").and_then(css::length);
    if tag == Tag::Table {
        let width = get("border").map(str::trim);
        let drawn = width.is_some_and(|width| width != "0");
        style.edges = Edges::NONE.with(Edges::ALL, drawn);
    }
    places(tag, start, style);
    sheet.apply(&start.name, get("class").unwrap_or_default(), style);
    if let Some(css) = get("style") {
        // What a class hides the element itself may show.
        let shows = |css| {
            let said = css::checked(css);
            said.iter()
                .any(|(name, value)| name == "display" && value != "none")
        };
        style.hidden = style.hidden && !shows(css);
        // The addresses were counted with the tag.
        css::declarations(style, css);
    }
    attrs.title = get("title").map(label);
    attrs.named = get("class").and_then(Named::of);
    attrs.mark = get("class").and_then(Mark::of);
    attrs.dir = match get("dir").map(str::to_ascii_lowercase).as_deref() {
        Some("rtl") => Some(Dir::Rtl),
        Some("ltr") => Some(Dir::Ltr),
        _ => None,
    };
    if matches!(tag, Tag::Td | Tag::Th) {
        let span = |key, max: u16| {
            get(key)?
                .trim()
                .parse::<u32>()
                .ok()
                .map(|n| n.clamp(1, u32::from(max)) as u16)
        };
        attrs.colspan = span("colspan", 1_000);
        attrs.rowspan = span("rowspan", 65_534);
    }
    match tag {
        Tag::A => {
            let href = get("href");
            let own = |href: &&str| href.len() <= MAX_TARGET_BYTES && key_of(href).is_some();
            attrs.link = href.and_then(url::link);
            attrs.mention = href.filter(own).map(str::to_owned);
        }
        Tag::Img => {
            let src = get("src").map(str::trim).filter(|src| !src.is_empty());
            let first_of_set = || {
                get("srcset")?
                    .split_whitespace()
                    .next()
                    .map(|s| s.trim_end_matches(','))
            };
            let src = src.or_else(first_of_set).unwrap_or_default();
            let source = if starts_with_ci(src, "cid:") {
                ImageSource::Cid(percent_decode(&src[4..]))
            } else if starts_with_ci(src, "data:") {
                let kind = src.split([',', ';']).next().unwrap_or("data:");
                ImageSource::Blocked(cut_at(kind, 64).to_owned())
            } else {
                ImageSource::Blocked(cut_at(src, MAX_TARGET_BYTES).to_owned())
            };
            let alt = get("alt").map_or_else(|| "image".to_owned(), label);
            attrs.image = Some(Image { alt, source });
        }
        _ => {}
    }
    attrs
}

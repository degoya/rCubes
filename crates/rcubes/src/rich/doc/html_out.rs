//! A document as HTML, with few elements: `div`, `ul`,
//! `ol`, `li`, `blockquote`, `br`, `hr`, `a`, `b`, `i`, `u`, `s`, `sup`, `sub`, `span` with a
//! colour, a background, a font or a size, `img` of a part beside it (`cid:`); a table's
//! `table`, `tr` and `td`.
//! Read again (`html_in`) it is the same document.
//!
//! A paragraph is a `div`, not a `p`: it has no margins, so another program shows it
//! as it looks here. Blanks HTML would swallow - at a line's end, several in a row - are written
//! as hard ones, which every mail program keeps.

use std::fmt::Write as _;

use crate::rich::{doc::Edges, html::Named};

use super::{
    Align, Block, Color, Document, Format, Kind, List, Mark, Para, Script, Shape, Style, html_para,
    para::share_box,
    picture::{MARK, Picture},
    table::{Cell, one_mark},
};

/// The document's HTML, without a head.
#[must_use]
pub fn to_html(doc: &Document) -> String {
    let mut out = String::with_capacity(doc.size() + doc.blocks.len() * 16);
    let mut quote = 0;
    let mut lists: Vec<Open> = Vec::new();
    let mut table: Option<Cell> = None;
    // The paragraph before, while the frame it stands in is open.
    let mut framed: Option<Shape> = None;
    for (at, block) in doc.blocks.iter().enumerate() {
        let shape = block.shape;
        if framed.is_some_and(|above| !share_box(&above, &shape)) {
            out.push_str("</div>");
            framed = None;
        }
        if table.is_some() && block.cell().is_none() {
            out.push_str("</table>");
        }
        if shape.quote != quote {
            close(&mut out, &mut lists, 0);
            while quote < shape.quote {
                out.push_str("<blockquote>");
                quote += 1;
            }
            while quote > shape.quote {
                out.push_str("</blockquote>");
                quote -= 1;
            }
        }
        match shape.kind {
            Kind::Cell(cell) => {
                close(&mut out, &mut lists, 0);
                if table.is_none() {
                    let table = doc.table_at(at).map(|table| table.blocks());
                    table_start(&mut out, &doc.blocks[table.unwrap_or(at..at + 1)]);
                }
                table_cell(&mut out, cell, &doc.blocks[at..]);
            }
            Kind::Paragraph => {
                close(&mut out, &mut lists, 0);
                if shape.para.is_boxed() {
                    if framed.is_none() {
                        html_para::open_box(&mut out, &shape.para, shape.mark);
                    }
                    framed = Some(shape);
                }
                let end = html_para::open(&mut out, &shape, shape.mark);
                text(&mut out, block);
                out.push_str(end);
            }
            Kind::Rule => {
                close(&mut out, &mut lists, 0);
                let _ = write!(out, "<hr{}>", classes(shape.mark, None));
            }
            Kind::Item { list, level } => {
                let depth = usize::from(level) + 1;
                close(&mut out, &mut lists, depth);
                if let Some(last) = lists.get_mut(depth - 1) {
                    if std::mem::take(&mut last.item) {
                        out.push_str("</li>");
                    }
                    if last.list != list {
                        close(&mut out, &mut lists, depth - 1);
                    }
                }
                while lists.len() < depth {
                    out.push_str(match list {
                        List::Bullets => "<ul>",
                        List::Numbers => "<ol>",
                    });
                    lists.push(Open {
                        list,
                        item: false,
                        align: Align::Left,
                    });
                }
                // The alignment of the item around this one would be taken over.
                let around = lists.iter().rev().skip(1).find(|open| open.item);
                let around = around.map_or(Align::Left, |open| open.align);
                if let Some(last) = lists.last_mut() {
                    last.item = true;
                    last.align = shape.align;
                }
                out.push_str("<li");
                out.push_str(&classes(shape.mark, None));
                if shape.align == Align::Left && around != Align::Left {
                    out.push_str(" style=\"text-align:left\"");
                }
                let _ = write!(out, "{}>", align(shape.align));
                // In an element of its own: a list in this item takes nothing of it over.
                let para = Para {
                    style: Style::Normal,
                    ..shape.para
                };
                if para.is_boxed() {
                    html_para::open_box(&mut out, &para, None);
                }
                let end = if para == Para::default() {
                    ""
                } else {
                    html_para::open(&mut out, &shape, None)
                };
                text(&mut out, block);
                out.push_str(end);
                if para.is_boxed() {
                    out.push_str("</div>");
                }
            }
        }
        table = block.cell();
    }
    if framed.is_some() {
        out.push_str("</div>");
    }
    close(&mut out, &mut lists, 0);
    for _ in 0..quote {
        out.push_str("</blockquote>");
    }
    out
}

/// A table's start with its mark, which stands on it as a whole: lines for the programs that
/// read the attributes as for those that read the style. As wide as the page, or as its
/// columns say.
fn table_start(out: &mut String, cells: &[Block]) {
    let seen = || {
        cells
            .iter()
            .filter_map(Block::cell)
            .filter(|cell| !cell.is_covered())
    };
    let lined = seen().all(|cell| cell.edges == Edges::ALL);
    let _ = write!(
        out,
        "<table{} border=\"{}\" cellspacing=\"0\" cellpadding=\"4\"",
        classes(one_mark(cells), None),
        u8::from(lined)
    );
    let columns = cells[0].cell().map_or(1, |cell| usize::from(cell.columns));
    let widths: Vec<u32> = cells[..columns]
        .iter()
        .filter_map(Block::cell)
        .map(|cell| u32::from(cell.width))
        .collect();
    let total: u32 = widths.iter().sum();
    if total > 0 {
        let _ = write!(out, " width=\"{total}\"");
    }
    out.push_str(" style=\"");
    if seen().any(|cell| cell.edges.any()) {
        out.push_str("border-collapse:collapse;");
    }
    if total == 0 {
        out.push_str("width:100%\">");
        return;
    }
    let _ = write!(out, "width:{total}px\"><colgroup>");
    for width in widths {
        let _ = write!(out, "<col width=\"{width}\" style=\"width:{width}px\">");
    }
    out.push_str("</colgroup>");
}

/// The line around a cell: a grey that stands out from white and from a dark page alike: 3.9 : 1 and 4.3 : 1 on #1f1f1f.
pub(super) const LINE: &str = "1px solid #808080";

/// The cell at the start of `rest`, the cells of its table from there on, with its row's start
/// and end.
fn table_cell(out: &mut String, cell: Cell, rest: &[Block]) {
    if cell.column == 0 {
        out.push_str("<tr>");
    }
    if !cell.is_covered() {
        one_cell(out, cell, rest);
    }
    if cell.column + 1 == cell.columns {
        out.push_str("</tr>");
    }
}

fn one_cell(out: &mut String, cell: Cell, rest: &[Block]) {
    out.push_str("<td");
    if cell.across > 1 {
        let _ = write!(out, " colspan=\"{}\"", cell.across);
    }
    if cell.down > 1 {
        let _ = write!(out, " rowspan=\"{}\"", cell.down);
    }
    let across = usize::from(cell.across);
    let under = rest.iter().take(across).filter_map(Block::cell);
    let width: u32 = under.map(|cell| u32::from(cell.width)).sum();
    if width > 0 {
        let _ = write!(out, " width=\"{width}\"");
    }
    out.push_str(" style=\"");
    html_para::edges(out, cell.edges);
    if width > 0 {
        let _ = write!(out, "width:{width}px");
    } else {
        let share = 100 * u16::from(cell.across) / u16::from(cell.columns.max(1));
        let _ = write!(out, "width:{share}%");
    }
    out.push_str(";vertical-align:top");
    if let Some(Color { r, g, b }) = cell.fill {
        let _ = write!(out, ";background-color:#{r:02x}{g:02x}{b:02x}");
    }
    let block = &rest[0];
    let mut style = String::from(";");
    html_para::line(&mut style, block.shape.para.line);
    style.push_str(align_of(block.shape.align));
    out.push_str(style.trim_end_matches(';'));
    out.push_str("\">");
    text(out, block);
    out.push_str("</td>");
}

/// A list that is open, and whether an item in it is: a nested list stands in its item.
struct Open {
    list: List,
    item: bool,
    align: Align,
}

/// Closes the lists deeper than `depth`, each with its open item.
fn close(out: &mut String, lists: &mut Vec<Open>, depth: usize) {
    while lists.len() > depth {
        let Some(Open { list, item, .. }) = lists.pop() else {
            return;
        };
        if item {
            out.push_str("</li>");
        }
        out.push_str(match list {
            List::Bullets => "</ul>",
            List::Numbers => "</ol>",
        });
    }
}

/// The class with the mark of the program and the name of a paragraph's style.
pub(super) fn classes(mark: Option<Mark>, named: Option<Named>) -> String {
    match (mark.map(Mark::name), named.map(Named::class)) {
        (None, None) => String::new(),
        (Some(one), None) | (None, Some(one)) => format!(" class=\"{one}\""),
        (Some(mark), Some(named)) => format!(" class=\"{mark} {named}\""),
    }
}

/// The declaration of an alignment, none for the usual one.
pub(super) fn align_of(align: Align) -> &'static str {
    match align {
        Align::Left => "",
        Align::Center => "text-align:center",
        Align::Right => "text-align:right",
        Align::Justify => "text-align:justify",
    }
}

fn align(align: Align) -> String {
    match align_of(align) {
        "" => String::new(),
        said => format!(" style=\"{said}\""),
    }
}

/// The block's text: its runs, those of one link in one `a`.
fn text(out: &mut String, block: &Block) {
    let mut link = None;
    for (run, format) in block.runs() {
        if format.link != link {
            if link.is_some() {
                out.push_str("</a>");
            }
            if let Some(target) = &format.link {
                out.push_str("<a href=\"");
                target.chars().for_each(|c| escape(out, c));
                out.push_str("\">");
            }
            link.clone_from(&format.link);
        }
        let (start, end) = tags(format);
        out.push_str(&start);
        let text = block.text();
        for (at, c) in text[run.clone()].char_indices() {
            let at = run.start + at;
            match c {
                '\n' => out.push_str("<br>"),
                MARK => {
                    if let Some(picture) = &format.picture {
                        image(out, picture);
                    }
                }
                ' ' if is_lost(text, at) => out.push_str("&nbsp;"),
                c => escape(out, c),
            }
        }
        out.push_str(&end);
    }
    if link.is_some() {
        out.push_str("</a>");
    }
    // A line that ends the block empty shows only with a break of its own.
    if block.is_empty() || block.text().ends_with('\n') {
        out.push_str("<br>");
    }
}

/// Whether HTML would swallow a blank at `at` (or the next one): it starts or ends its line, or
/// another follows.
pub(super) fn is_lost(text: &str, at: usize) -> bool {
    let before = text[..at].chars().next_back();
    let after = text[at..].chars().nth(1);
    matches!(before, None | Some('\n')) || matches!(after, None | Some('\n' | ' ' | '\u{a0}'))
}

pub(super) fn escape(out: &mut String, c: char) {
    match c {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        '\u{a0}' => out.push_str("&nbsp;"),
        c => out.push(c),
    }
}

/// The tags around a run.
fn tags(format: &Format) -> (String, String) {
    let mut start = String::new();
    let mut end = String::new();
    let mut style = String::new();
    if let Some(c) = format.color {
        let _ = write!(style, "color:#{:02x}{:02x}{:02x};", c.r, c.g, c.b);
    }
    if let Some(c) = format.highlight {
        let _ = write!(
            style,
            "background-color:#{:02x}{:02x}{:02x};",
            c.r, c.g, c.b
        );
    }
    if let Some(face) = format.face {
        // Single quotes: the attribute's own are double.
        let _ = write!(style, "font-family:'{}',{};", face.name(), face.family());
    }
    if let Some(size) = format.size {
        let _ = write!(style, "font-size:{size}px;");
    }
    if !style.is_empty() {
        let _ = write!(start, "<span style=\"{}\">", style.trim_end_matches(';'));
        end.push_str("</span>");
    }
    // Outside the lines, so that they are drawn where the raised words stand.
    let switches = [
        (format.script == Some(Script::Super), "<sup>", "</sup>"),
        (format.script == Some(Script::Sub), "<sub>", "</sub>"),
        (format.bold, "<b>", "</b>"),
        (format.italic, "<i>", "</i>"),
        (format.underline, "<u>", "</u>"),
        (format.strike, "<s>", "</s>"),
    ];
    for (on, open, close) in switches {
        if on {
            start.push_str(open);
            end.insert_str(0, close);
        }
    }
    (start, end)
}

/// The tag of a picture: both sides as attributes, which old mail programs take its size from.
fn image(out: &mut String, picture: &Picture) {
    let _ = write!(out, "<img src=\"{}\" alt=\"", cid_address(&picture.id));
    picture.alt.chars().for_each(|c| escape(out, c));
    let (width, height) = (picture.width, picture.height);
    let _ = write!(out, "\" width=\"{width}\" height=\"{height}\">");
}

/// `id` as a `cid:` address's: what is no ordinary character of one is written in hex.
fn cid_address(id: &str) -> String {
    let mut out = String::from("cid:");
    for byte in id.bytes() {
        if byte.is_ascii_alphanumeric() || b"@.-_$+=".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

//! HTML out and in: the round trip over made-up documents, the written HTML inside the safe
//! subset, and foreign HTML, hostile and ordinary.

use std::time::{Duration, Instant};

use super::super::{
    Align, Block, Color, Document, Face, Format, Kind, List, MAX_BLOCK, MAX_BLOCKS, MAX_TEXT,
    Script, Shape, html_out::is_lost, split,
};
use super::{from_html, with_pictures};
use crate::rich::arbitrary::{self, Rng};

/// `doc` as HTML brings it back: a hard blank where only a hard one can be written is an
/// ordinary one.
fn canonical(doc: &Document) -> Document {
    let blocks = doc
        .blocks()
        .iter()
        .map(|block| {
            let mut out = Block::new(block.shape);
            for (run, format) in block.runs() {
                for (at, c) in block.text()[run.clone()].char_indices() {
                    let hard = c == '\u{a0}' && is_lost(block.text(), run.start + at);
                    out.push(&(if hard { ' ' } else { c }).to_string(), format);
                }
            }
            out
        })
        .collect();
    Document::new(blocks)
}

/// The written HTML holds only what the module says it does, and nothing
/// is cut in it.
fn inside_the_subset(html: &str) {
    let read = crate::rich::html::read(html);
    assert!(!read.cut.any(), "{:?}\n{html}", read.cut);
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        let end = at + rest[at..].find('>').expect("a tag ends");
        let tag = &rest[at + 1..end];
        let (name, attribute) = tag.split_once(' ').unwrap_or((tag, ""));
        let name = name.trim_start_matches('/');
        assert!(
            [
                "div",
                "hr",
                "p",
                "h1",
                "h2",
                "h3",
                "ul",
                "ol",
                "li",
                "blockquote",
                "br",
                "a",
                "b",
                "i",
                "u",
                "s",
                "sup",
                "sub",
                "span",
                "img",
                "colgroup",
                "col",
                "table",
                "tr",
                "td"
            ]
            .contains(&name),
            "{tag}"
        );
        // The mark of a program stands before all else.
        let own = ["sign-off", "answered"];
        let attribute = own.iter().fold(attribute.to_owned(), |rest, mark| {
            let rest = rest.replace(&format!("class=\"{mark}\""), "");
            rest.replace(&format!("class=\"{mark} "), "class=\"")
        });
        let attribute = attribute.trim_start();
        let good = match name {
            "a" if !attribute.is_empty() => {
                ["http://", "https://", "mailto:"].iter().any(|scheme| {
                    attribute
                        .to_lowercase()
                        .starts_with(&format!("href=\"{scheme}"))
                })
            }
            "img" => attribute.starts_with("src=\"cid:"),
            // A title, a subtitle and the style without room have their names.
            "p" if !attribute.is_empty() => {
                let names = ["MsoTitle", "MsoSubtitle", "MsoNoSpacing"];
                let style = names
                    .iter()
                    .find_map(|name| attribute.strip_prefix(&format!("class=\"{name}\" ")));
                let style = style.unwrap_or(attribute);
                style.starts_with("style=\"") && style.matches("=\"").count() == 1
            }
            "table" if !attribute.is_empty() => attribute.starts_with("border=\""),
            "td" | "col" => {
                let names = attribute
                    .split("=\"")
                    .map(|part| part.rsplit([' ', '"']).next());
                let allowed = [
                    Some("style"),
                    Some("width"),
                    Some("colspan"),
                    Some("rowspan"),
                ];
                let mut names = names.take(attribute.matches("=\"").count());
                names.all(|name| allowed.contains(&name))
            }
            _ => attribute.is_empty() || attribute.starts_with("style=\""),
        };
        assert!(good, "{tag}");
        if attribute.starts_with("style") {
            assert!(
                !attribute.contains("url") && !attribute.contains('('),
                "{tag}"
            );
        }
        rest = &rest[end + 1..];
    }
}

#[test]
fn what_is_written_comes_back_the_same() {
    for seed in 0..3_000 {
        let doc = arbitrary::document(&mut Rng::new(seed));
        let html = doc.to_html();
        inside_the_subset(&html);
        let (back, cut) = with_pictures(&html, &arbitrary::known);
        assert!(!cut, "seed {seed}");
        assert_eq!(back, canonical(&doc), "seed {seed}\n{html}");
        // And again: the same HTML, so a draft stored twice does not drift.
        assert_eq!(back.to_html(), html, "seed {seed}");
    }
}

#[test]
fn foreign_html_settles_after_one_reading() {
    let tags = [
        "<p>",
        "</p>",
        "<div>",
        "</div>",
        "<ul>",
        "</ul>",
        "<ol>",
        "<li>",
        "</li>",
        "<b>",
        "</b>",
        "<i style='color:red'>",
        "</i>",
        "<a href='https://example.test/'>",
        "</a>",
        "<br>",
        "<hr>",
        "<table><tr><td>",
        "</td><td>",
        "</td></tr></table>",
        "<blockquote>",
        "</blockquote>",
        "<h1>",
        "</h1>",
        "<pre>",
        "</pre>",
        "\n",
        "&nbsp;",
        "<span style='font-size:20pt'>",
        "</span>",
        "<div style='text-align:right'>",
        "<img alt='Bild' src='https://x.test/p.png'>",
        "<img alt='Logo' src='cid:a@image' width=40>",
        "<img src='cid:gone@elsewhere'>",
        "<style>b{}</style>",
        "<script>x</script>",
        "<a href='javascript:x'>",
        "<center>",
        "\t",
    ];
    for seed in 0..3_000 {
        let mut rng = Rng::new(seed);
        let mut html = String::new();
        for _ in 0..rng.below(40) {
            let pieces = if rng.one_in(2) {
                &tags[..]
            } else {
                arbitrary::PIECES
            };
            html.push_str(rng.pick(pieces));
        }
        let read = |html: &str| with_pictures(html, &arbitrary::known).0;
        let doc = read(&html);
        let written = doc.to_html();
        inside_the_subset(&written);
        assert_eq!(read(&written), doc, "seed {seed}\n{html}\n{written}");
    }
}

fn texts(html: &str) -> Vec<String> {
    let (doc, _) = from_html(html);
    doc.blocks().iter().map(|b| b.text().to_owned()).collect()
}

#[test]
fn ordinary_html_is_read_as_it_looks() {
    assert_eq!(
        texts("<p>Hallo  <b>Welt</b>,\n wie geht's?</p>\n<p>&nbsp;</p><p>Gru\u{df}<br>Bob</p>"),
        ["Hallo Welt, wie geht's?", " ", "Gru\u{df}\nBob"]
    );
    assert_eq!(texts(""), [""]);
    assert_eq!(texts("nur Text"), ["nur Text"]);
    assert_eq!(
        texts("<table><tr><td>a<table><tr><td>x</td></tr></table></td><td>b</td></tr></table>"),
        ["a", "x", "b"]
    );
    assert_eq!(texts("<pre>a  b\n\tc</pre>"), ["a  b\n    c"]);
    assert_eq!(
        texts("<p>x<img alt='Logo' src='https://x.test/a'><img src='https://x.test/b'></p>"),
        ["x[Logo]"]
    );
    assert_eq!(texts("<p>a<span style='display:none'>b</span></p>"), ["a"]);
    let (doc, _) = from_html(
        "<h1>Titel</h1><ul><li>eins<ol><li>zwei</li></ol></li><li><p>drei</p><p>vier</p></li></ul>\
         <blockquote type='cite'>alt<blockquote>\u{e4}lter</blockquote></blockquote>",
    );
    let item = |list, level| Kind::Item { list, level };
    let shapes: Vec<(Kind, u8, &str)> = doc
        .blocks()
        .iter()
        .map(|block| (block.shape.kind, block.shape.quote, block.text()))
        .collect();
    assert_eq!(
        shapes,
        [
            (Kind::Paragraph, 0, "Titel"),
            (Kind::Paragraph, 0, ""),
            (item(List::Bullets, 0), 0, "eins"),
            (item(List::Numbers, 1), 0, "zwei"),
            (item(List::Bullets, 0), 0, "drei\nvier"),
            (Kind::Paragraph, 1, "alt"),
            (Kind::Paragraph, 2, "\u{e4}lter"),
        ]
    );
    let title = doc.blocks()[0].format_at(0);
    assert!(title.bold && title.size == Some(27));
}

/// What stands apart on the page stands apart in the document too.
#[test]
fn the_room_between_two_paragraphs_is_an_empty_line() {
    assert_eq!(texts("<p>a</p><p>b</p>"), ["a", "", "b"]);
    assert_eq!(
        texts("<p>a</p><div>b</div><div>c</div>"),
        ["a", "", "b", "c"]
    );
    // One is enough, and none stands at the start or the end.
    assert_eq!(texts("<p>a</p><div><br></div><p>b</p>"), ["a", "", "b"]);
    // A word processor's lines have no room around them; its empty ones are what parts them.
    let line = "<p style='margin:0cm;margin-bottom:.0001pt'>";
    assert_eq!(
        texts(&format!(
            "{line}a</p>{line}b</p>{line}&nbsp;</p>{line}c</p>"
        )),
        ["a", "b", " ", "c"]
    );
    // Room its style names is the paragraph's own: no line of its own stands for it.
    let named = "<p style='margin:0 0 8pt'>a</p><p style='margin:0 0 8pt'>b</p>";
    assert_eq!(texts(named), ["a", "b"]);
    let (doc, _) = from_html(named);
    assert!(doc.blocks().iter().all(|block| block.shape.para.after));
    // An item's paragraphs are its lines; a quote begins and ends with its words.
    assert_eq!(texts("<ul><li><p>a</p><p>b</p></li></ul>"), ["a\nb"]);
    let (doc, _) = from_html("<blockquote><p>a</p><p>b</p></blockquote><p>c</p>");
    let quotes: Vec<(u8, &str)> = doc
        .blocks()
        .iter()
        .map(|block| (block.shape.quote, block.text()))
        .collect();
    assert_eq!(quotes, [(1, "a"), (1, ""), (1, "b"), (0, ""), (0, "c")]);
    // What is pasted keeps the lines it has.
    let pasted = super::pasted("<p>a</p><p>b</p>", 10, &|_| None).0;
    assert_eq!(pasted.blocks().len(), 2);
}

#[test]
fn every_format_is_written_and_read() {
    let format = Format {
        bold: true,
        italic: true,
        underline: true,
        strike: true,
        script: Some(Script::Super),
        color: Some(Color { r: 1, g: 2, b: 3 }),
        highlight: Some(Color {
            r: 255,
            g: 255,
            b: 0,
        }),
        face: Face::named("courier new"),
        size: Some(24),
        link: Some("https://example.test/?a=1&b=2".into()),
        picture: None,
    };
    let shape = Shape {
        align: Align::Center,
        ..Shape::default()
    };
    let doc = Document::new(vec![Block::of(shape, "a<b", &format)]);
    assert_eq!(
        doc.to_html(),
        "<div style=\"text-align:center\"><a href=\"https://example.test/?a=1&amp;b=2\">\
         <span style=\"color:#010203;background-color:#ffff00;font-family:'Courier New',monospace;font-size:24px\">\
         <sup><b><i><u><s>a&lt;b</s></u></i></b></sup></span></a></div>"
    );
    assert_eq!(from_html(&doc.to_html()).0, doc);
}

#[test]
fn hostile_html_leaves_only_text() {
    let nasty = "<script>alert(1)</script><style>@import url(https://evil.test/s)</style>\
        <img src='https://evil.test/p.png' onerror='alert(1)' alt='x'>\
        <a href='java&#9;script:alert(1)'>klick</a><a href='data:text/html,x'>d</a>\
        <form action='https://evil.test/f'><input value='y'></form>\
        <iframe src='https://evil.test/i'></iframe><base href='https://evil.test/'>\
        <p style='background:url(https://evil.test/b);color:red' onclick='x()'>rot\u{202e}</p>\
        <svg onload=alert(1)><a xlink:href='https://evil.test/x'>s</a></svg>\
        <meta http-equiv=refresh content='0;url=https://evil.test/r'>\
        <link rel=stylesheet href='https://evil.test/l'>";
    let (doc, _) = from_html(nasty);
    let html = doc.to_html();
    inside_the_subset(&html);
    assert!(!html.contains("evil.test"), "{html}");
    assert!(!html.contains("alert"), "{html}");
    assert!(!html.contains('\u{202e}'), "{html}");
    assert!(html.contains("rot") && html.contains("klick"), "{html}");
    for raw in [
        "<a href=\"https://a.test\"<img src=x onerror=alert(1)>><script>",
        "<script>alert(1)",
        "<table><td><table><td>a<tr>b</table><li>c",
        "</p></div><b><p>a</b>b</p><![CDATA[c]]>",
        "<a href='java&#9;script:x()'>d</a><style>p{background:url(//e.test)}",
        "<img src=cid:a@b><img src='data:image/svg+xml,<svg onload=x()>'>",
        "\u{0}<b\u{0}>\u{feff}\u{2066}x</b>&#0;&#x202e;&#xd800;",
    ] {
        let (doc, _) = from_html(raw);
        let html = doc.to_html();
        inside_the_subset(&html);
        // A stable reading, whatever came.
        assert_eq!(from_html(&html).0, doc, "{raw}");
    }
}

#[test]
fn huge_input_is_bounded_and_read_in_one_pass() {
    let start = Instant::now();
    let words = "Wort <b>fett</b> ".repeat(100_000);
    let (doc, cut) = from_html(&words);
    assert!(cut && doc.size() <= MAX_TEXT + MAX_BLOCK, "{}", doc.size());
    assert!(doc.blocks().iter().all(|block| block.len() <= MAX_BLOCK));
    let (doc, cut) = from_html(&"<p>x".repeat(60_000));
    assert!(cut && doc.blocks().len() <= MAX_BLOCKS);
    let (_, _) = from_html(&"<blockquote><ul><li>".repeat(20_000));
    let (_, _) = from_html(&"&nbsp; ".repeat(100_000));
    let _ = from_html(&format!(
        "<a href='https://x.test/{}'>a",
        "y".repeat(3_000_000)
    ));
    let took = start.elapsed();
    assert!(took < Duration::from_secs(60), "{took:?}");
}

#[test]
fn a_long_block_is_split_where_it_breaks() {
    let block = |text: &str| Block::of(Shape::default(), text, &Format::default());
    assert_eq!(split(block("kurz")), [block("kurz")]);
    let line = "x".repeat(MAX_BLOCK - 10);
    let parts = split(block(&format!("{line}\n{line}")));
    assert_eq!(parts, [block(&line), block(&line)]);
    let words = "Wort ".repeat(MAX_BLOCK / 2);
    let parts = split(block(&words));
    assert!(parts.iter().all(|part| part.len() <= MAX_BLOCK));
    let joined: String = parts.iter().map(Block::text).collect();
    assert_eq!(joined, words);
    // No blank and no letter that starts one for sure: still split, between characters.
    let marks = "\u{301}".repeat(MAX_BLOCK);
    let parts = split(block(&marks));
    assert!(parts.len() > 1 && parts.iter().all(|part| !part.is_empty()));
}

/// Raised by its element or by a style, as Word, the browsers and Google Docs write
/// it; the size it is made smaller with is no size of the words.
#[test]
fn superscript_and_subscript_are_read_however_they_are_written() {
    for (foreign, own) in [
        ("x<sup>2</sup>", "x<sup>2</sup>"),
        ("H<sub>2</sub>O", "H<sub>2</sub>O"),
        (
            "<span style='font-size:20px'>x<span style='font-size:0.6em;vertical-align:super'>2</span></span>",
            "<span style=\"font-size:20px\">x</span><span style=\"font-size:20px\"><sup>2</sup></span>",
        ),
        (
            "x<sup style='font-size:10.5px;vertical-align:super'>2</sup>",
            "x<sup>2</sup>",
        ),
        (
            "x<sup style='font-size:24px'>2</sup>",
            "x<span style=\"font-size:24px\"><sup>2</sup></span>",
        ),
        ("<sup>a<sub>b</sub></sup>", "<sup>a</sup><sub>b</sub>"),
        ("x<span style='vertical-align:7px'>2</span>", "x2"),
    ] {
        let doc = from_html(&format!("<div>{foreign}</div>")).0;
        assert_eq!(doc.to_html(), format!("<div>{own}</div>"), "{foreign}");
    }
    // Of a cell or a paragraph it says where the text stands.
    let table = "<table border=1><tr><td style='vertical-align:super'>a</td></tr></table>\
        <p style='vertical-align:sub'>b</p>";
    let doc = from_html(table).0;
    let blocks = doc.blocks().iter();
    let mut formats = blocks.flat_map(|block| block.runs().map(|(_, format)| format.script));
    assert!(formats.all(|script| script.is_none()));
}

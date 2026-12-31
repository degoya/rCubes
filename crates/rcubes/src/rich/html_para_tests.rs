use crate::rich::doc::Edges;

use crate::rich::doc::{
    Block, Color, Document, Format, Kind, List, Para, Shape, Style,
    html_in::from_html,
    paste::{Keep, from_clipboard},
};

fn doc(shapes: &[Shape]) -> Document {
    let blocks = shapes.iter().map(|shape| {
        let mut block = Block::of(*shape, "Text", &Format::default());
        block.restyle(shape.para.style, &Format::default());
        block
    });
    Document::new(blocks.collect())
}

fn with(para: Para) -> Shape {
    Shape {
        para,
        ..Shape::default()
    }
}

/// What `html` says of its first block and is read again as.
fn first(html: &str) -> Para {
    from_html(html).0.blocks()[0].shape.para
}

/// Nothing is written but what Outlook, Gmail and Thunderbird show: these
/// declarations, these elements, whole pixels or percent, no negative margin, no line wider
/// than a pixel.
#[test]
fn only_what_every_mail_program_shows_is_written() {
    const DECLARED: [&str; 11] = [
        "margin",
        "line-height",
        "font-weight",
        "font-size",
        "background-color",
        "border",
        "border-top",
        "border-bottom",
        "padding",
        "color",
        "text-align",
    ];
    let yellow = Some(Color {
        r: 255,
        g: 240,
        b: 120,
    });
    let mut shapes: Vec<Shape> = Style::ALL
        .into_iter()
        .map(|style| {
            with(Para {
                style,
                ..Para::default()
            })
        })
        .collect();
    for edges in [Edges::ALL, Edges::TOP, Edges::BOTTOM] {
        shapes.push(with(Para {
            line: Some(115),
            before: true,
            after: true,
            fill: yellow,
            edges,
            ..Para::default()
        }));
    }
    let doc = doc(&shapes);
    let html = doc.to_html();
    for style in html.split("style=\"").skip(1) {
        let style = style.split('"').next().expect("a value");
        for said in style.split(';').filter(|said| !said.is_empty()) {
            let (name, value) = said.split_once(':').expect("a declaration");
            assert!(DECLARED.contains(&name), "{name}: {html}");
            assert!(!value.contains('-') && !value.contains("em"), "{said}");
        }
    }
    for tag in html.split('<').skip(1) {
        let tag = tag.trim_start_matches('/');
        let tag = tag.split([' ', '>']).next().expect("a name");
        let known = ["div", "p", "h1", "h2", "h3", "span", "b"];
        assert!(known.contains(&tag), "{tag}: {html}");
    }
    assert!(html.contains("line-height:115%;line-height:1.15"), "{html}");
    // Read again it is the same.
    assert_eq!(from_html(&html).0, doc);
}

#[test]
fn headings_are_headings_and_titles_have_their_name() {
    let html = |style| {
        doc(&[with(Para {
            style,
            ..Para::default()
        })])
        .to_html()
    };
    assert_eq!(
        html(Style::Heading2),
        "<h2 style=\"margin:0px 0px 0px 0px;font-weight:normal;font-size:14px\">\
         <span style=\"font-size:21px\"><b>Text</b></span></h2>"
    );
    assert!(html(Style::Title).starts_with("<p class=\"MsoTitle\" style=\"margin:0px"));
    assert_eq!(html(Style::Normal), "<div>Text</div>", "as ever");
}

/// Neighbours with the same frame stand in one element, so one frame is seen.
#[test]
fn neighbours_share_one_frame_at_the_other_end_too() {
    let framed = with(Para {
        edges: Edges::ALL,
        ..Para::default()
    });
    let mut quoted = framed;
    quoted.quote = 1;
    let doc = doc(&[framed, framed, Shape::default(), framed, quoted]);
    let html = doc.to_html();
    let frame = "<div style=\"border:1px solid #808080;padding:2px 6px\">";
    assert_eq!(html.matches(frame).count(), 3, "{html}");
    assert!(html.starts_with(&format!("{frame}<div>Text</div><div>Text</div></div>")));
    assert_eq!(from_html(&html).0, doc);
}

/// A line above alone moves no text in, there as here.
#[test]
fn a_line_above_alone_has_no_room_at_the_sides() {
    let top = with(Para {
        edges: Edges::TOP,
        ..Para::default()
    });
    assert_eq!(
        doc(&[top]).to_html(),
        "<div style=\"border-top:1px solid #808080;padding:2px 0px\"><div>Text</div></div>"
    );
}

/// An item's look stands in its item: a list in it takes nothing over.
#[test]
fn an_item_keeps_its_own() {
    let item = |level, para| Shape {
        kind: Kind::Item {
            list: List::Numbers,
            level,
        },
        para,
        ..Shape::default()
    };
    let look = Para {
        line: Some(200),
        after: true,
        edges: Edges::ALL,
        ..Para::default()
    };
    let doc = doc(&[
        item(0, look),
        item(1, Para::default()),
        item(0, Para::default()),
    ]);
    assert_eq!(from_html(&doc.to_html()).0, doc, "{}", doc.to_html());
}

/// What Word, Outlook and web mailers write for the same.
#[test]
fn the_same_of_other_programs_is_read() {
    let word = "<div style='border:solid windowtext 1.0pt;padding:1.0pt 4.0pt 1.0pt 4.0pt'>\
        <p class=MsoNormal style='margin:0cm;line-height:150%;border:none;padding:0cm'>Eins</p>\
        <p class=MsoNormal style='margin:0cm;line-height:150%;border:none;padding:0cm'>Zwei</p>\
        </div>";
    let (read, _) = from_html(word);
    assert_eq!(read.blocks().len(), 2);
    for block in read.blocks() {
        let para = block.shape.para;
        assert_eq!((para.edges, para.line), (Edges::ALL, Some(150)));
    }
    let title = first("<p class=MsoTitle><span style='font-size:28pt'>Bericht</span></p>");
    assert_eq!(title.style, Style::Title);
    assert_eq!(first("<h3>Drei</h3>").style, Style::Heading3);
    assert_eq!(first("<h5>F\u{fc}nf</h5>").style, Style::Normal);
    let shaded = first("<p style='background:#ffff00;margin:0 0 8pt'>Gelb</p>");
    assert_eq!(
        shaded.fill,
        Some(Color {
            r: 255,
            g: 255,
            b: 0
        })
    );
    assert!(shaded.after && !shaded.before);
    let top = first("<div style='border-top:solid #E1E1E1 1.0pt'><p>Von: Ada</p></div>");
    assert_eq!(top.edges, Edges::TOP);
}

/// A page's sheet, its paper and heights nobody chose are none of the text's.
#[test]
fn what_is_the_page_s_is_left_out() {
    let nothing = Para::default();
    assert_eq!(first("<p style='background:#fff;margin:0'>a</p>"), nothing);
    assert_eq!(first("<p style='line-height:107%;margin:0'>a</p>"), nothing);
    assert_eq!(first("<p style='line-height:20px;margin:0'>a</p>"), nothing);
    let sheet = "<div style='background:#eee;border:1px solid red'><div><div>a</div></div>\
                 <blockquote>b</blockquote></div>";
    assert_eq!(first(sheet), nothing);
    assert_eq!(
        first("<p style='line-height:5000%;margin:0'>a</p>").line,
        Some(500)
    );
}

/// Pasted: with its formats all of it; without, a heading stays one and looks like it.
#[test]
fn a_paste_keeps_what_the_setting_says() {
    let html = "<h1>Titel</h1><p style='line-height:200%;margin:0;background:#ffff00'>Text</p>";
    let (all, _) = from_clipboard(html, Keep::Formats);
    assert_eq!(all.blocks()[0].shape.para.style, Style::Heading1);
    assert_eq!(all.blocks()[1].shape.para.line, Some(200));
    assert!(all.blocks()[1].shape.para.fill.is_some());
    let (some, _) = from_clipboard(html, Keep::Meaning);
    assert_eq!(some.blocks()[0].shape.para.style, Style::Heading1);
    assert_eq!(some.blocks()[0].format_at(1).size, Some(27));
    assert_eq!(some.blocks()[1].shape.para, Para::default());
}

/// The text part has an empty line where the text shows room.
#[test]
fn room_is_an_empty_line_in_the_plain_text() {
    let apart = with(Para {
        after: true,
        ..Para::default()
    });
    let doc = doc(&[apart, apart, Shape::default(), Shape::default()]);
    assert_eq!(doc.to_text(), "Text\n\nText\n\nText\nText");
}

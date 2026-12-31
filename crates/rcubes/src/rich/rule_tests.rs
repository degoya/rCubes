//! The horizontal line read from HTML and written as HTML and as text.

use super::DASHES;
use crate::rich::doc::{
    Align, Block, Document, Format, Kind, MAX_BLOCKS, Shape, html_in::from_html,
};

fn read(html: &str) -> Document {
    from_html(html).0
}

/// The words of each block, a line as `=`, with its quotes before it.
fn told(document: &Document) -> Vec<String> {
    let blocks = document.blocks().iter();
    let one = |block: &Block| {
        let words = if block.is_rule() { "=" } else { block.text() };
        format!("{}{words}", ">".repeat(usize::from(block.shape.quote)))
    };
    blocks.map(one).collect()
}

/// As Outlook, Gmail, Thunderbird and a newsletter write it.
#[test]
fn foreign_lines_are_read() {
    for (html, says) in [
        ("<div>a</div><hr><div>b</div>", vec!["a", "=", "b"]),
        // Its look is the sender's; here it is a line.
        (
            "<div>a</div><hr size='3' width='50%' align='center' color='red' \
             style='border:none;border-top:3px solid #f00'><div>b</div>",
            vec!["a", "=", "b"],
        ),
        // Outlook wraps it in a paragraph of its own.
        (
            "<div>a</div><div class=MsoNormal align=center style='text-align:center'>\
             <hr size=2 width='100%' align=center></div><div>b</div>",
            vec!["a", "=", "b"],
        ),
        // In the middle of words it parts them.
        ("<div>a<hr>b</div>", vec!["a", "=", "b"]),
        ("<div><b>a<hr>b</b></div>", vec!["a", "=", "b"]),
        ("<div>a</div><hr><hr><div>b</div>", vec!["a", "=", "=", "b"]),
        ("<blockquote>a<hr>b</blockquote>", vec![">a", ">=", ">b"]),
    ] {
        let document = read(html);
        assert_eq!(told(&document), says, "{html}");
        let rules = document.blocks().iter().filter(|block| block.is_rule());
        assert!(rules.clone().all(|rule| rule.shape.align == Align::Left));
        // Written and read again it is the same.
        assert_eq!(read(&document.to_html()), document, "{html}");
    }
    // A cell holds one text: the line there parts it and is none.
    let cell = read("<table border=1><tr><td>a<hr>b</td><td>c</td></tr></table>");
    assert!(!cell.blocks().iter().any(Block::is_rule));
    assert_eq!(cell.blocks()[0].text(), "a\nb");
}

#[test]
fn it_is_written_bare_in_html_and_as_dashes_in_text() {
    let line = |text: &str| Block::of(Shape::default(), text, &Format::default());
    let document = Document::new(vec![line("a"), Block::rule(0), line("b")]);
    let html = document.to_html();
    assert_eq!(html.matches("<hr>").count(), 1, "{html}");
    assert_eq!(document.to_text(), format!("a\n{DASHES}\nb"));
    let quoted = Document::new(vec![line("a"), Block::rule(1)]);
    assert!(quoted.to_text().ends_with(&format!("> {DASHES}")));
    // It is no signature's dashes, and it fits a line.
    assert!(DASHES.len() <= 72 && DASHES.trim() != "--");
}

#[test]
fn it_says_something_and_is_no_line_to_write_in() {
    let rule = Block::rule(2);
    assert!(rule.is_rule() && !rule.says_nothing() && Block::default().says_nothing());
    assert_eq!(rule.beside().shape.kind, Kind::Paragraph);
    assert_eq!(rule.beside().shape.quote, 2);
    assert_eq!(rule.clone().or_line(), rule.beside());
    assert!(!Document::new(vec![rule]).is_blank());
}

#[test]
fn a_flood_of_lines_has_an_end() {
    let (document, _) = from_html(&"<hr>".repeat(MAX_BLOCKS + 50));
    assert!(document.blocks().len() <= MAX_BLOCKS);
}

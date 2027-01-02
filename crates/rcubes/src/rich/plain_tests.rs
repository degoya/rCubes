//! What a document says as plain text.

use super::{formatted, plain};
use crate::rich::{
    doc::{Block, Document, html_in::from_html},
    edit::Pos,
};

fn read(html: &str) -> Document {
    from_html(html).0
}

fn lines(html: &str) -> Vec<String> {
    let blocks = plain(&read(html)).blocks;
    blocks.iter().map(|line| line.text().to_owned()).collect()
}

#[test]
fn it_says_everything_the_document_says() {
    assert_eq!(
        lines("<ul><li>eins</li></ul><ol><li>zwei</li><li>drei</li></ol>"),
        ["- eins", "1. zwei", "2. drei"]
    );
    assert_eq!(
        lines("<div>Siehe <a href=\"https://evil.example.test/x\">Ihre Bank</a>.</div>"),
        ["Siehe Ihre Bank <https://evil.example.test/x>."],
        "no address hides"
    );
    assert_eq!(
        lines("<blockquote>alt<blockquote>\u{e4}lter</blockquote></blockquote>"),
        ["> alt", "> > \u{e4}lter"]
    );
    let table = "<table border='1'><tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr>\
        </table><div>nach</div>";
    assert_eq!(lines(table), ["a\tb", "c\td", "nach"]);
}

#[test]
fn the_marks_stay_and_the_caret_stays_where_it_was() {
    let html = "<div>eins</div><ul><li>zwei</li></ul><div class=\"answered\">Von: Bob</div>";
    let [_, answered] = crate::rich::arbitrary::marks();
    let text = plain(&read(html));
    let marks: Vec<_> = text.blocks.iter().map(|line| line.shape.mark).collect();
    assert_eq!(marks.last(), Some(&answered));
    assert_eq!(text.place(Pos::new(0, 2)), Pos::new(0, 2));
    assert_eq!(text.place(Pos::new(2, 3)).block, 2);
    assert_eq!(text.place(Pos::new(1, 2)), Pos::new(1, 4), "- zw|ei");
    let numbers = "<blockquote><ol><li>a</li><li>b<br>c</li></ol></blockquote>\
        <table border='1'><tr><td>de</td><td>fg</td></tr></table>";
    let text = plain(&read(numbers));
    let behind = |block, offset| {
        let pos = text.place(Pos::new(block, offset));
        &text.blocks[pos.block].text()[pos.offset..]
    };
    assert_eq!((behind(0, 0), behind(1, 0), behind(1, 2)), ("a", "b", "c"));
    assert_eq!((behind(2, 1), behind(3, 1)), ("e\tfg", "g"));
    // Every cell of a row is in its line.
    let table = "<div>vor</div><table border='1'><tr><td>a</td><td>b</td></tr></table>\
        <div>nach</div>";
    let text = plain(&read(table));
    let block = |at| text.place(Pos::new(at, 0)).block;
    assert_eq!([0, 1, 2, 3].map(block), [0, 1, 1, 2]);
}

#[test]
fn a_text_takes_formats_again_with_its_words() {
    let doc = Document::from_plain("a\tb\n> alt").0;
    let texts: Vec<_> = formatted(&doc)
        .iter()
        .map(Block::text)
        .map(str::to_owned)
        .collect();
    assert_eq!(texts, ["a    b", "> alt"]);
}

#[test]
fn a_horizontal_line_is_dashes() {
    let dashes = "-".repeat(40);
    assert_eq!(
        lines("<div>oben</div><hr><div>unten</div>"),
        ["oben", &dashes, "unten"]
    );
}

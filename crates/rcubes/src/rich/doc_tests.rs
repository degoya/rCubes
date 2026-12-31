//! The document and its plain text.

use super::{Block, Document, Format, Kind, List, MAX_BLOCKS, MAX_TEXT, Shape, clean};

fn bold() -> Format {
    Format {
        bold: true,
        ..Format::default()
    }
}

#[test]
fn text_is_cleaned_of_what_no_document_holds() {
    assert_eq!(clean("a\r\nb\rc\u{2028}d\u{b}e"), "a\nb\nc\nd\ne");
    assert_eq!(clean("a\tb\u{7}\u{0}c"), "a    bc");
    assert_eq!(clean("exe\u{202e}gpj\u{2066}x\u{feff}"), "exegpjx");
    assert_eq!(
        clean("\u{1f468}\u{200d}\u{1f469}"),
        "\u{1f468}\u{200d}\u{1f469}"
    );
}

#[test]
fn runs_cover_the_text_and_neighbours_differ() {
    let mut block = Block::of(Shape::default(), "eins zwei", &Format::default());
    block.format(&(5..9), &|format| format.bold = true);
    let runs: Vec<_> = block.runs().map(|(run, f)| (run, f.bold)).collect();
    assert_eq!(runs, [(0..5, false), (5..9, true)]);
    assert_eq!(block.format_at(5), Format::default(), "the one before");
    assert_eq!(block.format_at(6), bold());
    let back = {
        let mut joined = block.slice(0..7);
        joined.append(&block.slice(7..9));
        joined
    };
    assert_eq!(back, block);
    block.format(&(0..9), &|format| format.bold = false);
    assert_eq!(block.runs().count(), 1);
}

#[test]
fn plain_text_marks_lists_and_quotes() {
    let item = |list, level, quote| Shape {
        kind: Kind::Item { list, level },
        quote,
        ..Shape::default()
    };
    let of = |shape, text| Block::of(shape, text, &Format::default());
    let quoted = Shape {
        quote: 2,
        ..Shape::default()
    };
    let doc = Document::new(vec![
        of(Shape::default(), "Hallo"),
        of(item(List::Numbers, 0, 0), "eins\nweiter"),
        of(item(List::Bullets, 1, 0), "darunter"),
        of(item(List::Numbers, 0, 0), "zwei"),
        of(quoted, "alt\n"),
        of(Shape::default(), ""),
    ]);
    assert_eq!(
        doc.to_text(),
        "Hallo\n1. eins\n   weiter\n  - darunter\n2. zwei\n> > alt\n> >\n"
    );
}

#[test]
fn text_becomes_a_document_within_its_limits() {
    let (doc, cut) = Document::from_text("a\r\n\r\nb");
    assert!(!cut);
    let texts: Vec<&str> = doc.blocks().iter().map(Block::text).collect();
    assert_eq!(texts, ["a", "", "b"]);
    assert!(Document::from_text("").0.is_blank());
    let (doc, cut) = Document::from_text(&"\u{fc}".repeat(MAX_TEXT));
    assert!(cut && doc.size() <= MAX_TEXT);
    let (doc, cut) = Document::from_text(&"\t".repeat(MAX_TEXT));
    assert!(cut && doc.size() <= MAX_TEXT);
    let (doc, cut) = Document::from_text(&"\n".repeat(MAX_BLOCKS + 5));
    assert!(cut && doc.blocks().len() == MAX_BLOCKS);
}

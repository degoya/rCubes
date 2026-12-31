use super::{is_table, table};
use crate::rich::doc::table::{MAX_CELLS, is_sound};

fn cells(text: &str) -> Vec<String> {
    let (doc, cut) = table(text).expect("a table");
    assert!(!cut && is_sound(doc.blocks()), "{text}");
    let cells = doc.blocks().iter().filter(|block| block.cell().is_some());
    cells.map(|block| block.text().to_owned()).collect()
}

#[test]
fn lines_and_tabs_make_rows_and_columns() {
    assert_eq!(cells("a\tb\r\nc\td\r\n"), ["a", "b", "c", "d"]);
    assert_eq!(cells("a\tb\tc\nd\n"), ["a", "b", "c", "d", "", ""]);
    assert_eq!(cells("\tb"), ["", "b"]);
    // A cell with a break, a tab or quotes stands in quotes; typed quotes are the text's.
    assert_eq!(
        cells("\"a\nb\"\t\"x \"\"y\"\"\"\n\"c\"\td"),
        ["a\nb", "x \"y\"", "\"c\"", "d"]
    );
    assert_eq!(cells("\"a\tb"), ["\"a", "b"]);
    // Borders, so it looks like one.
    let (doc, _) = table("a\tb").expect("a table");
    assert!(doc.table_at(0).expect("a table").border);
}

#[test]
fn only_an_even_one_is_offered() {
    assert!(is_table("a\tb\nc\td\n"));
    for text in [
        "",
        "a b",
        "a\nb",
        "\tAbsatz mit Einzug\nweiter",
        &"x\t".repeat(40),
    ] {
        assert!(!is_table(text), "{text}");
    }
    assert!(table("a b\nc").is_none() && table(&"x\t".repeat(40)).is_none());
}

#[test]
fn a_huge_one_is_cut_at_a_row() {
    let text = "a\tb\tc\n".repeat(MAX_CELLS);
    let (doc, cut) = table(&text).expect("a table");
    assert!(cut && is_sound(doc.blocks()));
    assert!(doc.blocks().len() <= MAX_CELLS + 1);
    assert!(is_table(&text));
}

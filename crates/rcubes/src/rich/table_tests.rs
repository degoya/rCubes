//! Tables: put in, rows and columns, the borders; the edges of a cell; from HTML and to it.

use super::TableChange;
use crate::rich::{
    doc::{Block, Document, html_in::from_html, table::is_sound},
    edit::{Change, Editor, Move, Pos},
};

/// The table's text by rows, the other blocks as they are.
fn shown(editor: &Editor) -> String {
    let doc = editor.document();
    assert!(is_sound(doc.blocks()), "{}", doc.to_html());
    doc.to_text()
}

fn editor(html: &str) -> Editor {
    Editor::new(from_html(html).0)
}

const TWO: &str = "<div>vor</div><table border='1'><tr><td>a</td><td>b</td></tr>\
                   <tr><td>c</td><td>d</td></tr></table><div>nach</div>";

fn at(editor: &mut Editor, block: usize, offset: usize) {
    editor.select(Pos::new(block, offset), Pos::new(block, offset));
}

#[test]
fn rows_and_columns_come_and_go() {
    for (cell, change, wanted) in [
        (3, TableChange::RowAbove, "vor\na | b\n | \nc | d\nnach"),
        (3, TableChange::RowBelow, "vor\na | b\nc | d\n | \nnach"),
        (
            1,
            TableChange::ColumnBefore,
            "vor\n | a | b\n | c | d\nnach",
        ),
        (1, TableChange::ColumnAfter, "vor\na |  | b\nc |  | d\nnach"),
        (2, TableChange::DeleteRow, "vor\nc | d\nnach"),
        (4, TableChange::DeleteRow, "vor\na | b\nnach"),
        (2, TableChange::DeleteColumn, "vor\na\nc\nnach"),
        (2, TableChange::Delete, "vor\nnach"),
    ] {
        let mut editor = editor(TWO);
        at(&mut editor, cell, 0);
        assert!(editor.change_table(change), "{change:?}");
        assert_eq!(shown(&editor), wanted, "{change:?}");
        let caret = editor.selection().caret.block;
        let here = editor.document().blocks()[caret].cell().is_some();
        assert_eq!(here, change != TableChange::Delete, "{change:?}");
        assert!(editor.undo());
        assert_eq!(shown(&editor), "vor\na | b\nc | d\nnach", "{change:?}");
        assert!(editor.redo());
        assert_eq!(shown(&editor), wanted, "{change:?}");
    }
    let mut editor = editor(TWO);
    assert!(!editor.change_table(TableChange::Delete), "no table here");
}

#[test]
fn rows_are_chosen_and_go_together() {
    let mut editor = editor(TWO);
    at(&mut editor, 2, 1);
    assert!(editor.change_table(TableChange::SelectRow));
    assert_eq!(
        editor.selection().ends(),
        (Pos::new(1, 0), Pos::new(2, 1)),
        "the first row"
    );
    let copy = editor.chosen().expect("chosen");
    assert_eq!(copy.to_text(), "a | b\n");
    // Chosen text goes, the cells stay.
    editor.delete(Move::Right);
    assert_eq!(shown(&editor), "vor\n | \nc | d\nnach");
    assert!(editor.change_table(TableChange::Select));
    assert!(editor.change_table(TableChange::DeleteRow));
    assert_eq!(shown(&editor), "vor\nnach");
}

#[test]
fn a_border_goes_and_comes_and_one_column_keeps_it() {
    let mut editor = editor(TWO);
    at(&mut editor, 1, 0);
    assert!(
        editor
            .document()
            .to_html()
            .contains("border:1px solid #808080")
    );
    assert!(editor.change_table(TableChange::Borders));
    let html = editor.document().to_html();
    assert!(
        html.contains("border=\"0\"") && !html.contains("solid"),
        "{html}"
    );
    assert_eq!(from_html(&html).0, *editor.document());
    assert!(editor.change_table(TableChange::DeleteColumn));
    assert!(editor.document().to_html().contains("border=\"1\""));
    assert!(editor.change_table(TableChange::Borders));
    assert!(editor.document().to_html().contains("border=\"1\""));
}

#[test]
fn nothing_is_joined_over_a_cells_edge() {
    let mut editor = editor(TWO);
    at(&mut editor, 1, 0);
    editor.delete(Move::Left);
    assert_eq!(editor.selection().caret, Pos::new(0, 3), "only the caret");
    editor.delete(Move::Right);
    assert_eq!(editor.selection().caret, Pos::new(1, 0));
    assert!(!editor.is_changed());
    at(&mut editor, 5, 0);
    editor.delete(Move::Left);
    assert_eq!(editor.selection().caret, Pos::new(4, 1));
    // From a word before into a cell: the words go, the cells stay.
    editor.select(Pos::new(0, 1), Pos::new(2, 1));
    assert!(editor.insert("X"));
    assert_eq!(shown(&editor), "vX\n | \nc | d\nnach");
    // Enter in a cell is a line of it.
    at(&mut editor, 3, 1);
    assert!(editor.enter());
    assert!(editor.paste_text("1\n2"));
    assert_eq!(editor.document().blocks()[3].text(), "c\n1\n2");
    assert!(is_sound(editor.document().blocks()));
}

#[test]
fn an_empty_line_by_a_table_goes_unless_it_is_needed() {
    let table = "<table border='1'><tr><td>a</td></tr></table>";
    let mut editor = editor(&format!("{table}{table}<div><br></div><div>x</div>"));
    assert_eq!(shown(&editor), "a\n\na\n\nx");
    at(&mut editor, 1, 0);
    editor.delete(Move::Left);
    assert_eq!(shown(&editor), "a\n\na\n\nx", "it parts two tables");
    at(&mut editor, 3, 0);
    editor.delete(Move::Left);
    assert_eq!(shown(&editor), "a\n\na\nx");
    assert_eq!(editor.selection().caret, Pos::new(2, 1));
    // A line to write on before a table that begins the text.
    at(&mut editor, 0, 0);
    assert!(editor.enter());
    assert_eq!(shown(&editor), "\na\n\na\nx");
    assert_eq!(editor.selection().caret, Pos::default());
}

#[test]
fn a_table_is_quoted_whole_and_its_cells_aligned_alone() {
    let mut editor = editor(TWO);
    at(&mut editor, 2, 0);
    editor.change(Change::Align(crate::rich::doc::Align::Right));
    editor.change(Change::Quote);
    editor.change(Change::List(crate::rich::doc::List::Bullets));
    let doc = editor.document().clone();
    assert!(is_sound(doc.blocks()));
    let html = doc.to_html();
    assert_eq!(html.matches("text-align:right").count(), 1, "{html}");
    assert!(html.contains("<blockquote><table") && html.contains("</table></blockquote>"));
    assert!(!html.contains("<li"), "{html}");
    assert_eq!(from_html(&html).0, doc);
}

#[test]
fn tables_of_other_programs_are_made_whole() {
    let read = |html: &str| {
        let (doc, cut) = from_html(html);
        assert!(!cut);
        assert!(is_sound(doc.blocks()));
        assert_eq!(from_html(&doc.to_html()).0, doc);
        doc.to_text()
    };
    // Excel: no paragraphs, a title over two columns, a short row.
    let excel = "<table border=0 cellpadding=0 width=192 style='border-collapse:collapse'>\
        <!--StartFragment--><col width=64 span=3><tr height=20><td colspan=2 class=xl65 \
        style='border:.5pt solid windowtext'>Quartal</td><td>Q1</td></tr>\
        <tr><td align=right>1,5</td><td><b>2</b></td></tr><!--EndFragment--></table>";
    assert_eq!(read(excel), "Quartal |  | Q1\n1,5 | 2 | \n");
    // Word: paragraphs in the cells, a list.
    let word = "<table class=MsoTableGrid border=1 style='border:none'><tr><td \
        style='border:solid windowtext 1.0pt'><p class=MsoNormal>eins<o:p></o:p></p>\
        <p class=MsoNormal>zwei</p></td><td><ul><li>x</li><li>y</li></ul></td></tr></table>";
    assert_eq!(read(word), "eins zwei | \u{2022} x \u{2022} y\n");
    let spans = "<table><tr><td rowspan=2>a</td><td>b</td></tr><tr><td>c</td></tr></table>";
    assert_eq!(read(spans), "a | b\n | c\n");
    // Frames of a page stay text.
    assert_eq!(
        read("<table><tr><td>a</td></tr><tr><td>b</td></tr></table>"),
        "a\nb"
    );
    let wide = "<td>z</td>".repeat(27);
    assert!(!read(&format!("<table><tr>{wide}</tr></table>")).contains('|'));
    assert_eq!(
        read("<table border=1><caption>Titel</caption><tr><th>a</th></tr></table>"),
        "Titel\na\n"
    );
}

#[test]
fn a_chosen_part_is_copied_in_whole_rows() {
    let mut editor = editor(TWO);
    editor.select(Pos::new(2, 0), Pos::new(3, 1));
    let copy = editor.chosen().expect("chosen");
    assert!(is_sound(copy.blocks()));
    assert_eq!(copy.to_text(), " | b\nc | \n");
    // Into another document, between two words.
    let mut other = Editor::new(Document::from_text("xy").0);
    at(&mut other, 0, 1);
    assert!(other.paste(&copy));
    assert_eq!(shown(&other), "x\n | b\nc | \ny");
    let words: Vec<&str> = copy.blocks().iter().map(Block::text).collect();
    assert_eq!(words, ["", "b", "c", "", ""]);
}

/// `a` over two columns, `b` over two rows: `a a b / c d b`.
const MERGED: &str = "<table border=1><tr><td colspan=2>a</td><td rowspan=2>b</td></tr>\
    <tr><td>c</td><td>d</td></tr></table>";

#[test]
fn merged_cells_stay_rectangles_whatever_is_done_to_the_table() {
    let cell = |editor: &Editor, at: usize| {
        let cell = editor.document().blocks()[at].cell().expect("a cell");
        (cell.across, cell.down)
    };
    let mut editor = editor(MERGED);
    assert_eq!([cell(&editor, 0), cell(&editor, 2)], [(2, 1), (1, 2)]);
    // The caret passes over what lies under another cell.
    editor.select(Pos::new(0, 1), Pos::new(0, 1));
    editor.go(Move::Right, false);
    assert_eq!(editor.selection().caret, Pos::new(2, 0));
    editor.select(Pos::new(1, 0), Pos::new(5, 0));
    assert_eq!(editor.selection().anchor.block, 0);
    assert_eq!(editor.selection().caret.block, 2);
    assert_eq!(editor.next_cell(false), Some(true));
    assert_eq!(editor.selection().caret.block, 3);
    // A column within the merged cell widens it, a row within the other lengthens that.
    editor.select(Pos::new(3, 0), Pos::new(3, 0));
    assert!(editor.change_table(TableChange::ColumnAfter));
    assert!(is_sound(editor.document().blocks()));
    assert_eq!(cell(&editor, 0), (3, 1));
    assert!(editor.undo());
    editor.select(Pos::new(3, 0), Pos::new(3, 0));
    assert!(editor.change_table(TableChange::RowAbove));
    assert!(is_sound(editor.document().blocks()));
    assert_eq!(cell(&editor, 2), (1, 3));
    assert!(editor.undo());
    assert_eq!(editor.document(), &from_html(MERGED).0);
    // Its first column gone, the cell keeps its words.
    editor.select(Pos::new(3, 0), Pos::new(3, 0));
    assert!(editor.change_table(TableChange::DeleteColumn));
    assert!(is_sound(editor.document().blocks()));
    assert_eq!(shown(&editor), "a | b\nd | \n");
    assert!(editor.undo());
    // Tab behind the last cell: a row below all of them.
    editor.select(Pos::new(4, 0), Pos::new(4, 0));
    assert_eq!(editor.next_cell(false), Some(true));
    assert!(is_sound(editor.document().blocks()));
    assert_eq!(
        editor.document().table_at(0).map(|table| table.rows),
        Some(3)
    );
    assert!(editor.undo());
    // A part of it is a table of its own.
    editor.select(Pos::new(3, 0), Pos::new(4, 1));
    let copy = editor.chosen().expect("chosen");
    assert!(is_sound(copy.blocks()));
    assert_eq!(copy.to_text(), "c | d | \n");
    for change in [TableChange::Select, TableChange::DeleteRow] {
        assert!(editor.change_table(change));
    }
    assert_eq!(shown(&editor), "");
}

#[test]
fn a_table_larger_than_the_room_is_cut_at_a_row_and_said_so() {
    use crate::rich::doc::{
        MAX_BLOCKS,
        paste::{Keep, from_clipboard},
        table::MAX_CELLS,
    };
    let rows = "<tr><td>a<td>b<td>c</tr>".repeat(MAX_CELLS / 3 + 50);
    let (doc, cut) = from_clipboard(&format!("<table>{rows}</table>"), Keep::Formats);
    assert!(cut && doc.blocks().len() <= MAX_BLOCKS);
    assert!(is_sound(doc.blocks()));
    let table = doc.table_at(0).expect("a table");
    assert_eq!((table.columns, table.rows), (3, MAX_CELLS / 3));
    // Spans that claim more than there is.
    let huge = "<table border=1><tr><td rowspan=65000 colspan=2>a</td><td>b</td></tr></table>";
    let (doc, _) = from_clipboard(huge, Keep::Formats);
    assert!(is_sound(doc.blocks()));
    assert_eq!(doc.to_text(), "a |  | b\n");
}

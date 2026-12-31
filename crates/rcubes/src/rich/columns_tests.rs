//! Whole columns chosen: what is done to them is done to their cells alone, in one
//! step; merged cells; what a pasted column becomes.

use super::super::{Change, Editor, Move, Pos, Switch, TableChange};
use crate::rich::{
    arbitrary::{self, Rng},
    doc::{
        Align, Block, Document,
        html_in::{from_html, with_pictures},
        table::is_sound,
    },
};

const THREE: &str = "<div>vor</div><table border='1'>\
    <tr><td>a</td><td>b</td><td>c</td></tr>\
    <tr><td>d</td><td>e</td><td>f</td></tr></table><div>nach</div>";

/// A title over all three columns, `b` over two rows.
const MERGED: &str = "<table border='1'><tr><td colspan='3'>Titel</td></tr>\
    <tr><td>a</td><td rowspan='2'>b</td><td>c</td></tr>\
    <tr><td>d</td><td>f</td></tr></table>";

fn editor(html: &str) -> Editor {
    Editor::new(from_html(html).0)
}

fn shown(editor: &Editor) -> String {
    let doc = editor.document();
    assert!(is_sound(doc.blocks()), "{}", doc.to_html());
    doc.to_text()
}

/// The caret in the cell `block`, its column chosen by the command.
fn column(editor: &mut Editor, block: usize) {
    editor.select(Pos::new(block, 0), Pos::new(block, 0));
    assert!(editor.change_table(TableChange::SelectColumn));
}

fn words(editor: &Editor) -> Vec<String> {
    let blocks = editor.document().blocks();
    let cells = editor.chosen_cells().expect("columns are chosen");
    let words = cells.iter().map(|at| blocks[*at].text().to_owned());
    words.collect()
}

#[test]
fn the_column_at_the_caret_is_chosen_and_shift_draws_it_on() {
    let mut editor = editor(THREE);
    column(&mut editor, 5);
    assert_eq!(words(&editor), ["b", "e"]);
    // The caret stays in its row: the screen does not jump.
    assert_eq!(editor.selection().caret, Pos::new(5, 1));
    editor.go(Move::Right, true);
    editor.go(Move::Right, true);
    assert_eq!(words(&editor), ["b", "c", "e", "f"]);
    editor.go(Move::Left, true);
    editor.go(Move::Left, true);
    assert_eq!(words(&editor), ["a", "b", "d", "e"]);
    // Without Shift nothing is chosen any more.
    editor.go(Move::Left, false);
    assert!(editor.chosen_cells().is_none() && editor.selection().is_empty());
    // From a selection of text: the columns it touches.
    editor.select(Pos::new(1, 0), Pos::new(5, 1));
    assert!(editor.change_table(TableChange::SelectColumn));
    assert_eq!(words(&editor), ["a", "b", "d", "e"]);
    // An empty column is chosen as well.
    editor.delete(Move::Right);
    column(&mut editor, 1);
    assert!(!editor.selection().is_empty());
    // Outside of a table there is none.
    editor.select(Pos::default(), Pos::default());
    assert!(!editor.change_table(TableChange::SelectColumn));
}

#[test]
fn formats_and_typing_reach_the_chosen_cells_alone_in_one_step() {
    let first = from_html(THREE).0;
    for change in [
        Change::Switch(Switch::Bold),
        Change::Align(Align::Right),
        Change::Grow,
    ] {
        let mut editor = Editor::new(first.clone());
        column(&mut editor, 2);
        editor.change(change);
        for (at, block) in first.blocks().iter().enumerate() {
            let same = editor.document().blocks()[at] == *block;
            assert_eq!(same, ![2, 5].contains(&at), "{change:?} {at}");
        }
        assert_eq!(words(&editor), ["b", "e"], "still chosen");
        assert!(editor.undo());
        assert_eq!(editor.document(), &first, "{change:?}");
        assert_eq!(words(&editor), ["b", "e"], "chosen again");
        assert!(!editor.can_turn(true), "one step");
    }
    let mut editor = Editor::new(first.clone());
    column(&mut editor, 2);
    editor.change(Change::Switch(Switch::Bold));
    assert!(editor.is_on(Switch::Bold), "pressed for the column");
    editor.change(Change::Switch(Switch::Bold));
    assert_eq!(editor.document(), &first, "and off again");
    // Typing goes on in the first cell, all of it one step.
    let mut editor = Editor::new(first.clone());
    column(&mut editor, 5);
    for letter in ["n", "e", "u"] {
        assert!(editor.insert(letter));
    }
    assert_eq!(shown(&editor), "vor\na | neu | c\nd |  | f\nnach");
    assert!(editor.undo() && editor.document() == &first);
    assert!(!editor.can_turn(true));
    // Delete empties the cells, the column stays; its command takes it away.
    column(&mut editor, 2);
    editor.delete(Move::Right);
    assert_eq!(shown(&editor), "vor\na |  | c\nd |  | f\nnach");
    assert!(editor.undo());
    editor.go(Move::Right, true);
    assert!(editor.change_table(TableChange::DeleteColumn));
    assert_eq!(shown(&editor), "vor\na\nd\nnach");
}

#[test]
fn links_and_replacing_mind_the_columns() {
    let mut editor = editor(THREE);
    column(&mut editor, 2);
    assert_eq!(editor.link_text(), "b e");
    assert!(editor.set_link("b e", "https://example.test/"));
    assert_eq!(shown(&editor), "vor\na | b | c\nd | e | f\nnach");
    let links = editor.document().to_html().matches("<a href").count();
    assert_eq!(links, 2);
    assert!(editor.link_here().is_none());
    editor.remove_link();
    assert!(!editor.document().to_html().contains("<a href"));
    // Replace looks for one place; a column whose cell says it is none.
    let needle = crate::find::Find::new("b");
    assert!(editor.replace_next(&needle, "x"));
    assert_eq!(shown(&editor), "vor\na | b | c\nd | e | f\nnach");
}

#[test]
fn merged_cells_belong_to_the_columns_they_lie_in_whole() {
    let mut editor = editor(MERGED);
    let first = editor.document().clone();
    // The title reaches beyond the first column.
    column(&mut editor, 3);
    assert_eq!(words(&editor), ["a", "d"]);
    let copy = editor.chosen().expect("chosen");
    assert!(is_sound(copy.blocks()));
    assert_eq!(copy.to_text(), "\na\nd\n");
    editor.delete(Move::Right);
    assert_eq!(shown(&editor), "Titel |  | \n | b | c\n |  | f\n");
    assert!(editor.undo());
    // A cell over two rows is one cell of its column.
    column(&mut editor, 4);
    assert_eq!(words(&editor), ["b"]);
    editor.go(Move::Right, true);
    assert_eq!(words(&editor), ["b", "c", "f"]);
    // In the title all columns are its own.
    column(&mut editor, 0);
    assert_eq!(words(&editor), ["Titel", "a", "b", "c", "d", "f"]);
    // Nothing lies whole in the one column of a cell over two: both are chosen.
    let mut wide = Editor::new(from_html("<table border='1'><tr><td colspan='2'>x</td></tr><tr><td colspan='2'>y</td></tr></table>").0);
    wide.choose_column(1);
    assert_eq!(words(&wide), ["x", "y"]);
    assert_eq!(editor.document(), &first);
}

#[test]
fn copied_columns_are_new_ones_in_a_table_and_a_table_elsewhere() {
    let mut editor = editor(THREE);
    column(&mut editor, 2);
    editor.go(Move::Right, true);
    let copy = editor.chosen().expect("chosen");
    assert_eq!(copy.to_text(), "b | c\ne | f\n");
    // Between two words: a table of its own.
    let mut other = Editor::new(Document::from_text("xy").0);
    other.select(Pos::new(0, 1), Pos::new(0, 1));
    assert!(other.paste_columns(&copy));
    assert_eq!(shown(&other), "x\nb | c\ne | f\ny");
    // The caret in a cell: left of its column, nothing written over.
    editor.select(Pos::new(4, 1), Pos::new(4, 1));
    let before = editor.document().clone();
    assert!(editor.paste_columns(&copy));
    assert_eq!(
        shown(&editor),
        "vor\nb | c | a | b | c\ne | f | d | e | f\nnach"
    );
    assert!(editor.undo());
    assert_eq!(editor.document(), &before, "one step");
    // Over a chosen column: into its cells, the second one new behind it.
    column(&mut editor, 1);
    assert!(editor.paste(&copy));
    assert_eq!(shown(&editor), "vor\nb | c | b | c\ne | f | e | f\nnach");
    assert!(editor.undo());
    // Over more columns than there are: the others are empty then.
    let one = "<table border='1'><tr><td>1</td></tr><tr><td>2</td></tr><tr><td>3</td></tr></table>";
    let one = from_html(one).0;
    column(&mut editor, 1);
    editor.go(Move::Right, true);
    assert!(editor.paste(&one));
    assert_eq!(
        shown(&editor),
        "vor\n1 |  | c\n2 |  | f\n3 |  | \nnach",
        "a row more"
    );
    assert!(editor.undo());
    // Words are no table: into the first cell.
    column(&mut editor, 2);
    assert!(editor.paste_text("eins\nzwei"));
    assert_eq!(shown(&editor), "vor\na | eins zwei | c\nd |  | f\nnach");
    // More than 26 columns are refused, and nothing is changed.
    let wide = format!(
        "<table border='1'><tr>{}</tr></table>",
        "<td>z</td>".repeat(24)
    );
    let wide = from_html(&wide).0;
    let before = editor.document().clone();
    column(&mut editor, 1);
    assert!(
        editor.paste_columns(&wide) && editor.undo(),
        "26 with the chosen one filled"
    );
    editor.select(Pos::new(1, 0), Pos::new(1, 0));
    assert!(!editor.paste_columns(&wide));
    assert_eq!(editor.document(), &before);
}

#[test]
fn a_pasted_column_loses_no_words_where_a_merged_cell_stands() {
    let words = |editor: &Editor| {
        let blocks = editor.document().blocks().iter();
        let mut words: Vec<String> = blocks.map(|block| block.text().to_owned()).collect();
        words.retain(|word| !word.is_empty());
        words.sort();
        words
    };
    let piece =
        "<table border='1'><tr><td>1</td></tr><tr><td>2</td></tr><tr><td>3</td></tr></table>";
    let piece = from_html(piece).0;
    // Within the title: it is parted there, and keeps its words.
    let mut one = editor(MERGED);
    one.select(Pos::new(4, 0), Pos::new(4, 0));
    assert!(one.paste_columns(&piece));
    assert_eq!(
        shown(&one),
        "Titel | 1 |  | \na | 2 | b | c\nd | 3 |  | f\n"
    );
    // Over the title's first column: its words move on.
    let mut one = editor(MERGED);
    column(&mut one, 3);
    assert!(one.paste(&piece));
    assert_eq!(shown(&one), "1 | Titel | \n2 | b | c\n3 |  | f\n");
    assert_eq!(words(&one), ["1", "2", "3", "Titel", "b", "c", "f"]);
    // Its own column again: the empty place under the title lets it stand.
    let mut one = editor(MERGED);
    column(&mut one, 3);
    let copy = one.chosen().expect("chosen");
    one.select(Pos::new(5, 0), Pos::new(5, 0));
    assert!(one.paste_columns(&copy));
    assert_eq!(shown(&one), "Titel |  |  | \na | b | a | c\nd |  | d | f\n");
}

/// Whatever is done to chosen columns of any table, the other cells and everything around the
/// table stay as they are, and one undo brings all of it back.
#[test]
fn any_change_of_chosen_columns_leaves_the_others_byte_for_byte() {
    let mut tried = 0;
    for seed in 0..1_500 {
        let mut rng = Rng::new(seed);
        let first = arbitrary::document(&mut rng);
        let cell = |block: &Block| block.cell().is_some();
        let Some(start) = first.blocks().iter().position(cell) else {
            continue;
        };
        let table = first.table_at(start).expect("a table");
        let mut editor = Editor::new(first.clone());
        editor.choose_column(start + rng.below(table.blocks().len()));
        for _ in 0..rng.below(3) {
            editor.go(*rng.pick(&[Move::Left, Move::Right]), true);
        }
        let chosen = editor.chosen_cells().expect("columns are chosen");
        assert!(!chosen.is_empty(), "seed {seed}");
        let copy = editor.chosen().expect("chosen");
        assert!(is_sound(copy.blocks()), "seed {seed}");
        let copied = with_pictures(&copy.to_html(), &arbitrary::known).0;
        // Of two blanks HTML keeps one as a hard one, as everywhere.
        let texts = |doc: &Document| -> String {
            let text: String = doc.blocks().iter().map(Block::text).collect();
            text.replace('\u{a0}', " ")
        };
        assert_eq!(
            texts(&copied),
            texts(&copy),
            "seed {seed}: as the clipboard has it"
        );
        match rng.below(8) {
            0 | 1 => editor.delete(*rng.pick(&[Move::Left, Move::Right, Move::End])),
            2 => assert!(editor.insert("neu")),
            3 => editor.change(Change::Switch(Switch::Italic)),
            4 => editor.change(Change::Align(Align::Center)),
            5 => assert!(editor.set_link("hier", "https://example.test/")),
            6 => editor.change(Change::Clear),
            _ => assert!(editor.paste_text("a\nb")),
        }
        let (old, new) = (first.blocks(), editor.document().blocks());
        assert_eq!(old.len(), new.len(), "seed {seed}");
        assert!(is_sound(new), "seed {seed}");
        for at in (0..old.len()).filter(|at| !chosen.contains(at)) {
            assert_eq!(old[at], new[at], "seed {seed}, block {at}");
        }
        while editor.can_turn(true) {
            assert_eq!(editor.steps(true), 1, "seed {seed}: one step");
            assert!(editor.undo());
        }
        assert_eq!(editor.document(), &first, "seed {seed}");
        tried += 1;
    }
    assert!(tried > 300, "{tried} tables");
}

/// Any table pasted into any other, as new columns or over chosen ones: it stays a table, no
/// word of the pasted cells and none that was not chosen is lost, one undo brings it back.
#[test]
fn any_table_pasted_into_another_loses_no_words() {
    let mut tried = 0;
    let table = |rng: &mut Rng| {
        let doc = arbitrary::document(rng);
        let start = doc
            .blocks()
            .iter()
            .position(|block| block.cell().is_some())?;
        let cells = doc.table_at(start)?.blocks();
        let mut blocks = doc.blocks()[cells].to_vec();
        blocks.push(Block::default());
        Some(Document::new(blocks))
    };
    for seed in 0..12_000 {
        let mut rng = Rng::new(seed);
        let (Some(first), Some(piece)) = (table(&mut rng), table(&mut rng)) else {
            continue;
        };
        let mut editor = Editor::new(first.clone());
        let at = rng.below(first.blocks().len() - 1);
        let chosen = if rng.one_in(2) {
            editor.choose_column(at);
            editor.go(Move::Right, rng.one_in(2));
            editor.chosen_cells().unwrap_or_default()
        } else {
            editor.select(Pos::new(at, 0), Pos::new(at, 0));
            Vec::new()
        };
        assert!(editor.paste_columns(&piece), "seed {seed}");
        assert!(is_sound(editor.document().blocks()), "seed {seed}");
        let said = |blocks: &[Block], but: &[usize]| {
            let blocks = blocks.iter().enumerate();
            let blocks = blocks.filter(|(at, block)| !but.contains(at) && !block.is_empty());
            let words = blocks.map(|(_, block)| block.text().to_owned());
            words.collect::<Vec<String>>()
        };
        let mut wanted = said(first.blocks(), &chosen);
        wanted.extend(said(piece.blocks(), &[]));
        let mut now = said(editor.document().blocks(), &[]);
        wanted.sort();
        now.sort();
        assert_eq!(now, wanted, "seed {seed}");
        if editor.can_turn(true) {
            assert_eq!(editor.steps(true), 1, "seed {seed}");
            assert!(editor.undo());
        }
        assert_eq!(editor.document(), &first, "seed {seed}");
        tried += 1;
    }
    assert!(tried > 300, "{tried} pairs");
}

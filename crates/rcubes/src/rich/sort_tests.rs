use super::Sorted;
use crate::rich::{
    arbitrary::{self, Rng},
    doc::{Block, Document, Format, Kind, List, Shape},
    edit::{Change, Editor, Pos, Switch, TableChange},
};

/// By the words, whatever their capitals; an empty line has none.
fn words(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_lowercase())
}

/// By the whole number at the start.
fn number(text: &str) -> Option<i64> {
    text.split(' ').next()?.parse().ok()
}

fn texts(editor: &Editor) -> Vec<String> {
    let blocks = editor.document().blocks().iter();
    blocks.map(|block| block.text().to_owned()).collect()
}

/// Equal ones keep their order up and down; formats, links and pictures go along, and undo
/// brings all of it back.
#[test]
fn a_sorting_is_stable_and_moves_paragraphs_whole() {
    let mut rng = Rng::new(7);
    for _ in 0..200 {
        let mut blocks: Vec<Block> = (0..8).map(|_| arbitrary::block(&mut rng)).collect();
        for (at, block) in blocks.iter_mut().enumerate() {
            block.shape = Shape {
                para: block.shape.para,
                ..Shape::default()
            };
            block.shape.para.style = crate::rich::doc::Style::Normal;
            // Three values, each more than once.
            let mut own = Block::of(block.shape, &format!("{} ", at % 3), &Format::default());
            own.append(block);
            *block = own;
        }
        let first = Document::new(blocks.clone());
        for down in [false, true] {
            let mut editor = Editor::new(first.clone());
            editor.select_all();
            assert_eq!(editor.sort(down, number), Sorted::Done);
            let mut wanted: Vec<(usize, Block)> = blocks.iter().cloned().enumerate().collect();
            wanted.sort_by_key(|(at, _)| if down { 2 - at % 3 } else { at % 3 });
            let wanted: Vec<Block> = wanted.into_iter().map(|(_, block)| block).collect();
            assert_eq!(editor.document().blocks(), &wanted[..]);
            assert!(editor.undo());
            assert_eq!(editor.document(), &first);
        }
    }
}

/// Without a selection it is the list, or the lines up to the next empty one; a deeper item goes
/// with the one above it.
#[test]
fn without_a_selection_it_is_the_list_or_the_block() {
    let mut editor = Editor::new(Document::from_text("z\nb\na\n\nd\nc").0);
    editor.select(Pos::new(1, 0), Pos::new(1, 0));
    assert_eq!(editor.sort(false, words), Sorted::Done);
    assert_eq!(texts(&editor), ["a", "b", "z", "", "d", "c"]);
    let item = |level, text: &str| {
        let shape = Shape {
            kind: Kind::Item {
                list: List::Bullets,
                level,
            },
            ..Shape::default()
        };
        Block::of(shape, text, &Format::default())
    };
    let doc = Document::new(vec![
        Block::of(Shape::default(), "vor", &Format::default()),
        item(0, "zwei"),
        item(1, "zu zwei"),
        item(0, "eins"),
        Block::of(Shape::default(), "danach", &Format::default()),
    ]);
    let mut editor = Editor::new(doc);
    editor.select(Pos::new(2, 0), Pos::new(2, 0));
    assert_eq!(editor.sort(false, words), Sorted::Done);
    assert_eq!(texts(&editor), ["vor", "eins", "zwei", "zu zwei", "danach"]);
}

/// Chosen up to the start of a line, that line stays; without a value there is nothing to do.
#[test]
fn only_what_is_chosen_is_sorted() {
    let mut editor = Editor::new(Document::from_text("c\nb\na").0);
    editor.select(Pos::new(0, 0), Pos::new(2, 0));
    assert_eq!(editor.sort(false, number), Sorted::Nothing);
    assert!(!editor.is_changed());
    editor.change(Change::Switch(Switch::Bold));
    assert_eq!(editor.sort(false, words), Sorted::Done);
    assert_eq!(texts(&editor), ["b", "c", "a"]);
    assert!(editor.is_on(Switch::Bold), "they stay chosen");
}

/// A horizontal line parts: it stays, and each side of it is sorted on its own, in one step.
#[test]
fn nothing_goes_over_a_horizontal_line() {
    let one = |text: &str| Block::of(Shape::default(), text, &Format::default());
    let blocks = vec![one("d"), one("c"), Block::rule(0), one("b"), one("a")];
    let doc = Document::new(blocks);
    let mut editor = Editor::new(doc.clone());
    editor.select_all();
    assert_eq!(editor.sort(false, words), Sorted::Done);
    assert_eq!(texts(&editor), ["c", "d", "", "a", "b"]);
    assert!(editor.document().blocks()[2].is_rule());
    assert!(editor.undo());
    assert_eq!(editor.document(), &doc);
    // Without a selection the block ends at it, and the line itself is nothing to sort.
    editor.select(Pos::new(4, 0), Pos::new(4, 0));
    assert_eq!(editor.sort(false, words), Sorted::Done);
    assert_eq!(texts(&editor), ["d", "c", "", "a", "b"]);
    editor.select(Pos::new(2, 0), Pos::new(2, 0));
    assert_eq!(editor.sort(false, words), Sorted::Alone);
    // One on each side is nothing to sort either.
    editor.select(Pos::new(1, 0), Pos::new(3, 1));
    assert_eq!(editor.sort(false, words), Sorted::Alone);
}

#[test]
fn what_has_nothing_to_sort_by_is_last_either_way() {
    for (down, wanted) in [
        (false, ["-3 a", "9", "12 b", "none"]),
        (true, ["12 b", "9", "-3 a", "none"]),
    ] {
        let mut editor = Editor::new(Document::from_text("12 b\nnone\n-3 a\n9").0);
        editor.select_all();
        assert_eq!(editor.sort(down, number), Sorted::Done);
        assert_eq!(texts(&editor), wanted);
    }
}

#[test]
fn the_rows_of_a_table_are_sorted_by_the_column_of_the_caret() {
    let html = "<table border=1><tr><td>Bed<td>Litres<tr><td>Roses<td>12<tr><td>Herbs<td>4\
        <tr><td>Leeks<td></table>";
    let doc = crate::rich::doc::html_in::from_html(html).0;
    let mut editor = Editor::new(doc.clone());
    editor.select(Pos::new(3, 1), Pos::new(3, 1));
    assert_eq!(editor.sort(false, number), Sorted::Alone, "no paragraph");
    assert_eq!(editor.sort_rows(false, true, number), Sorted::Done);
    let sorted = [
        "Bed", "Litres", "Herbs", "4", "Roses", "12", "Leeks", "", "",
    ];
    assert_eq!(texts(&editor), sorted);
    assert_eq!(
        editor.selection().caret,
        Pos::new(5, 1),
        "it goes with its cell"
    );
    assert!(editor.undo());
    assert_eq!(editor.document(), &doc);
    // By the other column, and the first row with them.
    editor.select(Pos::new(0, 0), Pos::new(0, 0));
    assert_eq!(editor.sort_rows(true, false, words), Sorted::Done);
    assert_eq!(texts(&editor)[..4], ["Roses", "12", "Leeks", ""]);
    assert_eq!(
        editor.sort_rows(true, false, |_| None::<i64>),
        Sorted::Nothing
    );
    editor.change_table(TableChange::Delete);
    assert_eq!(editor.sort_rows(true, false, words), Sorted::Alone);
    let merged = "<table border=1><tr><td colspan=2>a<tr><td>b<td>c</table>";
    let mut editor = Editor::new(crate::rich::doc::html_in::from_html(merged).0);
    assert_eq!(editor.sort_rows(true, false, words), Sorted::Merged);
}

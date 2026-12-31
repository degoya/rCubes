//! What typing, deleting, the caret and the clipboard do at a horizontal line.

use crate::rich::{
    doc::{Block, Document, Format, Kind, List, Shape, html_in::from_html},
    edit::{Change, Editor, Move, Pos, Switch},
};

/// `=` is a horizontal line, everything else a paragraph.
fn editor(lines: &[&str]) -> Editor {
    let block = |text: &&str| match *text {
        "=" => Block::rule(0),
        text => Block::of(Shape::default(), text, &Format::default()),
    };
    Editor::new(Document::new(lines.iter().map(block).collect()))
}

fn told(document: &Document) -> Vec<String> {
    let blocks = document.blocks().iter();
    let words = |block: &Block| match block.is_rule() {
        true => "=".to_owned(),
        false => block.text().to_owned(),
    };
    blocks.map(words).collect()
}

fn lines(editor: &Editor) -> Vec<String> {
    told(editor.document())
}

fn at(editor: &mut Editor, block: usize, offset: usize) {
    editor.select(Pos::new(block, offset), Pos::new(block, offset));
}

fn caret(editor: &Editor) -> (usize, usize) {
    let caret = editor.selection().caret;
    (caret.block, caret.offset)
}

#[test]
fn it_comes_between_the_words_and_the_caret_after_it() {
    for (from, place, says, to) in [
        (&["ab"][..], (0, 2), &["ab", "=", ""][..], (2, 0)),
        (&["ab"], (0, 1), &["a", "=", "b"], (2, 0)),
        (&["ab"], (0, 0), &["=", "ab"], (1, 0)),
        (&[""], (0, 0), &["=", ""], (1, 0)),
        (&["a", "", "b"], (1, 0), &["a", "=", "", "b"], (2, 0)),
    ] {
        let mut editor = editor(from);
        let before = lines(&editor);
        at(&mut editor, place.0, place.1);
        assert!(editor.insert_rule());
        assert_eq!(lines(&editor), says, "{from:?} {place:?}");
        assert_eq!(caret(&editor), to, "{from:?} {place:?}");
        assert!(editor.insert("x"));
        assert!(
            !editor
                .document()
                .blocks()
                .iter()
                .any(|one| one.is_rule() && !one.is_empty())
        );
        editor.undo();
        editor.undo();
        assert_eq!(lines(&editor), before);
        editor.redo();
        assert_eq!(lines(&editor), says);
    }
}

#[test]
fn it_takes_the_place_of_what_is_chosen() {
    let mut editor = editor(&["eins", "zwei", "drei"]);
    editor.select(Pos::new(0, 2), Pos::new(2, 2));
    assert!(editor.insert_rule());
    assert_eq!(lines(&editor), ["ei", "=", "ei"]);
}

#[test]
fn a_table_s_cell_takes_none() {
    let mut editor = editor(&["a"]);
    assert!(editor.takes_rule());
    assert!(editor.insert_table(1, 2));
    assert!(!editor.takes_rule());
    let before = lines(&editor);
    assert!(!editor.insert_rule());
    assert_eq!(lines(&editor), before);
}

#[test]
fn backspace_and_delete_take_it_and_leave_the_words_apart() {
    for (place, step) in [((2, 0), Move::Left), ((0, 1), Move::Right)] {
        let mut editor = editor(&["a", "=", "b"]);
        at(&mut editor, place.0, place.1);
        editor.delete(step);
        assert_eq!(lines(&editor), ["a", "b"], "{step:?}");
        let to = if place.0 == 2 { (1, 0) } else { (0, 1) };
        assert_eq!(caret(&editor), to);
        editor.undo();
        assert_eq!(lines(&editor), ["a", "=", "b"]);
    }
    // Chosen by a click.
    for step in [Move::Left, Move::Right] {
        let mut editor = editor(&["a", "=", "b"]);
        at(&mut editor, 1, 0);
        assert!(editor.on_rule());
        editor.delete(step);
        assert_eq!(lines(&editor), ["a", "b"], "{step:?}");
    }
    // It was all there is.
    let mut editor = editor(&["="]);
    editor.delete(Move::Right);
    assert_eq!(lines(&editor), [""]);
}

#[test]
fn between_two_tables_an_empty_line_stays() {
    let table = "<table border=1><tr><td>a</td></tr></table>";
    let mut editor = Editor::new(from_html(&format!("{table}<hr>{table}")).0);
    let rule = editor.document().blocks().iter().position(Block::is_rule);
    let rule = rule.expect("the line");
    at(&mut editor, rule, 0);
    editor.delete(Move::Right);
    assert!(!editor.document().blocks().iter().any(Block::is_rule));
    let html = editor.document().to_html();
    assert_eq!(html.matches("<table").count(), 2, "{html}");
}

#[test]
fn the_arrows_go_over_it() {
    let mut editor = editor(&["a", "=", "b"]);
    at(&mut editor, 0, 1);
    editor.go(Move::Right, false);
    assert_eq!(caret(&editor), (2, 0));
    editor.go(Move::Left, false);
    assert_eq!(caret(&editor), (0, 1));
    // At the text's edge it is reached itself, or nobody could write there.
    let mut edge = super::Editor::new(Document::new(vec![
        Block::rule(0),
        Block::of(Shape::default(), "a", &Format::default()),
        Block::rule(0),
    ]));
    at(&mut edge, 1, 0);
    edge.go(Move::Left, false);
    assert_eq!(caret(&edge), (0, 0));
    assert!(edge.enter());
    assert_eq!(lines(&edge), ["", "=", "a", "="]);
    at(&mut edge, 2, 1);
    edge.go(Move::Right, false);
    assert!(edge.on_rule());
    assert!(edge.enter());
    assert_eq!(lines(&edge), ["", "=", "a", "=", ""]);
}

#[test]
fn what_is_typed_or_pasted_at_it_comes_below_it() {
    let mut editor = editor(&["a", "=", "b"]);
    at(&mut editor, 1, 0);
    assert!(editor.insert("x"));
    assert_eq!(lines(&editor), ["a", "=", "x", "b"]);
    at(&mut editor, 1, 0);
    assert!(editor.paste_text("eins\nzwei"));
    assert_eq!(lines(&editor), ["a", "=", "eins", "zwei", "x", "b"]);
}

#[test]
fn it_is_copied_and_pasted_with_the_words_or_alone() {
    let mut editor = editor(&["ab", "=", "cd"]);
    editor.select(Pos::new(0, 1), Pos::new(2, 1));
    let piece = editor.chosen().expect("chosen");
    assert_eq!(told(&piece), ["b", "=", "c"]);
    // As it goes through the clipboard.
    let piece = from_html(&piece.to_html()).0;
    at(&mut editor, 2, 2);
    assert!(editor.paste(&piece));
    assert_eq!(lines(&editor), ["ab", "=", "cdb", "=", "c"]);
    at(&mut editor, 1, 0);
    let alone = editor.chosen().expect("the line");
    assert_eq!(told(&alone), ["="]);
    at(&mut editor, 0, 1);
    assert!(editor.paste(&alone));
    assert_eq!(lines(&editor)[..4], ["a", "=", "b", "="]);
}

#[test]
fn formats_leave_it_as_it_is() {
    let mut editor = editor(&["a", "=", "b"]);
    let end = Pos::new(2, 1);
    editor.select(Pos::default(), end);
    editor.change(Change::Switch(Switch::Bold));
    editor.change(Change::List(List::Bullets));
    let blocks = editor.document().blocks();
    assert!(blocks[1].is_rule() && blocks[1].is_empty());
    let item = |at: usize| matches!(blocks[at].shape.kind, Kind::Item { .. });
    assert!(item(0) && item(2));
    // The lists beside it are two.
    let html = editor.document().to_html();
    assert_eq!(html.matches("<ul").count(), 2, "{html}");
}

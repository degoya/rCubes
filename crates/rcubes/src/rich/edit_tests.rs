//! Every change and its undo, the grouping of what is typed, and what Enter, Backspace and Tab
//! do at a block's ends.

use super::{Change, Editor, Move, Pos, Switch};
use crate::rich::doc::{Align, Block, Document, Format, Kind, List, MAX_LEVEL, MAX_TEXT, Shape};

fn editor(lines: &[&str]) -> Editor {
    let plain = |text: &&str| Block::of(Shape::default(), text, &Format::default());
    Editor::new(Document::new(lines.iter().map(plain).collect()))
}

fn lines(editor: &Editor) -> Vec<String> {
    let blocks = editor.document().blocks().iter();
    blocks.map(|block| block.text().to_owned()).collect()
}

fn at(editor: &mut Editor, block: usize, offset: usize) {
    editor.select(Pos::new(block, offset), Pos::new(block, offset));
}

fn kind(editor: &Editor, block: usize) -> Kind {
    editor.document().blocks()[block].shape.kind
}

const fn item(list: List, level: u8) -> Kind {
    Kind::Item { list, level }
}

#[test]
fn every_change_is_undone_and_done_again() {
    let changes = [
        Change::Switch(Switch::Bold),
        Change::Switch(Switch::Italic),
        Change::Switch(Switch::Underline),
        Change::Switch(Switch::Strike),
        Change::Switch(Switch::Super),
        Change::Switch(Switch::Sub),
        Change::Clear,
        Change::Grow,
        Change::Shrink,
        Change::List(List::Bullets),
        Change::List(List::Numbers),
        Change::Quote,
        Change::Indent,
        Change::Outdent,
        Change::Align(Align::Center),
        Change::Align(Align::Right),
        Change::Align(Align::Justify),
    ];
    for change in changes {
        let mut editor = editor(&["eins zwei", "drei"]);
        editor.select(Pos::new(0, 0), Pos::new(0, 4));
        editor.change(Change::Switch(Switch::Bold));
        editor.change(Change::List(List::Bullets));
        editor.change(Change::Quote);
        editor.change(Change::Indent);
        editor.select(Pos::new(0, 2), Pos::new(1, 2));
        let before = editor.document().clone();
        let chosen = editor.selection();
        editor.change(change);
        let after = editor.document().clone();
        assert_ne!(before, after, "{change:?}");
        assert_eq!(editor.selection(), chosen, "{change:?} keeps the selection");
        assert!(editor.undo());
        assert_eq!(editor.document(), &before, "{change:?}");
        assert_eq!(editor.selection(), chosen, "{change:?}");
        assert!(editor.redo());
        assert_eq!(editor.document(), &after, "{change:?}");
    }
}

#[test]
fn what_is_typed_in_one_go_is_one_step() {
    let mut editor = editor(&[""]);
    for c in "Hallo".chars() {
        editor.insert(&c.to_string());
    }
    assert_eq!(editor.history.steps(true), 1);
    // A move of the caret, Enter and a deletion each end it.
    editor.go(Move::Start, false);
    editor.insert("X");
    editor.go(Move::End, false);
    editor.delete(Move::Left);
    editor.delete(Move::Left);
    editor.enter();
    editor.insert("neu");
    assert_eq!(editor.history.steps(true), 5);
    assert_eq!(lines(&editor), ["XHal", "neu"]);
    let mut seen = Vec::new();
    while editor.undo() {
        seen.push(lines(&editor).join("|"));
    }
    assert_eq!(seen, ["XHal|", "XHal", "XHallo", "Hallo", ""]);
    assert!(!editor.is_changed(), "back where it began");
    while editor.redo() {}
    assert_eq!(lines(&editor), ["XHal", "neu"]);
    // A new change forgets what was undone.
    editor.undo();
    editor.insert("a");
    assert!(!editor.redo());
}

#[test]
fn a_kept_document_is_unchanged_until_the_next_change() {
    let mut editor = editor(&["a"]);
    assert!(!editor.is_changed());
    editor.insert("b");
    assert!(editor.is_changed());
    editor.mark_kept();
    assert!(!editor.is_changed());
    editor.insert("c");
    assert!(editor.is_changed());
    editor.undo();
    assert!(!editor.is_changed(), "only what was typed after it");
    editor.undo();
    assert!(editor.is_changed());
}

#[test]
fn enter_splits_goes_on_and_leaves_an_empty_item() {
    let mut editor = editor(&["einszwei"]);
    editor.change(Change::List(List::Numbers));
    editor.change(Change::Indent);
    at(&mut editor, 0, 4);
    editor.enter();
    assert_eq!(lines(&editor), ["eins", "zwei"]);
    assert_eq!(kind(&editor, 1), item(List::Numbers, 1));
    editor.go(Move::End, false);
    editor.enter();
    assert_eq!(kind(&editor, 2), item(List::Numbers, 1));
    editor.enter();
    assert_eq!(kind(&editor, 2), item(List::Numbers, 0), "one level up");
    editor.enter();
    assert_eq!(kind(&editor, 2), Kind::Paragraph, "then out of the list");
    editor.enter();
    assert_eq!(lines(&editor).len(), 4);
    // The format goes on in the next line, a link does not.
    editor.change(Change::Switch(Switch::Bold));
    editor.insert("fett");
    editor.enter();
    editor.insert("auch");
    assert!(editor.document().blocks()[4].format_at(1).bold);
}

#[test]
fn backspace_at_the_start_takes_the_list_then_the_quote_then_joins() {
    let mut editor = editor(&["a", "b"]);
    at(&mut editor, 1, 0);
    editor.change(Change::Quote);
    editor.change(Change::List(List::Bullets));
    editor.delete(Move::Left);
    assert_eq!(kind(&editor, 1), Kind::Paragraph);
    assert_eq!(editor.document().blocks()[1].shape.quote, 1);
    editor.delete(Move::Left);
    assert_eq!(editor.document().blocks()[1].shape.quote, 0);
    editor.delete(Move::Left);
    assert_eq!(lines(&editor), ["ab"]);
    assert_eq!(editor.selection().caret, Pos::new(0, 1));
    at(&mut editor, 0, 0);
    editor.delete(Move::Left);
    editor.go(Move::End, false);
    editor.delete(Move::Right);
    assert_eq!(lines(&editor), ["ab"], "nothing past the ends");
}

#[test]
fn levels_stay_within_their_bounds() {
    let mut editor = editor(&["a"]);
    editor.change(Change::List(List::Bullets));
    for _ in 0..20 {
        editor.change(Change::Indent);
    }
    assert_eq!(kind(&editor, 0), item(List::Bullets, MAX_LEVEL));
    for _ in 0..20 {
        editor.change(Change::Outdent);
    }
    assert_eq!(kind(&editor, 0), Kind::Paragraph);
    for _ in 0..40 {
        editor.change(Change::Grow);
    }
    editor.insert("x");
    assert_eq!(editor.document().blocks()[0].format_at(1).size, Some(64));
}

#[test]
fn a_switch_without_a_selection_is_for_what_is_typed_next() {
    let mut editor = editor(&["ab"]);
    at(&mut editor, 0, 1);
    editor.change(Change::Switch(Switch::Bold));
    assert!(editor.is_on(Switch::Bold));
    assert!(!editor.is_changed());
    editor.insert("X");
    editor.change(Change::Switch(Switch::Bold));
    editor.insert("Y");
    let bold: Vec<bool> = editor.document().blocks()[0]
        .runs()
        .map(|(_, format)| format.bold)
        .collect();
    assert_eq!(bold, [false, true, false]);
    // Half of the selection on: the switch turns all of it on first.
    editor.select_all();
    assert!(!editor.is_on(Switch::Bold));
    editor.change(Change::Switch(Switch::Bold));
    assert!(editor.is_on(Switch::Bold));
    editor.change(Change::Switch(Switch::Bold));
    assert_eq!(editor.document().blocks()[0].runs().count(), 1);
}

#[test]
fn a_link_is_set_changed_and_taken_away() {
    let mut editor = editor(&["siehe Seite hier"]);
    at(&mut editor, 0, 8);
    editor.select_for_link();
    assert_eq!(editor.link_text(), "Seite");
    assert!(!editor.set_link("Seite", "javascript:alert(1)"));
    assert!(!editor.is_changed());
    assert!(editor.set_link("Seite", "https://example.test/"));
    assert_eq!(lines(&editor), ["siehe Seite hier"]);
    at(&mut editor, 0, 8);
    let (from, to, target) = editor.link_here().expect("in the link");
    assert_eq!(
        (from.offset, to.offset, &*target),
        (6, 11, "https://example.test/")
    );
    assert!(editor.set_link("die Seite", "https://example.test/b"));
    assert_eq!(lines(&editor), ["siehe die Seite hier"]);
    // Typed behind it, the text is no link; in it, it is.
    editor.insert("!");
    assert_eq!(editor.document().blocks()[0].format_at(16).link, None);
    at(&mut editor, 0, 8);
    editor.insert("x");
    assert!(editor.document().blocks()[0].format_at(9).link.is_some());
    editor.change(Change::Clear);
    editor.remove_link();
    assert_eq!(lines(&editor), ["siehe dixe Seite! hier"]);
    assert!(editor.link_here().is_none());
    // Over several blocks the words stay where they are.
    let mut editor = super::tests::editor(&["a", "b"]);
    editor.select_all();
    let words = editor.link_text();
    assert!(editor.set_link(&words, "mailto:bob@example.test"));
    assert_eq!(lines(&editor), ["a", "b"]);
    // Nothing chosen: the address is the text.
    at(&mut editor, 1, 1);
    editor.enter();
    assert!(editor.set_link("", "https://example.test/"));
    assert_eq!(lines(&editor)[2], "https://example.test/");
}

#[test]
fn a_piece_is_pasted_into_the_text() {
    let mut editor = editor(&["vorn hinten"]);
    let mut list = super::tests::editor(&["eins", "zwei"]);
    list.select_all();
    list.change(Change::List(List::Bullets));
    let piece = list.chosen().expect("all of it");
    at(&mut editor, 0, 5);
    assert!(editor.paste(&piece));
    assert_eq!(lines(&editor), ["vorn eins", "zweihinten"]);
    assert_eq!(
        kind(&editor, 0),
        Kind::Paragraph,
        "the line it goes into stays"
    );
    assert_eq!(kind(&editor, 1), item(List::Bullets, 0));
    editor.undo();
    assert_eq!(lines(&editor), ["vorn hinten"]);
    // Text takes the look of the place.
    editor.select_all();
    editor.change(Change::Quote);
    editor.go(Move::End, false);
    editor.paste_text("\r\nneu\r\n");
    assert_eq!(lines(&editor), ["vorn hinten", "neu", ""]);
    assert!(
        editor
            .document()
            .blocks()
            .iter()
            .all(|b| b.shape.quote == 1)
    );
}

#[test]
fn there_is_an_end_to_a_document() {
    let mut editor = editor(&["a"]);
    assert!(!editor.paste_text(&"x".repeat(MAX_TEXT)));
    assert!(!editor.is_changed());
    assert!(editor.paste_text(&"x".repeat(MAX_TEXT - 1)));
    assert!(!editor.insert("y"));
    editor.delete(Move::Left);
    assert!(editor.insert("y"));
}

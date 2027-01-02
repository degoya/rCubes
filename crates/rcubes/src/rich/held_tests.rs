//! The place of a paste that comes later, while the person goes on writing.

use super::{Editor, Pos};
use crate::rich::doc::{Block, Document, Format, Shape};

fn document(lines: &[&str]) -> Document {
    let plain = |text: &&str| Block::of(Shape::default(), text, &Format::default());
    Document::new(lines.iter().map(plain).collect())
}

fn editor(lines: &[&str], from: (usize, usize), to: (usize, usize)) -> Editor {
    let mut editor = Editor::new(document(lines));
    editor.select(Pos::new(from.0, from.1), Pos::new(to.0, to.1));
    editor
}

fn at(editor: &mut Editor, block: usize, offset: usize) {
    editor.select(Pos::new(block, offset), Pos::new(block, offset));
}

/// Puts `lines` where `key` is held.
fn put(editor: &mut Editor, key: u64, lines: &[&str]) {
    editor.begin_held(key);
    assert!(editor.paste(&document(lines)));
    editor.end_held();
}

fn text(editor: &Editor) -> String {
    let blocks = editor.document().blocks().iter();
    blocks.map(Block::text).collect::<Vec<_>>().join("/")
}

fn caret(editor: &Editor) -> (usize, usize) {
    let caret = editor.selection().caret;
    (caret.block, caret.offset)
}

#[test]
fn with_nothing_typed_it_is_a_paste_as_any_other() {
    let mut editor = editor(&["one two"], (0, 0), (0, 3));
    let key = editor.hold();
    put(&mut editor, key, &["1"]);
    assert_eq!((text(&editor).as_str(), caret(&editor)), ("1 two", (0, 1)));
    editor.undo();
    assert_eq!(text(&editor), "one two");
}

#[test]
fn what_is_typed_meanwhile_stands_behind_it_and_the_caret_stays_there() {
    let mut editor = editor(&["ab"], (0, 1), (0, 1));
    let key = editor.hold();
    assert!(editor.insert("x") && editor.enter() && editor.insert("y"));
    assert_eq!(text(&editor), "ax/yb");
    put(&mut editor, key, &["P", "Q"]);
    assert_eq!(text(&editor), "aP/Qx/yb");
    assert_eq!(caret(&editor), (2, 1));
    // The words that came are the ones typed: the caret stays behind the typed ones.
    let mut editor = self::editor(&[""], (0, 0), (0, 0));
    let key = editor.hold();
    assert!(editor.insert("abc"));
    put(&mut editor, key, &["abX"]);
    assert_eq!((text(&editor).as_str(), caret(&editor)), ("abXabc", (0, 6)));
}

#[test]
fn what_changes_before_it_moves_it_along() {
    let mut editor = editor(&["one", "two"], (1, 3), (1, 3));
    let key = editor.hold();
    at(&mut editor, 0, 0);
    assert!(editor.enter() && editor.insert("zero "));
    put(&mut editor, key, &["P"]);
    assert_eq!(text(&editor), "/zero one/twoP");
    assert_eq!(caret(&editor), (1, 5));
    // Its own words taken away, and given back.
    let mut editor = self::editor(&["one two"], (0, 7), (0, 7));
    let key = editor.hold();
    editor.select(Pos::new(0, 3), Pos::new(0, 7));
    assert!(editor.insert("!"));
    put(&mut editor, key, &["P"]);
    assert_eq!(text(&editor), "one!P");
}

#[test]
fn chosen_words_are_replaced_unless_something_else_was_typed_over_them() {
    let mut editor = editor(&["one two"], (0, 4), (0, 7));
    let key = editor.hold();
    at(&mut editor, 0, 0);
    assert!(editor.insert("a "));
    put(&mut editor, key, &["P"]);
    assert_eq!(text(&editor), "a one P");
    let mut editor = self::editor(&["one two"], (0, 4), (0, 7));
    let key = editor.hold();
    assert!(editor.insert("three"));
    put(&mut editor, key, &["P"]);
    assert_eq!(text(&editor), "one Pthree", "what was typed stays");
}

#[test]
fn two_at_one_place_stand_in_the_order_they_were_asked_for() {
    for first_comes_first in [true, false] {
        let mut editor = editor(&["()"], (0, 1), (0, 1));
        let (one, two) = (editor.hold(), editor.hold());
        assert!(editor.insert("x"));
        if first_comes_first {
            put(&mut editor, one, &["1"]);
            put(&mut editor, two, &["2"]);
        } else {
            put(&mut editor, two, &["2"]);
            put(&mut editor, one, &["1"]);
        }
        assert_eq!(text(&editor), "(12x)", "{first_comes_first}");
        assert_eq!(caret(&editor), (0, 4));
    }
}

#[test]
fn a_place_that_is_not_held_changes_nothing() {
    let mut editor = editor(&["one"], (0, 3), (0, 3));
    let key = editor.hold();
    editor.let_place_go(key);
    at(&mut editor, 0, 1);
    put(&mut editor, key, &["P"]);
    assert_eq!((text(&editor).as_str(), caret(&editor)), ("oPne", (0, 2)));
}

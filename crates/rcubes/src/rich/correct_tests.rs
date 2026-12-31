//! A word put right: its format, the caret, one undo.

use super::{
    super::{Change, Editor, Pos, Switch},
    Spot,
};
use crate::rich::doc::{Block, Document, Format, Shape};

fn spot(block: usize, offset: usize, word: &str) -> Spot {
    Spot {
        from: Pos::new(block, offset),
        word: word.to_owned(),
    }
}

fn editor(text: &str) -> Editor {
    let block = Block::of(Shape::default(), text, &Format::default());
    Editor::new(Document::new(vec![block]))
}

#[test]
fn a_word_is_replaced_in_its_format_and_the_caret_keeps_its_place() {
    let mut editor = editor("das ist nciht gut");
    editor.select(Pos::new(0, 8), Pos::new(0, 13));
    editor.change(Change::Switch(Switch::Bold));
    for (caret, then) in [(17, 20), (4, 4), (10, 16)] {
        editor.select(Pos::new(0, caret), Pos::new(0, caret));
        assert!(editor.correct(&spot(0, 8, "nciht"), "gar nich"));
        assert_eq!(editor.selection().caret, Pos::new(0, then), "{caret}");
        let block = &editor.document().blocks()[0];
        assert_eq!(block.text(), "das ist gar nich gut");
        let bold: Vec<_> = block.runs().filter(|(_, format)| format.bold).collect();
        assert_eq!(bold[0].0, 8..16);
        assert!(editor.undo());
        assert_eq!(editor.document().blocks()[0].text(), "das ist nciht gut");
        assert_eq!(editor.selection().caret, Pos::new(0, caret));
    }
}

#[test]
fn a_word_that_is_not_there_any_more_is_left_alone() {
    let mut editor = editor("gr\u{fc}n");
    for gone in [
        spot(0, 0, "rot"),
        spot(0, 2, "xxx"),
        spot(0, 3, "n"),
        spot(0, 99, "a"),
        spot(7, 0, "gr"),
    ] {
        assert!(!editor.correct(&gone, "blau"), "{gone:?}");
    }
    assert!(!editor.is_changed());
}

//! The way a text is written as a part of its history.

use std::sync::Arc;

use super::super::{Editor, Pos, Way};
use crate::rich::doc::{Document, html_in::from_html, plain::plain};

fn way(plain: bool, carried: &[&str]) -> Way {
    Way {
        plain,
        carried: carried.iter().map(|id| Arc::from(*id)).collect(),
    }
}

fn read(html: &str) -> Document {
    from_html(html).0
}

fn to_plain(editor: &mut Editor, carried: &[&str]) {
    let doc = Document::new(plain(editor.document()).blocks);
    assert!(editor.rewrite(doc, way(true, carried), Pos::default()));
}

#[test]
fn a_switch_is_one_operation_and_undo_brings_the_way_back() {
    let mut page = Editor::new(read("<div><b>Hallo</b></div>"));
    let before = page.document().to_html();
    to_plain(&mut page, &["logo@x"]);
    page.insert("Oh, ");
    assert!(page.is_plain());
    assert!(page.undo() && page.is_plain(), "the typing alone");
    assert!(page.undo());
    assert_eq!(page.document().to_html(), before);
    assert_eq!(*page.way(), way(false, &[]));
    assert!(page.redo());
    assert_eq!(*page.way(), way(true, &["logo@x"]));
    assert_eq!(page.document().to_text(), "Hallo");
}

#[test]
fn a_picture_carried_is_a_part_of_the_paste_or_an_operation_of_its_own() {
    let mut page = Editor::default();
    page.begin_in(way(true, &[]));
    let since = page.state();
    page.insert("Bild ");
    page.carry(since, [Arc::from("a@x")]);
    assert!(page.undo());
    assert!(page.way().carried.is_empty() && page.document().is_blank());
    assert!(page.redo());
    // Nothing of the text changed with this one.
    let since = page.state();
    page.carry(since, [Arc::from("b@x")]);
    assert_eq!(page.way().carried.len(), 2);
    assert!(page.undo());
    assert_eq!(page.way().carried, [Arc::from("a@x")]);
    assert_eq!(page.document().to_text(), "Bild ");
}

#[test]
fn an_attachment_taken_away_does_not_come_back_with_undo_or_redo() {
    let mut page = Editor::new(read("<div>Hallo</div>"));
    to_plain(&mut page, &["logo@x"]);
    page.let_go("logo@x");
    assert!(page.undo() && page.redo());
    assert_eq!(*page.way(), way(true, &[]));
}

#[test]
fn a_rewrite_leaves_what_is_the_same_alone_and_keeps_the_marks_it_is_given() {
    let [own, other] = crate::rich::arbitrary::marks();
    let mut page = Editor::new(read(
        "<div>a</div><div class=\"sign-off\">Ada</div><div class=\"answered\">b</div>",
    ));
    let before = page.ids().to_vec();
    page.keep_marks(Some(|_, new| {
        new.iter_mut().for_each(|block| block.shape.mark = None)
    }));
    let new = read("<div>a</div><div class=\"sign-off\">Bob</div><div class=\"answered\">b</div>");
    assert!(page.rewrite(new.clone(), Way::default(), Pos::new(0, 1)));
    assert_eq!(page.document(), &new);
    let marks: Vec<_> = new.blocks().iter().map(|block| block.shape.mark).collect();
    assert_eq!(marks, [None, own, other]);
    let after = page.ids();
    assert_eq!((after[0], after[2]), (before[0], before[2]));
    assert_ne!(after[1], before[1]);
    assert_eq!(page.steps(true), 1);
    // The same once more is no step.
    assert!(page.rewrite(new, Way::default(), Pos::new(0, 0)));
    assert_eq!(page.steps(true), 1);
    assert!(page.undo() && page.document().to_text().contains("Ada"));
}

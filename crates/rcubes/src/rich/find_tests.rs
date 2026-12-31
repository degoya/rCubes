use super::MAX_FOUND;
use crate::find::Find;
use crate::rich::{
    doc::{Document, html_in::from_html},
    edit::{Change, Editor, Pos, Switch},
};

fn looked(text: &str, case: bool) -> Find {
    let words = false;
    let text = text.into();
    Find { text, case, words }
}

fn editor(html: &str) -> Editor {
    Editor::new(from_html(html).0)
}

fn places(editor: &Editor, text: &str, case: bool) -> Vec<(usize, usize, usize)> {
    editor
        .find(&looked(text, case))
        .into_iter()
        .map(|(from, to)| (from.block, from.offset, to.offset))
        .collect()
}

#[test]
fn every_place_is_found_in_whole_letters() {
    let text = "Haus haus HAUS\nkein Ha\u{dc}s\naaa";
    let editor = Editor::new(Document::from_text(text).0);
    assert_eq!(
        places(&editor, "haus", false),
        [(0, 0, 4), (0, 5, 9), (0, 10, 14)]
    );
    assert_eq!(places(&editor, "haus", true), [(0, 5, 9)]);
    assert_eq!(places(&editor, "ha\u{fc}s", false), [(1, 5, 10)]);
    assert_eq!(places(&editor, "aa", false), [(2, 0, 2)], "none twice");
    assert_eq!(places(&editor, "", false), []);
    assert_eq!(places(&editor, "haus\nkein", false), []);
    // Never half of a letter with its accent.
    let editor = Editor::new(Document::from_text("e\u{301} e").0);
    assert_eq!(places(&editor, "e", false), [(0, 4, 5)]);
}

#[test]
fn finding_goes_round_both_ways() {
    let mut editor = Editor::new(Document::from_text("x a x\nx").0);
    let needle = looked("x", false);
    let mut seen = Vec::new();
    for back in [false, false, false, false, true, true] {
        assert!(editor.find_next(&needle, back));
        let start = editor.selection().ends().0;
        seen.push((start.block, start.offset));
    }
    assert_eq!(seen, [(0, 0), (0, 4), (1, 0), (0, 0), (1, 0), (0, 4)]);
    assert!(!editor.find_next(&looked("y", false), false));
}

#[test]
fn replacing_keeps_the_formats_and_is_one_step_back() {
    let html = "<div>eins <b>eins</b></div><ul><li>Eins</li></ul>";
    let mut editor = editor(html);
    let needle = looked("eins", false);
    let count = editor.replace_all(&needle, "zwei\ndrei");
    assert_eq!(count, Some(3));
    assert_eq!(
        editor.document().to_html(),
        "<div>zwei drei <b>zwei drei</b></div><ul><li>zwei drei</li></ul>"
    );
    assert!(editor.undo());
    assert_eq!(
        editor.document().to_html(),
        "<div>eins <b>eins</b></div><ul><li>Eins</li></ul>"
    );
    assert_eq!(editor.replace_all(&looked("fehlt", false), "x"), Some(0));
    // One at a time: the first press only chooses it.
    let one = looked("eins", true);
    editor.select(Pos::default(), Pos::default());
    assert!(editor.replace_next(&one, ""));
    assert!(editor.replace_next(&one, "1"));
    assert!(editor.replace_next(&one, "2"));
    assert_eq!(
        editor.document().to_html(),
        "<div>1 <b>2</b></div><ul><li>Eins</li></ul>"
    );
}

#[test]
fn a_replacement_without_room_changes_nothing() {
    let text = "a".repeat(MAX_FOUND + 5);
    let mut editor = Editor::new(Document::from_text(&text).0);
    let needle = looked("a", false);
    assert_eq!(editor.replace_all(&needle, &"b".repeat(100)), None);
    assert!(!editor.is_changed());
    assert_eq!(editor.replace_all(&needle, "b"), Some(MAX_FOUND));
}

#[test]
fn a_format_goes_from_one_place_to_another() {
    let mut editor = editor(
        "<div><span style='color:#ff0000'><b>rot</b></span> und \
         <a href='https://example.test/'><i>Link</i></a></div><div>Wort und</div>",
    );
    editor.select(Pos::new(0, 0), Pos::new(0, 3));
    let format = editor.format_to_take();
    editor.select(Pos::new(0, 8), Pos::new(0, 12));
    assert!(editor.paint(&format));
    // With nothing chosen: the word.
    editor.select(Pos::new(1, 2), Pos::new(1, 2));
    assert!(editor.paint(&format));
    assert_eq!(
        editor.document().to_html(),
        "<div><span style=\"color:#ff0000\"><b>rot</b></span> und \
         <a href=\"https://example.test/\"><span style=\"color:#ff0000\"><b>Link</b></span></a>\
         </div><div><span style=\"color:#ff0000\"><b>Wort</b></span> und</div>"
    );
    let mut empty = Editor::default();
    empty.change(Change::Switch(Switch::Bold));
    assert!(!empty.paint(&format));
}

//! The marks of a program on blocks: read, written, kept and let go.

use crate::rich::doc::{Document, Mark, html_in::from_html};
use crate::rich::{
    arbitrary::marks,
    edit::{Change, Editor, Pos, Switch},
};

fn read(html: &str) -> Document {
    _ = marks();
    from_html(html).0
}

fn named(doc: &Document) -> Vec<Option<&'static str>> {
    let blocks = doc.blocks().iter();
    blocks
        .map(|block| block.shape.mark.map(Mark::name))
        .collect()
}

const OWN: Option<&str> = Some("sign-off");

#[test]
fn a_class_from_the_list_is_read_and_written_and_no_other() {
    let html = "<div class=\"x sign-off\">a</div><div class=\"stranger\">b</div>\
        <ul><li class=\"sign-off\">c<ul><li>d</li></ul></li></ul><hr class=\"answered\">\
        <table class=\"sign-off\" border=\"1\"><tr><td>e</td><td>f</td></tr></table>\
        <div class=\"answered\"><div>g</div><ul><li>h</li></ul></div>";
    let doc = read(html);
    let answered = Some("answered");
    let wanted = [OWN, None, OWN, None, answered, OWN, OWN, answered, answered];
    assert_eq!(named(&doc), wanted);
    let html = doc.to_html();
    assert!(
        !html.contains("stranger") && !html.contains("class=\"x"),
        "{html}"
    );
    assert_eq!(read(&html), doc, "{html}");
    // Beside the class of a style.
    let titled = read("<p class=\"MsoTitle sign-off\">t</p>");
    assert_eq!(named(&titled), [OWN]);
    assert!(titled.to_html().contains("class=\"sign-off MsoTitle\""));
    assert_eq!(read(&titled.to_html()), titled);
}

#[test]
fn what_is_copied_and_pasted_has_none() {
    let mut editor = Editor::new(read("<div class=\"sign-off\">Ada</div><div>x</div>"));
    editor.select(Pos::new(0, 0), Pos::new(1, 1));
    let piece = editor.chosen().expect("chosen");
    assert_eq!(named(&piece), [None, None]);
    editor.select(Pos::new(1, 1), Pos::new(1, 1));
    assert!(editor.paste(&read(
        "<div>1</div><div class=\"sign-off\">2</div><div>3</div>"
    )));
    assert_eq!(named(editor.document()), [OWN, None, None, None]);
    // Columns of another table bring none into this one.
    let table = |class: &str| {
        read(&format!(
            "<table {class} border=\"1\"><tr><td>a</td><td>b</td></tr></table>"
        ))
    };
    let mut editor = Editor::new(table(""));
    editor.select(Pos::new(0, 0), Pos::new(0, 0));
    assert!(editor.paste_columns(&table("class=\"sign-off\"")));
    assert!(named(editor.document()).iter().all(Option::is_none));
}

#[test]
fn without_a_word_of_the_program_a_block_keeps_its_mark() {
    let mut editor = Editor::new(read("<div class=\"sign-off\">Ada</div>"));
    editor.select(Pos::new(0, 3), Pos::new(0, 3));
    assert!(editor.insert(" L.") && editor.enter() && editor.insert("x"));
    assert_eq!(named(editor.document()), [OWN, OWN]);
}

#[test]
fn the_program_says_which_line_keeps_it_and_undo_brings_it_back() {
    let mut editor = Editor::new(read("<div class=\"sign-off\">Ada</div><div>x</div>"));
    editor.keep_marks(Some(|old, new| {
        for block in new {
            let same = old.iter().any(|one| one.text() == block.text());
            block.shape.mark = block.shape.mark.filter(|_| same);
        }
    }));
    editor.select(Pos::new(0, 0), Pos::new(0, 3));
    editor.change(Change::Switch(Switch::Bold));
    assert_eq!(
        named(editor.document()),
        [OWN, None],
        "a look changes no word"
    );
    editor.select(Pos::new(0, 3), Pos::new(0, 3));
    assert!(editor.insert("!"));
    assert_eq!(named(editor.document()), [None, None]);
    assert!(editor.undo());
    assert_eq!(named(editor.document()), [OWN, None]);
    assert!(editor.redo());
    assert_eq!(named(editor.document()), [None, None]);
}

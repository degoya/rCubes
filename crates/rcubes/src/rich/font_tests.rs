//! What the font dialog reads and sets: nine formats of all that is chosen, as one
//! operation.

use super::super::{Change, Editor, Letters, Pos, Switch, TableChange};
use crate::rich::doc::{Color, Document, Face, Script, html_in::from_html};

const RED: Color = Color { r: 200, g: 0, b: 0 };
const YELLOW: Color = Color {
    r: 255,
    g: 240,
    b: 120,
};

fn all() -> Letters {
    Letters {
        face: Some(Face::named("Georgia")),
        size: Some(Some(24)),
        bold: Some(true),
        italic: Some(true),
        underline: Some(true),
        strike: Some(true),
        script: Some(Some(Script::Super)),
        color: Some(Some(RED)),
        highlight: Some(Some(YELLOW)),
    }
}

fn editor(html: &str) -> Editor {
    Editor::new(from_html(html).0)
}

#[test]
fn all_nine_are_set_and_read_over_paragraphs_and_cells_and_undone_at_once() {
    let html = "<div>eins</div><div><b>zwei</b></div>\
        <table border='1'><tr><td>a</td><td>b</td></tr></table><div>drei</div>";
    let mut editor = editor(html);
    let before = editor.document().clone();
    editor.select_all();
    assert_eq!(editor.letters().bold, None, "several");
    assert_eq!(editor.letters().italic, Some(false));
    editor.change(Change::Letters(all()));
    assert_eq!(editor.letters(), all());
    let written = editor.document().to_html();
    let mut again = Editor::new(from_html(&written).0);
    again.select_all();
    assert_eq!(again.letters(), all(), "{written}");
    assert!(editor.undo());
    assert_eq!(*editor.document(), before);
    assert!(!editor.undo(), "it was one step");
}

#[test]
fn what_was_not_chosen_stays_as_it_is() {
    let mut editor = editor("<div><b>fett</b> und <i>kursiv</i></div>");
    editor.select_all();
    let size = Letters {
        size: Some(Some(24)),
        ..Letters::default()
    };
    editor.change(Change::Letters(size));
    let letters = editor.letters();
    assert_eq!((letters.bold, letters.italic), (None, None));
    assert_eq!(letters.size, Some(Some(24)));
    let html = editor.document().to_html();
    assert!(html.contains("<b>") && html.contains("<i>"), "{html}");
}

#[test]
fn with_nothing_chosen_it_is_for_what_is_typed_next() {
    let mut editor = Editor::new(Document::from_text("alt").0);
    let end = Pos::new(0, 3);
    editor.select(end, end);
    editor.change(Change::Letters(all()));
    assert_eq!(editor.letters(), all());
    editor.insert("neu");
    editor.select(Pos::new(0, 0), end);
    assert_eq!(editor.letters().bold, Some(false));
    editor.select(end, Pos::new(0, 6));
    assert_eq!(editor.letters(), all());
}

#[test]
fn a_column_of_a_table_alone_is_changed() {
    let rows = "<tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr>";
    let mut editor = editor(&format!("<table border='1'>{rows}</table>"));
    editor.select(Pos::new(0, 0), Pos::new(0, 0));
    assert!(editor.change_table(TableChange::SelectColumn));
    assert_eq!(editor.chosen_cells(), Some(vec![0, 2]));
    editor.change(Change::Letters(all()));
    assert_eq!(editor.letters(), all());
    let bold = |at: usize| {
        let block = &editor.document().blocks()[at];
        block.runs().all(|(_, format)| format.bold)
    };
    assert_eq!([0, 1, 2, 3].map(bold), [true, false, true, false]);
}

#[test]
fn above_and_below_the_line_take_each_other_away() {
    let mut editor = editor("<div>x2</div>");
    editor.select(Pos::new(0, 1), Pos::new(0, 2));
    editor.change(Change::Switch(Switch::Super));
    assert_eq!(editor.document().to_html(), "<div>x<sup>2</sup></div>");
    assert!(editor.is_on(Switch::Super) && !editor.is_on(Switch::Sub));
    editor.change(Change::Switch(Switch::Sub));
    assert_eq!(editor.document().to_html(), "<div>x<sub>2</sub></div>");
    editor.change(Change::Switch(Switch::Sub));
    assert_eq!(editor.document().to_html(), "<div>x2</div>");
    for _ in 0..2 {
        assert!(editor.undo());
    }
    assert!(editor.is_on(Switch::Super));

    let mut letters = Letters::default();
    letters.turn(Switch::Sub, true);
    letters.turn(Switch::Super, true);
    assert_eq!(letters.switch(Switch::Sub), Some(false));
    letters.turn(Switch::Super, false);
    assert_eq!(letters.script, Some(None));
}

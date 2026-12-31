//! What is chosen of the text in one look, and where it ends.

use super::super::{Editor, Pos};
use crate::rich::doc::html_in::from_html;

/// The text chosen from the caret in the block `at` at `offset`.
fn chosen(html: &str, at: usize, offset: usize) -> Option<String> {
    let mut editor = Editor::new(from_html(html).0);
    editor.select(Pos::new(at, offset), Pos::new(at, offset));
    editor.select_similar();
    let doc = editor.chosen()?;
    let lines: Vec<&str> = doc.blocks().iter().map(|block| block.text()).collect();
    Some(lines.join("|"))
}

fn text(html: &str, at: usize, offset: usize) -> String {
    chosen(html, at, offset).expect("something is chosen")
}

#[test]
fn it_goes_as_far_as_the_letters_look_the_same() {
    let html = "<div>eins <b>zwei drei</b> vier</div>";
    assert_eq!(text(html, 0, 2), "eins ");
    assert_eq!(text(html, 0, 7), "zwei drei");
    assert_eq!(text(html, 0, 5), "eins ", "as what is typed there");
    assert_eq!(text(html, 0, 17), " vier");
    // A link is no look.
    let html = "<div>vor <a href='https://example.org/'>dem Ziel</a> nach</div>";
    assert_eq!(text(html, 0, 1), "vor dem Ziel nach");
    assert_eq!(text(html, 0, 8), "vor dem Ziel nach");
}

#[test]
fn it_goes_over_paragraphs_and_empty_lines_of_the_same_shape() {
    let html = "<div>a<b>b</b></div><div><b>c</b></div><div><br></div><div><b>d</b> e</div>";
    assert_eq!(text(html, 1, 0), "b|c||d");
    assert_eq!(text(html, 0, 1), "a");
    assert_eq!(text(html, 3, 2), " e");
    // An empty line behind it is not chosen for itself.
    assert_eq!(text("<div>a</div><div><br></div>", 0, 0), "a");
    assert_eq!(chosen("<div><br></div>", 0, 0), None);
    let html = "<div>a</div><ul><li>b</li><li>c</li></ul><div>d</div>";
    assert_eq!(text(html, 1, 0), "b|c");
    assert_eq!(text(html, 0, 0), "a");
}

#[test]
fn another_look_of_the_paragraph_ends_it() {
    for (own, like) in [
        ("<h1 style='margin:0'>b</h1>", "<h1 style='margin:0'>c</h1>"),
        (
            "<div style='line-height:1.5'>b</div>",
            "<div style='line-height:1.5'>c</div>",
        ),
        (
            "<div style='background-color:#ffff00'>b</div>",
            "<div style='background-color:#ffff00'>c</div>",
        ),
    ] {
        let html = format!("<div>a</div>{own}{like}<div>d</div>");
        assert_eq!(text(&html, 0, 0), "a", "{own}");
        assert_eq!(text(&html, 1, 0), "b|c", "{own}");
    }
}

#[test]
fn a_cell_ends_it() {
    let html = "<table border='1'><tr><td>a <b>b</b></td><td>c</td></tr></table>";
    assert_eq!(text(html, 0, 0), "a ");
    assert_eq!(text(html, 1, 0), "c");
}

#[test]
fn with_words_chosen_it_starts_at_their_first_letter() {
    let html = "<div>eins <i>zwei</i> drei</div>";
    let mut editor = Editor::new(from_html(html).0);
    editor.select(Pos::new(0, 5), Pos::new(0, 12));
    editor.select_similar();
    let ends = editor.selection().ends();
    assert_eq!(ends, (Pos::new(0, 5), Pos::new(0, 9)));
    assert!(!editor.is_changed());
}

/// So does a horizontal line, and at one nothing is chosen.
#[test]
fn a_horizontal_line_ends_it() {
    let html = "<div>eins</div><hr><div>zwei</div>";
    assert_eq!(text(html, 0, 1), "eins");
    assert_eq!(text(html, 2, 1), "zwei");
    let mut editor = Editor::new(from_html(html).0);
    editor.select(Pos::new(1, 0), Pos::new(1, 0));
    let before = editor.selection();
    editor.select_similar();
    assert_eq!(editor.selection(), before);
}

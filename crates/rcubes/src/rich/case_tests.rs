//! Capitals and small letters: umlauts, the sharp s, emoji, sentences, formats, links, undo.

use super::{
    super::{Editor, Pos},
    Case,
};
use crate::rich::doc::{Document, MAX_TEXT, html_in::from_html};

fn written(text: &str, case: Case) -> String {
    let mut editor = Editor::new(Document::from_text(text).0);
    editor.select_all();
    assert!(editor.change_case(case));
    let blocks = editor.document().blocks().iter();
    let lines: Vec<&str> = blocks.map(|block| block.text()).collect();
    lines.join("\n")
}

fn html(editor: &Editor) -> String {
    editor.document().to_html()
}

fn select(editor: &mut Editor, from: (usize, usize), to: (usize, usize)) {
    editor.select(Pos::new(from.0, from.1), Pos::new(to.0, to.1));
}

#[test]
fn umlauts_the_sharp_s_and_emoji_are_right() {
    let text = "\u{dc}ber die Stra\u{df}e \u{1f600} geht's e\u{301}";
    for (case, wanted) in [
        (
            Case::Upper,
            "\u{dc}BER DIE STRASSE \u{1f600} GEHT'S E\u{301}",
        ),
        (
            Case::Lower,
            "\u{fc}ber die stra\u{df}e \u{1f600} geht's e\u{301}",
        ),
        (
            Case::Words,
            "\u{dc}ber Die Stra\u{df}e \u{1f600} Geht's E\u{301}",
        ),
        (
            Case::Sentence,
            "\u{dc}ber die stra\u{df}e \u{1f600} geht's e\u{301}",
        ),
        (
            Case::Toggle,
            "\u{fc}BER DIE sTRASSE \u{1f600} GEHT'S E\u{301}",
        ),
    ] {
        assert_eq!(written(text, case), wanted, "{case:?}");
    }
    assert_eq!(written("\u{df}a", Case::Words), "Ssa");
    // The Greek sigma at a word's end.
    assert_eq!(
        written("\u{39f}\u{394}\u{39f}\u{3a3} \u{3a3}", Case::Lower),
        "\u{3bf}\u{3b4}\u{3bf}\u{3c2} \u{3c3}"
    );
}

#[test]
fn a_word_starts_behind_a_blank_a_hyphen_or_a_quote() {
    assert_eq!(
        written(
            "e-mail (kopie) \"neu\" 3d don\u{2019}t snake_case 'so'",
            Case::Words
        ),
        "E-Mail (Kopie) \"Neu\" 3d Don\u{2019}t Snake_case 'So'"
    );
    assert_eq!(written("HALLO WELT", Case::Words), "Hallo Welt");
}

#[test]
fn a_sentence_starts_behind_its_mark_and_not_behind_an_abbreviation() {
    for (text, wanted) in [
        (
            "das ist es. und JETZT? ja! gut",
            "Das ist es. Und jetzt? Ja! Gut",
        ),
        (
            "er sagte: \"komm.\" dann ging er",
            "Er sagte: \"komm.\" Dann ging er",
        ),
        ("(erst das. dann dies)", "(Erst das. Dann dies)"),
        (
            "siehe z. B. dort, usw. und dr. meier",
            "Siehe z. b. dort, usw. und dr. meier",
        ),
        (
            "am 3. mai kommt er. es ist 2026. gut",
            "Am 3. mai kommt er. Es ist 2026. Gut",
        ),
        ("und dann... weiter", "Und dann... Weiter"),
        ("eins\nzwei", "Eins\nZwei"),
        (
            "\u{1f600} hallo. \u{1f600} du",
            "\u{1f600} Hallo. \u{1f600} Du",
        ),
        ("auf example.org. danach", "Auf example.org. Danach"),
    ] {
        assert_eq!(written(text, Case::Sentence), wanted);
    }
    // Only the end of a text is chosen: what stands before it says whether a sentence starts.
    let mut editor = Editor::new(Document::from_text("Das ist GUT. so Ist es").0);
    select(&mut editor, (0, 8), (0, 22));
    assert!(editor.change_case(Case::Sentence));
    assert_eq!(
        editor.document().blocks()[0].text(),
        "Das ist gut. So ist es"
    );
}

#[test]
fn formats_and_links_stay_over_their_borders_and_it_is_one_step() {
    let text = "<div>stra<b>\u{df}e u</b>nd <a href=\"https://example.org/Ziel\">Ziel</a></div>\
        <div>zwei</div>";
    let mut editor = Editor::new(from_html(text).0);
    let before = html(&editor);
    editor.select_all();
    assert!(editor.change_case(Case::Upper));
    assert_eq!(
        html(&editor),
        "<div>STRA<b>SSE U</b>ND <a href=\"https://example.org/Ziel\">ZIEL</a></div>\
         <div>ZWEI</div>"
    );
    let chosen = editor.selection().ends();
    assert_eq!(chosen, (Pos::default(), Pos::new(1, 4)), "still chosen");
    assert!(editor.undo());
    assert_eq!(html(&editor), before);
    assert!(!editor.undo(), "it was one step");
    assert!(editor.redo());
    assert!(html(&editor).contains("<b>SSE U</b>"));

    // A word of two formats is one word.
    let mut editor = Editor::new(from_html("<div>ha<i>llo</i> du</div>").0);
    editor.select_all();
    assert!(editor.change_case(Case::Words));
    assert_eq!(html(&editor), "<div>Ha<i>llo</i> Du</div>");
}

#[test]
fn with_nothing_chosen_it_is_the_word_at_the_caret() {
    let mut editor = Editor::new(Document::from_text("die Stra\u{df}e hier").0);
    let end = "die Stra\u{df}e".len();
    select(&mut editor, (0, end), (0, end));
    assert!(editor.change_case(Case::Upper));
    assert_eq!(editor.document().blocks()[0].text(), "die STRASSE hier");
    let caret = editor.selection();
    assert!(caret.is_empty() && caret.caret == Pos::new(0, end));
    editor.insert("N");
    assert_eq!(editor.document().blocks()[0].text(), "die STRASSEN hier");
    // Between two blanks there is no word.
    let mut editor = Editor::new(Document::from_text("a  b").0);
    select(&mut editor, (0, 2), (0, 2));
    assert!(editor.change_case(Case::Upper) && editor.next_case());
    assert!(!editor.is_changed());
}

#[test]
fn the_key_goes_round_and_loses_no_sharp_s() {
    let mut editor = Editor::new(Document::from_text("gro\u{df}e wege").0);
    editor.select_all();
    for wanted in [
        "Gro\u{df}e Wege",
        "GROSSE WEGE",
        "gro\u{df}e wege",
        "Gro\u{df}e Wege",
    ] {
        assert!(editor.next_case());
        assert_eq!(editor.document().blocks()[0].text(), wanted);
    }
    // With a sentence's end it is the sentence that starts with a capital.
    let mut editor = Editor::new(Document::from_text("gut so. wir gehen").0);
    editor.select_all();
    assert!(editor.next_case());
    assert_eq!(editor.document().blocks()[0].text(), "Gut so. Wir gehen");
    // Something else done in between: it starts from what is there.
    assert!(editor.next_case());
    editor.insert("GROSSE");
    editor.select_all();
    assert!(editor.next_case());
    assert_eq!(editor.document().blocks()[0].text(), "grosse");
}

#[test]
fn only_the_chosen_cells_are_written_anew() {
    let rows = "<tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr>";
    let mut editor = Editor::new(from_html(&format!("<table border='1'>{rows}</table>")).0);
    editor.choose_column(0);
    assert!(editor.change_case(Case::Upper));
    let blocks = editor.document().blocks().iter();
    let cells: Vec<&str> = blocks.map(|block| block.text()).collect();
    assert_eq!(cells[..4], ["A", "b", "C", "d"]);
    assert_eq!(editor.chosen_cells(), Some(vec![0, 2]));
}

#[test]
fn without_room_nothing_is_changed() {
    // Capitals of this one letter take three times its bytes.
    let line = format!("{}\n", "\u{390}".repeat(500));
    let text = line.repeat(MAX_TEXT / 2000);
    let mut editor = Editor::new(Document::from_text(&text).0);
    editor.select_all();
    let before = editor.document().size();
    assert!(before * 3 > MAX_TEXT, "the text is too short: {before}");
    assert!(!editor.change_case(Case::Upper));
    assert_eq!(editor.document().size(), before);
    assert!(!editor.is_changed());
}

/// A horizontal line stays as it is, chosen with the words or by itself.
#[test]
fn a_horizontal_line_stays() {
    let mut editor = Editor::new(from_html("<div>eins</div><hr><div>zwei</div>").0);
    editor.select_all();
    assert!(editor.change_case(Case::Upper) && editor.next_case());
    assert_eq!(html(&editor), "<div>eins</div><hr><div>zwei</div>");
    editor.select(Pos::new(1, 0), Pos::new(1, 0));
    let before = editor.document().clone();
    editor.change_case(Case::Upper);
    editor.next_case();
    assert_eq!(editor.document().blocks(), before.blocks());
}

use crate::rich::doc::{Edges, Script};

use super::Set;
use crate::rich::{
    doc::{Block, Color, Document, Format, Kind, List, Para, Style},
    edit::{Case, Change, Editor, Pos, Switch},
};

fn editor(text: &str) -> Editor {
    Editor::new(Document::from_text(text).0)
}

fn set(editor: &mut Editor, set: Set) {
    editor.change(Change::Para(set));
}

fn blocks(editor: &Editor) -> &[Block] {
    editor.document().blocks()
}

fn styles(editor: &Editor) -> Vec<Style> {
    let blocks = blocks(editor).iter();
    blocks.map(|block| block.shape.para.style).collect()
}

fn at(editor: &mut Editor, block: usize, offset: usize) {
    editor.select(Pos::new(block, offset), Pos::new(block, offset));
}

#[test]
fn enter_at_the_end_of_a_heading_goes_on_with_a_normal_paragraph() {
    let mut editor = editor("Bericht");
    editor.set_base(Format {
        size: Some(16),
        ..Format::default()
    });
    set(&mut editor, Set::Style(Style::Heading1));
    at(&mut editor, 0, 7);
    assert!(editor.enter() && editor.insert("Text"));
    assert_eq!(styles(&editor), [Style::Heading1, Style::Normal]);
    let format = blocks(&editor)[1].format_at(1);
    assert_eq!((format.bold, format.size), (false, Some(16)));
    // In its middle both are headings, at its start the line above is an ordinary one.
    at(&mut editor, 0, 3);
    assert!(editor.enter());
    assert_eq!(styles(&editor)[..2], [Style::Heading1, Style::Heading1]);
    at(&mut editor, 0, 0);
    assert!(editor.enter());
    assert_eq!(styles(&editor)[..2], [Style::Normal, Style::Heading1]);
    assert_eq!(editor.selection().caret, Pos::new(1, 0));
}

#[test]
fn an_empty_heading_is_written_in_its_look_and_left_by_enter() {
    let mut editor = editor("");
    set(&mut editor, Set::Style(Style::Heading2));
    assert!(editor.insert("Teil"));
    let format = blocks(&editor)[0].format_at(1);
    assert_eq!((format.bold, format.size), (true, Some(21)));
    editor.select_all();
    editor.delete(crate::rich::edit::Move::Left);
    assert_eq!(styles(&editor), [Style::Heading2]);
    assert!(editor.enter());
    assert_eq!(styles(&editor), [Style::Normal], "one block still");
}

/// Several paragraphs that differ show nothing, and a choice is for all of them.
#[test]
fn a_mixed_choice_shows_nothing_and_a_change_is_for_all() {
    let mut editor = editor("eins\nzwei\ndrei");
    set(&mut editor, Set::Style(Style::Title));
    editor.select_all();
    assert_eq!(editor.style_here(), None);
    set(&mut editor, Set::Style(Style::Heading3));
    assert_eq!(styles(&editor), [Style::Heading3; 3]);
    assert_eq!(editor.style_here(), Some(Set::Style(Style::Heading3)));
    set(&mut editor, Set::Line(Some(150)));
    set(&mut editor, Set::Before(true));
    set(&mut editor, Set::Edges(Edges::ALL, true));
    set(&mut editor, Set::Edges(Edges::LEFT, false));
    let para = blocks(&editor)[2].shape.para;
    assert_eq!((para.line, para.before), (Some(150), true));
    assert!(!para.edges.has(Edges::LEFT) && para.edges.has(Edges::RIGHT));
    let after = editor.document().clone();
    for _ in 0..6 {
        assert!(editor.undo());
    }
    assert_eq!(
        editor.document(),
        &Document::from_text("eins\nzwei\ndrei").0
    );
    while editor.redo() {}
    assert_eq!(editor.document(), &after);
}

#[test]
fn the_normal_style_ends_a_list_and_a_quote() {
    let mut editor = editor("eins");
    set(&mut editor, Set::Quote);
    assert_eq!(editor.style_here(), Some(Set::Quote));
    set(&mut editor, Set::Style(Style::Normal));
    assert_eq!(blocks(&editor)[0].shape.quote, 0);
    // A list has no headings: the one ends the other.
    set(&mut editor, Set::Style(Style::Heading1));
    editor.change(Change::List(List::Bullets));
    let block = &blocks(&editor)[0];
    assert!(matches!(block.shape.kind, Kind::Item { .. }));
    assert_eq!(block.shape.para.style, Style::Normal);
    assert!(!block.format_at(1).bold);
    set(&mut editor, Set::Style(Style::Heading1));
    assert_eq!(blocks(&editor)[0].shape.kind, Kind::Paragraph);
}

#[test]
fn clearing_takes_a_whole_paragraph_s_look_a_word_s_only_its_own() {
    let mut editor = editor("eins zwei");
    set(&mut editor, Set::After(true));
    set(&mut editor, Set::Style(Style::Heading1));
    editor.select(Pos::new(0, 0), Pos::new(0, 4));
    editor.change(Change::Clear);
    assert_eq!(styles(&editor), [Style::Heading1]);
    assert!(!blocks(&editor)[0].format_at(1).bold);
    editor.select_all();
    editor.change(Change::Clear);
    assert_eq!(blocks(&editor)[0].shape.para, Para::default());
}

/// In a table the shading is the cell's, lines have their height, and nothing else is.
#[test]
fn a_cell_takes_the_shading_and_the_height_of_its_lines() {
    let mut editor = editor("");
    assert!(editor.insert_table(1, 2) && editor.in_cells());
    let red = Color { r: 200, g: 0, b: 0 };
    for one in [
        Set::Fill(Some(red)),
        Set::Line(Some(200)),
        Set::Style(Style::Heading1),
        Set::Before(true),
        Set::Edges(Edges::TOP, false),
    ] {
        set(&mut editor, one);
    }
    let caret = editor.selection().caret.block;
    let cell = &blocks(&editor)[caret];
    assert_eq!(cell.fill(), Some(red));
    let lines = Para {
        line: Some(200),
        ..Para::default()
    };
    assert_eq!(cell.shape.para, lines);
    assert_eq!(cell.cell().map(|cell| cell.edges), Some(Edges::ALL));
}

/// White on white paper is no shading, and no height is out of bounds.
#[test]
fn what_nobody_sees_is_not_kept() {
    let mut editor = editor("eins");
    let white = Color {
        r: 255,
        g: 255,
        b: 255,
    };
    set(&mut editor, Set::Fill(Some(white)));
    set(&mut editor, Set::Line(Some(9_000)));
    assert_eq!(blocks(&editor)[0].shape.para, Para::default());
    assert!(!editor.is_changed());
}

/// A paragraph copied whole is pasted as it looks; words out of it are words.
#[test]
fn a_whole_paragraph_is_copied_with_its_look() {
    let mut editor = editor("Bericht\n");
    set(&mut editor, Set::Style(Style::Heading1));
    set(&mut editor, Set::Fill(Some(Color { r: 9, g: 9, b: 99 })));
    editor.select(Pos::new(0, 0), Pos::new(0, 7));
    let piece = editor.chosen().expect("chosen");
    at(&mut editor, 1, 0);
    assert!(editor.paste(&piece));
    assert_eq!(blocks(&editor)[1], blocks(&editor)[0]);
    editor.select(Pos::new(0, 0), Pos::new(0, 3));
    let words = editor.chosen().expect("chosen");
    assert_eq!(words.blocks()[0].shape.para, Para::default());
    editor.change(Change::Switch(Switch::Italic));
}

/// A horizontal line has no text: no format touches it, and it hides the state of nothing.
#[test]
fn a_horizontal_line_is_left_alone() {
    let mut editor = editor("eins");
    at(&mut editor, 0, 4);
    assert!(editor.insert_rule() && editor.insert("zwei"));
    editor.select_all();
    for one in [
        Set::Quote,
        Set::Style(Style::Heading1),
        Set::Line(Some(200)),
        Set::After(true),
        Set::Fill(Some(Color { r: 9, g: 9, b: 99 })),
        Set::Edges(Edges::ALL, true),
    ] {
        set(&mut editor, one);
    }
    assert_eq!(blocks(&editor)[1], Block::rule(0));
    assert_eq!(styles(&editor)[0], Style::Heading1);
    assert_eq!(blocks(&editor)[0].shape, blocks(&editor)[2].shape);
    assert_eq!(editor.style_here(), Some(Set::Style(Style::Heading1)));
}

#[test]
fn a_style_leaves_raised_letters_and_new_cases_leave_the_style() {
    let mut editor = editor("Flur 25 m2\nFlur");
    editor.select(Pos::new(0, 9), Pos::new(0, 10));
    editor.change(Change::Switch(Switch::Super));
    at(&mut editor, 0, 0);
    for style in [
        Style::Heading1,
        Style::Title,
        Style::Normal,
        Style::Heading2,
    ] {
        set(&mut editor, Set::Style(style));
        let block = &blocks(&editor)[0];
        assert_eq!(block.format_at(10).script, Some(Script::Super));
        assert_eq!(block.format_at(4).script, None);
    }
    set(&mut editor, Set::Line(Some(150)));
    set(&mut editor, Set::Edges(Edges::ALL, true));
    let shape = blocks(&editor)[0].shape;
    editor.select(Pos::new(0, 0), Pos::new(1, 4));
    editor.change_case(Case::Upper);
    assert_eq!(blocks(&editor)[0].text(), "FLUR 25 M2");
    assert_eq!(blocks(&editor)[0].shape, shape);
    assert_eq!(blocks(&editor)[1].shape.para, Para::default());
}

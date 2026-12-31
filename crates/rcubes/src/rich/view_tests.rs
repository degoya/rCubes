use iced_core::Color;
use iced_core::Size;

use super::{
    Look, MARK_GAP, Vertical, View,
    letters::{font, legible},
};
use crate::rich::{
    arbitrary::{self, Rng},
    doc::{Color as Of, Document, Format},
    edit::{Change, Editor, Pos},
    graphemes,
};

fn look(width: f32) -> Look {
    Look {
        size: Size::new(width, 200.0),
        link: Color::from_rgb8(0, 0, 200),
        font: crate::rich::arbitrary::font(),
        surface: Color::WHITE,
        zoom: 1.0,
    }
}

fn view(text: &str, width: f32) -> (Editor, View) {
    let editor = Editor::new(Document::from_text(text).0);
    let mut view = View::default();
    view.sync(&editor, look(width));
    (editor, view)
}

#[test]
fn every_place_is_found_again_under_its_caret() {
    let text = "Gr\u{fc}\u{df}e aus K\u{f6}ln e\u{301} \u{1f468}\u{200d}\u{1f469} und ein langer Satz, der \
                mehrmals umbricht\n\nzwei\nEnde";
    let (editor, mut view) = view(text, 160.0);
    assert!(view.height() > 100.0, "it wraps");
    for (at, block) in editor.document().blocks().iter().enumerate() {
        let mut offset = 0;
        loop {
            let pos = Pos::new(at, offset);
            let caret = view.caret(pos);
            assert!(
                caret.height > 10.0 && caret.x >= 0.0 && caret.x <= 161.0,
                "{caret:?}"
            );
            let found = view.point(caret.center());
            view.forget();
            assert_eq!(found, pos, "{caret:?}");
            if offset == block.len() {
                break;
            }
            offset = graphemes::next(block.text(), offset);
        }
    }
}

#[test]
fn up_and_down_keep_their_column_and_home_and_end_their_line() {
    let (_, mut view) = view("eine lange Zeile\nkurz\nnoch eine lange Zeile", 600.0);
    let from = Pos::new(0, 14);
    let short = view.vertical(from, Vertical::Down);
    assert_eq!(short, Pos::new(1, 4));
    let long = view.vertical(short, Vertical::Down);
    assert!(long.block == 2 && long.offset > 10, "{long:?}");
    assert_eq!(view.vertical(long, Vertical::LineStart), Pos::new(2, 0));
    assert_eq!(view.vertical(long, Vertical::LineEnd), Pos::new(2, 21));
    view.forget();
    assert_eq!(view.vertical(from, Vertical::Up), from, "no line above");
    assert_eq!(view.vertical(long, Vertical::Down), long);
}

#[test]
fn only_what_changed_is_laid_out_anew_and_a_width_breaks_again() {
    let words = "viele Worte in einem Absatz ".repeat(6);
    let (mut editor, mut view) = view(&format!("{words}\nb\n{words}"), 600.0);
    let ids: Vec<u64> = view.rows().iter().map(|row| row.id).collect();
    editor.select(Pos::new(1, 1), Pos::new(1, 1));
    editor.insert("c");
    view.sync(&editor, look(600.0));
    let after: Vec<u64> = view.rows().iter().map(|row| row.id).collect();
    assert_eq!((ids[0], ids[2]), (after[0], after[2]));
    assert_ne!(ids[1], after[1]);
    let wide = view.height();
    view.sync(&editor, look(200.0));
    assert!(view.height() > wide * 1.5, "{} {wide}", view.height());
    let mut fresh = View::default();
    fresh.sync(&editor, look(200.0));
    assert!((view.height() - fresh.height()).abs() < 0.5);
    view.sync(&editor, look(600.0));
    assert!((view.height() - wide).abs() < 0.5);
}

#[test]
fn any_document_has_a_place_for_every_caret() {
    for seed in 0..60 {
        let doc = arbitrary::document(&mut Rng::new(seed));
        let editor = Editor::new(doc.clone());
        let mut view = View::default();
        view.sync(&editor, look(240.0));
        let mut top = 0.0;
        for (at, (row, block)) in view.rows().iter().zip(doc.blocks()).enumerate() {
            // A small picture alone in its line makes a low one.
            let high = row.height > 5.0 || block.has_picture();
            assert!((row.top - top).abs() < 0.1 && high, "seed {seed}");
            // A table's row ends with its last cell.
            if block
                .cell()
                .is_none_or(|cell| cell.column + 1 == cell.columns)
            {
                top += row.height;
            }
            let mut offset = 0;
            while offset < block.len() {
                let caret = view.caret(Pos::new(at, offset));
                assert!(
                    caret.y >= row.top - 0.1 && caret.y < row.top + row.tall,
                    "seed {seed} {at} {offset}"
                );
                offset = graphemes::next(block.text(), offset);
            }
        }
    }
}

#[test]
fn lists_are_numbered_and_marked() {
    let mut editor = Editor::new(Document::from_text("a\nb\nc\nd").0);
    editor.select_all();
    editor.change(Change::List(crate::rich::doc::List::Numbers));
    editor.select(Pos::new(1, 0), Pos::new(1, 0));
    editor.change(Change::Indent);
    let mut view = View::default();
    view.sync(&editor, look(300.0));
    let marks: Vec<&str> = view
        .rows()
        .iter()
        .filter_map(|row| Some(row.mark.as_ref()?.words.as_str()))
        .collect();
    assert_eq!(marks, ["1.", "1.", "2.", "3."]);
    assert!(view.rows()[1].left > view.rows()[0].left + MARK_GAP);
}

#[test]
fn a_colour_nobody_could_read_is_not_drawn() {
    let dark = Color::from_rgb8(32, 32, 32);
    let black = Of { r: 0, g: 0, b: 0 };
    assert_eq!(legible(black, dark), None);
    assert!(legible(black, Color::WHITE).is_some());
    // A colour stays one: dark red is drawn as a lighter red.
    let red = Of {
        r: 120,
        g: 10,
        b: 10,
    };
    let drawn = legible(red, dark).expect("a red");
    assert!(
        drawn.r > drawn.g + 0.2 && drawn.r > drawn.b + 0.2,
        "{drawn:?}"
    );
    assert!(super::shade::reads(drawn, dark) >= 3.0);
}

/// With an italic font it is drawn slanted, in a family that has one. The tests have none: iced ends
/// a program that asks for one then.
#[test]
fn italic_text_is_drawn_upright_where_no_font_is_italic() {
    use iced_core::font::{Family, Style};

    use crate::rich::doc::Format;
    let own = iced_core::Font {
        family: Family::Name("Segoe UI Variable"),
        ..crate::rich::arbitrary::font()
    };
    let upright = font(&Format::default(), own);
    assert_eq!((upright.style, upright.family), (Style::Normal, own.family));
    let italic = Format {
        italic: true,
        ..Format::default()
    };
    let italic = font(&italic, own);
    assert_eq!(italic.style, Style::Normal);
    assert_eq!(italic.family, Family::Name("Segoe UI"));
}

/// higher lines, room and frames are laid out as they are written, and every place is
/// found again under its caret.
#[test]
fn a_paragraph_s_room_and_frame_are_where_it_is_drawn() {
    use crate::rich::doc::Edges;
    use crate::rich::edit::Set;
    let (editor, _) = view("eins\nzwei\ndrei", 300.0);
    let laid = |sets: &[(usize, Set)]| {
        let mut editor = editor.clone();
        for (at, set) in sets {
            editor.select(Pos::new(*at, 0), Pos::new(*at, 0));
            editor.change(Change::Para(*set));
        }
        let mut view = View::default();
        view.sync(&editor, look(300.0));
        for at in 0..3 {
            let pos = Pos::new(at, 2);
            let caret = view.caret(pos);
            view.forget();
            assert_eq!(view.point(caret.center()), pos);
        }
        let tops: Vec<f32> = (0..3).map(|at| view.caret(Pos::new(at, 0)).y).collect();
        (tops, view)
    };
    let (plain, _) = laid(&[]);
    let line = plain[1] - plain[0];
    let (high, view) = laid(&[(0, Set::Line(Some(200)))]);
    assert!((view.rows()[0].height - 2.0 * line).abs() < 1.0, "{high:?}");
    let (apart, _) = laid(&[(0, Set::After(true)), (1, Set::Before(true))]);
    assert!((apart[1] - plain[1] - 12.0).abs() < 0.1, "one of the two");
    let all = Set::Edges(Edges::ALL, true);
    let (_, view) = laid(&[(0, all), (1, all)]);
    let rows = view.rows();
    let ends: Vec<(bool, bool)> = rows
        .iter()
        .map(|row| (row.ends.first, row.ends.last))
        .collect();
    assert_eq!(ends, [(true, false), (false, true), (false, false)]);
    let (one, two) = (rows[0].frame(), rows[1].frame());
    assert!((one.y + one.height - two.y).abs() < 0.01, "they meet");
    assert!(one.x.abs() < 0.01 && rows[0].start > one.x);
    // A line above alone moves no text in.
    let (_, view) = laid(&[(0, Set::Edges(Edges::TOP, true))]);
    assert!(view.rows()[0].start.abs() < 0.01 && view.rows()[0].ends.first);
}

#[test]
fn italic_words_are_oblique_where_no_font_is_italic() {
    let italic = Format {
        italic: true,
        ..Format::default()
    };
    let own = crate::text::only_oblique();
    assert_eq!(font(&italic, own).style, iced_core::font::Style::Oblique);
}

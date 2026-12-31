//! Words and pictures in one line: one baseline, the next line where there is no
//! room, and a caret for every place.

use std::sync::Arc;

use iced_core::Color;
use iced_core::Point;
use iced_core::Size;

use crate::rich::{
    doc::{Align, Block, Document, Format, Picture, Shape},
    edit::{Editor, Pos},
    graphemes,
    view::{Look, Vertical, View},
};

fn look(width: f32) -> Look {
    Look {
        size: Size::new(width, 400.0),
        link: Color::from_rgb8(0, 0, 200),
        font: crate::rich::arbitrary::font(),
        surface: Color::WHITE,
        zoom: 1.0,
    }
}

/// `text`, in which every `#` is a picture of `size`, laid out `width` wide.
fn view(text: &str, size: (u16, u16), width: f32) -> (Editor, View) {
    aligned(text, size, width, Align::Left)
}

fn aligned(text: &str, size: (u16, u16), width: f32, align: Align) -> (Editor, View) {
    let shape = Shape {
        align,
        ..Shape::default()
    };
    let mut block = Block::new(shape);
    for (nth, words) in text.split('#').enumerate() {
        if nth > 0 {
            let picture = Picture::new(Arc::from("a@image"), "", size);
            block.push_picture(picture, Format::default());
        }
        block.append(&Block::of(Shape::default(), words, &Format::default()));
    }
    let editor = Editor::new(Document::new(vec![block]));
    let mut view = View::default();
    view.sync(&editor, look(width));
    (editor, view)
}

/// The byte that each line starts with.
fn starts(view: &View) -> Vec<usize> {
    let flow = view.rows()[0].flow.as_ref().expect("a picture");
    flow.lines.iter().map(|line| line.from).collect()
}

#[test]
fn words_stand_on_the_lower_edge_of_the_picture_beside_them() {
    let (_, view) = view("vor # nach", (60, 80), 600.0);
    let row = &view.rows()[0];
    let (at, picture) = row.pictures().next().expect("a picture");
    assert_eq!((at, picture.width, picture.height), (4, 60.0, 80.0));
    let words = row.pieces(0, 3, 0.0, 400.0);
    assert_eq!(words.len(), 1);
    let bottom = picture.y + picture.height;
    assert!((words[0].baseline - bottom).abs() <= 2.5, "{words:?}");
    assert!(words[0].bounds.x + words[0].bounds.width <= picture.x);
    let behind = view.caret(Pos::new(0, 8));
    assert!(behind.x >= picture.x + picture.width, "{behind:?}");
    assert!((behind.y - words[0].bounds.y).abs() < 0.5, "one line");
    assert_eq!(starts(&view), [0]);
    assert!(row.height >= 84.0 && row.height < 110.0, "{}", row.height);
}

#[test]
fn a_picture_without_room_goes_to_the_next_line_and_a_wide_one_is_smaller() {
    let (_, view) = view("Wort #", (100, 50), 110.0);
    let (at, picture) = view.rows()[0].pictures().next().expect("a picture");
    assert_eq!((at, picture.x, picture.width), (5, 0.0, 100.0));
    assert_eq!(starts(&view), [0, 5]);
    let (_, view) = self::view("#", (300, 150), 100.0);
    let (_, picture) = view.rows()[0].pictures().next().expect("a picture");
    assert_eq!((picture.width, picture.height), (100.0, 50.0));
}

#[test]
fn a_word_beside_a_picture_is_not_broken() {
    let text = "# Donaudampfschifffahrt und noch mehr Worte, die nicht in eine Zeile gehen";
    let (editor, view) = view(text, (120, 40), 200.0);
    let starts = starts(&view);
    assert!(starts.len() > 2, "{starts:?}");
    let text = editor.document().blocks()[0].text();
    for start in &starts[1..] {
        assert!(text[..*start].ends_with(' '), "{starts:?}");
    }
}

#[test]
fn every_place_is_found_again_under_its_caret() {
    let text = "vor ## nach\nund # viele Worte hinter dem Bild, die umbrechen\n\n#";
    for width in [90.0, 200.0, 700.0] {
        let (editor, mut view) = view(text, (40, 30), width);
        let block = &editor.document().blocks()[0];
        let mut offset = 0;
        loop {
            let pos = Pos::new(0, offset);
            let caret = view.caret(pos);
            assert!(caret.height > 10.0, "{width} {caret:?}");
            let found = view.point(caret.center());
            view.forget();
            assert_eq!(found, pos, "{width} {caret:?}");
            if offset == block.len() {
                break;
            }
            offset = graphemes::next(block.text(), offset);
        }
    }
}

#[test]
fn up_and_down_leave_a_line_with_a_high_picture() {
    let (_, mut view) = view("oben\nab # cd\nunten", (40, 120), 400.0);
    // Behind the picture's words: on the baseline, far below the line's top.
    let from = Pos::new(0, 13);
    let up = view.vertical(from, Vertical::Up);
    assert!(up.offset <= 4, "{up:?}");
    view.forget();
    let down = view.vertical(from, Vertical::Down);
    assert!(down.offset >= 14, "{down:?}");
    view.forget();
    assert_eq!(view.vertical(from, Vertical::LineStart), Pos::new(0, 5));
    assert_eq!(view.vertical(from, Vertical::LineEnd), Pos::new(0, 14));
}

#[test]
fn a_line_is_aligned_with_its_picture() {
    let (_, view) = aligned("ab#", (40, 30), 400.0, Align::Right);
    let (_, picture) = view.rows()[0].pictures().next().expect("a picture");
    assert!((picture.x + picture.width - 400.0).abs() < 0.5);
    let (_, view) = aligned("#", (40, 30), 400.0, Align::Center);
    let (_, picture) = view.rows()[0].pictures().next().expect("a picture");
    assert!((picture.x - 180.0).abs() < 0.5, "{picture:?}");
}

#[test]
fn a_click_on_either_half_goes_before_or_behind_the_picture() {
    let (_, mut view) = view("a#b", (60, 40), 400.0);
    let (_, picture) = view.rows()[0].pictures().next().expect("a picture");
    let at = |x: f32| Point::new(picture.x + x, picture.center_y());
    assert_eq!(view.point(at(5.0)), Pos::new(0, 1));
    assert_eq!(view.point(at(55.0)), Pos::new(0, 4));
    assert_eq!(view.picture_at(at(30.0)), Some((0, 1)));
    assert_eq!(view.picture_at(Point::new(0.5, picture.center_y())), None);
}

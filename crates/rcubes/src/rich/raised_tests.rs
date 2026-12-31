//! Superscript and subscript as they are laid out: small, above and below, in a line as high as
//! any other; what a click means does not change.

use iced_core::Color as Ink;
use iced_core::Size;

use super::{MAX_PIECES, is_raised, rise};
use crate::rich::{
    doc::{Color, Format, Script, html_in::from_html},
    edit::{Change, Editor, Pos, Switch},
    view::{Look, View},
};

fn view(html: &str, width: f32) -> (Editor, View) {
    let editor = Editor::new(from_html(html).0);
    let mut view = View::default();
    let look = Look {
        size: Size::new(width, 400.0),
        link: Ink::from_rgb8(0, 0, 200),
        font: crate::rich::arbitrary::font(),
        surface: Ink::WHITE,
        zoom: 1.0,
    };
    view.sync(&editor, look);
    (editor, view)
}

/// The baseline of every raised piece over that of the block's first line.
fn above(view: &View, block: usize) -> Vec<f32> {
    let mut paragraphs = view.rows()[block].paragraphs();
    let line = |(at, paragraph): (iced_core::Point, &super::Paragraph)| {
        let run = paragraph.buffer().layout_runs().next().expect("a line");
        at.y + run.line_y
    };
    let first = line(paragraphs.next().expect("the text"));
    paragraphs.map(|one| first - line(one)).collect()
}

#[test]
fn raised_letters_stand_above_and_below_a_line_as_high_as_before() {
    let (_, plain) = view("<div>x2 H2O</div>", 400.0);
    let (_, view) = view("<div>x<sup>2</sup> H<sub>2</sub>O</div>", 400.0);
    let up = above(&view, 0);
    assert_eq!(up.len(), 2);
    assert!((up[0] - 14.0 * 0.33).abs() < 0.1, "{up:?}");
    assert!((up[1] + 14.0 * 0.14).abs() < 0.1, "{up:?}");
    assert!((view.height() - plain.height()).abs() < 0.1);
    let line = plain.caret(Pos::new(0, 0)).height;
    assert!((view.caret(Pos::new(0, 2)).height - line).abs() < 0.1);
}

#[test]
fn a_click_finds_them_and_they_follow_their_line_when_it_breaks() {
    let html = "<div>ein Wort <sup>und viele hochgestellte Worte in einer Zeile</sup> Ende</div>";
    let (editor, mut narrow) = view(html, 120.0);
    let lines = above(&narrow, 0).len();
    assert!(lines > 2, "one piece for each line, not {lines}");
    for at in 0..editor.document().blocks()[0].len() {
        let caret = narrow.caret(Pos::new(0, at));
        assert_eq!(narrow.point(caret.center()), Pos::new(0, at));
        narrow.forget();
    }
    let look = Look {
        size: Size::new(900.0, 400.0),
        link: Ink::BLACK,
        font: crate::rich::arbitrary::font(),
        surface: Ink::WHITE,
        zoom: 1.0,
    };
    narrow.sync(&editor, look);
    assert_eq!(above(&narrow, 0).len(), 1, "one line again");
}

#[test]
fn in_a_cell_and_justified_they_are_raised_too() {
    let html = "<table border='1'><tr><td>m<sup>2</sup></td></tr></table>\
        <div style='text-align:justify'>a <sup>zwei Worte</sup></div>";
    let (_, view) = view(html, 400.0);
    assert_eq!(above(&view, 0).len(), 1);
    assert_eq!(above(&view, 1).len(), 2, "each word for itself");
}

#[test]
fn an_emoji_and_too_many_stay_on_the_line() {
    let raised = Format {
        script: Some(Script::Super),
        ..Format::default()
    };
    assert!(is_raised("a \u{e4}", &raised));
    assert!(!is_raised("a\u{1f600}", &raised));
    assert!(!is_raised("a", &Format::default()));
    assert!(rise(&Format::default()).abs() < f32::EPSILON);
    let many = "a<sup>b</sup>".repeat(MAX_PIECES + 1);
    let (_, view) = view(&format!("<div>{many}</div>"), 400.0);
    assert!(above(&view, 0).is_empty());
}

#[test]
fn their_colour_is_the_one_of_the_words() {
    let html = "<div><span style='color:#c00000'>a<sup>b</sup></span></div>";
    let (editor, view) = view(html, 400.0);
    let block = &editor.document().blocks()[0];
    let (_, format) = block.runs().last().expect("the raised one");
    assert_eq!(format.color, Some(Color { r: 192, g: 0, b: 0 }));
    let ink = view.ink(format, None).expect("a colour");
    assert!(ink.a > 0.99, "the line under them can be seen: {ink:?}");
}

/// the page is drawn larger as a whole, so they stand to their line as at 100 %.
#[test]
fn at_every_zoom_they_stand_alike() {
    let html = "<div>x<sup>2</sup> H<sub>2</sub>O</div>";
    let (editor, mut page) = view(html, 400.0);
    let (whole, height) = (above(&page, 0), page.height());
    for zoom in [0.5, 1.3, 2.0] {
        let look = Look {
            size: Size::new(400.0, 400.0),
            link: Ink::BLACK,
            font: crate::rich::arbitrary::font(),
            surface: Ink::WHITE,
            zoom: 1.0,
        };
        page.sync(&editor, look.zoomed(zoom));
        assert_eq!(above(&page, 0), whole, "{zoom}");
        assert!((page.height() - height).abs() < 0.1);
    }
}

/// A horizontal line has no letters: nothing is raised at it.
#[test]
fn a_horizontal_line_raises_nothing() {
    let (mut editor, _) = view("<div>a</div><hr><div>b</div>", 400.0);
    editor.select_all();
    editor.change(Change::Switch(Switch::Super));
    let blocks = editor.document().blocks();
    assert!(blocks[1].is_rule() && blocks[1].is_empty());
    let html = editor.document().to_html();
    assert_eq!(html.matches("<sup>").count(), 2, "{html}");
    assert!(html.contains("<hr>"), "{html}");
}

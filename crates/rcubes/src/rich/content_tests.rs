use iced_core::{Color, Size, image::Handle};

use super::{Action, Image, Link, Rich};
use crate::rich::{
    doc::{List, html_in::from_html, text::to_linked_text},
    edit::{Change, Move, Pos, Switch, TableChange},
    view::{Look, Vertical},
};

fn html(rich: &Rich) -> String {
    rich.document().to_html()
}

fn line(rich: &Rich, at: usize) -> &str {
    rich.document().blocks()[at].text()
}

fn bold(text: &str) -> Rich {
    let mut rich = Rich::default();
    rich.act(Action::Change(Change::Switch(Switch::Bold)));
    rich.act(Action::Insert(text.into()));
    rich
}

#[test]
fn a_copy_keeps_its_formats_only_while_the_clipboard_is_the_same() {
    let mut rich = bold("only this test copies this");
    assert_eq!(rich.copy(false), None, "nothing is chosen");
    rich.act(Action::SelectAll);
    let text = rich.copy(false).expect("chosen");
    let mut other = Rich::default();
    assert!(other.act(Action::Paste(format!("{text}\r\n"))));
    assert_eq!(html(&other), "<div><b>only this test copies this</b></div>");
    let mut other = Rich::default();
    other.act(Action::Paste("from elsewhere".into()));
    assert_eq!(html(&other), "<div>from elsewhere</div>");

    assert_eq!(rich.copy(true).as_deref(), Some(text.as_str()));
    let mut other = Rich::default();
    other.act(Action::Paste(text));
    assert_eq!(html(&other), "<div>only this test copies this</div>");
}

#[test]
fn tab_is_a_level_in_a_list_and_blanks_elsewhere() {
    let mut rich = Rich::from_text("a").0;
    rich.act(Action::Tab { back: true });
    rich.act(Action::Tab { back: false });
    assert_eq!(line(&rich, 0), "    a");
    rich.act(Action::Change(Change::List(List::Bullets)));
    rich.act(Action::Tab { back: false });
    let deep = "<ul><ul><li>&nbsp;&nbsp;&nbsp; a</li></ul></ul>";
    assert_eq!(html(&rich), deep);
    rich.act(Action::Tab { back: true });
    rich.act(Action::Tab { back: true });
    assert_eq!(html(&rich), "<div>&nbsp;&nbsp;&nbsp; a</div>");
}

#[test]
fn what_a_program_needs_to_save_it() {
    let (doc, cut) = from_html("<p>Hello <i>Bob</i></p>");
    let mut rich = Rich::new(doc);
    assert!(!cut && !rich.editor().is_changed());
    rich.act(Action::Insert("x".into()));
    assert!(rich.editor().is_changed());
    rich.mark_kept();
    assert!(!rich.editor().is_changed());
    let link = |target: &str| {
        Action::Link(Some(Link {
            text: "here".into(),
            target: target.into(),
        }))
    };
    assert!(!rich.act(link("javascript:x()")), "no link goes there");
    assert!(rich.act(link("https://example.test/")));
    let text = to_linked_text(rich.document());
    assert_eq!(text, "xhere <https://example.test/>Hello Bob");
    assert!(rich.act(Action::Undo) && !rich.editor().is_changed());
}

#[test]
fn actions_before_the_first_frame_need_no_screen() {
    let mut rich = Rich::from_text("a\nb").0;
    let down = || Action::Vertical {
        step: Vertical::Down,
        extend: false,
    };
    rich.act(down());
    assert_eq!(rich.editor().selection().caret.block, 0);
    rich.lay_out(Look {
        size: Size::new(300.0, 200.0),
        font: crate::rich::arbitrary::font(),
        link: Color::BLACK,
        surface: Color::WHITE,
        zoom: 1.0,
    });
    rich.act(down());
    assert_eq!(rich.editor().selection().caret.block, 1);
}

#[test]
fn an_address_becomes_a_link_until_somebody_takes_it_back() {
    let mut rich = Rich::default();
    rich.act(Action::Insert("see www.example.test".into()));
    assert!(rich.editor().link_here().is_none(), "the word may go on");
    rich.act(Action::Insert(" ".into()));
    assert!(html(&rich).contains("<a href="), "{}", html(&rich));
    rich.act(Action::Undo);
    assert!(!html(&rich).contains("<a "), "the text stays");
    assert!(line(&rich, 0).starts_with("see www.example.test"));
    rich.act(Action::Go {
        step: Move::End,
        extend: false,
    });
    rich.act(Action::Insert(" ".into()));
    assert!(!html(&rich).contains("<a "), "taken back is taken back");
    let mut plain = Rich::default().without_links();
    plain.act(Action::Insert("www.example.test".into()));
    plain.act(Action::Insert(" ".into()));
    assert!(!html(&plain).contains("<a "));
}

#[test]
fn a_picture_is_put_in_as_large_as_there_is_room() {
    let image = |id: &str, size| Image::new(id, size, Handle::from_rgba(1, 1, vec![0; 4]));
    let mut rich = Rich::default().images([image("unseen", (9, 9))]);
    assert!(rich.act(Action::Picture(image("a", (1280, 400)))));
    let block = &rich.document().blocks()[0];
    let picture = block.picture_at(0).expect("a picture");
    assert_eq!((picture.width, picture.height), (640, 200));
    let shown: Vec<_> = rich.shown().iter().map(|one| one.id().to_owned()).collect();
    assert_eq!(shown, ["a"]);
    rich.act(Action::Undo);
    assert!(rich.shown().is_empty());
    rich.act(Action::Redo);
    assert_eq!(rich.shown().len(), 1, "undo and redo keep its pixels");
}

#[test]
fn a_table_is_put_in_and_typed_in() {
    let mut rich = Rich::from_text("vorher").0;
    rich.act(Action::Go {
        step: Move::End,
        extend: false,
    });
    assert!(rich.act(Action::InsertTable {
        rows: 2,
        columns: 2
    }));
    for (text, back) in [("a", false), ("b", false), ("c", false), ("d", false)] {
        rich.act(Action::Insert(text.into()));
        rich.act(Action::Tab { back });
    }
    // Tab behind the last cell made a third row.
    assert_eq!(rich.document().to_text(), "vorher\na | b\nc | d\n | \n");
    rich.act(Action::Undo);
    assert_eq!(rich.document().to_text(), "vorher\na | b\nc | d\n");
    rich.act(Action::Tab { back: true });
    rich.act(Action::Insert("C".into()));
    assert_eq!(rich.document().to_text(), "vorher\na | b\nC | d\n");
    let inside = rich.editor().selection().caret;
    assert_eq!(inside, Pos::new(3, 1));
    // No table in a table.
    assert!(!rich.act(Action::InsertTable {
        rows: 1,
        columns: 2
    }));
    while rich.act(Action::Undo) && rich.editor().is_changed() {}
    assert_eq!(rich.document().to_text(), "vorher");
}

#[test]
fn the_clipboard_knows_a_column_from_a_row() {
    let three = "<div>vor</div><table border='1'>\
    <tr><td>a</td><td>b</td><td>c</td></tr>\
    <tr><td>d</td><td>e</td><td>f</td></tr></table><div>nach</div>";
    let doc = from_html(three).0;
    let mut rich = Rich::new(doc);
    rich.act(Action::Select(Pos::new(2, 0), Pos::new(2, 0)));
    rich.act(Action::Table(TableChange::SelectColumn));
    let text = rich.copy(false).expect("chosen");
    assert_eq!(text, "b\ne\n");
    rich.act(Action::Select(Pos::new(1, 0), Pos::new(1, 0)));
    assert!(rich.act(Action::Paste(text)));
    assert_eq!(
        rich.document().to_text(),
        "vor\nb | a | b | c\ne | d | e | f\nnach"
    );
    rich.act(Action::Undo);
    // A row goes into one cell as text, as ever.
    rich.act(Action::Table(TableChange::SelectRow));
    let text = rich.copy(false).expect("chosen");
    rich.act(Action::Select(Pos::new(1, 0), Pos::new(1, 0)));
    rich.act(Action::Paste(text));
    let table = rich.editor().table_here().expect("still in it");
    assert_eq!((table.rows, table.columns), (2, 3));
}

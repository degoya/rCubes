use iced_core::Color;
use iced_core::Point;
use iced_core::Size;

use super::super::{Look, View};
use crate::rich::{doc::html_in::from_html, edit::Editor};

/// A title over both columns, a line before the table.
const TABLE: &str = "<div>vor</div><table border='1'><tr><td colspan='2'>Titel</td></tr>\
    <tr><td>a</td><td>b</td></tr></table>";

#[test]
fn the_upper_edge_is_the_column_under_the_pointer_and_nothing_else_is() {
    let editor = Editor::new(from_html(TABLE).0);
    let mut view = View::default();
    let look = Look {
        size: Size::new(401.0, 300.0),
        link: Color::BLACK,
        font: crate::rich::arbitrary::font(),
        surface: Color::WHITE,
        zoom: 1.0,
    };
    view.sync(&editor, look);
    let blocks = editor.document().blocks();
    let top = view.rows()[1].top;
    let at = |x: f32, y: f32| view.edge_at(blocks, Point::new(x, y));
    // Under the title each column has its own part of the edge.
    assert_eq!(at(20.0, top), Some(1));
    assert_eq!(at(300.0, top - 2.0), Some(2));
    assert_eq!(at(300.0, top + 3.0), Some(2));
    // The words above, the title's own, the next row's edge, beside the table.
    assert_eq!(at(20.0, top - 8.0), None);
    assert_eq!(at(20.0, top + 10.0), None);
    assert_eq!(at(20.0, view.rows()[3].top), None);
    assert_eq!(at(500.0, top), None);
    assert_eq!(at(-5.0, top), None);
    let edge = view.upper_edge(2, blocks).expect("an edge");
    assert!((edge.x - 200.0).abs() < 1.0 && (edge.width - 200.0).abs() < 1.0);
}

use crate::rich::doc::Edges;

use super::{Para, ROOM, Style, is_apart, room_above, share_box};
use crate::rich::doc::{Block, Color, Format, Kind, List, Shape};

fn boxed() -> Shape {
    let mut shape = Shape::default();
    shape.para.edges = Edges::ALL;
    shape
}

/// Neighbours with the same frame share it; whatever else differs parts them.
#[test]
fn neighbours_with_the_same_frame_share_it() {
    let one = boxed();
    assert!(share_box(&one, &one));
    assert!(!share_box(&Shape::default(), &Shape::default()), "no frame");
    let mut lines = one;
    (lines.para.line, lines.para.after) = (Some(150), true);
    assert!(share_box(&one, &lines), "their lines may differ");
    let mut others = [one; 4];
    others[0].para.edges = Edges::TOP;
    others[1].para.fill = Some(Color { r: 255, g: 0, b: 0 });
    others[2].quote = 1;
    others[3].kind = Kind::Item {
        list: List::Bullets,
        level: 0,
    };
    for other in others {
        assert!(!share_box(&one, &other), "{other:?}");
    }
}

#[test]
fn of_two_rooms_that_meet_one_counts() {
    let mut both = Shape::default();
    (both.para.before, both.para.after) = (true, true);
    assert_eq!(room_above(None, &both), ROOM);
    assert_eq!(room_above(Some(&Shape::default()), &both), ROOM);
    assert_eq!(room_above(Some(&both), &both), 0, "the one above has it");
    let mut framed = boxed();
    framed.para.before = true;
    // A frame lies between them.
    assert_eq!(room_above(Some(&both), &framed), ROOM);
    assert!(is_apart(&both, &Shape::default()) && is_apart(&Shape::default(), &both));
    assert!(!is_apart(&Shape::default(), &Shape::default()));
}

#[test]
fn a_style_gives_its_look_and_takes_it_away_again() {
    let base = Format {
        size: Some(15),
        ..Format::default()
    };
    let own = Format {
        italic: true,
        size: Some(40),
        ..Format::default()
    };
    let mut block = Block::of(Shape::default(), "Angebot", &own);
    for style in Style::ALL {
        block.restyle(style, &base);
        assert_eq!(block.shape.para.style, style);
        let format = block.format_at(1);
        assert!(format.italic, "{style:?}");
        if let Some(look) = style.look() {
            assert_eq!((format.size, format.bold), (Some(look.size), look.bold));
            assert_eq!(format.color, look.color, "{style:?}");
        }
    }
    block.restyle(Style::Normal, &base);
    let format = block.format_at(1);
    assert_eq!(
        (format.size, format.bold, format.color),
        (Some(15), false, None)
    );
    // No spacing takes the room away too.
    block.shape.para = Para {
        line: Some(200),
        before: true,
        after: true,
        ..Para::default()
    };
    block.restyle(Style::NoSpacing, &base);
    let bare = Para {
        style: Style::NoSpacing,
        ..Para::default()
    };
    assert_eq!(block.shape.para, bare);
}

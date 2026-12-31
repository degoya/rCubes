use super::{Areas, Border, Edge, GridEvent, Part, To};

type Tested = Areas<char>;

/// `(a|b/c)`: `|` beside each other, `/` above each other, `[ab]` two pages in one area with a
/// capital for the one that shows when it is not the first.
fn drawn(areas: &Tested) -> String {
    fn draw(part: &Part<char>, all: &mut String) {
        match part {
            Part::Area { pages, chosen } => {
                for (at, page) in pages.iter().enumerate() {
                    all.push(if at == *chosen && pages.len() > 1 {
                        page.to_ascii_uppercase()
                    } else {
                        *page
                    });
                }
            }
            Part::Split { stacked, parts, .. } => {
                all.push('(');
                draw(&parts[0], all);
                all.push(if *stacked { '/' } else { '|' });
                draw(&parts[1], all);
                all.push(')');
            }
        }
    }
    let mut all = String::new();
    if let Some(root) = areas.part() {
        draw(root, &mut all);
    }
    all
}

/// Two areas beside each other, the first one with two pages.
fn some() -> Tested {
    let mut areas = Areas::new('a');
    assert!(areas.put('c', &To::Beside('a', Edge::Right)));
    assert!(areas.put('b', &To::Tab('a', 1)));
    assert_eq!(drawn(&areas), "(aB|c)");
    areas
}

#[test]
fn an_area_is_divided_again_and_again() {
    let mut areas = Areas::new('a');
    for (page, beside, edge, seen) in [
        ('b', 'a', Edge::Right, "(a|b)"),
        ('c', 'b', Edge::Bottom, "(a|(b/c))"),
        ('d', 'c', Edge::Left, "(a|(b/(d|c)))"),
        ('e', 'a', Edge::Top, "((e/a)|(b/(d|c)))"),
    ] {
        assert!(areas.put(page, &To::Beside(beside, edge)));
        assert_eq!(drawn(&areas), seen);
        assert_eq!(areas.active(), Some(&page));
    }
    assert!(areas.put('f', &To::Outer(Edge::Bottom)));
    assert_eq!(drawn(&areas), "(((e/a)|(b/(d|c)))/f)");
}

#[test]
fn the_part_beside_gets_the_room_of_an_area_that_goes() {
    let mut areas = some();
    assert!(areas.close(&'a'));
    assert_eq!(drawn(&areas), "(b|c)");
    assert!(areas.close(&'b'));
    assert_eq!((drawn(&areas), areas.active()), ("c".into(), Some(&'c')));
    assert!(!areas.close(&'x'));
    assert!(areas.close(&'c'));
    assert!(areas.is_empty() && areas.active().is_none());
    areas.open('d');
    assert_eq!(drawn(&areas), "d");
}

#[test]
fn after_a_closed_page_the_next_one_shows() {
    let mut areas = Areas::new('a');
    areas.open('b');
    areas.open('c');
    assert_eq!(drawn(&areas), "abC");
    areas.choose(&'b');
    areas.close(&'b');
    assert_eq!((drawn(&areas), areas.active()), ("aC".into(), Some(&'c')));
    areas.close(&'c');
    assert_eq!(drawn(&areas), "a");
}

#[test]
fn a_page_moves_out_of_its_area_and_into_another() {
    let mut areas = some();
    assert!(areas.put('b', &To::Beside('b', Edge::Bottom)));
    assert_eq!(drawn(&areas), "((a/b)|c)");
    assert!(areas.put('b', &To::Tab('c', 0)));
    assert_eq!(drawn(&areas), "(a|Bc)");
    assert!(areas.put('b', &To::Tab('c', 9)));
    assert_eq!(drawn(&areas), "(a|cB)");
    // Within its own area by its own name.
    assert!(areas.put('b', &To::Tab('b', 0)));
    assert_eq!(drawn(&areas), "(a|Bc)");
    assert!(areas.put('a', &To::Outer(Edge::Top)));
    assert_eq!(drawn(&areas), "(a/Bc)");
}

#[test]
fn what_changes_nothing_or_cannot_be_is_refused() {
    let mut areas = some();
    areas.share(&Border::default(), 0.2);
    let before = areas.clone();
    for (page, to) in [
        // It is there already.
        ('c', To::Outer(Edge::Right)),
        ('b', To::Tab('b', 1)),
        ('c', To::Beside('a', Edge::Right)),
        // It is alone in its area.
        ('c', To::Beside('c', Edge::Left)),
        ('c', To::Tab('c', 0)),
        ('c', To::Swap('c')),
        ('a', To::Swap('b')),
        // There is no such page.
        ('a', To::Tab('x', 0)),
        ('a', To::Beside('x', Edge::Left)),
        ('a', To::Swap('x')),
        ('x', To::Swap('a')),
    ] {
        assert!(!areas.put(page, &to), "{page} {to:?}");
        assert_eq!(areas, before, "{page} {to:?}");
    }
    let mut one = Areas::new('a');
    assert!(!one.put('a', &To::Outer(Edge::Left)));
    assert_eq!(drawn(&one), "a");
}

#[test]
fn areas_change_places_with_all_pages() {
    let mut areas = some();
    areas.share(&Border::default(), 0.25);
    assert!(areas.put('c', &To::Swap('a')));
    assert_eq!(drawn(&areas), "(c|aB)");
    // The sizes belong to the places.
    assert!(matches!(areas.part(), Some(Part::Split { share, .. }) if *share == 0.25));
}

#[test]
fn a_border_moves_where_it_is() {
    let mut areas = some();
    areas.put('d', &To::Beside('c', Edge::Bottom));
    let inner = Border(vec![true]);
    assert!(!areas.follow(&GridEvent::Border(inner, 0.75)));
    assert!(areas.follow(&GridEvent::Settled));
    let Some(Part::Split { share, parts, .. }) = areas.part() else {
        panic!("two parts");
    };
    assert_eq!(*share, 0.5);
    assert!(matches!(parts[1], Part::Split { share, .. } if share == 0.75));
    // One that is not there, and no number.
    let before = areas.clone();
    areas.share(&Border(vec![false, true]), 0.1);
    assert_eq!(areas, before);
    areas.share(&Border::default(), f32::NAN);
    assert_eq!(areas, before);
}

#[test]
fn one_area_has_all_of_the_room_until_something_moves() {
    let mut areas = some();
    areas.follow(&GridEvent::Enlarged('b', true));
    assert_eq!(areas.enlarged(), Some(&'b'));
    // Another page of the same area, also when the first one goes.
    areas.choose(&'a');
    areas.close(&'b');
    assert_eq!(areas.enlarged(), Some(&'a'));
    areas.open('d');
    assert_eq!(
        (drawn(&areas), areas.enlarged()),
        ("(aD|c)".into(), Some(&'a'))
    );
    areas.put('d', &To::Beside('c', Edge::Top));
    assert_eq!(areas.enlarged(), None);
    areas.follow(&GridEvent::Enlarged('c', true));
    areas.close(&'c');
    assert_eq!(areas.enlarged(), None);
    areas.follow(&GridEvent::Enlarged('x', true));
    assert_eq!(areas.enlarged(), None);
}

#[test]
fn what_was_stored_is_put_right() {
    let area = |pages: &str, chosen| Part::Area {
        pages: pages.chars().collect(),
        chosen,
    };
    let split = |share, first, second| Part::Split {
        stacked: false,
        share,
        parts: Box::new([first, second]),
    };
    let wrong = split(
        f32::NAN,
        area("aab", 2),
        split(7.0, area("", 0), area("bca", 9)),
    );
    let areas = Areas::of(wrong);
    assert_eq!(drawn(&areas), "(aB|c)");
    assert_eq!(areas.active(), Some(&'b'));
    let stored = areas.part().cloned().expect("a part");
    assert!(matches!(stored, Part::Split { share, .. } if share == 0.5));
    assert_eq!(Areas::of(stored), areas);
    assert!(Areas::of(area("", 3)).is_empty());
}

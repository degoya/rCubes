use crate::calendar::arrange::{Bar, Column, columns, lanes};

fn at(at: usize, wide: usize, of: usize) -> Column {
    Column { at, wide, of }
}

#[test]
fn events_that_overlap_share_the_width() {
    // 9-10 alone; 11-13, 11-12 and 12-13 hang together; 14-15 and 15-16 only touch.
    let events = [
        (540, 600),
        (660, 780),
        (660, 720),
        (720, 780),
        (840, 900),
        (900, 960),
    ];
    let expected = [
        at(0, 1, 1),
        at(0, 1, 2),
        at(1, 1, 2),
        at(1, 1, 2),
        at(0, 1, 1),
        at(0, 1, 1),
    ];
    assert_eq!(columns(&events, 0), expected);
    // The answer does not hang on the order they come in.
    assert_eq!(
        columns(&[(660, 720), (660, 780)], 0),
        [at(1, 1, 2), at(0, 1, 2)]
    );
    assert!(columns(&[], 0).is_empty());
}

#[test]
fn an_event_takes_the_room_nobody_needs() {
    // Three at nine; a fourth at ten only beside the long first one.
    let events = [(540, 720), (540, 600), (540, 600), (600, 660)];
    assert_eq!(columns(&events, 0)[3], at(1, 2, 3));
}

#[test]
fn a_short_event_takes_the_height_it_is_drawn_with() {
    let events = [(540, 540), (550, 600)];
    assert_eq!(columns(&events, 0), [at(0, 1, 1), at(0, 1, 1)]);
    assert_eq!(columns(&events, 24), [at(0, 1, 2), at(1, 1, 2)]);
}

#[test]
fn no_two_events_of_a_column_overlap() {
    // A day full of everything, by a fixed rule.
    let events: Vec<(i32, i32)> = (0..200)
        .map(|n| {
            let start = (n * 37) % 1380;
            (start, start + 15 + (n * 53) % 170)
        })
        .collect();
    let placed = columns(&events, 20);
    for (a, (one, first)) in events.iter().zip(&placed).enumerate() {
        assert!(first.at + first.wide <= first.of);
        for (two, second) in events.iter().zip(&placed).skip(a + 1) {
            let both = one.0 < two.1 && two.0 < one.1;
            let beside = first.at + first.wide <= second.at || second.at + second.wide <= first.at;
            assert!(
                !both || (beside && first.of == second.of),
                "{one:?} {two:?}"
            );
        }
    }
}

#[test]
fn bars_over_days_take_the_first_free_lane() {
    let bar = |event, from, to, lane, before, after| Bar {
        event,
        from,
        to,
        lane,
        before,
        after,
    };
    let events = [(-2, 1), (0, 0), (1, 3), (2, 9), (7, 8), (-3, -1)];
    let expected = [
        bar(0, 0, 1, 0, true, false),
        bar(1, 0, 0, 1, false, false),
        bar(2, 1, 3, 1, false, false),
        bar(3, 2, 6, 0, false, true),
    ];
    assert_eq!(lanes(&events, 7), expected);
}

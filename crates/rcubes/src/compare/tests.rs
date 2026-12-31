use iced_core::keyboard::{self, Modifiers, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::{Color, Event as Input, Font, Point, Theme};
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::{Compared, Ending, Form, Ignore, Kind, Side, Words, compare};
use crate::access;
use crate::focus::Window;
use crate::list::{Arrows, Chosen, Event, Keys};
use crate::look::{self, CompareStyle};

const EXACT: Ignore = Ignore {
    spaces: false,
    case: false,
    endings: false,
};

fn exact(left: &str, right: &str) -> Compared {
    Compared::new(left, right, EXACT)
}

fn kinds(compared: &Compared) -> Vec<Kind> {
    compared.rows().iter().map(|row| row.kind).collect()
}

#[test]
fn lines_keep_their_endings() {
    let compared = exact("a\r\nb\nc\rd", "");
    let line = |at| {
        (
            compared.line(Side::Left, at),
            compared.ending(Side::Left, at),
        )
    };
    let wanted = [
        ("a", Ending::CrLf),
        ("b", Ending::Lf),
        ("c", Ending::Cr),
        ("d", Ending::None),
    ];
    assert_eq!([0, 1, 2, 3].map(line), wanted);
    assert_eq!(compared.count(Side::Left), 4);
    assert_eq!(compared.count(Side::Right), 0);
    assert_eq!(line(4), ("", Ending::None), "there is none");
}

#[test]
fn the_same_has_no_difference() {
    let same = exact("a\nb\n", "a\nb\n");
    assert!(same.is_same());
    assert_eq!((same.differences(), same.next(None)), (0, None));
    assert_eq!(same.unified(3), "");
    assert!(exact("", "").rows().is_empty());
}

#[test]
fn replaced_lines_stand_in_pairs_and_the_rest_is_added() {
    let changed = exact("a\nb\nc\n", "a\nB\nB2\nc\n");
    let wanted = [Kind::Same, Kind::Changed, Kind::Added, Kind::Same];
    assert_eq!(kinds(&changed), wanted);
    let added = changed.rows()[2];
    assert_eq!((added.left, added.right), (None, Some(2)));
    assert_eq!(changed.differences(), 1);
}

#[test]
fn removed_lines_have_nothing_at_the_right() {
    let removed = exact("a\nb\nc\n", "a\nc\n");
    assert_eq!(kinds(&removed), [Kind::Same, Kind::Removed, Kind::Same]);
    assert_eq!(removed.rows()[1].left, Some(1));
}

#[test]
fn what_is_to_be_ignored_is_no_difference() {
    let spaces = Ignore {
        spaces: true,
        ..EXACT
    };
    let case = Ignore {
        case: true,
        ..EXACT
    };
    let endings = Ignore {
        endings: true,
        ..EXACT
    };
    for (left, right, ignore) in [
        ("int  x = 1;\n\tfoo()\n", "int x=1;\nfoo()\n", spaces),
        ("Hello\n", "hELLO\n", case),
        ("a\nb\n", "a\r\nb\r\n", endings),
        ("a\n", "a", endings),
    ] {
        assert!(!exact(left, right).is_same(), "{left:?}");
        assert!(Compared::new(left, right, ignore).is_same(), "{left:?}");
    }
}

#[test]
fn it_goes_from_difference_to_difference() {
    // Same, b and X, same, same, e and Y, Z added.
    let all = exact("a\nb\nc\nd\ne\n", "a\nX\nc\nd\nY\nZ\n");
    assert_eq!(
        [None, Some(1), Some(4)].map(|at| all.next(at)),
        [Some(1), Some(4), None]
    );
    assert_eq!(
        [5, 4, 1].map(|at| all.previous(at)),
        [Some(4), Some(1), None]
    );
    let numbers = [0, 1, 4, 5, 6].map(|at| all.difference_at(at));
    assert_eq!(numbers, [None, Some(0), Some(1), Some(1), None]);
}

#[test]
fn it_is_written_as_diff_does() {
    let left = "1\n2\n3\n4\n5\n6\n7\n8\n9\n";
    let written = exact(left, &left.replace('5', "five")).unified(2);
    assert_eq!(written, "@@ -3,5 +3,5 @@\n 3\n 4\n-5\n+five\n 6\n 7\n");
    assert_eq!(
        exact("a\n", "new\na\n").unified(0),
        "@@ -0,0 +1,1 @@\n+new\n"
    );
    let no_end = "@@ -1,1 +1,1 @@\n-a\n+a\n\\ No newline at end of file\n";
    assert_eq!(exact("a\n", "a").unified(0), no_end);
}

/// Texts from a few lines in any order, so that all sorts of differences come one after the other.
#[test]
fn the_forms_hold_the_same_lines_and_go_back() {
    let mut seed = 7_u32;
    let mut random = |below: u32| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) % below
    };
    for _ in 0..300 {
        let mut text = || -> String {
            let count = random(12);
            (0..count)
                .map(|_| format!("line {}\n", random(5)))
                .collect()
        };
        let beside = exact(&text(), &text());
        let below = beside.clone().form(Form::Below);
        for compared in [&beside, &below] {
            for (side, count) in [Side::Left, Side::Right].map(|side| (side, compared.count(side)))
            {
                let lines = compared.rows().iter().filter_map(|row| match side {
                    Side::Left => row.left,
                    // In one column the same line stands there once, with both numbers.
                    Side::Right => row.right,
                });
                assert!(lines.eq(0..count), "each line once and in order");
            }
        }
        assert_eq!(below.unified(1), beside.unified(1));
        assert_eq!(below.differences(), beside.differences());
        assert_eq!(below.form(Form::Beside).rows(), beside.rows());
    }
}

#[test]
fn only_the_words_that_differ_are_parts() {
    let (left, right) = ("the red gate is open", "the green old gate is open!");
    for form in [Form::Beside, Form::Below] {
        let compared = exact(left, right).form(form);
        let rows = compared.rows();
        let of = |row: &super::Row, side, text: &'static str| {
            let parts = compared.parts(row, side).into_iter();
            parts.map(|part| &text[part]).collect::<Vec<_>>()
        };
        let last = rows.len() - 1;
        assert_eq!(of(&rows[0], Side::Left, left), ["red"]);
        assert_eq!(of(&rows[last], Side::Right, right), ["green old", "!"]);
    }
    let long = "word ".repeat(10_000);
    let compared = exact(&long, &format!("{long}more"));
    assert!(compared.parts(&compared.rows()[0], Side::Right).is_empty());
}

struct App {
    compared: Compared,
    chosen: Chosen<usize>,
}

fn words() -> Words {
    Words {
        changed: "Changed".into(),
        removed: "Removed".into(),
        added: "Added".into(),
    }
}

fn view(app: &App) -> Element<'_, Event<usize>> {
    let all = compare("Versions", &app.compared, &app.chosen, words());
    Window::new(all.on_event(|event| event)).into()
}

fn rig(compared: Compared) -> Rig<App, Event<usize>> {
    let app = App {
        compared,
        chosen: Chosen::default(),
    };
    let update = |app: &mut App, event| {
        let keys = Keys::new(app.compared.rows().len(), |row| row);
        app.chosen.follow(&event, Arrows::Choose, &keys);
        Task::none()
    };
    Rig::new(app, view, update, (600.0, 200.0))
}

fn texts(rig: &mut Rig<App, Event<usize>>) -> Vec<String> {
    rig.texts().into_iter().map(|(text, _)| text).collect()
}

#[test]
fn both_stand_beside_each_other_or_in_one_column() {
    let compared = exact("a\nb\n", "a\nB\nc\n");
    let mut beside = rig(compared.clone());
    assert_eq!(texts(&mut beside), ["a", "a", "b", "B", "", "c"]);
    let mut below = rig(compared.form(Form::Below));
    assert_eq!(texts(&mut below), ["a", "b", "B", "c"]);
}

#[test]
fn an_ending_shows_when_it_is_all_that_differs() {
    let mut rig = rig(exact("a\nb", "a\r\nb\n"));
    assert_eq!(texts(&mut rig), ["a LF", "a CRLF", "b", "b LF"]);
}

#[test]
fn long_lines_and_tabs_are_no_trouble() {
    let mut rig = rig(exact(&format!("\tä{}", "x".repeat(3_000_000)), "\tö"));
    let shown = texts(&mut rig);
    assert!(shown[0].starts_with("    äx") && shown[0].len() < 3000);
}

#[test]
fn a_screen_reader_hears_what_differs() {
    let mut rig = rig(exact("a\nb\nc\n", "a\nB\nc\nd\n"));
    rig.named(Named::Tab);
    let mut heard = Vec::new();
    for _ in 0..4 {
        rig.named(if heard.is_empty() {
            Named::Home
        } else {
            Named::ArrowDown
        });
        let all = rig.result(access::tree()).expect("the list");
        let mut rows = all
            .iter()
            .filter(|node| node.info.role == access::Role::Row);
        let row = rows
            .find(|node| node.focused)
            .expect("a row with the focus");
        heard.push(row.info.label.clone());
    }
    let wanted = ["1 a", "Changed, 2 b, 2 B", "3 c", "Added, 4 d"];
    assert_eq!(heard, wanted);
}

#[test]
fn no_line_is_cut_off_at_its_edge() {
    let more = "same\n".repeat(12);
    let (left, right) = (format!("{more}red\n"), format!("{more}green\nnew\n"));
    let mut rig = rig(exact(&left, &right));
    rig.resize((600.0, 400.0));
    assert_eq!(rig.misfits(&Theme::Light), [""; 0]);
}

#[test]
fn long_lines_go_to_the_side_together() {
    let long = "word ".repeat(40);
    let mut rig = rig(exact(&format!("{long}\nshort\n"), "a\nshort\n"));
    // What is painted right behind the number: with it all lines move.
    let look = |rig: &mut Rig<App, Event<usize>>| rig.picture(&Theme::Light, 1.0).1;
    let mut seen = vec![look(&mut rig)];
    let mut moved = |rig: &mut Rig<App, Event<usize>>, what: &str| {
        let now = look(rig);
        assert!(!seen.contains(&now), "{what} moved nothing");
        seen.push(now);
    };
    let place = Point::new(100.0, 20.0);
    let wheel = |x, y| {
        Input::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x, y },
        })
    };
    rig.point(place);
    rig.send(wheel(-30.0, 2.0));
    moved(&mut rig, "the touchpad");
    let shift = keyboard::Event::ModifiersChanged(Modifiers::SHIFT);
    rig.send(Input::Keyboard(shift));
    if !crate::MAC {
        rig.send(wheel(0.0, -25.0));
        moved(&mut rig, "Shift and the wheel");
    }
    let none = keyboard::Event::ModifiersChanged(Modifiers::empty());
    rig.send(Input::Keyboard(none));
    rig.named(Named::Tab);
    rig.picture(&Theme::Light, 1.0);
    rig.named(Named::ArrowRight);
    moved(&mut rig, "the arrow");
    // The bar at the lower edge.
    rig.hold(Point::new(150.0, 194.0), Button::Left);
    rig.point(Point::new(250.0, 194.0));
    rig.let_go(Button::Left);
    moved(&mut rig, "the bar");
    assert_eq!(rig.misfits(&Theme::Light), [""; 0]);
}

#[test]
fn at_rest_nothing_is_painted() {
    assert_eq!(rig(exact("a\nb\n", "a\nc\n")).restless(), None);
}

#[test]
fn a_program_may_paint_it_its_way() {
    fn view(app: &App) -> Element<'_, Event<usize>> {
        let look = look::Compare::new(|theme, status| CompareStyle {
            ground: (status.kind == Kind::Removed && status.there).then_some(Color::BLACK),
            ..CompareStyle::of(theme, status)
        });
        let look = look.numbers(50.0).text(12, Font::MONOSPACE);
        compare("Versions", &app.compared, &app.chosen, words())
            .look(look)
            .into()
    }
    let app = App {
        compared: exact("a\n", ""),
        chosen: Chosen::default(),
    };
    let mut rig = Rig::new(app, view, |_, _| Task::none(), (600.0, 40.0));
    let (size, dots) = rig.picture(&Theme::Light, 1.0);
    let at = |x: usize| dots[(4 * size.width as usize + x) * 4];
    assert_eq!(at(250), 0, "the ground of the program");
    assert!(at(20) > 200, "the number has none");
}

/// `cargo test --release -p rcubes --features compare compare::tests::measure -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn measure() {
    use std::time::Instant;
    let text = |other: usize| -> String {
        let line = |at: usize| match at % other {
            0 => format!("fn changed_{at}(value: u32) -> u{other} {{ value * {other} }}\n"),
            _ => format!("fn number_{at}(value: u32) -> u32 {{ value + {at} }}\n"),
        };
        (0..100_000).map(line).collect()
    };
    let (left, right) = (text(10), text(7));
    let start = Instant::now();
    let compared = exact(&left, &right);
    println!(
        "compared: {:?}, {} differences",
        start.elapsed(),
        compared.differences()
    );
    let mut rig = rig(compared);
    rig.resize((1200.0, 900.0));
    rig.picture(&Theme::Light, 1.0);
    let place = Point::new(100.0, 100.0);
    rig.send(Input::Mouse(mouse::Event::CursorMoved { position: place }));
    let start = Instant::now();
    for _ in 0..200 {
        rig.wheel(place, -3.0);
    }
    println!("a turn of the wheel: {:?}", start.elapsed() / 200);
}

use super::{Action, Code, Indent, Motion, Place};
use crate::find::Find;

/// A text in which `|` is the caret and `^` the beginning of the selection.
fn code(text: &str) -> Code {
    let mut plain = String::new();
    let (mut anchor, mut caret) = (None, Place::default());
    let mut at = Place::default();
    for one in text.chars() {
        match one {
            '|' => caret = at,
            '^' => anchor = Some(at),
            _ => {
                plain.push(one);
                at = if one == '\n' {
                    Place::new(at.line + 1, 0)
                } else {
                    Place::new(at.line, at.byte + one.len_utf8())
                };
            }
        }
    }
    let mut code = Code::new(&plain);
    code.select(anchor.unwrap_or(caret), caret);
    code
}

/// The same way round.
fn shown(code: &Code) -> String {
    let mut lines: Vec<String> = (0..code.count()).map(|at| code.line(at).into()).collect();
    let mut marks = vec![(code.caret(), '|')];
    if code.selection().is_some() {
        marks.push((code.anchor(), '^'));
        marks.sort();
    }
    for (place, mark) in marks.into_iter().rev() {
        lines[place.line].insert(place.byte, mark);
    }
    lines.join("\n")
}

#[track_caller]
fn check(before: &str, actions: impl IntoIterator<Item = Action>, after: &str) {
    let mut code = code(before);
    let text = code.text();
    let mut edits = 0;
    for action in actions {
        edits += usize::from(code.act(action));
    }
    assert_eq!(shown(&code), after);
    for _ in 0..edits {
        code.act(Action::Undo);
    }
    assert_eq!(code.text(), text, "taken back");
}

fn go(to: Motion) -> Action {
    Action::Go { to, select: false }
}

fn typed(text: &str) -> Vec<Action> {
    text.chars().map(|one| Action::Type(one.into())).collect()
}

#[test]
fn a_text_comes_out_as_it_went_in() {
    for text in ["", "a", "a\n", "a\r\nb\r\n", "a\rb", "\n\n", "ä\n\tö"] {
        assert_eq!(Code::new(text).text(), text);
    }
    assert_eq!(Code::new("a\r\nb\nc").text(), "a\r\nb\r\nc", "all alike");
}

#[test]
fn it_sees_what_lines_go_in_with() {
    for (text, indent) in [
        ("a\n  b", Indent::Spaces(2)),
        ("/*\n * a\n */\n\tb", Indent::Tab),
        ("a\n   \n    b\n        c", Indent::Spaces(4)),
        ("a", Indent::Spaces(4)),
        ("a\n                    b", Indent::Spaces(4)),
    ] {
        assert_eq!(Code::new(text).indent(), indent, "{text:?}");
    }
}

#[test]
fn the_caret_goes_by_letters_and_words() {
    use Motion::{Down, End, First, Home, Last, Left, Right, Up, WordLeft, WordRight};
    check("a|\nb", [go(Right)], "a\n|b");
    check("a\n|b", [go(Left)], "a|\nb");
    check("|e\u{301}x", [go(Right)], "e\u{301}|x");
    check("|foo_bar(baz)", [go(WordRight)], "foo_bar|(baz)");
    check("foo_bar(baz|)", [go(WordLeft)], "foo_bar(|baz)");
    check("let  |x", [go(WordLeft)], "|let  x");
    check("a|\n  b", [go(WordRight)], "a\n|  b");
    check("    a|b", [go(Home)], "    |ab");
    check("    |ab", [go(Home)], "|    ab");
    check("a|b\nc", [go(End)], "ab|\nc");
    check("ab\nc|d", [go(First)], "|ab\ncd");
    check("|ab\ncd", [go(Last)], "ab\ncd|");
    check(
        "abcdef|\nab\nabcdef",
        [go(Down(1)), go(Down(1))],
        "abcdef\nab\nabcdef|",
    );
    check("\tx|\nabcdef", [go(Down(1))], "\tx\nabcde|f");
    check("ab|\ncd", [go(Up(1))], "|ab\ncd");
    check("ab\nc|d", [go(Down(5))], "ab\ncd|");
    check("a^bc|d", [go(Left)], "a|bcd");
    check("a^bc|d", [go(Right)], "abc|d");
}

#[test]
fn moving_with_shift_selects() {
    let select = |to| Action::Go { to, select: true };
    let word = select(Motion::WordRight);
    check("|let x\ny", [word, select(Motion::Down(1))], "^let x\ny|");
    check("a|b\ncd", [Action::All], "^ab\ncd|");
}

#[test]
fn typing_is_undone_by_words() {
    let mut code = code("|");
    for action in typed("let it be") {
        code.act(action);
    }
    let mut steps = Vec::new();
    while code.can_undo() {
        code.act(Action::Undo);
        steps.push(shown(&code));
    }
    assert_eq!(steps, ["let it |", "let |", "|"]);
    while code.can_redo() {
        code.act(Action::Redo);
    }
    assert_eq!(shown(&code), "let it be|");
}

#[test]
fn a_version_belongs_to_a_text() {
    let mut code = code("a|");
    let saved = code.version();
    code.act(go(Motion::Left));
    assert_eq!(code.version(), saved, "only the caret");
    assert!(code.act(Action::Type("b".into())));
    assert_ne!(code.version(), saved);
    assert!(code.act(Action::Undo));
    assert_eq!(code.version(), saved);
    assert!(!code.act(Action::Undo), "nothing is left");
    assert!(
        !code.act(Action::Paste(String::new())),
        "nothing is changed"
    );
    assert!(!code.can_undo());
}

#[test]
fn a_new_line_goes_in_as_the_one_before() {
    check("    a|", [Action::Enter], "    a\n    |");
    check("  | a", [Action::Enter], "  \n  | a");
    check("f() {|", [Action::Enter], "f() {\n    |");
    check("\tf(|)", [Action::Enter], "\tf(\n\t\t|\n\t)");
    check("a^b\nc|d", [Action::Enter], "a\n|d");
}

#[test]
fn a_bracket_that_closes_goes_out() {
    let close = || typed("}");
    check("  if {\n    a\n    |", close(), "  if {\n    a\n  }|");
    check("  if { a\n    b |", close(), "  if { a\n    b }|");
    check("    |", close(), "    }|");
}

#[test]
fn deleting_goes_back_and_on() {
    use Motion::{Left, Right, WordLeft, WordRight};
    check("a\n|b", [Action::Delete(Left)], "a|b");
    check("a|\nb", [Action::Delete(Right)], "a|b");
    check("let foo|", [Action::Delete(WordLeft)], "let |");
    check("|let foo", [Action::Delete(WordRight)], "| foo");
    check("a\n      |b", [Action::Delete(Left)], "a\n|b");
    check(
        "x\n    a\n      |b",
        [Action::Delete(Left)],
        "x\n    a\n    |b",
    );
    check("a^b\nc|d", [Action::Delete(Right)], "a|d");
    check("|a", [Action::Delete(Left)], "|a");
}

#[test]
fn lines_go_in_and_out_together() {
    check("a|b", [Action::Indent], "a   |b");
    check("a^\n\n|b", [Action::Indent], "    a^\n\n|b");
    check("^a\nb|", [Action::Indent], "^    a\n    b|");
    check("^    a\n  b|\nc", [Action::Outdent], "^a\nb|\nc");
    check("      a|", [Action::Outdent], "a|");
    check("\t\ta|", [Action::Outdent], "\ta|");
    check("a|", [Action::Outdent], "a|");
}

#[test]
fn it_knows_the_other_bracket() {
    let other = |text: &str| {
        let code = code(text);
        code.brackets().map(|(_, other)| (other.line, other.byte))
    };
    assert_eq!(other("|(a(b)\nc)"), Some((1, 1)));
    assert_eq!(other("(a(b)\nc)|"), Some((0, 0)));
    assert_eq!(other("(a(b|)\nc)"), Some((0, 2)));
    assert_eq!(other("|(a"), None);
    assert_eq!(other("a|b"), None);
}

#[test]
fn a_word_is_what_stands_together() {
    let word = |text: &str| {
        let mut code = code(text);
        let word = code.word_at(code.caret());
        code.select(word.start, word.end);
        code.selected()
    };
    let found = ["a fo|o_1(b)", "a foo_1|(b)", "a ==| b", "a|  b", "|"].map(word);
    assert_eq!(found, ["foo_1", "foo_1", "==", "a", ""]);
}

#[test]
fn it_finds_on_and_back_and_round_again() {
    let mut code = code("|Bed bed\nbedroom BED");
    let find = Find::new("bed");
    let mut found = |find: &Find, back| {
        assert!(code.find(find, back));
        let place = code.selection().expect("a place").start;
        (place.line, place.byte)
    };
    let on = [false; 5].map(|back| found(&find, back));
    assert_eq!(on, [(0, 0), (0, 4), (1, 0), (1, 8), (0, 0)]);
    let back = [true; 4].map(|back| found(&find, back));
    assert_eq!(back, [(1, 8), (1, 0), (0, 4), (0, 0)]);
    let exact = Find {
        case: true,
        ..find.clone()
    };
    let words = Find {
        words: true,
        ..find
    };
    assert_eq!([false; 2].map(|back| found(&exact, back)), [(0, 4), (1, 0)]);
    assert_eq!([false; 2].map(|back| found(&words, back)), [(1, 8), (0, 0)]);
    assert_eq!(code.places(&words).len(), 3);
    let before = shown(&code);
    for nothing in ["", "bad"] {
        assert!(!code.find(&Find::new(nothing), false));
    }
    assert_eq!(shown(&code), before);
    assert_eq!(Find::new("ÄÖ").places("xäöÄÖ"), [1..5, 5..9]);
}

#[test]
fn it_replaces_one_or_all() {
    let find = Find::new("a");
    let mut code = code("|a b a\na");
    assert!(!code.replace_next(&find, "xy"), "it is only found");
    assert!(code.replace_next(&find, "aa"));
    assert_eq!(shown(&code), "aa b ^a|\na");
    assert_eq!(code.replace_all(&find, "1\n2"), 4);
    assert_eq!(code.text(), "1\n21\n2 b 1\n2\n1\n2");
    assert_eq!(code.caret(), Place::new(5, 1));
    code.act(Action::Undo);
    assert_eq!(shown(&code), "aa b ^a|\na", "all at once");
}

#[test]
fn places_that_there_are_not_do_no_harm() {
    let mut code = code("ä\nb|");
    code.select(Place::new(0, 1), Place::new(9, 9));
    assert_eq!(shown(&code), "^ä\nb|");
    code.go_to(99);
    code.replace(Place::new(7, 7)..Place::new(0, 1), "\r\nx\r");
    assert_eq!(code.text(), "\nx\n");
}

/// Any actions one after the other, then all taken back, and all done again.
#[test]
fn whatever_is_done_can_be_undone() {
    let mut seed = 11_u32;
    let mut random = |below: usize| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) as usize % below
    };
    let ways = [
        Motion::Left,
        Motion::Right,
        Motion::Up(2),
        Motion::Down(1),
        Motion::WordLeft,
        Motion::WordRight,
        Motion::Home,
        Motion::End,
        Motion::First,
        Motion::Last,
    ];
    let texts = [
        "a", " ", "{", "}", "\t", "ü", "e\u{301}", "x\ny", "\r\n", "",
    ];
    for _ in 0..200 {
        let start = "fn a() {\n    b(c, [d]);\n}\n";
        let mut code = Code::new(start);
        for _ in 0..60 {
            let (way, text) = (ways[random(ways.len())], texts[random(texts.len())]);
            let action = match random(14) {
                0..=3 => Action::Go {
                    to: way,
                    select: random(3) == 0,
                },
                4..=6 => Action::Type(text.into()),
                7 => Action::Paste(text.into()),
                8 => Action::Enter,
                9 => Action::Delete(way),
                10 => Action::Indent,
                11 => Action::Outdent,
                12 => Action::Undo,
                _ => Action::Redo,
            };
            code.act(action);
            for place in [code.caret(), code.anchor()] {
                assert_eq!(code.nearest(place), place, "a place that there is");
            }
        }
        while code.can_redo() {
            code.act(Action::Redo);
        }
        let (end, version) = (code.text(), code.version());
        while code.can_undo() {
            code.act(Action::Undo);
        }
        assert_eq!(code.text(), start);
        while code.can_redo() {
            code.act(Action::Redo);
        }
        assert_eq!((code.text(), code.version()), (end, version));
    }
}

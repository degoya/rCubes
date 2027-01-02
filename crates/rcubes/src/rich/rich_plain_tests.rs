//! A text written as plain text: switched to and back whole, and no key, no paste and no command
//! makes a format in it.

use crate::rich::{
    Action, Image, Link, Rich,
    doc::{
        Align, Document, Format, List,
        html_in::{from_html, with_pictures},
    },
    edit::{Change, Editor, Pos, Spot, Switch, TableChange},
};

fn logo() -> Image {
    Image::new(
        "logo@x",
        (30, 20),
        iced_core::image::Handle::from_rgba(1, 1, vec![0; 4]),
    )
}

/// A picture, a table, a list, a link and formats.
fn rich() -> Rich {
    let html = "<div>Hallo <b>Bob</b></div><div><img src=\"cid:logo@x\" alt=\"Logo\"></div>\
         <table border='1'><tr><td>a</td><td>b</td></tr></table>\
         <ul><li>eins</li></ul><div><a href=\"https://example.org/x\">hier</a></div>";
    Rich::new(with_pictures(html, &|_| Some((30, 20))).0).images([logo()])
}

fn text(rich: &Rich) -> String {
    rich.document().to_text()
}

fn has_looks(rich: &Rich) -> bool {
    let blocks = rich.document().blocks();
    let mut runs = blocks.iter().flat_map(|block| block.runs());
    runs.any(|(_, format)| *format != Format::default())
}

#[test]
fn a_switch_and_its_undo_lose_nothing() {
    let mut rich = rich();
    let before = rich.document().clone();
    assert!(rich.set_plain(true) && rich.is_plain() && !has_looks(&rich));
    let now = text(&rich);
    for said in [
        "Hallo Bob",
        "a\tb",
        "- eins",
        "hier <https://example.org/x>",
    ] {
        assert!(now.contains(said), "{said}: {now}");
    }
    assert_eq!(&*rich.editor().way().carried[0], "logo@x");
    rich.act(Action::Undo);
    assert!(!rich.is_plain() && rich.editor().way().carried.is_empty());
    assert_eq!(rich.document(), &before);
    rich.act(Action::Redo);
    assert!(rich.is_plain());
    assert_eq!(text(&rich), now);
}

#[test]
fn back_with_formats_the_words_and_the_carried_names_stay() {
    let mut rich = rich();
    assert!(rich.set_plain(true) && rich.set_plain(false));
    assert!(!rich.is_plain() && rich.editor().way().carried.len() == 1);
    assert!(text(&rich).contains("a    b"));
    rich.act(Action::SelectAll);
    rich.act(Action::Change(Change::Switch(Switch::Bold)));
    assert!(has_looks(&rich));
}

#[test]
fn nothing_makes_a_format() {
    let (mut rich, cut) = Rich::from_plain("eins\n\tzwei");
    assert!(!cut);
    rich.act(Action::SelectAll);
    let before = text(&rich);
    for action in [
        Action::Change(Change::Switch(Switch::Bold)),
        Action::Change(Change::List(List::Bullets)),
        Action::Change(Change::Align(Align::Center)),
        Action::Change(Change::Quote),
        Action::Change(Change::Indent),
        Action::InsertTable {
            rows: 2,
            columns: 2,
        },
        Action::InsertRule,
        Action::Table(TableChange::RowBelow),
        Action::Link(Some(Link {
            text: "x".into(),
            target: "https://example.org".into(),
        })),
        Action::ChooseForLink,
        Action::Painter,
        Action::Paint,
    ] {
        let said = format!("{action:?}");
        assert!(rich.act(action), "{said}");
        assert_eq!(text(&rich), before, "{said}");
        assert!(!rich.is_painting(), "{said}");
    }
    assert!(!rich.editor().can_turn(true), "nothing was done");
    // An address typed or pasted becomes no link, and a tab stays one.
    rich.act(Action::Insert("https://example.org ".into()));
    rich.act(Action::PasteText("www.example.org\tx".into()));
    rich.act(Action::Tab { back: false });
    assert_eq!(text(&rich), "https://example.org www.example.org\tx\t");
    assert!(!has_looks(&rich));
}

#[test]
fn what_is_pasted_gives_its_words_and_its_pictures_are_carried() {
    let copied = {
        let mut from = rich();
        from.act(Action::SelectAll);
        from.copy(false).expect("chosen")
    };
    let (mut rich, _) = Rich::from_plain("");
    rich.act(Action::Paste(copied));
    assert!(text(&rich).contains("a\tb") && !has_looks(&rich));
    assert_eq!(rich.editor().way().carried.len(), 1);
    rich.act(Action::Undo);
    assert!(text(&rich).is_empty() && rich.editor().way().carried.is_empty());
    // A picture alone.
    rich.act(Action::Picture(logo()));
    assert_eq!(rich.editor().way().carried.len(), 1);
    assert!(rich.image("logo@x").is_some());
    rich.act(Action::Undo);
    assert!(rich.editor().way().carried.is_empty());
}

#[test]
fn a_text_that_arrives_bit_by_bit_takes_no_format() {
    let (mut rich, _) = Rich::from_plain("a");
    rich.renew(from_html("<div>a <b>b</b></div>").0);
    assert!(rich.is_plain() && !has_looks(&rich));
    assert_eq!(text(&rich), "a b");
}

#[test]
fn what_is_put_where_it_was_asked_for_leaves_the_caret_with_the_writer() {
    let (mut rich, _) = Rich::from_plain("ab");
    rich.act(Action::Select(Pos::new(0, 1), Pos::new(0, 1)));
    let key = rich.edit(Editor::hold);
    rich.act(Action::Insert("x".into()));
    assert_eq!(
        rich.act_held(key, Action::PasteText("P".into())),
        Some(true)
    );
    assert_eq!(text(&rich), "aPxb");
    assert_eq!(rich.editor().selection().caret, Pos::new(0, 3));
    assert_eq!(rich.act_held(key, Action::PasteText("P".into())), None);
    assert_eq!(text(&rich), "aPxb");
}

#[test]
fn a_change_of_the_program_goes_where_it_was_asked_for() {
    let mut rich = Rich::from_text("ab\nc").0;
    rich.act(Action::Select(Pos::new(0, 1), Pos::new(0, 1)));
    let key = rich.edit(Editor::hold);
    rich.act(Action::Select(Pos::new(1, 1), Pos::new(1, 1)));
    rich.act(Action::Insert("x".into()));
    let piece = Document::from_text("P").0;
    let done = rich.edit_held(key, |editor| {
        let there = editor.selection().caret;
        // Two steps at once.
        (there, editor.paste(&piece) && editor.paste(&piece))
    });
    assert_eq!(done, Some((Pos::new(0, 1), true)));
    assert_eq!(text(&rich), "aPPb\ncx");
    assert_eq!(rich.editor().selection().caret, Pos::new(1, 2));
    assert_eq!(rich.edit_held(key, |_| ()), None, "it is no longer held");
}

#[test]
fn a_prefix_stands_once_before_the_own_words_in_a_quote() {
    let html = "<blockquote><div>alt</div><div>mehr</div></blockquote><div>frei</div>";
    let mut rich = Rich::new(from_html(html).0);
    rich.edit(|editor| editor.set_prefix(Some("[Ada] ".into())));
    let end = Pos::new(0, 3);
    rich.act(Action::Select(end, end));
    for letter in ["x", "y"] {
        rich.act(Action::Insert(letter.into()));
    }
    assert_eq!(rich.document().blocks()[0].text(), "alt[Ada] xy");
    rich.act(Action::Enter);
    for letter in ["z", "y"] {
        rich.act(Action::Insert(letter.into()));
    }
    assert_eq!(rich.document().blocks()[1].text(), "zy", "it goes on");
    rich.act(Action::Enter);
    for letter in ["u", "v"] {
        rich.act(Action::Insert(letter.into()));
    }
    assert_eq!(rich.document().blocks()[2].text(), "uv", "and on");
    // What somebody else wrote below it is still theirs.
    let end = Pos::new(3, 4);
    rich.act(Action::Select(end, end));
    rich.act(Action::Insert("w".into()));
    assert_eq!(rich.document().blocks()[3].text(), "mehr[Ada] w");
    let end = Pos::new(4, 4);
    rich.act(Action::Select(end, end));
    rich.act(Action::Insert("!".into()));
    assert_eq!(rich.document().blocks()[4].text(), "frei!");
    // In plain text a line with `>` is a quoted one, and the prefix has no look.
    let (mut rich, _) = Rich::from_plain("> alt");
    rich.edit(|editor| editor.set_prefix(Some("[Ada] ".into())));
    let end = Pos::new(0, 5);
    rich.act(Action::Select(end, end));
    rich.act(Action::Insert("x".into()));
    rich.act(Action::Enter);
    for letter in [">", " ", "y"] {
        rich.act(Action::Insert(letter.into()));
    }
    assert_eq!(text(&rich), "> alt[Ada] x\n> y");
    assert!(!has_looks(&rich));
}

#[test]
fn a_word_is_replaced_with_a_look_in_one_step() {
    let mut rich = Rich::new(from_html("<div>an @ad heute</div>").0);
    let spot = Spot {
        from: Pos::new(0, 3),
        word: "@ad".into(),
    };
    let look = |link: &str| Format {
        bold: true,
        link: Some(link.into()),
        ..Format::default()
    };
    let good = look("mailto:ada@example.org");
    assert!(rich.edit(|editor| editor.exchange(&spot, "Ada", Some(&good))));
    assert_eq!(text(&rich), "an Ada heute");
    let (at, format) = rich.document().blocks()[0].runs().nth(1).expect("the name");
    assert_eq!((at, format), (3..6, &good));
    assert_eq!(rich.editor().steps(true), 1);
    rich.act(Action::Undo);
    assert_eq!(text(&rich), "an @ad heute");
    // A target nobody may set is none.
    let bad = look("javascript:alert(1)");
    assert!(rich.edit(|editor| editor.exchange(&spot, "Ada", Some(&bad))));
    let blocks = rich.document().blocks();
    assert!(blocks[0].runs().all(|(_, format)| format.link.is_none()));
}

#[test]
fn only_changed_blocks_are_told() {
    let mut rich = Rich::from_text("a\nb\nc").0;
    let places =
        |rich: &mut Rich| -> Vec<usize> { rich.changed().into_iter().map(|(at, _)| at).collect() };
    assert_eq!(places(&mut rich), [0, 1, 2]);
    assert!(places(&mut rich).is_empty());
    let end = Pos::new(1, 1);
    rich.act(Action::Select(end, end));
    assert!(places(&mut rich).is_empty(), "the caret changes nothing");
    rich.act(Action::Insert("x".into()));
    let told = rich.changed();
    assert_eq!(told, [(1, rich.editor().ids()[1])]);
    rich.act(Action::Undo);
    assert_eq!(places(&mut rich), [1]);
}

#[test]
fn a_held_place_goes_along_when_much_changes_at_once() {
    let list = "<ul><li>a</li><li>b</li><li>c</li></ul><table border='1'><tr><td>d</td><td>e</td>\
        </tr></table><div>f</div>";
    let hold = |rich: &mut Rich, from: Pos, to: Pos| {
        rich.act(Action::Select(from, to));
        let key = rich.edit(Editor::hold);
        rich.act(Action::Select(Pos::default(), Pos::default()));
        key
    };
    let at = |block, offset| Pos::new(block, offset);
    let mut rich = Rich::new(from_html(list).0);
    let behind_b = hold(&mut rich, at(1, 1), at(1, 1));
    let f = hold(&mut rich, at(5, 0), at(5, 1));
    assert!(rich.set_plain(true));
    rich.act_held(behind_b, Action::PasteText("B".into()));
    rich.act_held(f, Action::PasteText("F".into()));
    let now = text(&rich);
    assert!(
        now.contains("- bB") && now.ends_with('F') && !now.contains('f'),
        "{now}"
    );
    // Lines above and below it that change in one step.
    let mut rich = Rich::from_text("X\nb c\nX").0;
    let key = hold(&mut rich, at(1, 1), at(1, 1));
    let chosen = hold(&mut rich, at(1, 2), at(1, 3));
    rich.edit(|editor| {
        let doc = Document::from_text("YY\nb c\nYY").0;
        assert!(editor.rewrite(doc, editor.way().clone(), Pos::default()));
    });
    rich.act_held(key, Action::PasteText("!".into()));
    rich.act_held(chosen, Action::PasteText("C".into()));
    assert_eq!(text(&rich), "YY\nb! C\nYY");
}

#[test]
fn what_comes_later_leaves_the_writer_their_next_format() {
    let mut rich = Rich::from_text("a\nb").0;
    let key = rich.edit(Editor::hold);
    rich.act(Action::Select(Pos::new(1, 1), Pos::new(1, 1)));
    rich.act(Action::Change(Change::Switch(Switch::Bold)));
    rich.act_held(key, Action::PasteText("P".into()));
    rich.act(Action::Insert("x".into()));
    let blocks = rich.document().blocks();
    assert_eq!(blocks[1].text(), "bx");
    assert!(blocks[1].format_at(2).bold);
}

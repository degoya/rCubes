use std::time::Instant;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::{Event as Input, Length, Point, touch};
use iced_runtime::Task;
use iced_widget::{Container, column, container, scrollable, space};
use rcubes_test::{Element, Rig};

use super::{Event, Picker, Sign, Signs};
use crate::access::{self, Node, Role};
use crate::float::Popover;
use crate::focus::{Stop, Window};
use crate::input;
use crate::look;

/// Three groups with 10, 3 and 5 signs.
fn letters() -> Picker {
    let sign = |letter: char| {
        let name = format!("Letter {}", letter.to_uppercase());
        Sign::new(letter, name)
    };
    let group = |name: &str, all: std::ops::RangeInclusive<char>| {
        (name.to_owned(), all.map(sign).collect::<Vec<_>>())
    };
    Picker::new([
        group("First", 'a'..='j'),
        group("Second", 'k'..='m'),
        group("Third", 'n'..='r'),
    ])
}

fn found(picker: &Picker) -> String {
    picker.found().collect()
}

fn does(picker: &mut Picker, event: Event) -> Option<String> {
    assert_eq!(picker.update(event), None);
    picker.on().map(str::to_owned)
}

fn on(sign: &str) -> Option<String> {
    Some(sign.to_owned())
}

fn typed(picker: &mut Picker, text: &str) {
    assert_eq!(picker.update(Event::Typed(text.to_owned())), None);
}

#[test]
fn the_search_takes_words_in_any_order_from_name_and_keywords() {
    let flags = vec![
        Sign::new("1", "Flag of Übersee").keywords("banner sea"),
        Sign::new("2", "White flag"),
    ];
    let other = vec![Sign::new("3", "White cloud")];
    let mut picker = Picker::new([("Flags".to_owned(), flags), ("Sky".to_owned(), other)]);
    for (text, wanted) in [
        ("flag", "12"),
        ("FLAG white", "2"),
        ("white", "23"),
        ("übersee banner", "1"),
        ("sky", ""),
        (" ", "123"),
    ] {
        typed(&mut picker, text);
        assert_eq!(found(&picker), wanted, "{text}");
    }
    // Only a group with something in it has a heading.
    typed(&mut picker, "cloud");
    assert_eq!((picker.groups.len(), picker.heading(0)), (1, "Sky"));
    assert_eq!(picker.name(), Some("White cloud"));
    typed(&mut picker, "none of them");
    assert_eq!(picker.on(), None);
    assert_eq!(picker.update(Event::Take), None);
}

#[test]
fn the_arrows_go_through_the_lines_of_all_groups() {
    let mut picker = letters();
    assert_eq!(
        picker.update(Event::Take),
        None,
        "nothing is chosen at first"
    );
    let down = |by| Event::Line { by, columns: 4 };
    // a b c d / e f g h / i j // k l m // n o p q / r
    for (event, wanted) in [
        (Event::Step(1), "a"),
        (Event::Step(-1), "a"),
        (Event::Step(3), "d"),
        (down(1), "h"),
        (down(1), "j"),
        (down(1), "l"),
        (Event::Step(1), "m"),
        (Event::Step(1), "n"),
        (Event::Step(-1), "m"),
        (down(1), "p"),
        (down(1), "r"),
        (down(1), "r"),
        (down(-1), "n"),
        (down(-1), "k"),
        (down(-2), "e"),
        (down(-9), "a"),
        (down(9), "r"),
        (Event::First, "a"),
        (down(-1), "a"),
        (Event::Last, "r"),
    ] {
        assert_eq!(does(&mut picker, event.clone()), on(wanted), "{event:?}");
    }
    assert_eq!(picker.update(Event::Take), on("r"));
    assert_eq!(picker.update(Event::Pick(10)), on("k"));
    assert_eq!(picker.update(Event::Pick(99)), None);
    // Before the first arrow up means the end.
    let mut picker = letters();
    assert_eq!(does(&mut picker, down(-1)), on("r"));
    let mut none = Picker::new([]);
    for event in [down(1), Event::Step(1), Event::First, Event::Last] {
        assert_eq!(does(&mut none, event), None);
    }
}

#[test]
fn those_used_last_stand_first_until_somebody_types() {
    let mut picker = letters().recent("Used last", ["m", "?", "b", "m"]);
    assert_eq!(found(&picker), "mbabcdefghijklmnopqr");
    assert_eq!(
        (picker.heading(0), picker.heading(1)),
        ("Used last", "First")
    );
    assert_eq!(does(&mut picker, Event::Step(2)), on("m"));
    assert_eq!(does(&mut picker, Event::Step(1)), on("b"));
    // The keyboard goes with its sign.
    picker.set_recent("Used last", ["b", "m"]);
    assert_eq!(
        (found(&picker).get(..2), picker.on()),
        (Some("bm"), Some("b"))
    );
    assert_eq!(does(&mut picker, Event::Step(1)), on("m"));
    assert_eq!(does(&mut picker, Event::Step(1)), on("a"));
    picker.set_recent("Used last", ["c", "b", "m"]);
    assert_eq!(does(&mut picker, Event::Step(1)), on("b"));
    typed(&mut picker, "letter");
    assert_eq!(found(&picker), "abcdefghijklmnopqr");
    typed(&mut picker, "");
    assert_eq!(found(&picker).get(..4), Some("cbma"));
}

#[test]
fn a_sign_shows_in_the_way_that_is_chosen() {
    let hands = vec![
        Sign::new("h", "Hand").variants(["1", "2"]),
        Sign::new("x", "Box"),
    ];
    let mut picker = Picker::new([("All".to_owned(), hands)])
        .recent("Used last", ["1"])
        .variant(2);
    assert_eq!(found(&picker), "12x", "what was used stays as it was");
    assert_eq!(picker.update(Event::Pick(1)), on("2"));
    picker.set_variant(3);
    assert_eq!(found(&picker), "1hx", "there is no third one");
    picker.set_variant(0);
    assert_eq!(found(&picker), "1hx");
}

struct App {
    picker: Picker,
    taken: Vec<String>,
    /// It stands in a popover, and whether that is open.
    popover: Option<bool>,
    /// It lies in a page that scrolls.
    scrolls: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Signs(Event),
    Open,
    Close,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Signs(event) => {
            if let Some(sign) = app.picker.update(event) {
                app.taken.push(sign);
                app.popover = app.popover.map(|_| false);
            }
        }
        Message::Open => app.popover = Some(true),
        Message::Close => app.popover = Some(false),
    }
    Task::none()
}

/// Squares of 40 without a gap, six in a line of 252, below headings of 30.
fn look() -> look::Signs {
    let field = look::Field::new(iced_widget::text_input::default)
        .padding(0)
        .line(20.0);
    let list = look::List::new(|_, status| look::RowStyle {
        border: iced_core::Border::default().width(if status.focused && status.cursor {
            3.0
        } else {
            0.0
        }),
        ..look::RowStyle::default()
    });
    look::Signs::new(field, list.heading(30.0))
        .square(40.0, 0.0)
        .sign(16.0, None)
        .height(200.0)
        .spacing(10.0)
}

fn view(app: &App) -> Element<'_, Message> {
    let signs = Signs::new("Letters", "Clear", &app.picker, Message::Signs)
        .empty("Nothing found")
        .look(look());
    let signs = container(signs).width(252);
    if let Some(open) = app.popover {
        let button = input::button("Insert", Some(Message::Open));
        let panel = open.then(|| signs.into());
        return Window::new(Popover::new(button, "Letters", panel, Message::Close)).into();
    }
    if app.scrolls {
        let page = column![space().height(100), signs, space().height(900)];
        return Window::new(scrollable(page).width(Length::Fill)).into();
    }
    let before = Stop::button(space().width(20).height(20), "Before", Some(Message::Close));
    Window::new(column![before, signs]).into()
}

fn rig(picker: Picker, popover: bool) -> Rig<App, Message> {
    let app = App {
        picker,
        taken: Vec::new(),
        popover: popover.then_some(false),
        scrolls: false,
    };
    Rig::new(app, view, update, (300.0, 400.0))
}

fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn focused(rig: &mut Rig<App, Message>) -> Vec<String> {
    let nodes = nodes(rig).into_iter();
    nodes
        .filter(|node| node.focused)
        .map(|node| node.info.label)
        .collect()
}

fn into_field(rig: &mut Rig<App, Message>) {
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(focused(rig), ["Letters"]);
}

/// 100 signs in four groups.
fn many(count: usize) -> Picker {
    let sign = |at: usize| Sign::new(format!("s{at}"), format!("Sign {at}"));
    let group = |of: usize| {
        let all = of * count / 4..(of + 1) * count / 4;
        (format!("Group {of}"), all.map(sign).collect())
    };
    Picker::new((0..4).map(group))
}

fn place(rig: &mut Rig<App, Message>, sign: &str) -> Point {
    let texts = rig.texts();
    let found = texts.iter().find(|(words, _)| words == sign);
    found
        .unwrap_or_else(|| panic!("{sign} in {texts:?}"))
        .1
        .center()
}

#[test]
fn the_field_keeps_the_keyboard_and_the_arrows_lead_through_the_signs() {
    let mut rig = rig(letters(), false);
    into_field(&mut rig);
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowDown);
    // Six in a line: a and g.
    assert_eq!(rig.app.picker.on(), Some("g"));
    assert_eq!(
        focused(&mut rig),
        ["Letter G"],
        "the sign is told, not the field"
    );
    rig.named(Named::End);
    assert_eq!(rig.app.picker.on(), Some("r"));
    rig.named(Named::PageUp);
    // 200 high shows three lines with the two headings between them: g to j, k to m, n to r.
    assert_eq!(rig.app.picker.on(), Some("j"));
    rig.write("k");
    assert_eq!(
        (rig.app.picker.typed(), found(&rig.app.picker)),
        ("k", "k".into())
    );
    rig.named(Named::Enter);
    assert_eq!(rig.app.taken, ["k"]);
    // Home belongs to the text now.
    rig.write(" L");
    rig.named(Named::Home);
    rig.write("e");
    assert_eq!(rig.app.picker.typed(), "ek L");
    // With Shift an arrow marks in the text.
    let before = rig.app.picker.on().map(str::to_owned);
    rig.press(Key::Named(Named::ArrowRight), Modifiers::SHIFT);
    assert_eq!(rig.app.picker.on().map(str::to_owned), before);
    // The first Escape empties the field.
    rig.named(Named::Escape);
    assert_eq!(rig.app.picker.typed(), "");
    assert_eq!(focused(&mut rig), ["Letters"]);
}

#[test]
fn on_the_cross_the_keys_are_for_the_cross() {
    let mut rig = rig(letters(), false);
    into_field(&mut rig);
    rig.write("letter");
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.picker.on(), Some("b"));
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), ["Clear"], "one alone is told");
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.picker.on(), Some("b"));
    rig.named(Named::Enter);
    assert!(rig.app.taken.is_empty(), "{:?}", rig.app.taken);
    assert_eq!(rig.app.picker.typed(), "");
    // From the cross a click on a sign brings the keyboard back into the field.
    rig.app.picker = letters();
    rig.named(Named::Tab);
    rig.app.picker.update(Event::Typed("letter".to_owned()));
    rig.frame();
    while focused(&mut rig) != ["Clear"] {
        rig.named(Named::Tab);
    }
    let at = place(&mut rig, "c");
    rig.click(at);
    rig.named(Named::ArrowRight);
    assert_eq!(
        (&rig.app.taken[..], rig.app.picker.on()),
        (&["c".to_owned()][..], Some("b"))
    );
    assert_eq!(focused(&mut rig), ["Letter B"]);
}

#[test]
fn a_page_leaves_no_sign_out_however_small_the_groups_are() {
    for (each, back) in [(3, false), (3, true), (40, false), (40, true)] {
        let sign = |at: usize| Sign::new(format!("s{at}"), format!("Sign {at}"));
        let group = |of: usize| {
            let all = of * each..(of + 1) * each;
            (format!("Group {of}"), all.map(sign).collect())
        };
        let mut rig = rig(Picker::new((0..120 / each).map(group)), false);
        into_field(&mut rig);
        let (first, key) = if back {
            (Named::End, Named::PageUp)
        } else {
            (Named::Home, Named::PageDown)
        };
        rig.named(first);
        let mut seen = std::collections::BTreeSet::new();
        let mut pages = 0;
        loop {
            let nodes = nodes(&mut rig);
            let list = nodes.iter().find(|node| node.info.role == Role::List);
            let list = list.expect("the signs").bounds;
            let texts = rig.texts().into_iter();
            let whole = texts.filter(|(_, at)| list.contains(at.center()));
            seen.extend(
                whole.filter_map(|(words, _)| words.strip_prefix('s')?.parse::<usize>().ok()),
            );
            let before = rig.app.picker.on().map(str::to_owned);
            rig.named(key);
            if rig.app.picker.on().map(str::to_owned) == before {
                break;
            }
            pages += 1;
        }
        let missed: Vec<_> = (0..120).filter(|at| !seen.contains(at)).collect();
        assert!(missed.is_empty(), "{each} in a group, {back}: {missed:?}");
        // 20 or 40 lines, and three or four of them at once.
        assert!(pages < 21, "{pages}");
    }
}

#[test]
fn a_press_beside_the_signs_leaves_the_keyboard_in_the_field() {
    for popover in [false, true] {
        let mut rig = rig(letters(), popover);
        rig.named(Named::Tab);
        rig.named(if popover { Named::Enter } else { Named::Tab });
        rig.named(Named::ArrowDown);
        let name = place(&mut rig, "Letter A");
        let heading = place(&mut rig, "First");
        for at in [name, heading] {
            rig.click(at);
            assert_eq!(focused(&mut rig), ["Letter A"], "{popover} {at:?}");
        }
        rig.write("k");
        assert_eq!(rig.app.picker.typed(), "k");
        assert!(rig.app.taken.is_empty());
    }
    // Without the keyboard a click there brings it.
    let mut rig = rig(letters(), false);
    rig.app.picker.update(Event::First);
    rig.frame();
    let name = place(&mut rig, "Letter A");
    rig.click(name);
    assert_eq!(focused(&mut rig), ["Letter A"]);
}

#[test]
fn while_the_chosen_sign_is_out_of_sight_the_field_is_told() {
    let mut rig = rig(many(100), false);
    into_field(&mut rig);
    rig.named(Named::ArrowDown);
    assert_eq!(focused(&mut rig), ["Sign 0"]);
    rig.wheel(Point::new(50.0, 150.0), -20.0);
    assert_eq!(focused(&mut rig), ["Letters"]);
    rig.named(Named::ArrowDown);
    assert_eq!(focused(&mut rig), ["Sign 6"]);
}

#[test]
fn enter_that_is_held_takes_one_sign() {
    let mut rig = rig(letters(), false);
    into_field(&mut rig);
    rig.write("k");
    let key = Key::Named(Named::Enter);
    for repeat in [false, true, true] {
        rig.send(Input::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key.clone(),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Enter),
            location: keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat,
        }));
    }
    assert_eq!(rig.app.taken, ["k"]);
}

#[test]
fn keys_elsewhere_do_nothing_to_the_signs() {
    let mut rig = rig(letters(), false);
    rig.named(Named::ArrowDown);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), ["Before"]);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.picker.on(), None);
}

#[test]
fn where_nothing_was_found_the_arrows_are_for_the_text() {
    let mut rig = rig(letters(), false);
    into_field(&mut rig);
    rig.write("zz");
    let nothing = nodes(&mut rig);
    let nothing = nothing.iter().find(|node| node.info.role == Role::Status);
    assert_eq!(nothing.map(|node| &*node.info.label), Some("Nothing found"));
    rig.named(Named::ArrowLeft);
    rig.write("y");
    assert_eq!(rig.app.picker.typed(), "zyz");
    rig.named(Named::Enter);
    assert!(rig.app.taken.is_empty());
}

#[test]
fn it_says_what_each_sign_is() {
    let mut rig = rig(letters(), false);
    rig.app.picker = letters().recent("Used last", ["m"]);
    rig.frame();
    let nodes = nodes(&mut rig);
    let of = |role| -> Vec<&str> {
        let found = nodes.iter().filter(move |node| node.info.role == role);
        found.map(|node| &*node.info.label).collect()
    };
    assert_eq!(of(Role::Heading), ["Used last", "First", "Second"]);
    assert_eq!(of(Role::List), ["Letters"]);
    let rows: Vec<_> = nodes
        .iter()
        .filter(|node| node.info.role == Role::Row)
        .collect();
    assert_eq!(rows[0].info.label, "Letter M");
    assert_eq!(rows[1].info.state.position, Some((2, 19)));
}

#[test]
fn a_click_takes_a_sign_when_the_button_comes_up_and_the_field_keeps_the_keyboard() {
    let mut rig = rig(letters(), false);
    into_field(&mut rig);
    let at = place(&mut rig, "b");
    rig.hold(at, iced_core::mouse::Button::Left);
    assert!(rig.app.taken.is_empty());
    // Let go elsewhere it does nothing.
    let other = place(&mut rig, "c");
    rig.point(other);
    rig.let_go(iced_core::mouse::Button::Left);
    assert!(rig.app.taken.is_empty(), "{:?}", rig.app.taken);
    // Into the corner of the square.
    rig.click(at - iced_core::Vector::new(19.0, 19.0));
    rig.click(at);
    rig.click(at);
    assert_eq!(
        rig.app.taken,
        ["b", "b", "b"],
        "each click of a double one counts"
    );
    assert_eq!(focused(&mut rig), ["Letters"]);
    rig.hold(at, iced_core::mouse::Button::Right);
    rig.let_go(iced_core::mouse::Button::Right);
    assert_eq!(rig.app.taken.len(), 3, "the right button takes nothing");
}

#[test]
fn a_click_brings_the_keyboard_to_the_field_and_a_finger_does_not() {
    let mut rig = rig(letters(), false);
    let position = place(&mut rig, "b");
    let id = touch::Finger(1);
    rig.send(Input::Touch(touch::Event::FingerPressed { id, position }));
    rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(rig.app.taken, ["b"]);
    assert!(focused(&mut rig).is_empty(), "no keyboard on the screen");
    rig.click(position);
    assert_eq!(focused(&mut rig), ["Letters"]);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.picker.on(), Some("a"));
}

/// Without a [`Window`], which would give the keyboard back.
#[test]
fn a_click_on_a_sign_never_takes_the_keyboard_from_the_field() {
    fn view(app: &App) -> Element<'_, Message> {
        let signs = Signs::new("Letters", "Clear", &app.picker, Message::Signs);
        signs.id("field").look(look()).into()
    }
    let mut rig = Rig::new(rig(letters(), false).app, view, update, (252.0, 400.0));
    let field = iced_core::widget::operation::focusable::focus::<()>("field".into());
    let _: Option<()> = rig.result(field);
    let at = place(&mut rig, "b");
    rig.click(at);
    rig.write("k");
    assert_eq!(
        (rig.app.picker.typed(), &rig.app.taken[..]),
        ("k", &["b".to_owned()][..])
    );
}

#[test]
fn a_finger_that_moves_scrolls_and_takes_nothing() {
    let mut rig = rig(many(100), false);
    let from = place(&mut rig, "s7");
    let id = touch::Finger(1);
    rig.send(Input::Touch(touch::Event::FingerPressed {
        id,
        position: from,
    }));
    let position = from - iced_core::Vector::new(0.0, 60.0);
    rig.send(Input::Touch(touch::Event::FingerMoved { id, position }));
    rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
    assert!(rig.app.taken.is_empty());
    let moved = from.y - place(&mut rig, "s7").y;
    assert!((moved - 60.0).abs() < 1.0, "{moved}");
}

#[test]
fn only_what_is_in_sight_is_laid_out_and_the_keyboard_stays_in_sight() {
    let mut rig = rig(many(4_000), false);
    let count = |rig: &mut Rig<App, Message>| {
        let texts = rig.texts().into_iter();
        texts.filter(|(words, _)| words.starts_with('s')).count()
    };
    assert!((24..60).contains(&count(&mut rig)), "{}", count(&mut rig));
    into_field(&mut rig);
    let start = Instant::now();
    for _ in 0..50 {
        rig.named(Named::PageDown);
    }
    eprintln!("50 pages in 4,000 signs: {:?}", start.elapsed());
    let on = rig.app.picker.on().expect("a sign").to_owned();
    let at = place(&mut rig, &on);
    // Below the button of 20, the field of 20 and the gap.
    assert!((50.0..250.0).contains(&at.y), "{on} at {at:?}");
    rig.named(Named::End);
    assert!((50.0..250.0).contains(&place(&mut rig, "s3999").y));
    assert!((12..60).contains(&count(&mut rig)));
    // What is found begins at the top, also when the wheel led away from the same first one.
    rig.write("sign");
    rig.wheel(Point::new(50.0, 150.0), -20.0);
    assert!(rig.texts().iter().all(|(words, _)| words != "s0"));
    rig.write(" 0");
    assert!(place(&mut rig, "s0").y < 110.0);
}

#[test]
fn in_a_popover_it_has_the_keyboard_and_gives_it_back() {
    let mut rig = rig(letters(), true);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), ["Letters"]);
    rig.write("letter q");
    // The first one empties the field, the second one closes.
    rig.named(Named::Escape);
    assert_eq!((rig.app.popover, rig.app.picker.typed()), (Some(true), ""));
    rig.named(Named::Escape);
    assert_eq!(rig.app.popover, Some(false));
    assert_eq!(focused(&mut rig), ["Insert"]);
    rig.named(Named::Enter);
    rig.write("q");
    rig.named(Named::Enter);
    assert_eq!(
        (rig.app.popover, &rig.app.taken[..]),
        (Some(false), &["q".to_owned()][..])
    );
    assert_eq!(focused(&mut rig), ["Insert"]);
    rig.app.popover = Some(true);
    rig.frame();
    let at = place(&mut rig, "q");
    rig.click(at);
    assert_eq!(rig.app.taken.len(), 2);
}

#[test]
fn it_has_its_height_in_a_page_that_scrolls_and_less_in_a_low_window() {
    let mut rig = rig(many(100), false);
    let height = |rig: &mut Rig<App, Message>| {
        let nodes = nodes(rig);
        let list = nodes.iter().find(|node| node.info.role == Role::List);
        list.expect("the signs").bounds.height
    };
    assert_eq!(height(&mut rig), 200.0);
    rig.resize((300.0, 160.0));
    let low = height(&mut rig);
    assert!((60.0..110.0).contains(&low), "{low}");
    rig.app.scrolls = true;
    rig.frame();
    assert_eq!(height(&mut rig), 200.0);
}

#[test]
fn it_rests_and_each_text_can_be_read_in_its_own_look() {
    rcubes_test::load_font(crate::icon::FONT);
    let picker = letters().recent("Used last", ["m"]);
    fn view(picker: &Picker) -> Element<'_, Event> {
        let signs = Signs::new("Letters", "Clear", picker, |event| event);
        let signs = signs.placeholder("Search").empty("Nothing found");
        let signs = Container::new(signs).padding(10);
        Window::new(signs).into()
    }
    let update = |picker: &mut Picker, event| {
        picker.update(event);
        Task::none()
    };
    for colors in crate::theme::Colors::ALL {
        let theme = colors.theme("any");
        let mut rig = Rig::new(picker.clone(), view, update, (260.0, 420.0));
        // A caret blinks, so without it.
        assert_eq!(rig.restless(), None);
        rig.named(Named::Tab);
        rig.named(Named::ArrowDown);
        assert_eq!(rig.misfits(&theme), Vec::<String>::new());
        rig.write("no such sign");
        assert!(
            rig.texts()
                .iter()
                .any(|(words, _)| words == "Nothing found")
        );
        assert_eq!(rig.misfits(&theme), Vec::<String>::new());
    }
}

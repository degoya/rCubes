use iced_core::keyboard::{self, Modifiers, key};
use iced_core::{Event, InputMethod, Vector, input_method, mouse, touch, window};
use iced_widget::text_editor::{Action, Content};
use iced_widget::{column, scrollable, space};

use super::*;
use crate::focus::Area;
use crate::input::area::Scrolled;
use crate::input::{TextArea, text_area};

struct Note {
    content: Content,
    heard: Vec<&'static str>,
    set: fn(TextArea<'_, Said>) -> TextArea<'_, Said>,
    disabled: bool,
    /// The field stands in a page that scrolls, below so much of something else.
    page: Option<f32>,
}

#[derive(Debug, Clone)]
enum Said {
    Act(Action),
    Heard(&'static str),
}

fn note_view(note: &Note) -> Element<'_, Said> {
    let mut area = (note.set)(text_area(Marked::parse("&Note"), &note.content));
    if !note.disabled {
        area = area.on_action(Said::Act);
    }
    let page = column![area, button("Next", Some(Said::Heard("next")))].spacing(20);
    match note.page {
        None => Window::new(page).into(),
        Some(above) => {
            let page = column![space().height(above), page, space().height(600)];
            Window::new(scrollable(page).id("page").width(Length::Fill)).into()
        }
    }
}

fn note_update(note: &mut Note, said: Said) -> Task<Said> {
    match said {
        Said::Act(action) => note.content.perform(action),
        Said::Heard(what) => note.heard.push(what),
    }
    Task::none()
}

type NoteRig = Rig<Note, Said>;

fn noted(note: Note) -> NoteRig {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new(note, note_view, note_update, (300.0, 300.0))
}

fn note(text: &str) -> Note {
    Note {
        content: Content::with_text(text),
        heard: Vec::new(),
        set: |area| area,
        disabled: false,
        page: None,
    }
}

fn numbered(count: usize) -> String {
    let lines: Vec<_> = (1..=count).map(|line| format!("Line {line}")).collect();
    lines.join("\n")
}

fn own(rig: &mut NoteRig) -> Node {
    let mut nodes = nodes(rig).into_iter();
    nodes
        .find(|node| node.info.label == "Note")
        .expect("the field")
}

/// Where the caret or the beginning of what is marked is in the window, as the keyboard of the system
/// hears it.
fn caret(rig: &mut NoteRig) -> Rectangle {
    match rig.input_method() {
        InputMethod::Enabled { cursor, .. } => cursor,
        InputMethod::Disabled => panic!("nobody writes"),
    }
}

fn into_it(rig: &mut NoteRig) {
    rig.named(Named::Tab);
    assert!(own(rig).focused);
}

const SHIFT: Modifiers = Modifiers::SHIFT;
/// What sends and copies: Ctrl, on a Mac Cmd.
const COMMAND: Modifiers = Modifiers::COMMAND;
/// What goes by words and to the ends of the text: Ctrl, on a Mac Option.
pub(super) const JUMP: Modifiers = if crate::MAC {
    Modifiers::ALT
} else {
    Modifiers::CTRL
};

fn finger(id: u64, at: Point, what: fn(touch::Finger, Point) -> touch::Event) -> Event {
    Event::Touch(what(touch::Finger(id), at))
}

fn down(id: touch::Finger, position: Point) -> touch::Event {
    touch::Event::FingerPressed { id, position }
}

fn moved(id: touch::Finger, position: Point) -> touch::Event {
    touch::Event::FingerMoved { id, position }
}

fn up(id: touch::Finger, position: Point) -> touch::Event {
    touch::Event::FingerLifted { id, position }
}

#[test]
fn enter_begins_a_line_and_tab_leaves_the_field() {
    let mut rig = noted(note(""));
    rig.named(Named::Tab);
    rig.write("ab");
    rig.named(Named::Enter);
    rig.write("c");
    assert_eq!(rig.app.content.text(), "ab\nc");
    rig.named(Named::Tab);
    assert!(!own(&mut rig).focused);
    rig.named(Named::Enter);
    assert_eq!(rig.app.heard, ["next"]);
    rig.press(Key::Named(Named::Tab), SHIFT);
    assert!(own(&mut rig).focused);
    assert_eq!(rig.app.content.text(), "ab\nc", "no tab is written");
}

#[test]
fn enter_with_the_command_key_tells_the_program_once() {
    let enter = Key::Named(Named::Enter);
    let mut rig = noted(note("ab"));
    into_it(&mut rig);
    rig.press(enter.clone(), COMMAND);
    assert_eq!(rig.app.content.text(), "ab", "nobody asked for it");
    rig.app.set = |area| area.on_submit(Said::Heard("done"));
    rig.press(enter.clone(), COMMAND);
    assert_eq!(rig.app.heard, ["done"]);
    let physical_key = key::Physical::Unidentified(key::NativeCode::Unidentified);
    rig.send(Event::Keyboard(keyboard::Event::KeyPressed {
        key: enter.clone(),
        modified_key: enter,
        physical_key,
        location: keyboard::Location::Standard,
        modifiers: COMMAND,
        text: None,
        repeat: true,
    }));
    assert_eq!(rig.app.heard, ["done"], "not while it is held");
    assert_eq!(rig.app.content.text(), "ab");
}

#[test]
fn it_says_what_it_is() {
    let mut rig = noted(Note {
        set: |area| area.error(Some("Too long")).help("For the team"),
        ..note("ab\ncd")
    });
    let info = own(&mut rig).info;
    assert_eq!((info.role, info.state.multiline), (Role::Field, true));
    assert_eq!(info.state.value.as_deref(), Some("ab\ncd"));
    assert!(info.state.invalid && !info.state.disabled);
    assert_eq!(info.description.as_deref(), Some("Too long\nFor the team"));
    letter(&mut rig, "n");
    assert!(own(&mut rig).focused, "its letter leads there");
    // Of a long text only the beginning is told, with each look at the view.
    rig.app.content = Content::with_text(&"ä".repeat(20_000));
    let value = own(&mut rig).info.state.value.expect("a value");
    assert!(value.len() < 10_010 && value.ends_with('…'));
}

#[test]
fn a_disabled_one_takes_nothing() {
    let mut rig = noted(Note {
        disabled: true,
        ..note("ab")
    });
    let node = own(&mut rig);
    assert!(node.info.state.disabled);
    rig.click(node.bounds.center());
    rig.named(Named::Tab);
    assert!(!own(&mut rig).focused);
    rig.write("c");
    assert_eq!(rig.app.content.text(), "ab");
    // One that becomes disabled gives the keyboard away, also with a look of its own.
    rig.app.set = |area| area.look(look::Field::new(iced_widget::text_input::default));
    rig.app.disabled = false;
    letter(&mut rig, "n");
    assert!(own(&mut rig).focused);
    rig.app.disabled = true;
    rig.frame();
    assert_eq!(rig.input_method(), InputMethod::Disabled);
}

#[test]
fn it_grows_with_its_text_and_then_scrolls() {
    let mut rig = noted(Note {
        set: |area| area.lines(2..=4),
        ..note("")
    });
    let mut heights = Vec::new();
    for count in 1..=6 {
        rig.app.content = Content::with_text(&numbered(count));
        rig.frame();
        heights.push(own(&mut rig).bounds.height);
    }
    assert_eq!(heights[0], heights[1]);
    assert!(heights[1] < heights[2] && heights[2] < heights[3]);
    assert_eq!((heights[3], heights[4]), (heights[4], heights[5]));
    rig.app.set = |area| area.height(84);
    rig.frame();
    assert_eq!(own(&mut rig).bounds.height, 84.0);
}

#[test]
fn it_fills_what_is_left() {
    let mut rig = noted(Note {
        set: |area| area.height(Length::Fill),
        ..note("ab")
    });
    // Below its label, above the button.
    let node = own(&mut rig);
    assert!(node.bounds.height > 200.0, "{:?}", node.bounds);
    // A click below the only line counts.
    rig.click(Point::new(20.0, node.bounds.y + node.bounds.height - 4.0));
    assert!(own(&mut rig).focused);
    // Without an end there is nothing to fill.
    rig.app.page = Some(0.0);
    rig.frame();
    assert!(own(&mut rig).bounds.height < 100.0);
}

#[test]
fn the_caret_stays_in_sight() {
    let mut rig = noted(note(&numbered(40)));
    into_it(&mut rig);
    let field = own(&mut rig).bounds;
    let inside = |rig: &mut NoteRig| {
        let caret = caret(rig);
        assert!(
            caret.y >= field.y && caret.y + caret.height <= field.y + field.height,
            "{caret:?} in {field:?}"
        );
    };
    for _ in 0..12 {
        rig.named(Named::ArrowDown);
        inside(&mut rig);
    }
    assert_eq!(rig.app.content.cursor().position.line, 12);
    rig.press(Key::Named(Named::End), JUMP);
    inside(&mut rig);
    rig.named(Named::Enter);
    rig.write("x");
    inside(&mut rig);
    rig.named(Named::PageUp);
    let line = rig.app.content.cursor().position.line;
    assert_eq!(line, 40 - 7, "a page is a line less than what is seen");
    inside(&mut rig);
    rig.press(Key::Named(Named::Home), JUMP);
    inside(&mut rig);
    // The wheel leads away from it, and a key brings it back.
    rig.wheel(field.center(), -5.0);
    assert!(caret(&mut rig).y < field.y);
    rig.named(Named::Delete);
    inside(&mut rig);
}

/// How far the text is scrolled.
fn scrolled(rig: &mut NoteRig) -> f32 {
    struct Find(f32);
    impl Operation for Find {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
            visit(self);
        }
        fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn std::any::Any) {
            if let Some(Scrolled(offset)) = state.downcast_ref() {
                self.0 = *offset;
            }
        }
    }
    let mut find = Find(f32::NAN);
    rig.operate(&mut find);
    find.0
}

#[test]
fn what_is_marked_by_keys_stays_in_sight_at_its_moving_end() {
    // Long and empty lines: iced tells only where the beginning of what is marked is.
    let text = format!("\n{}\n\n{}", "word ".repeat(60), numbered(30));
    let mut rig = noted(note(&text));
    into_it(&mut rig);
    let line = 20.8;
    let field = own(&mut rig).bounds;
    let mut last = scrolled(&mut rig);
    for _ in 0..30 {
        rig.press(Key::Named(Named::ArrowDown), SHIFT);
        let now = scrolled(&mut rig);
        assert!(now >= last && now - last <= line + 0.1, "{last} to {now}");
        last = now;
    }
    assert!(last > 200.0, "{last}");
    // What was marked ends where the caret is, as soon as nothing is marked any more.
    let moves = |rig: &mut NoteRig| {
        let before = scrolled(rig);
        rig.named(Named::ArrowRight);
        let caret = caret(rig);
        assert!((scrolled(rig) - before).abs() < 0.1, "it was in sight");
        assert!(caret.y >= field.y && caret.y + caret.height <= field.y + field.height);
    };
    moves(&mut rig);
    for _ in 0..25 {
        rig.press(Key::Named(Named::ArrowUp), SHIFT);
    }
    assert!(scrolled(&mut rig) < last - 100.0);
}

#[test]
fn a_key_deletes_a_word() {
    let mut rig = noted(note("one two three"));
    into_it(&mut rig);
    rig.press(Key::Named(Named::End), JUMP);
    rig.press(Key::Named(Named::Backspace), JUMP);
    assert_eq!(rig.app.content.text(), "one two ");
    rig.press(Key::Named(Named::Home), JUMP);
    rig.press(Key::Named(Named::Delete), JUMP);
    assert_eq!(rig.app.content.text().trim_start(), "two ");
    rig.press(Key::Named(Named::ArrowRight), SHIFT);
    let before = rig.app.content.text().len();
    rig.press(Key::Named(Named::Backspace), JUMP);
    assert_eq!(
        rig.app.content.text().len(),
        before - 1,
        "only what is marked"
    );
}

#[test]
fn what_an_input_method_brings_is_written() {
    let mut rig = noted(note(""));
    into_it(&mut rig);
    let commit = |text: &str| Event::InputMethod(input_method::Event::Commit(text.to_owned()));
    rig.send(Event::InputMethod(input_method::Event::Opened));
    let preedit = input_method::Event::Preedit("に".to_owned(), None);
    rig.send(Event::InputMethod(preedit));
    assert_eq!(rig.app.content.text(), "");
    rig.send(commit("日本"));
    assert_eq!(rig.app.content.text(), "日本");
    rig.named(Named::Tab);
    rig.send(commit("x"));
    assert_eq!(rig.app.content.text(), "日本");
}

#[test]
fn the_wheel_goes_on_to_the_page_where_there_is_nothing_to_scroll() {
    let page = |text: &str| {
        noted(Note {
            page: Some(40.0),
            ..note(text)
        })
    };
    let mut rig = page("short");
    let before = own(&mut rig).bounds;
    rig.wheel(before.center(), -1.0);
    assert!(own(&mut rig).bounds.y < before.y, "the page scrolls");

    let mut rig = page(&numbered(12));
    let field = own(&mut rig).bounds;
    rig.wheel(field.center(), -1.0);
    assert_eq!(own(&mut rig).bounds.y, field.y, "the text scrolls");
    assert!(scrolled(&mut rig) > 0.0);
    rig.now += std::time::Duration::from_secs(3);
    for _ in 0..3 {
        rig.wheel(field.center(), -1.0);
    }
    assert!(own(&mut rig).bounds.y < field.y, "and then the page");
}

#[test]
fn the_page_follows_the_caret_and_stays_where_somebody_scrolls_it() {
    let mut rig = noted(Note {
        set: |area| area.lines(3..=60),
        page: Some(10.0),
        ..note("")
    });
    into_it(&mut rig);
    for _ in 0..25 {
        rig.named(Named::Enter);
        let caret = caret(&mut rig);
        // iced scrolls a page by whole dots.
        assert!(
            caret.y >= 0.0 && caret.y + caret.height < 301.0,
            "{caret:?}"
        );
    }
    let before = own(&mut rig).bounds.y;
    rig.wheel(Point::new(20.0, 150.0), 2.0);
    rig.frame();
    let after = own(&mut rig).bounds.y;
    assert!(after > before + 100.0, "{before} to {after}");
}

#[test]
fn the_thumb_and_the_track_scroll() {
    let mut rig = noted(note(&numbered(100)));
    let field = own(&mut rig).bounds;
    let bar = field.x + field.width - 6.0;
    rig.click(Point::new(bar, field.y + field.height - 8.0));
    let page = scrolled(&mut rig);
    assert!(page > 100.0, "a page on: {page}");
    assert!(!own(&mut rig).focused, "the bar is not the text");
    rig.hold(Point::new(bar, field.y + 22.0), mouse::Button::Left);
    rig.point(Point::new(bar - 200.0, field.y + field.height + 90.0));
    let end = scrolled(&mut rig);
    rig.let_go(mouse::Button::Left);
    rig.point(Point::new(bar, field.y));
    assert_eq!(scrolled(&mut rig), end);
    assert!(end > 1_800.0, "{end}");
}

#[test]
fn the_text_goes_on_while_something_is_marked_beyond_its_edge() {
    let mut rig = noted(note(&numbered(100)));
    let field = own(&mut rig).bounds;
    rig.hold(Point::new(20.0, field.y + 10.0), mouse::Button::Left);
    rig.point(Point::new(60.0, field.y + field.height + 30.0));
    let first = scrolled(&mut rig);
    for _ in 0..10 {
        rig.now += std::time::Duration::from_millis(50);
        rig.frame();
    }
    let then = scrolled(&mut rig);
    assert!(then > first + 200.0, "{first} to {then}");
    rig.let_go(mouse::Button::Left);
    let marked = rig.app.content.selection().expect("something marked");
    assert!(marked.contains("1\nLine 2\n"), "from where it began");
    assert!(marked.lines().count() > 15, "{marked}");
    // Without the caret nothing moves any more.
    rig.named(Named::Escape);
    assert_eq!(rig.restless(), None);
}

#[test]
fn a_text_that_changes_while_something_is_marked_is_no_end() {
    let mut rig = noted(note(&numbered(50)));
    let field = own(&mut rig).bounds;
    rig.hold(Point::new(20.0, field.y + 10.0), mouse::Button::Left);
    rig.point(Point::new(60.0, field.y + 100.0));
    rig.app.content = Content::with_text("a");
    rig.point(Point::new(60.0, field.y + 60.0));
    rig.write("bc");
    rig.press(Key::Named(Named::ArrowDown), SHIFT);
    rig.app.content = Content::with_text("");
    rig.point(Point::new(10.0, field.y + 5.0));
    rig.press(Key::Named(Named::ArrowUp), SHIFT);
    rig.let_go(mouse::Button::Left);
}

#[test]
fn one_finger_taps_and_scrolls() {
    let mut rig = noted(note(&numbered(50)));
    let field = own(&mut rig).bounds;
    let at = Point::new(40.0, field.y + 100.0);
    rig.send(finger(1, at, down));
    rig.send(finger(2, at + Vector::new(0.0, 20.0), down));
    rig.send(finger(2, at + Vector::new(0.0, -80.0), moved));
    assert_eq!(scrolled(&mut rig), 0.0, "a second one changes nothing");
    rig.send(finger(1, at - Vector::new(0.0, 60.0), moved));
    assert_eq!(scrolled(&mut rig), 60.0);
    rig.send(finger(1, at - Vector::new(0.0, 60.0), up));
    assert!(!own(&mut rig).focused, "that was no tap");
    rig.send(finger(3, at, down));
    rig.send(finger(3, at, up));
    assert!(own(&mut rig).focused);
    // 60 are three lines, almost.
    assert_eq!(rig.app.content.cursor().position.line, 7);
    let beside = Point::new(150.0, 295.0);
    rig.send(finger(4, beside, down));
    rig.send(finger(4, beside, up));
    assert!(!own(&mut rig).focused);
}

#[test]
fn a_finger_scrolls_the_page_where_the_text_fits() {
    let mut rig = noted(Note {
        page: Some(40.0),
        ..note("short")
    });
    let field = own(&mut rig).bounds;
    let at = field.center();
    rig.send(finger(1, at, down));
    rig.send(finger(1, at - Vector::new(0.0, 30.0), moved));
    rig.send(finger(1, at - Vector::new(0.0, 30.0), up));
    let now = own(&mut rig);
    assert_eq!(now.bounds.y, field.y - 30.0);
    assert!(!now.focused);
}

#[test]
fn escape_and_another_window_leave_it_alone() {
    let mut rig = noted(note("ab"));
    into_it(&mut rig);
    rig.send(Event::Window(window::Event::Unfocused));
    assert_eq!(rig.input_method(), InputMethod::Disabled);
    rig.send(Event::Window(window::Event::Focused));
    rig.write("c");
    assert_eq!(rig.app.content.text(), "cab");
    rig.named(Named::Escape);
    assert!(!own(&mut rig).focused);
    rig.write("d");
    assert_eq!(rig.app.content.text(), "cab");
}

#[test]
fn a_dialog_gives_the_caret_back() {
    fn view(note: &Note) -> Element<'_, Said> {
        let ask = note.disabled.then(|| {
            let answer = button("Yes", Some(Said::Heard("yes")));
            Element::from(Area::new(answer, "Ask"))
        });
        let area = text_area("Note", &note.content).on_action(Said::Act);
        Window::new(crate::layout::over(area, ask)).into()
    }
    let mut rig: NoteRig = Rig::new(note("abcd"), view, note_update, (300.0, 300.0));
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    rig.app.disabled = true;
    rig.frame();
    assert!(!own(&mut rig).focused);
    rig.app.disabled = false;
    rig.frame();
    rig.write("x");
    assert_eq!(rig.app.content.text(), "axbcd");
}

/// The longest of it holds the fonts, so another test would wait too long for its double click.
#[test]
#[ignore = "a measurement"]
fn a_very_long_text_stays_fluent() {
    use std::time::Instant;
    let mut rig = noted(note(&numbered(10_000)));
    into_it(&mut rig);
    let took = |rig: &mut NoteRig, act: &dyn Fn(&mut NoteRig)| {
        let begin = Instant::now();
        act(rig);
        begin.elapsed().as_millis()
    };
    let times = [
        took(&mut rig, &|rig| rig.write("a")),
        took(&mut rig, &|rig| rig.press(Key::Named(Named::End), JUMP)),
        took(&mut rig, &|rig| rig.write("a")),
        took(&mut rig, &|rig| rig.named(Named::PageUp)),
        took(&mut rig, &|rig| {
            rig.press(Key::Named(Named::ArrowUp), SHIFT)
        }),
        took(&mut rig, &|rig| {
            rig.press(Key::Character("a".into()), COMMAND)
        }),
        took(&mut rig, &|rig| rig.wheel(Point::new(50.0, 80.0), 3.0)),
        took(&mut rig, &|rig| rig.resize((280.0, 300.0))),
        took(&mut rig, &|rig| {
            rig.picture(&Theme::Light, 1.0);
        }),
    ];
    println!("a, end, a, page, shift+up, all, wheel, width, picture: {times:?} ms");
    // Several events and views each. A machine that does much else is slow, too.
    assert!(times.iter().all(|time| *time < 3_000), "{times:?}");
}

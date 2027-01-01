use std::time::Duration;

use iced_core::keyboard::{self, Key, Modifiers, key, key::Named};
use iced_core::mouse::Button;
use iced_core::text::highlighter::Format;
use iced_core::{
    Color, Event as Input, Font, InputMethod, Point, Theme, input_method, touch, window,
};
use iced_runtime::Task;
use iced_widget::{column, text_input};
use rcubes_test::{Element, Rig};

use super::{Action, Code, Place, editor};
use crate::MAC;
use crate::access;
use crate::find::Find;
use crate::focus::{Stop, Window};
use crate::look::{self, CodeStyle};

#[derive(Default)]
struct App {
    code: Code,
    find: Find,
    fixed: bool,
    blanks: bool,
    disabled: bool,
    other: String,
}

#[derive(Debug, Clone)]
enum Message {
    Code(Action),
    Other(String),
}

type Tested = Rig<App, Message>;

/// Colours all that stands behind a quote until the next one, also over lines.
struct Quotes {
    line: usize,
    /// Whether a line begins within quotes.
    open: Vec<bool>,
}

impl iced_core::text::Highlighter for Quotes {
    type Settings = ();
    type Highlight = ();
    type Iterator<'a> = std::vec::IntoIter<(std::ops::Range<usize>, ())>;

    fn new((): &()) -> Self {
        Self {
            line: 0,
            open: vec![false],
        }
    }

    fn update(&mut self, (): &()) {}

    fn change_line(&mut self, line: usize) {
        self.line = line;
        self.open.truncate(line + 1);
    }

    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        let mut begun = self.open[self.line].then_some(0);
        let mut found = Vec::new();
        for (at, _) in line.match_indices('"') {
            match begun.take() {
                Some(from) => found.push((from..at + 1, ())),
                None => begun = Some(at),
            }
        }
        found.extend(begun.map(|from| (from..line.len(), ())));
        self.open.push(begun.is_some());
        self.line += 1;
        found.into_iter()
    }

    fn current_line(&self) -> usize {
        self.line
    }
}

const RED: Color = Color::from_rgb(1.0, 0.0, 0.0);

/// The editor is 400 wide and 204 high, so ten lines fit. A field stands below it.
fn view(app: &App) -> Element<'_, Message> {
    let mut all = editor("Source", &app.code)
        .highlight::<Quotes>((), |(), _| Format {
            color: Some(RED),
            font: None,
        })
        .found(&app.find)
        .blanks(app.blanks)
        .read_only(app.fixed)
        .height(204);
    if !app.disabled {
        all = all.on_action(Message::Code);
    }
    // no-label: the stop has it
    let other = text_input("", &app.other).on_input(Message::Other);
    Window::new(column![all, Stop::field(other, "Other")]).into()
}

fn rig(text: &str) -> Tested {
    let app = App {
        code: Code::new(text),
        ..App::default()
    };
    let update = |app: &mut App, message| {
        match message {
            Message::Code(action) => {
                app.code.act(action);
            }
            Message::Other(text) => app.other = text,
        }
        Task::none()
    };
    let mut rig = Rig::new(app, view, update, (400.0, 250.0));
    rig.named(Named::Tab);
    rig
}

fn many(count: usize) -> String {
    (0..count).map(|at| format!("line {at}\n")).collect()
}

fn command(rig: &mut Tested, letter: &str) {
    let held = if MAC {
        Modifiers::LOGO
    } else {
        Modifiers::CTRL
    };
    rig.press(Key::Character(letter.into()), held);
}

/// Where the lines are scrolled to, and how large all of it is.
fn pane(rig: &mut Tested) -> (f32, f32) {
    struct Look(Option<(f32, f32)>);
    impl iced_core::widget::Operation for Look {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn iced_core::widget::Operation)) {
            visit(self);
        }
        fn scrollable(
            &mut self,
            _: Option<&iced_core::widget::Id>,
            bounds: iced_core::Rectangle,
            content: iced_core::Rectangle,
            _: iced_core::Vector,
            _: &mut dyn iced_core::widget::operation::Scrollable,
        ) {
            self.0 = Some((bounds.x - content.x, bounds.y - content.y));
        }
    }
    let mut look = Look(None);
    rig.operate(&mut look);
    look.0.expect("the lines")
}

/// How many dots have a colour.
fn dots(rig: &mut Tested, color: impl Fn([u8; 3]) -> bool) -> usize {
    let (_, dots) = rig.picture(&Theme::Light, 1.0);
    let all = dots.chunks(4);
    all.filter(|dot| color([dot[0], dot[1], dot[2]])).count()
}

fn is_red([red, green, blue]: [u8; 3]) -> bool {
    red > 200 && green < 120 && blue < 120
}

#[test]
fn it_is_written_in() {
    let mut rig = rig("");
    rig.write("if a {");
    rig.named(Named::Enter);
    rig.write("b");
    rig.named(Named::Enter);
    rig.write("}");
    assert_eq!(rig.app.code.text(), "if a {\n    b\n}");
    rig.named(Named::Backspace);
    command(&mut rig, "z");
    assert_eq!(rig.app.code.text(), "if a {\n    b\n}");
}

#[test]
fn it_copies_cuts_and_pastes() {
    let mut rig = rig("ab\ncd");
    command(&mut rig, "c");
    assert_eq!(rig.copied(), None, "nothing is selected");
    command(&mut rig, "a");
    command(&mut rig, "x");
    assert_eq!(
        (rig.copied(), rig.app.code.text().as_str()),
        (Some("ab\ncd"), "")
    );
    command(&mut rig, "v");
    command(&mut rig, "v");
    assert_eq!(rig.app.code.text(), "ab\ncdab\ncd");
}

#[test]
fn tab_writes_and_leads_out_after_escape() {
    let mut rig = rig("a");
    rig.named(Named::Tab);
    assert_eq!(rig.app.code.text(), "    a");
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    assert_eq!(rig.app.code.text(), "a");
    rig.named(Named::Escape);
    rig.write("b");
    rig.named(Named::Tab);
    assert_eq!(rig.app.code.text(), "b   a", "another key came between");
    rig.named(Named::Escape);
    rig.named(Named::Tab);
    rig.write("x");
    assert_eq!(rig.app.other, "x");
    rig.app.fixed = true;
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    rig.write("y");
    rig.named(Named::Tab);
    rig.write("z");
    assert_eq!(
        (rig.app.code.text().as_str(), rig.app.other.as_str()),
        ("b   a", "xz")
    );
}

#[test]
fn alt_gr_writes() {
    let mut rig = rig("");
    let modifiers = Modifiers::CTRL | Modifiers::ALT;
    rig.send(Input::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Character("q".into()),
        modified_key: Key::Character("@".into()),
        physical_key: key::Physical::Code(key::Code::KeyQ),
        location: keyboard::Location::Standard,
        modifiers,
        text: Some("@".into()),
        repeat: false,
    }));
    assert_eq!(rig.app.code.text(), "@");
}

#[test]
fn the_mouse_selects_letters_words_and_lines() {
    let mut rig = rig("one two\nthree four\nfive");
    let two = rig.app.code.count();
    assert_eq!(two, 3);
    // The numbers have two digits of room, so the text begins behind 40.
    let at = |x: f32, line: f32| Point::new(x, 12.0 + line * 20.0);
    rig.click(at(390.0, 1.0));
    assert_eq!(rig.app.code.caret(), Place::new(1, 10));
    // A computer that has much to do takes its time between two clicks.
    std::thread::sleep(std::time::Duration::from_millis(400));
    rig.click(at(390.0, 1.0));
    assert_eq!(rig.app.code.selected(), "four");
    rig.click(at(390.0, 1.0));
    assert_eq!(rig.app.code.selected(), "three four\n");
    rig.click(at(10.0, 0.0));
    assert_eq!(rig.app.code.selected(), "one two\n", "the number");
    rig.hold(at(390.0, 0.0), Button::Left);
    rig.point(at(390.0, 2.0));
    rig.let_go(Button::Left);
    rig.point(at(390.0, 0.0));
    assert_eq!(rig.app.code.selected(), "\nthree four\nfive");
    rig.click(at(390.0, 9.0));
    assert_eq!(
        rig.app.code.caret(),
        Place::new(2, 4),
        "below the last line"
    );
    rig.send(Input::Keyboard(keyboard::Event::ModifiersChanged(
        Modifiers::SHIFT,
    )));
    rig.click(at(390.0, 1.0));
    assert_eq!(rig.app.code.selected(), "\nfive");
}

#[test]
fn a_right_click_keeps_what_is_selected() {
    let mut rig = rig("one two\nthree");
    command(&mut rig, "a");
    let at = Point::new(390.0, 12.0);
    rig.hold(at, Button::Right);
    assert_eq!(rig.app.code.selected(), "one two\nthree");
    rig.app.code.select(Place::new(1, 0), Place::new(1, 5));
    rig.hold(at, Button::Right);
    assert_eq!(rig.app.code.caret(), Place::new(0, 7));
}

#[test]
fn the_caret_stays_in_sight() {
    let mut rig = rig(&many(1000));
    for _ in 0..12 {
        rig.named(Named::ArrowDown);
    }
    assert_eq!(pane(&mut rig), (0.0, 60.0));
    rig.named(Named::PageDown);
    assert_eq!(rig.app.code.caret().line, 21);
    rig.press(Key::Named(Named::End), Modifiers::CTRL);
    if !MAC {
        assert_eq!(pane(&mut rig), (0.0, 1001.0 * 20.0 - 200.0));
    }
    rig.app.code.go_to(500);
    rig.frame();
    let (_, top) = pane(&mut rig);
    assert!(
        (9_800.0..10_000.0).contains(&top),
        "{top}: with some lines above"
    );
    rig.wheel(Point::new(100.0, 100.0), 100.0);
    rig.frame();
    assert_eq!(
        pane(&mut rig),
        (0.0, top - 6000.0),
        "it follows only a caret that goes"
    );
}

#[test]
fn long_lines_go_to_the_side() {
    let mut rig = rig(&format!("{}\nshort", "word ".repeat(100)));
    rig.named(Named::End);
    assert!(pane(&mut rig).0 > 1000.0);
    rig.named(Named::ArrowDown);
    assert_eq!(pane(&mut rig).0, 0.0);
    assert_eq!(rig.misfits(&Theme::Light), [""; 0]);
}

#[test]
fn a_finger_scrolls_and_taps() {
    let mut rig = rig(&many(100));
    let finger = |y: f32, what: u8| {
        let (id, position) = (touch::Finger(1), Point::new(200.0, y));
        Input::Touch(match what {
            0 => touch::Event::FingerPressed { id, position },
            1 => touch::Event::FingerMoved { id, position },
            _ => touch::Event::FingerLifted { id, position },
        })
    };
    for (y, what) in [(150.0, 0), (100.0, 1), (50.0, 1), (50.0, 2)] {
        rig.send(finger(y, what));
    }
    assert_eq!(pane(&mut rig).1, 100.0);
    assert_eq!(rig.app.code.caret(), Place::default());
    rig.send(finger(12.0, 0));
    rig.send(finger(12.0, 2));
    assert_eq!(rig.app.code.caret(), Place::new(5, 6));
}

#[test]
fn a_selection_beyond_the_edge_goes_on() {
    let mut rig = rig(&many(100));
    rig.hold(Point::new(200.0, 100.0), Button::Left);
    rig.point(Point::new(200.0, 300.0));
    let before = rig.app.code.caret();
    for _ in 0..20 {
        rig.now += Duration::from_millis(50);
        rig.frame();
    }
    assert!(rig.app.code.caret().line > before.line + 20);
    rig.let_go(Button::Left);
}

#[test]
fn colours_go_over_lines_and_come_anew() {
    let mut rig = rig("a \"b\nc\" d");
    let both = dots(&mut rig, is_red);
    assert!(both > 0);
    rig.write("\"");
    assert_eq!(rig.app.code.text(), "\"a \"b\nc\" d");
    let other = dots(&mut rig, is_red);
    assert!(other > 0 && other != both);
    command(&mut rig, "z");
    assert_eq!(dots(&mut rig, is_red), both);
    rig.app.code = Code::new("nothing");
    rig.frame();
    assert_eq!(dots(&mut rig, is_red), 0, "another text");
}

#[test]
fn what_is_found_is_marked() {
    let mut rig = rig("bed bed");
    let before = rig.picture(&Theme::Light, 1.0).1;
    rig.app.find = Find::new("bed");
    rig.frame();
    let found = rig.picture(&Theme::Light, 1.0).1;
    assert_ne!(found, before);
    assert!(rig.app.code.find(&rig.app.find, false));
    rig.frame();
    assert_ne!(
        rig.picture(&Theme::Light, 1.0).1,
        found,
        "and one is selected"
    );
}

#[test]
fn tabs_and_signs_for_blanks_do_not_move_a_click() {
    let mut rig = rig("\tab  c");
    for blanks in [false, true] {
        rig.app.blanks = blanks;
        rig.frame();
        for (byte, _) in "\tab  c".char_indices() {
            let place = Place::new(0, byte);
            rig.app.code.select(place, place);
            rig.frame();
            let InputMethod::Enabled { cursor, .. } = rig.input_method() else {
                panic!("it is written in");
            };
            rig.app.code.go_to(0);
            // Each click at another place, so none is a double one.
            rig.now += Duration::from_secs(1);
            rig.click(Point::new(cursor.x + 0.5, cursor.y + 10.0));
            assert_eq!(rig.app.code.caret(), place, "{blanks}");
            rig.click(Point::new(390.0, 100.0));
        }
    }
}

#[test]
fn an_input_method_writes_whole_words() {
    let mut rig = rig("");
    let told = |event| Input::InputMethod(event);
    rig.send(told(input_method::Event::Opened));
    rig.send(told(input_method::Event::Preedit("ni".into(), None)));
    let InputMethod::Enabled { preedit, .. } = rig.input_method() else {
        panic!("it is written in");
    };
    assert_eq!(preedit.expect("what is typed").content, "ni");
    rig.send(told(input_method::Event::Preedit(String::new(), None)));
    rig.send(told(input_method::Event::Commit("你好".into())));
    assert_eq!(rig.app.code.text(), "你好");
    rig.app.fixed = true;
    rig.frame();
    assert!(!rig.input_method().is_enabled());
}

#[test]
fn a_screen_reader_gets_the_text() {
    let mut rig = rig("one\ntwo");
    let all = rig.result(access::tree()).expect("the tree");
    let own = all.iter().find(|node| node.info.label == "Source");
    let state = &own.expect("the editor").info.state;
    assert_eq!(state.value.as_deref(), Some("one\ntwo"));
    assert!(state.multiline && !state.disabled);
}

#[test]
fn a_disabled_one_does_nothing() {
    let mut rig = rig("one");
    rig.app.disabled = true;
    rig.frame();
    rig.click(Point::new(200.0, 12.0));
    rig.write("x");
    assert_eq!(rig.app.code.text(), "one");
    assert_eq!(rig.restless(), None);
}

/// Only the caret blinks, and not while the keyboard is elsewhere.
#[test]
fn at_rest_nothing_is_painted() {
    let mut rig = rig("one");
    rig.send(Input::Window(window::Event::Unfocused));
    assert_eq!(rig.restless(), None);
}

#[test]
fn a_program_may_paint_it_its_way() {
    fn view(app: &App) -> Element<'_, Message> {
        let look = look::Code::new(|theme, status| CodeStyle {
            ground: RED,
            ..CodeStyle::of(theme, status)
        });
        let look = look.line(30.0).text(15, Font::MONOSPACE);
        let all = editor("Source", &app.code).look(look).numbers(false);
        all.on_action(Message::Code).into()
    }
    let app = App {
        code: Code::new(&many(10)),
        ..App::default()
    };
    let mut rig = Rig::new(app, view, |_, _| Task::none(), (400.0, 94.0));
    assert!(dots(&mut rig, is_red) > 20_000);
    assert_eq!(rig.misfits(&Theme::Light), [""; 0]);
}

/// `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release -p rcubes --features code
/// code::widget_tests::measure -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn measure() {
    use std::time::Instant;
    let line = |at: usize| format!("fn number_{at}(value: u32) -> u32 {{ value + {at} }}\n");
    let text: String = (0..100_000).map(line).collect();
    let mut rig = rig(&text);
    let time = |rig: &mut Tested, what: &str, count: u32, act: &dyn Fn(&mut Tested)| {
        let start = Instant::now();
        for _ in 0..count {
            act(rig);
        }
        println!("{what}: {:?}", start.elapsed() / count);
    };
    time(&mut rig, "a letter at the beginning", 50, &|rig| {
        rig.write("a")
    });
    time(&mut rig, "a new line", 50, &|rig| rig.named(Named::Enter));
    time(&mut rig, "the wheel", 100, &|rig| {
        rig.wheel(Point::new(99.0, 99.0), -3.0)
    });
    rig.app
        .code
        .act(Action::Select(Place::new(99_999, 0), Place::new(99_999, 0)));
    time(&mut rig, "to the end", 1, &|rig| {
        rig.frame();
    });
    time(&mut rig, "a letter at the end", 50, &|rig| rig.write("a"));
    let find = Find::new("number_99999");
    time(&mut rig, "all places", 5, &|rig| {
        assert_eq!(rig.app.code.places(&Find::new("NUMBER_99999")).len(), 1);
    });
    assert!(rig.app.code.find(&find, true));
}

#[test]
fn the_keypad_writes_where_the_caret_is() {
    let mut rig = rig("one\ntwo");
    rig.click(Point::new(42.0, 12.0));
    for (named, written) in [
        (Named::ArrowDown, "2"),
        (Named::Delete, ","),
        (Named::End, "1"),
    ] {
        for event in crate::focus::keypad::num_lock(named, written) {
            rig.send(event);
        }
    }
    assert_eq!(rig.app.code.text(), "o2,1ne\ntwo");
}

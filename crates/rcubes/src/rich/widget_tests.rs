use iced_core::keyboard::key::{Named, NativeCode, Physical};
use iced_core::keyboard::{self, Key, Modifiers};
use iced_core::mouse::Button;
use iced_core::{InputMethod, Point, Rectangle, Size, Theme, image::Handle, input_method};
use iced_runtime::Task;
use iced_widget::{column, text_input};
use rcubes_test::{Element, Rig};

use super::{Action, Event, Image, Rich, editor};
use crate::MAC;
use crate::focus::{Stop, Window};
use crate::rich::doc::{Kind, List, html_in::with_pictures};
use crate::rich::edit::{Pos, Selection};

#[derive(Default)]
struct App {
    rich: Rich,
    fixed: bool,
    disabled: bool,
    zoom: u16,
    asked: Vec<Event>,
    other: String,
    /// The program leads the keyboard.
    leads: bool,
    waves: Vec<(usize, std::ops::Range<usize>)>,
}

#[derive(Debug, Clone)]
enum Message {
    Rich(Event),
    Other(String),
}

type Tested = Rig<App, Message>;

/// The editor is 400 wide and 200 high. A field stands below it.
fn view(app: &App) -> Element<'_, Message> {
    let mut all = editor("Letter", &app.rich)
        .placeholder("Write here")
        .read_only(app.fixed)
        .hint(|link| vec![(format!("Goes to {}", link.target), true)])
        .zoom(app.zoom)
        .height(200);
    if app.leads {
        let look = crate::look::Rich::new(crate::look::RichStyle::of);
        all = all.look(look.focus(crate::look::Focus::Program));
    }
    if !app.waves.is_empty() {
        all = all.waves(|at| {
            let here = app.waves.iter().filter(|(block, _)| *block == at);
            here.map(|(_, bytes)| bytes.clone()).collect()
        });
    }
    if !app.disabled {
        all = all.on_event(Message::Rich);
    }
    // no-label: the stop has it
    let other = text_input("", &app.other).on_input(Message::Other);
    Window::new(column![all, Stop::field(other, "Other")]).into()
}

fn rig_of(rich: Rich) -> Tested {
    let app = App {
        rich,
        zoom: 100,
        ..App::default()
    };
    let update = |app: &mut App, message| {
        match message {
            Message::Rich(Event::Act(action)) => _ = app.rich.act(action),
            Message::Rich(event) => app.asked.push(event),
            Message::Other(text) => app.other = text,
        }
        Task::none()
    };
    let mut rig = Rig::new(app, view, update, (400.0, 250.0));
    rig.named(Named::Tab);
    // The colours, and with them the lines, are known after the first picture.
    rig.picture(&Theme::Light, 1.0);
    rig
}

fn read(html: &str) -> Rich {
    Rich::new(with_pictures(html, &|_| Some((60, 40))).0)
}

fn rig(html: &str) -> Tested {
    rig_of(read(html))
}

fn html(rig: &Tested) -> String {
    rig.app.rich.document().to_html()
}

fn text(rig: &Tested) -> String {
    rig.app.rich.document().to_text()
}

fn command(rig: &mut Tested, letter: &str) {
    let held = if MAC {
        Modifiers::LOGO
    } else {
        Modifiers::CTRL
    };
    rig.press(Key::Character(letter.into()), held);
}

/// Where the letter `offset` of the block `block` is in the window.
fn spot(rig: &Tested, block: usize, offset: usize) -> Point {
    let view = rig.app.rich.view();
    let caret = view.caret(crate::rich::edit::Pos::new(block, offset));
    Point::new(12.0 + caret.x + 1.0, 12.0 + caret.center_y() - view.scroll)
}

/// How many dots have a colour.
fn dots(rig: &mut Tested, color: impl Fn([u8; 3]) -> bool) -> usize {
    let (_, dots) = rig.picture(&Theme::Light, 1.0);
    let all = dots.chunks(4);
    all.filter(|dot| color([dot[0], dot[1], dot[2]])).count()
}

fn is_red([red, green, blue]: [u8; 3]) -> bool {
    red > 180 && green < 90 && blue < 90
}

#[test]
fn it_is_written_in_with_formats() {
    let mut rig = rig("");
    rig.write("a ");
    command(&mut rig, "b");
    rig.write("bold");
    command(&mut rig, "b");
    rig.named(Named::Enter);
    rig.write("c");
    assert_eq!(html(&rig), "<div>a <b>bold</b></div><div>c</div>");
    command(&mut rig, "z");
    command(&mut rig, "z");
    command(&mut rig, "z");
    assert_eq!(text(&rig), "a ");
}

#[test]
fn it_copies_cuts_and_pastes_with_the_formats() {
    let mut rig = rig("<div>a <b>b</b></div>");
    command(&mut rig, "c");
    assert_eq!(rig.copied(), None, "nothing is selected");
    command(&mut rig, "a");
    command(&mut rig, "x");
    assert_eq!((rig.copied(), text(&rig).as_str()), (Some("a b"), ""));
    command(&mut rig, "v");
    assert_eq!(html(&rig), "<div>a <b>b</b></div>");
}

#[test]
fn the_pointer_chooses_letters_words_and_paragraphs() {
    use std::time::{Duration, Instant};
    let words = |rig: &Tested| {
        let chosen = rig.app.rich.editor().chosen();
        chosen.map(|words| words.to_text())
    };
    let mut tries = 0;
    let mut rig = loop {
        let mut rig = rig("<div>one two three</div><div>four</div>");
        let two = spot(&rig, 0, 5);
        rig.click(two);
        let caret = rig.app.rich.editor().selection();
        assert!(caret.is_empty());
        assert_eq!((caret.caret.block, caret.caret.offset), (0, 5));
        // Clicks belong together within 300 ms of the real clock. A busy computer may need longer.
        let started = Instant::now();
        rig.click(two);
        let second = words(&rig);
        rig.click(two);
        let third = words(&rig);
        if started.elapsed() > Duration::from_millis(100) && tries < 20 {
            tries += 1;
            continue;
        }
        assert_eq!(second.as_deref(), Some("two"));
        assert_eq!(third.as_deref(), Some("one two three"));
        break rig;
    };
    let (from, to) = (spot(&rig, 0, 8), spot(&rig, 1, 2));
    rig.hold(from, Button::Left);
    rig.point(to);
    rig.let_go(Button::Left);
    command(&mut rig, "c");
    assert_eq!(rig.copied(), Some("three\nfo"));
}

#[test]
fn escape_and_tab_lead_out_of_it() {
    let mut rig = rig("");
    rig.named(Named::Tab);
    rig.write("x");
    assert_eq!(text(&rig), "    x");
    rig.named(Named::Escape);
    rig.named(Named::Tab);
    rig.write("y");
    assert_eq!((text(&rig).as_str(), &*rig.app.other), ("    x", "y"));
}

#[test]
fn one_that_is_read_only_can_be_read_and_copied() {
    let mut rig = rig("<div>one two</div>");
    rig.app.fixed = true;
    rig.write("x");
    command(&mut rig, "b");
    command(&mut rig, "v");
    rig.named(Named::Backspace);
    assert_eq!(html(&rig), "<div>one two</div>");
    command(&mut rig, "a");
    command(&mut rig, "c");
    assert_eq!(rig.copied(), Some("one two"));
    rig.named(Named::Tab);
    rig.write("y");
    assert_eq!(rig.app.other, "y");
}

#[test]
fn a_disabled_one_takes_nothing() {
    let mut rig = rig("<div>one</div>");
    rig.app.disabled = true;
    rig.click(Point::new(50.0, 30.0));
    rig.write("x");
    assert_eq!(text(&rig), "one");
}

#[test]
fn what_only_the_program_can_do_is_asked_of_it() {
    let mut rig = rig("<div><a href='https://example.test/'>here</a> and there</div>");
    let link = spot(&rig, 0, 1);
    rig.click(link);
    command(&mut rig, "k");
    command(&mut rig, "f");
    rig.press(Key::Named(Named::Enter), Modifiers::ALT);
    let follow = Event::Follow(super::Link {
        text: "here".into(),
        target: "https://example.test/".into(),
    });
    assert_eq!(rig.app.asked, [Event::Link, Event::Find, follow]);
    rig.app.asked.clear();
    let there = spot(&rig, 0, 10);
    rig.point(there);
    rig.send(iced_core::Event::Mouse(
        iced_core::mouse::Event::ButtonPressed(Button::Right),
    ));
    assert_eq!(rig.app.asked, [Event::Menu(there)]);
    assert_eq!(rig.app.rich.editor().selection().caret.offset, 10);
}

#[test]
fn the_wheel_scrolls_and_typing_comes_back_to_the_caret() {
    let many: String = (0..80).map(|at| format!("<div>line {at}</div>")).collect();
    let mut rig = rig(&many);
    let scroll = |rig: &Tested| rig.app.rich.view().scroll;
    assert!(scroll(&rig).abs() < 0.1);
    rig.wheel(Point::new(100.0, 100.0), -5.0);
    assert!((scroll(&rig) - 300.0).abs() < 1.0, "{}", scroll(&rig));
    rig.write("x");
    assert!(scroll(&rig).abs() < 0.1, "the caret is in the first line");
    // The menu key and the end of the text.
    let end = if MAC { Named::ArrowDown } else { Named::End };
    let held = if MAC {
        Modifiers::LOGO
    } else {
        Modifiers::CTRL
    };
    rig.press(Key::Named(end), held);
    assert!(scroll(&rig) > 1000.0);
}

#[test]
fn colours_and_pictures_are_seen() {
    let mut rig = rig("<div><span style='color:#ff0000'><b>MMMMMMMM</b></span></div>");
    assert!(dots(&mut rig, is_red) > 100);
    let handle = Handle::from_rgba(2, 2, [255, 0, 0, 255].repeat(4));
    let image = Image::new("a@b", (60, 40), handle);
    let mut rig = rig_of(read("<img src='cid:a@b' alt='Logo'>").images([image]));
    assert_eq!(dots(&mut rig, is_red), 0, "a frame with its words");
    let place = spot(&rig, 0, 0) + iced_core::Vector::new(20.0, 0.0);
    rig.click(place);
    rig.named(Named::Backspace);
    assert_eq!(text(&rig), "");
}

#[test]
fn a_link_says_where_it_goes_while_the_pointer_is_on_it() {
    let mut rig = rig("<div><a href='https://example.test/'>here</a> and there</div>");
    let (link, beside) = (spot(&rig, 0, 1), spot(&rig, 0, 10));
    // The caret is not in it.
    rig.named(Named::End);
    rig.point(beside);
    let without = dots(&mut rig, is_red);
    rig.point(link);
    assert!(dots(&mut rig, is_red) > without);
}

/// Whether the hint is there. The pointer is nowhere near.
fn hints(rig: &mut Tested) -> bool {
    dots(rig, is_red) > 0
}

const LINKED: &str = "<div>so <a href='https://example.test/'>here</a> and there</div>";

#[test]
fn a_link_says_where_it_goes_while_the_caret_is_in_it() {
    for fixed in [false, true] {
        let mut rig = rig(LINKED);
        rig.app.fixed = fixed;
        rig.frame();
        assert!(!hints(&mut rig), "the caret is before it");
        // From its first edge to its last one: there Alt+Enter opens it.
        for at in 1..=9 {
            rig.named(Named::ArrowRight);
            assert_eq!(hints(&mut rig), (3..=7).contains(&at), "{at}");
        }
        rig.named(Named::ArrowLeft);
        rig.named(Named::ArrowLeft);
        assert!(hints(&mut rig));
        // Not without the keyboard.
        rig.send(iced_core::Event::Window(
            iced_core::window::Event::Unfocused,
        ));
        assert!(!hints(&mut rig));
        rig.send(iced_core::Event::Window(iced_core::window::Event::Focused));
        assert!(hints(&mut rig));
        rig.click(Point::new(20.0, 230.0));
        assert!(!hints(&mut rig), "the field below has it");
        // Whoever comes back with the keyboard is in it again.
        rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
        assert!(hints(&mut rig));
    }
}

#[test]
fn the_hint_of_a_link_gives_way_to_who_writes_and_to_escape() {
    let mut rig = rig(LINKED);
    let into = |rig: &mut Tested| {
        rig.named(Named::ArrowLeft);
        rig.named(Named::ArrowRight);
        assert!(hints(rig));
    };
    let at = Pos::new(0, 5);
    rig.app.rich.act(Action::Select(at, at));
    into(&mut rig);
    rig.write("x");
    assert!(text(&rig).starts_with("so hexre"), "{}", text(&rig));
    assert!(!hints(&mut rig), "a letter");
    into(&mut rig);
    rig.named(Named::Backspace);
    assert!(!hints(&mut rig), "a letter less");
    into(&mut rig);
    rig.copy("y");
    command(&mut rig, "v");
    assert!(!hints(&mut rig), "pasted");
    into(&mut rig);
    let writes = input_method::Event::Preedit("z".into(), None);
    rig.send(iced_core::Event::InputMethod(writes));
    assert!(!hints(&mut rig), "the keyboard of the system");
    rig.send(iced_core::Event::InputMethod(input_method::Event::Closed));
    into(&mut rig);
    rig.named(Named::Escape);
    assert!(!hints(&mut rig), "Escape");
    // That does what it did before, too.
    rig.named(Named::Tab);
    rig.write("o");
    assert_eq!(rig.app.other, "o");
}

#[test]
fn a_hint_at_the_caret_is_gone_with_escape_also_where_nobody_writes() {
    let mut rig = rig(LINKED);
    rig.app.fixed = true;
    for _ in 0..4 {
        rig.named(Named::ArrowRight);
    }
    assert!(hints(&mut rig));
    rig.named(Named::Escape);
    assert!(!hints(&mut rig));
}

#[test]
fn a_hint_at_the_caret_does_not_stand_there_without_its_link() {
    let lines = "<div>more</div>".repeat(30);
    let mut rig = rig(&format!("{lines}{LINKED}{lines}"));
    let at = Pos::new(30, 4);
    rig.app.rich.act(Action::Select(at, at));
    rig.named(Named::ArrowRight);
    assert!(hints(&mut rig));
    // Just below the edge, where the hint would still have room above it.
    let line = rig.app.rich.view().caret(at);
    rig.app.rich.scroll_to(line.y - 195.0);
    assert!(!hints(&mut rig), "it is scrolled away");
    rig.app.rich.scroll_to(line.y - 100.0);
    assert!(hints(&mut rig));
}

#[test]
fn a_click_hits_the_same_letter_at_every_zoom() {
    let mut rig = rig("<div>one two three</div>");
    rig.app.zoom = 200;
    rig.picture(&Theme::Light, 1.0);
    let caret = rig.app.rich.view().caret(crate::rich::edit::Pos::new(0, 5));
    let at = Point::new(12.0 + caret.x * 2.0 + 1.0, 12.0 + caret.center_y() * 2.0);
    rig.click(at);
    assert_eq!(rig.app.rich.editor().selection().caret.offset, 5);
}

#[test]
fn all_of_it_has_room() {
    let mut rig = rig("<div>one</div><table border=1><tr><td>a<td>b</table><ul><li>x</ul>");
    assert!(rig.misfits(&Theme::Light).is_empty());
}

#[test]
fn a_tool_shows_the_format_at_the_caret() {
    let words = |word: &str| super::Words {
        undo: "Undo".into(),
        redo: "Redo".into(),
        painter: "Copy format".into(),
        bold: word.into(),
        italic: "Italic".into(),
        underline: "Underline".into(),
        strike: "Strikethrough".into(),
        superscript: "Superscript".into(),
        subscript: "Subscript".into(),
        clear: "Clear formats".into(),
        bullets: "Bullets".into(),
        numbers: "Numbers".into(),
        quote: "Quote".into(),
        outdent: "Indent less".into(),
        indent: "Indent more".into(),
        left: "Left".into(),
        center: "Centre".into(),
        right: "Right".into(),
        justify: "Justify".into(),
        link: "Link".into(),
    };
    let on = |rich: &Rich| {
        let tools = super::tools(rich, words("Bold"), |_| None, |event| event);
        let shown: Vec<_> = tools.iter().map(|tool| format!("{tool:?}")).collect();
        let is_on = |tool: &&String| tool.contains("on: Some(true)");
        shown.iter().filter(is_on).count()
    };
    let mut rich = read("<div><b>a</b></div><ul><li>b</ul>");
    assert_eq!(on(&rich), 2, "bold, and to the left");
    for step in [super::edit::Move::End, super::edit::Move::Right] {
        let extend = false;
        rich.act(Action::Go { step, extend });
    }
    assert_eq!(on(&rich), 2, "a list, and to the left");
}

/// The key that goes by words.
const WORD: Modifiers = if MAC { Modifiers::ALT } else { Modifiers::CTRL };

fn line(rig: &Tested, at: usize) -> String {
    rig.app.rich.document().blocks()[at].text().to_owned()
}

fn chosen(rig: &Tested) -> Selection {
    rig.app.rich.editor().selection()
}

/// Where the caret stands in the window, as an input method hears it.
fn caret(rig: &mut Tested) -> Rectangle {
    rig.frame();
    match rig.input_method() {
        InputMethod::Enabled { cursor, .. } => cursor,
        InputMethod::Disabled => panic!("the editor has the keyboard"),
    }
}

/// Types all of it with one press of a key.
fn typed(rig: &mut Tested, text: &str, held: Modifiers) {
    let key = Key::Character(text.into());
    rig.send(iced_core::Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers: held,
        text: Some(text.into()),
        repeat: false,
    }));
}

#[test]
fn a_list_is_begun_with_a_key_and_tab_goes_deeper() {
    let mut rig = rig("");
    let held = if MAC {
        Modifiers::LOGO
    } else {
        Modifiers::CTRL
    };
    rig.press(Key::Character("l".into()), held | Modifiers::SHIFT);
    rig.write("one");
    rig.named(Named::Enter);
    rig.named(Named::Tab);
    rig.write("two");
    let blocks = rig.app.rich.document().blocks();
    let kinds: Vec<Kind> = blocks.iter().map(|block| block.shape.kind).collect();
    let item = |level| Kind::Item {
        list: List::Bullets,
        level,
    };
    assert_eq!(kinds, [item(0), item(1)]);
}

#[test]
fn the_caret_steps_over_whole_graphemes() {
    let mut rig = rig("");
    // A family of four joined to one, an e with a combining acute, a flag.
    let family = "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{200d}\u{1f466}";
    for text in [family, "e\u{301}", "\u{1f1e9}\u{1f1ea}"] {
        typed(&mut rig, text, Modifiers::empty());
    }
    let end = line(&rig, 0).len();
    let mut seen = Vec::new();
    for _ in 0..4 {
        rig.named(Named::ArrowLeft);
        seen.push(chosen(&rig).caret.offset);
    }
    assert_eq!(seen, [end - 8, end - 11, 0, 0]);
    rig.named(Named::ArrowRight);
    rig.named(Named::Delete);
    rig.named(Named::Backspace);
    assert_eq!(line(&rig, 0), "\u{1f1e9}\u{1f1ea}");
}

#[test]
fn words_and_lines_are_chosen_with_the_keyboard() {
    let mut rig = rig("");
    rig.write("the gr\u{fc}ne house");
    rig.press(Key::Named(Named::ArrowLeft), WORD);
    assert_eq!(chosen(&rig).caret.offset, 11);
    rig.press(Key::Named(Named::ArrowLeft), WORD | Modifiers::SHIFT);
    assert_eq!(chosen(&rig).ends(), (Pos::new(0, 4), Pos::new(0, 11)));
    rig.write("a");
    assert_eq!(line(&rig, 0), "the ahouse");
    rig.press(Key::Named(Named::Home), Modifiers::SHIFT);
    assert_eq!(chosen(&rig).ends().0, Pos::new(0, 0));
}

#[test]
fn a_click_beside_the_text_goes_to_its_end() {
    let mut rig = rig("<div>one two three</div><div>four</div>");
    let start = caret(&mut rig);
    rig.click(Point::new(start.x - 4.0, start.center_y()));
    assert_eq!(chosen(&rig).caret, Pos::new(0, 0));
    rig.click(Point::new(380.0, start.center_y()));
    assert_eq!(chosen(&rig).caret, Pos::new(0, 13));
    rig.click(Point::new(380.0, 190.0));
    assert_eq!(chosen(&rig).caret, Pos::new(1, 4));
    // A drag back to the start.
    rig.hold(Point::new(340.0, 170.0), Button::Left);
    rig.point(Point::new(start.x, start.center_y()));
    rig.let_go(Button::Left);
    let wanted = Selection::of(Pos::new(1, 4), Pos::new(0, 0));
    assert_eq!(chosen(&rig), wanted);
}

#[test]
fn dead_keys_and_altgr_type_all_they_give() {
    let mut rig = rig("");
    // The dead key alone types nothing, the next key the joined letter.
    rig.press(Key::Unidentified, Modifiers::empty());
    assert_eq!(line(&rig, 0), "");
    typed(&mut rig, "\u{e9}", Modifiers::empty());
    // One that joins to nothing gives both characters in one press.
    typed(&mut rig, "\u{b4}x", Modifiers::empty());
    // AltGr+Q on a German keyboard: Ctrl and Alt are down. A Mac has Option for it.
    let altgr = if MAC {
        Modifiers::ALT
    } else {
        Modifiers::CTRL | Modifiers::ALT
    };
    typed(&mut rig, "@", altgr);
    assert_eq!(line(&rig, 0), "\u{e9}\u{b4}x@");
}

#[test]
fn an_input_method_composes_and_commits() {
    use iced_core::Event::InputMethod as Ime;
    use input_method::Event::{Closed, Commit, Opened, Preedit};
    let mut rig = rig("");
    rig.write("a");
    rig.send(Ime(Opened));
    rig.send(Ime(Preedit("ni".into(), Some(2..2))));
    let InputMethod::Enabled {
        cursor, preedit, ..
    } = rig.input_method()
    else {
        panic!("the input method is on while the editor has the keyboard");
    };
    assert!(cursor.height > 10.0);
    assert_eq!(preedit.map(|all| all.content), Some("ni".into()));
    assert_eq!(line(&rig, 0), "a", "what is composed is no text yet");
    rig.send(Ime(Preedit(String::new(), None)));
    rig.send(Ime(Commit("\u{4f60}\u{597d}".into())));
    rig.send(Ime(Closed));
    assert_eq!(line(&rig, 0), "a\u{4f60}\u{597d}");
    rig.named(Named::Backspace);
    assert_eq!(line(&rig, 0), "a\u{4f60}");
}

#[test]
fn a_click_a_drag_and_the_caret_hit_at_every_zoom() {
    const STEPS: [u16; 7] = [50, 75, 100, 110, 125, 150, 200];
    let mut heights = Vec::new();
    for percent in STEPS {
        let mut rig = rig("<div>one two three</div><div>four f\u{fc}ve</div>");
        rig.app.zoom = percent;
        rig.picture(&Theme::Light, 1.0);
        // Every place is where the caret shows it, and a click there comes back to it.
        let mut places = Vec::new();
        for (block, offset) in [(0, 0), (0, 4), (0, 13), (1, 0), (1, 5)] {
            let pos = Pos::new(block, offset);
            rig.app.rich.act(Action::Select(pos, pos));
            places.push((pos, caret(&mut rig)));
        }
        heights.push(places[0].1.height);
        let middle = |at: usize| Point::new(places[at].1.x, places[at].1.center_y());
        for (at, (pos, _)) in places.iter().enumerate() {
            rig.click(middle(at));
            assert_eq!(chosen(&rig), Selection::at(*pos), "{percent} %");
        }
        rig.hold(middle(1), Button::Left);
        rig.point(middle(4));
        rig.let_go(Button::Left);
        let wanted = Selection::of(places[1].0, places[4].0);
        assert_eq!(chosen(&rig), wanted, "{percent} %");
    }
    for (percent, height) in STEPS.into_iter().zip(&heights) {
        let wanted = heights[2] * f32::from(percent) / 100.0;
        assert!((height - wanted).abs() < 1.5, "{percent} %: {height}");
    }
}

#[test]
fn ctrl_and_the_wheel_ask_for_another_zoom_and_nothing_scrolls() {
    let many: String = (0..80).map(|at| format!("<div>line {at}</div>")).collect();
    let mut rig = rig(&many);
    let at = Point::new(100.0, 100.0);
    rig.wheel(at, -5.0);
    let scroll = rig.app.rich.view().scroll;
    let held = if MAC {
        Modifiers::LOGO
    } else {
        Modifiers::CTRL
    };
    let hold = |held| iced_core::Event::Keyboard(keyboard::Event::ModifiersChanged(held));
    rig.send(hold(held));
    rig.wheel(at, 1.0);
    rig.wheel(at, -1.0);
    let asked = [Event::Zoom { larger: true }, Event::Zoom { larger: false }];
    assert_eq!(rig.app.asked, asked);
    assert!((rig.app.rich.view().scroll - scroll).abs() < 0.1);
    rig.send(hold(Modifiers::empty()));
    rig.wheel(at, 1.0);
    assert!(rig.app.rich.view().scroll < scroll);
}

#[test]
fn a_horizontal_line_is_chosen_by_a_click_and_the_arrows_go_over_it() {
    for percent in [100, 200] {
        let mut rig = rig("<div>above</div><hr><div>below</div>");
        rig.app.zoom = percent;
        rig.picture(&Theme::Light, 1.0);
        rig.named(Named::ArrowDown);
        assert_eq!(chosen(&rig).caret.block, 2);
        rig.named(Named::ArrowUp);
        assert_eq!(chosen(&rig).caret.block, 0);
        let above = caret(&mut rig);
        rig.click(Point::new(above.x + 30.0, above.y + above.height * 1.5));
        assert!(rig.app.rich.editor().on_rule(), "{percent} %");
        rig.named(Named::Delete);
        assert_eq!(
            (line(&rig, 0), line(&rig, 1)),
            ("above".into(), "below".into())
        );
    }
}

const TABLE: &str = "<div>The numbers:</div><table border=1>\
    <tr><td colspan=3><b>First quarter</b><tr><td>Month<td>Plan<td>Real\
    <tr><td>January<td>1200<td>1310<tr><td>February<td>1150<td></table><div>Bye</div>";

#[test]
fn the_pointer_chooses_a_column_and_draws_it_on() {
    let mut rig = rig(TABLE);
    let edge = |rig: &Tested, column: usize| {
        let view = rig.app.rich.view();
        let blocks = rig.app.rich.document().blocks();
        let edge = view.upper_edge(1 + column, blocks).expect("the table");
        Point::new(12.0 + edge.center_x(), 12.0 + edge.y - view.scroll)
    };
    let cells = |rig: &Tested| rig.app.rich.editor().chosen_cells().unwrap_or_default();
    let plain = rig.picture(&Theme::Light, 1.0);
    let (first, last) = (edge(&rig, 0), edge(&rig, 2));
    rig.point(first);
    assert_ne!(rig.picture(&Theme::Light, 1.0), plain, "a line says which");
    rig.click(first);
    assert_eq!(cells(&rig), [4, 7, 10]);
    // Held and drawn to the last column, below the edge too.
    rig.hold(first, Button::Left);
    rig.point(Point::new(last.x, last.y + 60.0));
    rig.let_go(Button::Left);
    assert_eq!(cells(&rig), [1, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
    // Back with Shift and the arrows, then cut: the other columns stay.
    rig.press(Key::Named(Named::ArrowLeft), Modifiers::SHIFT);
    rig.press(Key::Named(Named::ArrowLeft), Modifiers::SHIFT);
    assert_eq!(cells(&rig), [4, 7, 10]);
    command(&mut rig, "x");
    assert_eq!(rig.copied(), Some("\nMonth\nJanuary\nFebruary\n"));
    assert_eq!(
        (line(&rig, 4), line(&rig, 5)),
        (String::new(), "Plan".into())
    );
    command(&mut rig, "z");
    assert_eq!(line(&rig, 7), "January");
    // A click into a cell lets the column go.
    rig.click(Point::new(last.x, last.y + 45.0));
    assert!(cells(&rig).is_empty());
}

/// The widths the columns of the first table have on the page.
fn widths(rig: &Tested) -> Vec<f32> {
    let blocks = rig.app.rich.document().blocks();
    let wide = |at| {
        rig.app
            .rich
            .view()
            .upper_edge(at, blocks)
            .map(|edge| edge.width)
    };
    (1..4).filter_map(wide).collect()
}

#[test]
fn the_line_between_two_columns_is_moved_by_hand() {
    for percent in [100, 150] {
        let mut rig = rig(TABLE);
        rig.app.zoom = percent;
        let plain = rig.picture(&Theme::Light, 1.0);
        let zoom = f32::from(percent) / 100.0;
        let (old, doc) = (widths(&rig), rig.app.rich.document().clone());
        // The end of the second row's first column, the title being over all of them.
        let at = {
            let view = rig.app.rich.view();
            let edge = view.upper_edge(1, doc.blocks()).expect("the table");
            let row = &view.rows()[4];
            Point::new(
                12.0 + (edge.x + edge.width) * zoom,
                12.0 + (row.top + row.height / 2.0) * zoom,
            )
        };
        let far = |by: f32| Point::new(at.x + by * zoom, at.y + 40.0);
        rig.hold(at, Button::Left);
        rig.point(far(-30.0));
        assert_ne!(rig.picture(&Theme::Light, 1.0), plain, "a line says where");
        assert_eq!(rig.app.rich.document(), &doc, "only when it is let go");
        rig.let_go(Button::Left);
        rig.picture(&Theme::Light, 1.0);
        let new = widths(&rig);
        for (new, wanted) in new.iter().zip([old[0] - 30.0, old[1] + 30.0, old[2]]) {
            assert!((new - wanted).abs() < 2.0, "{percent} %: {new} {wanted}");
        }
        command(&mut rig, "z");
        assert_eq!(rig.app.rich.document(), &doc, "one step");
        // Escape lets it go, a click changes nothing, and no column gets lost.
        rig.picture(&Theme::Light, 1.0);
        rig.hold(at, Button::Left);
        rig.point(far(-30.0));
        rig.named(Named::Escape);
        rig.let_go(Button::Left);
        rig.click(at);
        assert_eq!(rig.app.rich.document(), &doc);
        rig.hold(at, Button::Left);
        rig.point(far(-5000.0));
        rig.let_go(Button::Left);
        rig.picture(&Theme::Light, 1.0);
        assert!(widths(&rig).iter().all(|wide| *wide >= 23.0));
    }
}

#[test]
fn a_chosen_picture_is_pulled_by_its_corner() {
    for percent in [100, 150] {
        let mut rig = rig("<div><img src='cid:a@b' alt='Logo'></div>");
        rig.app.zoom = percent;
        rig.picture(&Theme::Light, 1.0);
        let zoom = f32::from(percent) / 100.0;
        let doc = rig.app.rich.document().clone();
        let place = {
            let view = rig.app.rich.view();
            let place = view.rows()[0].pictures().next().expect("the picture").1;
            place * zoom + iced_core::Vector::new(12.0, 12.0)
        };
        let corner = Point::new(place.x + place.width - 3.0, place.y + place.height - 3.0);
        let far = Point::new(corner.x + 60.0 * zoom, corner.y + 40.0 * zoom);
        let size = |rig: &Tested| {
            let picture = rig.app.rich.document().blocks()[0].pictures().next();
            picture.map(|(_, one)| (one.width, one.height, one.alt.clone()))
        };
        // Not chosen yet: a drag there chooses, and makes nothing larger.
        rig.click(corner);
        assert_eq!(rig.app.rich.document(), &doc);
        let chosen = rig.picture(&Theme::Light, 1.0);
        rig.hold(corner, Button::Left);
        rig.point(far);
        assert_ne!(
            rig.picture(&Theme::Light, 1.0),
            chosen,
            "a frame says how large"
        );
        assert_eq!(rig.app.rich.document(), &doc, "only when it is let go");
        rig.let_go(Button::Left);
        assert_eq!(size(&rig), Some((120, 80, "Logo".into())), "{percent} %");
        command(&mut rig, "z");
        assert_eq!(rig.app.rich.document(), &doc, "one step");
        // Never wider than the line, never gone.
        for (to, wanted) in [(5000.0, 300..=400), (-5000.0, 16..=16)] {
            rig.click(place.center());
            rig.picture(&Theme::Light, 1.0);
            rig.hold(corner, Button::Left);
            rig.point(Point::new(corner.x + to, corner.y));
            rig.let_go(Button::Left);
            let wide = size(&rig).expect("the picture").0;
            let wanted = if percent == 100 || to < 0.0 {
                wanted
            } else {
                200..=270
            };
            assert!(wanted.contains(&wide), "{percent} %: {wide}");
            command(&mut rig, "z");
        }
    }
}

#[test]
fn a_column_and_a_picture_are_sized_with_the_keyboard() {
    let press = |rig: &mut Tested, key| {
        let held = if MAC {
            Modifiers::LOGO | Modifiers::ALT
        } else {
            Modifiers::ALT | Modifiers::SHIFT
        };
        rig.press(Key::Named(key), held);
        rig.picture(&Theme::Light, 1.0);
    };
    let mut table = rig(TABLE);
    // In the table's second row: its first column.
    let at = Pos::new(4, 0);
    table.app.rich.act(Action::Select(at, at));
    table.picture(&Theme::Light, 1.0);
    let old = widths(&table);
    for _ in 0..3 {
        press(&mut table, Named::ArrowRight);
    }
    let new = widths(&table);
    assert!((new[0] - old[0] - 24.0).abs() < 2.0, "{old:?} {new:?}");
    assert!((new[1] - old[1] + 24.0).abs() < 2.0, "{old:?} {new:?}");
    assert_eq!(chosen(&table).caret, at);
    for _ in 0..3 {
        press(&mut table, Named::ArrowLeft);
    }
    assert!((widths(&table)[0] - old[0]).abs() < 2.0);

    let handle = Handle::from_rgba(2, 2, [255, 0, 0, 255].repeat(4));
    let image = Image::new("a@b", (60, 40), handle);
    let mut rig = rig_of(read("<img src='cid:a@b' alt='Logo'>").images([image]));
    let wide = |rig: &Tested| {
        let picture = rig.app.rich.document().blocks()[0].pictures().next();
        picture.map(|(_, one)| (one.width, one.height))
    };
    press(&mut rig, Named::ArrowRight);
    assert_eq!(wide(&rig), Some((60, 40)), "it is not chosen");
    rig.press(Key::Named(Named::ArrowRight), Modifiers::SHIFT);
    press(&mut rig, Named::ArrowRight);
    press(&mut rig, Named::ArrowRight);
    assert_eq!(wide(&rig), Some((76, 51)), "it stays chosen");
    press(&mut rig, Named::ArrowLeft);
    assert_eq!(wide(&rig), Some((68, 45)));
    // Small and large again: its sides are still in their ratio.
    for key in [Named::ArrowLeft, Named::ArrowRight] {
        for _ in 0..7 {
            press(&mut rig, key);
        }
    }
    let (wide, high) = wide(&rig).expect("the picture");
    assert_eq!(high, (wide * 2 + 1) / 3, "{wide}");
}

#[test]
fn columns_are_chosen_with_the_keyboard() {
    for key in [Named::PageUp, Named::PageDown] {
        let mut rig = rig(TABLE).unused(|event| {
            let iced_core::Event::Keyboard(iced_core::keyboard::Event::KeyPressed { .. }) = event
            else {
                return None;
            };
            Some(Message::Other("the program".to_owned()))
        });
        let held = Modifiers::ALT | Modifiers::SHIFT;
        // Outside of the table the key is not for it.
        rig.press(Key::Named(key), held);
        assert!(rig.app.rich.editor().columns_here().is_none());
        assert_eq!(std::mem::take(&mut rig.app.other), "the program");
        let at = Pos::new(4, 0);
        rig.app.rich.act(Action::Select(at, at));
        rig.picture(&Theme::Light, 1.0);
        rig.press(Key::Named(key), held);
        let here = |rig: &Tested| {
            let here = rig.app.rich.editor().columns_here();
            here.map(|(_, first, last)| (first, last))
        };
        assert_eq!(here(&rig), Some((0, 0)));
        assert_eq!(rig.app.other, "");
        // The arrows with Shift go on from there.
        rig.press(Key::Named(Named::ArrowRight), Modifiers::SHIFT);
        assert_eq!(here(&rig), Some((0, 1)));
    }
}

#[test]
fn a_tool_chooses_the_column_here() {
    fn view(app: &App) -> Element<'_, Message> {
        let key = |_: &str| None;
        let tool = super::select_column(&app.rich, "Select column", key, Message::Rich);
        Window::new(crate::toolbar::toolbar("Table", "More", vec![tool])).into()
    }
    let update = |app: &mut App, message| {
        if let Message::Rich(Event::Act(action)) = message {
            app.rich.act(action);
        }
        Task::none()
    };
    let app = App {
        rich: read(TABLE),
        zoom: 100,
        ..App::default()
    };
    let mut rig = Rig::new(app, view, update, (300.0, 60.0));
    let tool = |rig: &mut Tested| {
        let nodes = rig.result(crate::access::tree()).expect("at once");
        let mut nodes = nodes.into_iter();
        let tool = nodes.find(|node| node.info.label == "Select column");
        tool.expect("the tool")
    };
    assert!(tool(&mut rig).info.state.disabled, "outside of a table");
    let at = Pos::new(4, 0);
    rig.app.rich.act(Action::Select(at, at));
    rig.frame();
    let there = tool(&mut rig);
    assert_eq!(
        (there.info.state.disabled, there.info.state.checked),
        (false, Some(false))
    );
    rig.click(there.bounds.center());
    assert!(rig.app.rich.editor().columns_here().is_some());
    assert_eq!(tool(&mut rig).info.state.checked, Some(true));
}

#[test]
fn who_only_reads_moves_no_line() {
    let mut rig = rig(TABLE);
    rig.app.fixed = true;
    rig.picture(&Theme::Light, 1.0);
    let doc = rig.app.rich.document().clone();
    let (edge, row) = {
        let view = rig.app.rich.view();
        let edge = view.upper_edge(1, doc.blocks()).expect("the table");
        (edge.x + edge.width, view.rows()[4].top + 10.0)
    };
    rig.hold(Point::new(12.0 + edge, 12.0 + row), Button::Left);
    rig.point(Point::new(12.0 + edge - 30.0, 12.0 + row));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.rich.document(), &doc);
}

#[test]
fn the_tools_of_a_table_are_for_the_table_here() {
    let app = App {
        zoom: 100,
        ..App::default()
    };
    fn view(app: &App) -> Element<'_, Message> {
        let words = super::TableWords {
            insert: "Insert table".into(),
            row_above: "Row above".into(),
            row_below: "Row below".into(),
            column_before: "Column before".into(),
            column_after: "Column after".into(),
            delete_row: "Delete row".into(),
            delete_column: "Delete column".into(),
            borders: "Lines".into(),
            delete: "Delete table".into(),
        };
        let tools = super::table_tools(&app.rich, words, Message::Rich);
        crate::toolbar::toolbar("Table", "More", tools).into()
    }
    let update = |app: &mut App, message| {
        if let Message::Rich(Event::Act(action)) = message {
            app.rich.act(action);
        }
        Task::none()
    };
    let mut rig = Rig::new(app, view, update, (500.0, 60.0));
    let mut press = |icon: crate::icon::Icon| {
        let at = rig.find(&icon.glyph().to_string());
        rig.click(at);
        let table = rig.app.rich.editor().table_here();
        table.map(|table| (table.rows, table.columns, table.border))
    };
    use crate::icon::Icon;
    assert_eq!(press(Icon::RowAbove), None, "there is no table");
    assert_eq!(press(Icon::TableAdd), Some((3, 3, true)));
    assert_eq!(press(Icon::TableAdd), Some((3, 3, true)), "none in a cell");
    assert_eq!(press(Icon::RowBelow), Some((4, 3, true)));
    assert_eq!(press(Icon::ColumnAfter), Some((4, 4, true)));
    assert_eq!(press(Icon::RowDelete), Some((3, 4, true)));
    assert_eq!(press(Icon::ColumnDelete), Some((3, 3, true)));
    assert_eq!(press(Icon::Borders), Some((3, 3, false)));
    assert_eq!(press(Icon::TableDelete), None);
}

/// From a key to the drawn picture, in a text of 10 000 words:
/// `cargo test --release -p rcubes --all-features --lib rich::widget_tests::measure -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn measure() {
    use std::time::Instant;
    for (name, each) in [("80 words", 80), ("400 words", 400), ("2500 words", 2500)] {
        let words = |from: usize| -> String {
            let word = |at: usize| match at % 11 {
                0 => "<b>gr\u{fc}n</b> ",
                1..5 => "garden ",
                _ => "and ",
            };
            (from..from + each).map(word).collect()
        };
        let html: String = (0..10_000 / each)
            .map(|at| format!("<p>{}</p>", words(at * each)))
            .collect();
        let started = Instant::now();
        let mut rig = rig(&html);
        println!("a paragraph of {name}: opened in {:?}", started.elapsed());
        for _ in 0..20 {
            rig.named(Named::PageDown);
        }
        let mut times: Vec<_> = (0..100)
            .map(|at| {
                let started = Instant::now();
                rig.write(["a", "\u{f6}", "n", " ", "e"][at % 5]);
                rig.picture(&Theme::Light, 1.0);
                started.elapsed()
            })
            .collect();
        times.sort();
        println!(
            "  a letter: half {:?}, 95 of 100 {:?}",
            times[50], times[95]
        );
    }
}

#[test]
fn escape_goes_to_a_program_that_leads_the_keyboard() {
    for leads in [false, true] {
        let mut rig = rig("<div>a</div>").unused(|event| match event {
            iced_core::Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            }) => Some(Message::Other("heard".into())),
            _ => None,
        });
        rig.app.leads = leads;
        rig.named(Named::Escape);
        assert_eq!(rig.app.other, if leads { "heard" } else { "" });
        // Another key is the editor's, and it still writes.
        rig.write("b");
        assert_eq!(text(&rig), "ba", "{leads}");
    }
}

#[test]
fn a_wavy_line_stands_under_the_words_the_program_names() {
    let mut rig = rig("<div>one tw\u{f6} three</div><div>four</div>");
    let (_, plain) = rig.picture(&Theme::Light, 1.0);
    // The places of the dots that are others than without a line.
    let mut drawn = |waves: &[(usize, std::ops::Range<usize>)]| -> Vec<Point> {
        rig.app.waves = waves.to_vec();
        let (size, now) = rig.picture(&Theme::Light, 1.0);
        let pairs = plain.chunks(4).zip(now.chunks(4)).enumerate();
        let others = pairs.filter(|(_, (before, now))| before != now);
        let wide = size.width as usize;
        let place = |at: usize| Point::new((at % wide) as f32, (at / wide) as f32);
        others.map(|(at, _)| place(at)).collect()
    };
    let word = drawn(&[(0, 4..8)]);
    assert!(word.len() > 10, "{}", word.len());
    let both = drawn(&[(0, 4..8), (1, 0..4)]);
    assert!(both.len() > word.len() + 10);
    // What reaches out of the text or ends within a letter does no harm.
    let torn = drawn(&[(0, 4..8), (1, 0..400), (0, 30..40), (7, 0..1)]);
    assert_eq!(torn, both);
    assert!(!drawn(&[(0, 4..7)]).is_empty());
    // They stand below the word and nowhere else.
    let (from, to) = (spot(&rig, 0, 4), spot(&rig, 0, 8));
    for dot in word {
        assert!(dot.x >= from.x - 2.0 && dot.x <= to.x + 1.0, "{dot:?}");
        assert!(dot.y > from.y && dot.y < from.y + 15.0, "{dot:?}");
    }
    // It is no part of the text.
    assert_eq!(text(&rig), "one tw\u{f6} three\nfour");
    assert!(!rig.app.rich.editor().can_turn(true));
}

#[test]
fn what_is_copied_is_told_with_the_document() {
    let mut rig = rig("<div>a <b>b</b></div>");
    command(&mut rig, "a");
    command(&mut rig, "c");
    let copied = |event: &Event| match event {
        Event::Copied {
            document,
            text,
            plain,
        } => (document.to_html(), text.clone(), *plain),
        other => panic!("{other:?}"),
    };
    let asked = std::mem::take(&mut rig.app.asked);
    let all: Vec<_> = asked.iter().map(copied).collect();
    assert_eq!(all, [("<div>a <b>b</b></div>".into(), "a b".into(), false)]);
    command(&mut rig, "x");
    assert_eq!(rig.app.asked.len(), 1);
    assert_eq!(text(&rig), "");
    // With nothing chosen nothing is told.
    command(&mut rig, "c");
    assert_eq!(rig.app.asked.len(), 1);
}

#[test]
fn the_program_finds_a_place_of_the_text_in_the_window() {
    for zoom in [100, 200] {
        let lines = (0..40).map(|at| format!("<div>line {at}</div>"));
        let mut rig = rig(&lines.collect::<String>());
        rig.app.zoom = zoom;
        rig.picture(&Theme::Light, 1.0);
        let pos = Pos::new(1, 5);
        let place = rig.app.rich.place(pos).expect("drawn");
        // A click there hits it.
        rig.click(Point::new(place.x + 1.0, place.center_y()));
        assert_eq!(chosen(&rig).caret, pos, "{zoom}");
        // The word of a line has its place, too.
        let line = rig.app.rich.lines(1).swap_remove(0);
        let word = rig.app.rich.in_window(line.place_of(&(5..6)));
        let word = word.expect("drawn");
        assert!((word.x - place.x).abs() < 1.5, "{word:?} {place:?}");
        rig.app.rich.act(Action::Scroll(50.0));
        rig.picture(&Theme::Light, 1.0);
        assert!((rig.app.rich.scrolled() - 50.0).abs() < 0.1);
        let now = rig.app.rich.place(pos).expect("drawn");
        let moved = 50.0 * f32::from(zoom) / 100.0;
        assert!((place.y - moved - now.y).abs() < 0.1, "{place:?} {now:?}");
        assert!((rig.app.rich.zoomed() - f32::from(zoom) / 100.0).abs() < 0.01);
    }
}

#[test]
fn a_point_of_the_window_finds_its_place_and_the_caret_stays() {
    for zoom in [100, 200] {
        let lines = (0..40).map(|at| format!("<div>line {at}</div>"));
        let mut rig = rig(&lines.collect::<String>());
        assert_eq!(Rich::default().at(Point::ORIGIN), None, "never drawn");
        rig.app.zoom = zoom;
        rig.app.rich.act(Action::Scroll(50.0));
        rig.picture(&Theme::Light, 1.0);
        let pos = Pos::new(5, 3);
        let place = rig.app.rich.place(pos).expect("drawn");
        let there = Point::new(place.x + 1.0, place.center_y());
        assert_eq!(rig.app.rich.at(there), Some(pos), "{zoom}");
        assert_eq!(chosen(&rig).caret, Pos::default());
    }
}

#[test]
fn the_program_knows_what_is_in_sight_and_when_lines_wrap_anew() {
    let lines = (0..90).map(|at| format!("<div>line {at}</div>"));
    let mut rig = rig(&lines.collect::<String>());
    assert!(Rich::default().seen().is_empty(), "never drawn");
    let seen = rig.app.rich.seen();
    assert!(seen.start == 0 && seen.end > 3 && seen.end < 90, "{seen:?}");
    let before = rig.app.rich.wrapped();
    rig.app.rich.act(Action::Scroll(400.0));
    rig.frame();
    let later = rig.app.rich.seen();
    assert!(later.start > 0 && later.end > seen.end, "{later:?}");
    assert_eq!(rig.app.rich.wrapped(), before, "it only scrolled");
    rig.app.rich.act(Action::Insert("x".into()));
    let written = rig.app.rich.wrapped();
    assert_ne!(written, before);
    let Size { width, height } = rig.size();
    rig.resize(Size::new(width - 90.0, height));
    assert_ne!(rig.app.rich.wrapped(), written);
}

#[test]
fn plain_text_asks_for_no_link_and_no_font() {
    let mut rig = rig_of(Rich::from_plain("a").0);
    command(&mut rig, "k");
    command(&mut rig, "d");
    command(&mut rig, "b");
    rig.write("x");
    assert!(rig.app.asked.is_empty());
    assert_eq!(text(&rig), "xa");
}

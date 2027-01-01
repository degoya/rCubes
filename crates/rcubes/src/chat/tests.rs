//! What somebody sees and hears of a talk.

use iced_core::keyboard::key::{NativeCode, Physical};
use iced_core::keyboard::{self, Key, Location, Modifiers, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::{Event, Length, Point, Rectangle, Theme, input_method, touch};
use iced_runtime::Task;
use iced_widget::text_editor::{Action, Content};
use iced_widget::{column, container};
use rcubes_test::{Element, Rig};

use super::{Chat, Entry, Post, Side};
use crate::access::{self, Node, Role};
use crate::float::{Mention, Suggestions};
use crate::focus::Window;
use crate::list::Keys;
use crate::theme::{Colors, Rgb, Role as Shade};

#[derive(Debug, Clone)]
struct Said {
    key: usize,
    own: bool,
    words: String,
    grows: bool,
}

struct App {
    talk: &'static str,
    posts: Vec<Said>,
    draft: Content,
    /// An answer can be stopped.
    runs: bool,
    names: Vec<Mention>,
    sent: Vec<String>,
    stopped: usize,
    built: std::cell::Cell<usize>,
}

#[derive(Debug, Clone)]
enum Message {
    Edit(Action),
    Send,
    Stop,
    Chose,
}

fn view(app: &App) -> Element<'_, Message> {
    let keys = Keys::new(app.posts.len(), |at| app.posts[at].key);
    let chat = Chat::new("Messages", keys, |at| {
        app.built.set(app.built.get() + 1);
        let said = &app.posts[at];
        let post = if said.own {
            Post::text(Side::Own, "You", &said.words)
        } else {
            Post::text(Side::Other, "Mara", &said.words).detail("12:30")
        };
        if said.grows {
            post.grows("Writing")
        } else {
            post
        }
    });
    let chat = chat
        .id(app.talk)
        .to_end("To the newest")
        .empty(iced_widget::text("Nothing yet"));
    let mut entry = Entry::new("Message", "Send", &app.draft)
        .on_action(Message::Edit)
        .on_send(Message::Send);
    if app.runs {
        entry = entry.on_cancel("Stop", Message::Stop);
    }
    if !app.names.is_empty() {
        let names = Suggestions::of(&app.names);
        let none = None::<fn(String) -> Message>;
        entry = entry.mentions('@', names, |_| Message::Chose, none);
    }
    let page = column![container(chat).height(300), entry].width(Length::Fill);
    Window::new(page).into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Edit(action) => app.draft.perform(action),
        Message::Send => {
            app.sent.push(app.draft.text().trim_end().to_owned());
            app.draft = Content::new();
        }
        Message::Stop => app.stopped += 1,
        Message::Chose => {}
    }
    Task::none()
}

type Tested = Rig<App, Message>;

fn said(key: usize) -> Said {
    Said {
        key,
        own: key % 3 == 0,
        words: format!("Words {key}").repeat(1 + key % 4 * 12),
        grows: false,
    }
}

fn rig(count: usize) -> Tested {
    rcubes_test::load_font(crate::icon::FONT);
    let app = App {
        talk: "one",
        posts: (0..count).map(said).collect(),
        draft: Content::new(),
        runs: false,
        names: Vec::new(),
        sent: Vec::new(),
        stopped: 0,
        built: 0.into(),
    };
    Rig::new(app, view, update, (400.0, 420.0))
}

fn nodes(rig: &mut Tested) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn of_role(rig: &mut Tested, role: Role) -> Vec<Node> {
    let mut nodes = nodes(rig);
    nodes.retain(|node| node.info.role == role);
    nodes
}

/// The messages, by their numbers and where they are.
fn shown(rig: &mut Tested) -> Vec<(usize, Rectangle)> {
    let items = of_role(rig, Role::ListItem).into_iter();
    let number = |node: &Node| node.info.state.position.expect("its place").0 - 1;
    let all = items.map(|node| (number(&node), node.bounds));
    all.filter(|(_, at)| at.y < 300.0 && at.y + at.height > 0.0)
        .collect()
}

fn place(rig: &mut Tested, at: usize) -> f32 {
    let shown = shown(rig);
    let one = shown.iter().find(|(row, _)| *row == at);
    one.unwrap_or_else(|| panic!("no {at}: {shown:?}")).1.y
}

/// The last message ends at the lower edge.
fn at_end(rig: &mut Tested) -> bool {
    let last = rig.app.posts.len() - 1;
    let shown = shown(rig);
    let (row, at) = *shown.last().expect("messages");
    row == last && (at.y + at.height - 300.0).abs() <= 1.0
}

fn has_button(rig: &mut Tested) -> bool {
    nodes(rig)
        .iter()
        .any(|node| node.info.label == "To the newest")
}

const MIDDLE: Point = Point::new(120.0, 150.0);

fn news(rig: &mut Tested) -> Vec<String> {
    let status = of_role(rig, Role::Status).into_iter();
    status.map(|node| node.info.label).collect()
}

fn add(rig: &mut Tested, own: bool, words: &str, grows: bool) {
    let key = rig.app.posts.last().map_or(0, |last| last.key + 1);
    rig.app.posts.push(Said {
        key,
        own,
        words: words.to_owned(),
        grows,
    });
    rig.frame();
}

fn grow(rig: &mut Tested, by: &str) {
    rig.app.posts.last_mut().expect("one").words.push_str(by);
    rig.frame();
}

#[test]
fn it_begins_at_the_end_and_stays_there() {
    let mut rig = rig(50);
    assert!(at_end(&mut rig));
    assert!(!has_button(&mut rig));
    add(&mut rig, false, "New", true);
    assert!(at_end(&mut rig));
    for _ in 0..30 {
        grow(&mut rig, " and still more words of it");
        assert!(at_end(&mut rig));
    }
}

#[test]
fn few_messages_begin_at_the_top() {
    let mut rig = rig(2);
    assert_eq!(place(&mut rig, 0), 0.0);
    assert!(!has_button(&mut rig));
    let mut rig = self::rig(0);
    assert!(shown(&mut rig).is_empty());
    rig.find("Nothing yet");
    add(&mut rig, true, "First", false);
    assert_eq!(place(&mut rig, 0), 0.0);
    // An answer that gets longer than the window stays at its end.
    add(&mut rig, false, "So", true);
    grow(&mut rig, &" word".repeat(400));
    assert!(at_end(&mut rig));
}

#[test]
fn who_reads_further_up_stays_at_the_same_line() {
    let mut rig = rig(50);
    rig.app.posts[49].grows = true;
    rig.wheel(MIDDLE, 3.0);
    assert!(!at_end(&mut rig));
    let (row, before) = shown(&mut rig)[0];
    for _ in 0..5 {
        grow(&mut rig, " and still more words of it");
        add(&mut rig, false, "One more", false);
        assert_eq!(place(&mut rig, row), before.y);
    }
    // Also when the message that is read grows at its end.
    rig.app.posts[row].words.push_str(&" more".repeat(100));
    rig.frame();
    assert_eq!(place(&mut rig, row), before.y);
    // And when older ones are loaded in front.
    let older = (100..130).map(said).collect::<Vec<_>>();
    rig.app.posts.splice(0..0, older);
    rig.frame();
    assert_eq!(place(&mut rig, row + 30), before.y);
}

#[test]
fn the_button_and_the_end_key_lead_back() {
    let mut rig = rig(50);
    rig.wheel(MIDDLE, 10.0);
    assert!(has_button(&mut rig));
    let at = rig.find("To the newest");
    rig.click(at);
    assert!(at_end(&mut rig));
    assert!(!has_button(&mut rig));
    // The keyboard is at the messages now, and not nowhere.
    rig.named(Named::PageUp);
    assert!(has_button(&mut rig));
    rig.named(Named::End);
    assert!(at_end(&mut rig));
}

#[test]
fn the_wheel_back_to_the_end_sticks_again() {
    let mut rig = rig(50);
    rig.wheel(MIDDLE, 4.0);
    rig.wheel(MIDDLE, -4.0);
    assert!(at_end(&mut rig));
    add(&mut rig, false, "New", false);
    assert!(at_end(&mut rig));
    // Each small part of a touchpad counts.
    let delta = mouse::ScrollDelta::Pixels { x: 0.0, y: 0.4 };
    for _ in 0..10 {
        rig.send(Event::Mouse(mouse::Event::WheelScrolled { delta }));
    }
    assert!(!at_end(&mut rig));
}

#[test]
fn a_message_of_ones_own_leads_to_the_end() {
    let mut rig = rig(50);
    rig.wheel(MIDDLE, 10.0);
    add(&mut rig, false, "Another", false);
    assert!(!at_end(&mut rig));
    // The answer begins at once behind it.
    for (own, words) in [(true, "Mine"), (false, "")] {
        let key = rig.app.posts.len();
        let words = words.to_owned();
        rig.app.posts.push(Said {
            key,
            own,
            words,
            grows: !own,
        });
    }
    rig.frame();
    assert!(at_end(&mut rig));
}

#[test]
fn the_keys_lead_through_all_of_it() {
    let mut rig = rig(50);
    rig.named(Named::Tab);
    let list = of_role(&mut rig, Role::List);
    assert!(list[0].focused && list[0].info.label == "Messages");
    rig.named(Named::ArrowUp);
    assert!(!at_end(&mut rig));
    rig.named(Named::ArrowDown);
    assert!(at_end(&mut rig));
    rig.named(Named::Home);
    assert_eq!(place(&mut rig, 0), 0.0);
    let mut seen: Vec<_> = shown(&mut rig).iter().map(|(row, _)| *row).collect();
    for _ in 0..200 {
        rig.named(Named::PageDown);
        seen.extend(shown(&mut rig).iter().map(|(row, _)| *row));
        if at_end(&mut rig) {
            break;
        }
    }
    seen.dedup();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(
        seen,
        (0..50).collect::<Vec<_>>(),
        "a page leaves nothing out"
    );
}

#[test]
fn a_screen_reader_hears_a_message_once_and_as_a_whole() {
    let mut rig = rig(50);
    assert!(news(&mut rig).is_empty(), "what was there is not new");
    add(&mut rig, false, "Well", true);
    grow(&mut rig, ", I think");
    assert!(news(&mut rig).is_empty(), "it is not complete");
    rig.app.posts.last_mut().expect("one").grows = false;
    rig.frame();
    assert_eq!(news(&mut rig), ["Mara: Well, I think"]);
    add(&mut rig, true, "My own", false);
    assert_eq!(
        news(&mut rig),
        ["Mara: Well, I think"],
        "nobody has to hear that"
    );
    let last = nodes(&mut rig)
        .into_iter()
        .rfind(|node| node.info.role == Role::ListItem)
        .expect("messages");
    assert_eq!(last.info.label, "You: My own");
    assert_eq!(last.info.state.position, Some((52, 52)));
    // Two at once, while somebody reads further up.
    rig.wheel(MIDDLE, 10.0);
    for words in ["One", "Two"] {
        let key = rig.app.posts.len();
        let words = words.to_owned();
        rig.app.posts.push(Said {
            key,
            own: false,
            words,
            grows: false,
        });
    }
    rig.frame();
    assert_eq!(news(&mut rig), ["Mara: One\nMara: Two"]);
}

#[test]
fn a_last_message_that_goes_or_gets_another_key_makes_no_other_one_new() {
    for goes in [true, false] {
        let mut rig = rig(12);
        rig.wheel(MIDDLE, 8.0);
        assert!(!at_end(&mut rig));
        let (row, before) = shown(&mut rig)[0];
        let old = news(&mut rig);
        if goes {
            rig.app.posts.pop();
        } else {
            // One of ones own that the server has given its number.
            rig.app.posts[11].own = true;
            rig.app.posts[11].key = 500;
        }
        rig.frame();
        assert_eq!(place(&mut rig, row), before.y, "{goes}");
        assert_eq!(news(&mut rig), old, "{goes}");
        add(&mut rig, false, "Fresh", false);
        let now = news(&mut rig).concat();
        assert!(now.contains("Fresh") && !now.contains("Words"), "{now}");
    }
    // An answer that is being written meanwhile is told when it is done.
    let mut rig = rig(12);
    add(&mut rig, false, "Slow", true);
    rig.app.posts[11].key = 500;
    rig.frame();
    rig.app.posts[12].grows = false;
    rig.frame();
    let now = news(&mut rig).concat();
    assert!(now.contains("Slow") && !now.contains("Words"), "{now}");
}

#[test]
fn the_same_words_again_are_news_again() {
    let mut rig = rig(3);
    let mut last = news(&mut rig);
    for _ in 0..3 {
        add(&mut rig, false, "Yes", false);
        let now = news(&mut rig);
        assert!(now.concat().contains("Yes"));
        assert_ne!(now, last);
        last = now;
    }
}

fn tap(rig: &mut Tested, position: Point) {
    let id = touch::Finger(1);
    rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
    rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
    rig.frame();
}

#[test]
fn a_finger_elsewhere_takes_the_keyboard_along() {
    let mut rig = rig(50);
    rig.wheel(MIDDLE, 10.0);
    let at = rig.find("To the newest");
    tap(&mut rig, at);
    let has_keys = |rig: &mut Tested| of_role(rig, Role::List)[0].focused;
    assert!(at_end(&mut rig) && has_keys(&mut rig));
    let field = of_role(&mut rig, Role::Field)[0].bounds.center();
    tap(&mut rig, field);
    assert!(!has_keys(&mut rig));
    rig.named(Named::Home);
    assert!(at_end(&mut rig));
}

#[test]
fn an_old_talk_that_is_loaded_is_not_read_out() {
    let mut rig = rig(0);
    rig.app.posts = (0..500).map(said).collect();
    rig.app.posts.push(said(500));
    rig.frame();
    let news = news(&mut rig);
    assert!(news.len() <= 1 && news.iter().all(|news| news.matches("Mara").count() == 1));
}

#[test]
fn ten_thousand_messages_are_as_quick_as_ten() {
    let mut rig = rig(10_000);
    rig.app.built.set(0);
    rig.frame();
    let built = rig.app.built.get();
    assert!(built < 40, "{built}");
    // The bar leads anywhere.
    let bar = Point::new(396.0, 6.0);
    for _ in 0..3 {
        rig.app.built.set(0);
        let (from, to) = (thumb(&mut rig), bar);
        rig.hold(from, Button::Left);
        rig.point(to);
        rig.let_go(Button::Left);
    }
    assert_eq!(place(&mut rig, 0), 0.0);
    assert!(rig.app.built.get() < 400, "{}", rig.app.built.get());
    // Where nobody wrote anything, a click gives it the keyboard.
    rig.click(Point::new(385.0, 200.0));
    rig.named(Named::End);
    assert!(at_end(&mut rig));
}

/// The lower end of the bar at first.
fn thumb(rig: &mut Tested) -> Point {
    let y = if at_end(rig) { 290.0 } else { 6.0 };
    Point::new(396.0, y)
}

#[test]
fn a_finger_scrolls_the_messages() {
    let mut rig = rig(50);
    let id = touch::Finger(1);
    rig.send(Event::Touch(touch::Event::FingerPressed {
        id,
        position: MIDDLE,
    }));
    let (row, before) = shown(&mut rig)[0];
    for step in 1..=4_u8 {
        let position = MIDDLE + iced_core::Vector::new(0.0, 15.0 * f32::from(step));
        rig.send(Event::Touch(touch::Event::FingerMoved { id, position }));
    }
    assert_eq!(place(&mut rig, row), before.y + 60.0);
    let position = MIDDLE;
    rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
    assert!(!at_end(&mut rig));
}

#[test]
fn another_width_keeps_the_message() {
    let mut rig = rig(50);
    rig.resize((180.0, 420.0));
    assert!(at_end(&mut rig));
    for (_, at) in shown(&mut rig) {
        assert!(at.x >= 0.0 && at.x + at.width <= 180.0);
    }
    rig.wheel(Point::new(60.0, 150.0), 20.0);
    let (row, _) = shown(&mut rig)[0];
    rig.resize((400.0, 420.0));
    assert_eq!(shown(&mut rig)[0].0, row);
}

#[test]
fn a_very_long_word_stays_inside() {
    let mut rig = rig(1);
    add(&mut rig, false, &"abcdefghij".repeat(80), false);
    let last = *shown(&mut rig).last().expect("one");
    assert!(last.1.height > 100.0, "{last:?}");
    let texts = rig.texts();
    let (_, at) = texts
        .iter()
        .find(|(text, _)| text.starts_with("abcde"))
        .expect("it");
    assert!(at.x + at.width <= 392.0, "{at:?}");
}

#[test]
fn another_talk_begins_at_its_end() {
    let mut rig = rig(50);
    rig.wheel(MIDDLE, 10.0);
    add(&mut rig, false, "New", false);
    rig.app.talk = "two";
    rig.frame();
    assert!(at_end(&mut rig));
    assert!(news(&mut rig).is_empty());
    // One without a message that stood there.
    rig.wheel(MIDDLE, 10.0);
    rig.app.posts.truncate(3);
    rig.frame();
    assert!(!shown(&mut rig).is_empty());
    rig.app.posts.clear();
    rig.frame();
    rig.find("Nothing yet");
}

fn to_entry(rig: &mut Tested) {
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    let field = of_role(rig, Role::Field);
    assert!(field.iter().any(|node| node.focused), "{field:?}");
}

#[test]
fn enter_sends_and_shift_enter_begins_a_line() {
    let mut rig = rig(3);
    to_entry(&mut rig);
    rig.named(Named::Enter);
    assert!(rig.app.sent.is_empty(), "nothing to send");
    assert_eq!(rig.app.draft.line_count(), 1);
    rig.write("One");
    rig.press(Key::Named(Named::Enter), Modifiers::SHIFT);
    rig.write("Two");
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent, ["One\nTwo"]);
    assert_eq!(rig.app.draft.text().trim(), "");
}

#[test]
fn a_held_enter_sends_once() {
    let mut rig = rig(3);
    to_entry(&mut rig);
    rig.write("One");
    let key = Key::Named(Named::Enter);
    let down = |repeat| {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key.clone(),
            physical_key: Physical::Unidentified(NativeCode::Unidentified),
            location: Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat,
        })
    };
    rig.send(down(true));
    assert!(rig.app.sent.is_empty(), "it was pressed elsewhere");
    rig.send(down(false));
    assert_eq!(rig.app.sent.len(), 1);
    // Also when there is something to send again while it is held.
    rig.app.draft = Content::with_text("Two");
    rig.frame();
    rig.send(down(true));
    rig.frame();
    assert_eq!(rig.app.sent.len(), 1);
}

#[test]
fn enter_waits_for_what_was_typed_right_before_it() {
    let down = |key: Key, text: Option<&str>| {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: Physical::Unidentified(NativeCode::Unidentified),
            location: Location::Standard,
            modifiers: Modifiers::empty(),
            text: text.map(Into::into),
            repeat: false,
        })
    };
    let letter = |one: &str| down(Key::Character(one.into()), Some(one));
    let enter = || down(Key::Named(Named::Enter), None);
    let mut rig = rig(3);
    to_entry(&mut rig);
    rig.together(&[letter("a"), enter(), letter("b"), letter("c")]);
    rig.frame();
    rig.frame();
    assert_eq!(rig.app.sent, ["a"]);
    assert_eq!(rig.app.draft.text().trim_end(), "bc");
    rig.together(&[enter(), enter()]);
    rig.frame();
    rig.frame();
    assert_eq!(rig.app.sent, ["a", "bc"]);
}

#[test]
fn enter_belongs_to_an_input_method_that_composes() {
    let mut rig = rig(3);
    to_entry(&mut rig);
    rig.write("One");
    let input = |event| Event::InputMethod(event);
    rig.send(input(input_method::Event::Opened));
    rig.send(input(input_method::Event::Preedit("ni".into(), None)));
    rig.named(Named::Enter);
    assert!(rig.app.sent.is_empty());
    rig.send(input(input_method::Event::Preedit(String::new(), None)));
    rig.send(input(input_method::Event::Commit("你".into())));
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent, ["One你"]);
}

#[test]
fn the_buttons_send_and_stop() {
    let mut rig = rig(3);
    let button = |rig: &mut Tested, name: &str| {
        let nodes = nodes(rig);
        let found = nodes.iter().find(|node| node.info.label == name);
        found.unwrap_or_else(|| panic!("no {name}")).clone()
    };
    assert!(button(&mut rig, "Send").info.state.disabled);
    to_entry(&mut rig);
    rig.write("One");
    let send = button(&mut rig, "Send");
    assert!(!send.info.state.disabled);
    rig.click(send.bounds.center());
    assert_eq!(rig.app.sent, ["One"]);
    rig.app.runs = true;
    rig.frame();
    let stop = button(&mut rig, "Stop");
    rig.click(stop.bounds.center());
    assert_eq!(rig.app.stopped, 1);
}

#[test]
fn escape_stops_an_answer_but_first_closes_the_names() {
    let mut rig = rig(3);
    rig.app.runs = true;
    rig.app.names = vec![Mention::new("1", "Anna"), Mention::new("2", "Ben")];
    to_entry(&mut rig);
    rig.write("@");
    rig.named(Named::Escape);
    assert_eq!(rig.app.stopped, 0);
    rig.named(Named::Escape);
    assert_eq!(rig.app.stopped, 1);
    rig.write(" @b");
    rig.named(Named::Enter);
    assert!(rig.app.sent.is_empty(), "it took the name");
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent, ["@ @Ben"]);
}

#[test]
fn it_can_be_drawn_in_every_design() {
    let mut rig = rig(50);
    for theme in [Theme::Light, Theme::Dark] {
        for scale in [1.0, 2.0] {
            let (size, dots) = rig.picture(&theme, scale);
            let dots = dots.as_chunks::<4>().0;
            let has = |role| {
                let Rgb([r, g, b]) = Colors::of(&theme).get(role);
                dots.iter().filter(|dot| dot[..3] == [r, g, b]).count()
            };
            // The grounds of both sides and the letters on them.
            let all = (size.width * size.height) as usize;
            assert!(has(Shade::Surface) > all / 20, "{theme:?} {scale}");
            assert!(has(Shade::Selection) > all / 100, "{theme:?} {scale}");
            assert!(has(Shade::Text) > 100, "{theme:?} {scale}");
        }
    }
}

#[test]
fn the_keyboard_shows_a_ring_and_leaves_the_messages_as_they_are() {
    let mut rig = rig(4);
    let (size, before) = rig.picture(&Theme::Light, 1.0);
    rig.named(Named::Tab);
    assert!(
        nodes(&mut rig)
            .iter()
            .any(|node| node.focused && node.info.label == "Messages")
    );
    let (_, after) = rig.picture(&Theme::Light, 1.0);
    let inner = 6..size.width as usize - 6;
    let (mut ring, mut inside) = (0, 0);
    for (at, (old, new)) in before.chunks(4).zip(after.chunks(4)).enumerate() {
        let (x, y) = (at % size.width as usize, at / size.width as usize);
        if old != new {
            let is_inside = inner.contains(&x) && (6..294).contains(&y);
            *(if is_inside { &mut inside } else { &mut ring }) += 1;
        }
    }
    assert!(ring > 1000, "only {ring} dots show the focus");
    assert_eq!(inside, 0, "dots of the messages that are different");
}

#[cfg(feature = "html")]
mod formats {
    use super::*;
    use crate::chat::reading;
    use crate::rich::doc::html_in::from_html;
    use crate::rich::{self, Rich};

    struct Read {
        rich: Rich,
        others: usize,
    }

    fn read_view(read: &Read) -> Element<'_, rich::Event> {
        let keys = Keys::new(read.others + 1, |at| at);
        let chat = Chat::new("Messages", keys, |at| {
            if at < read.others {
                return Post::text(Side::Own, "You", "Words of mine");
            }
            let content = reading(Side::Other, "Answer", &read.rich).on_event(|event| event);
            Post::new(Side::Other, "Mara", read.rich.document().to_text(), content)
        });
        Window::new(chat).into()
    }

    fn read(html: &str, others: usize) -> Rig<Read, rich::Event> {
        let rich = Rich::new(from_html(html).0);
        let update = |read: &mut Read, event| {
            if let rich::Event::Act(action) = event {
                read.rich.act(action);
            }
            Task::none()
        };
        let mut rig = Rig::new(Read { rich, others }, read_view, update, (400.0, 300.0));
        rig.picture(&Theme::Light, 1.0);
        rig.frame();
        rig
    }

    fn answer(rig: &mut Rig<Read, rich::Event>) -> Rectangle {
        let nodes = rig.result(access::tree()).unwrap_or_default();
        let is = |node: &&Node| node.info.role == Role::Field;
        nodes.iter().find(is).expect("the answer").bounds
    }

    /// Where a paragraph of the answer is.
    fn words(rig: &mut Rig<Read, rich::Event>, wanted: &str) -> Option<Rectangle> {
        let nodes = rig.result(access::tree()).unwrap_or_default();
        let mut nodes = nodes
            .into_iter()
            .filter(|node| node.info.role == Role::Paragraph);
        nodes
            .find(|node| node.info.label == wanted)
            .map(|node| node.bounds)
    }

    #[test]
    fn a_text_with_formats_is_as_high_as_it_needs() {
        let mut rig = read("<p>One</p>", 0);
        let one = answer(&mut rig).height;
        assert!(one > 10.0 && one < 40.0, "{one}");
        let mut rig = read(&"<p>One <b>two</b></p>".repeat(6), 0);
        assert!(answer(&mut rig).height > 5.0 * one);
        // The wheel goes on to the messages.
        let mut rig = read(&"<p>One</p>".repeat(60), 3);
        let before = answer(&mut rig).y;
        rig.wheel(MIDDLE, 1.0);
        assert!(answer(&mut rig).y > before);
    }

    #[test]
    fn what_is_marked_stays_while_the_text_grows() {
        let mut rig = read("<p>One</p><p>Two words</p>", 0);
        let at = words(&mut rig, "Two words").expect("them").center();
        rig.click(at);
        rig.click(at);
        let marked = rig.app.rich.copy(true).expect("a word");
        for more in ["", " and", " and <b>more</b></p><p>Three"] {
            let html = format!("<p>One</p><p>Two words{more}</p>");
            rig.app.rich.renew(from_html(&html).0);
            rig.frame();
            assert_eq!(rig.app.rich.copy(true).as_ref(), Some(&marked));
        }
        assert!(rig.app.rich.document().to_text().contains("Three"));
        assert!(words(&mut rig, "Three").is_some());
        // Another text has nothing marked.
        rig.app
            .rich
            .renew(from_html("<p>Uno</p><p>Dos palabras</p>").0);
        assert_eq!(rig.app.rich.copy(true), None);
        rig.app.rich.renew(from_html("<p>Uno</p>").0);
        rig.frame();
    }

    #[test]
    fn nothing_moves_under_the_hand_that_marks() {
        let mut rig = read(&"<p>One word</p>".repeat(20), 3);
        let place = answer(&mut rig);
        rig.hold(MIDDLE, Button::Left);
        let html = "<p>One word</p>".repeat(26);
        rig.app.rich.renew(from_html(&html).0);
        rig.frame();
        assert_eq!(answer(&mut rig).y, place.y);
        rig.let_go(Button::Left);
        assert_eq!(answer(&mut rig).y, place.y, "and not when it is let go");
    }
}

use std::time::{Duration, Instant};

use iced_core::keyboard::{Key, key::Named};
use iced_core::window::RedrawRequest;
use iced_core::{Event as Input, Length, Point, mouse};
use iced_runtime::Task;
use iced_widget::{column, container, scrollable, space, stack, text_input};
use rcubes_test::{Element, Rig};

use super::toast::Does;
use super::*;
use crate::access::{self, Node};
use crate::focus::{HELD, Marked, Stop, Window};
use crate::theme::{Colors, Density};

#[derive(Default)]
struct App {
    /// The program's clock, which a test moves on.
    now: Option<Instant>,
    notices: Vec<(Kind, &'static str)>,
    open: bool,
    progress: Option<Amount>,
    /// So much stands above the progress.
    above: f32,
    count: usize,
    toasts: Toasts<&'static str>,
    done: Vec<&'static str>,
    text: String,
}

#[derive(Debug, Clone)]
enum Message {
    Text(String),
    Open,
    Did(&'static str),
    Toast(Event),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Text(text) => app.text = text,
        Message::Open => app.open = !app.open,
        Message::Did(what) => app.done.push(what),
        Message::Toast(event) => {
            let now = app.now.unwrap();
            app.done.extend(app.toasts.update(event, now));
        }
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let notices = app.notices.iter().map(|(kind, words)| {
        Notice::new(*kind, format!("{kind:?}"), *words)
            .action(Marked::parse("Show"), Message::Did(words))
    });
    let bar = Bar::new(notices)
        .more(|count| format!("and {count} more"), app.open, Message::Open)
        .close("Put away", Message::Did("away"));
    let progress = app.progress.map(|amount| {
        let progress = Progress::new("Saving", amount).words("2 minutes left");
        progress.button(Marked::parse("Cancel"), Message::Did("cancel"))
    });
    let field = text_input("", &app.text).on_input(Message::Text).id("work");
    let page = column![
        bar,
        collapsible(
            "Details",
            app.open.then(|| iced_widget::text("Inside").into()),
            Density::Normal,
            Message::Open
        ),
        badge(app.count, 99, "unread"),
        Stop::field(field, "Work"),
        space().height(app.above),
        progress,
    ];
    let toast = app.toasts.view("Close", Density::Normal, Message::Toast);
    let page = scrollable(page).width(Length::Fill).height(Length::Fill);
    Window::new(stack![page, toast]).into()
}

fn rig(mut app: App) -> Rig<App, Message> {
    let now = Instant::now();
    app.now = Some(now);
    let mut rig = Rig::new(app, view, update, (700.0, 400.0));
    rig.now = now;
    rig
}

/// Lets the time pass for the program and the window.
fn wait(rig: &mut Rig<App, Message>, time: Duration) -> RedrawRequest {
    rig.now += time;
    rig.app.now = Some(rig.now);
    rig.frame()
}

fn say(rig: &mut Rig<App, Message>, words: &str, action: &'static str) {
    let toast = Toast::new(words).action(Marked::parse("&Undo"), action);
    let now = rig.app.now.unwrap();
    rig.app.toasts.push(toast, now);
    rig.frame();
}

fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn node(rig: &mut Rig<App, Message>, label: &str) -> Node {
    let mut all = nodes(rig).into_iter();
    all.find(|node| node.info.label == label).expect("is there")
}

fn focused(rig: &mut Rig<App, Message>) -> String {
    let mut all = nodes(rig).into_iter().filter(|node| node.focused);
    all.next().map(|node| node.info.label).unwrap_or_default()
}

fn work(rig: &mut Rig<App, Message>) {
    for _ in 0..9 {
        if focused(rig) == "Work" {
            return;
        }
        rig.named(Named::Tab);
    }
    panic!("Tab does not reach the field");
}

fn alt_u(rig: &mut Rig<App, Message>) {
    rig.press(Key::Character("u".into()), HELD);
}

const SECOND: Duration = Duration::from_secs(1);

#[test]
fn the_most_important_comes_first() {
    let mut rig = rig(App {
        notices: vec![
            (Kind::Info, "new"),
            (Kind::Danger, "failed"),
            (Kind::Warning, "late"),
            (Kind::Danger, "failed too"),
        ],
        ..App::default()
    });
    let said = |rig: &mut Rig<App, Message>| {
        let all = nodes(rig).into_iter();
        let said = all.filter(|node| node.info.role == access::Role::Status);
        said.map(|node| node.info.label).collect::<Vec<_>>()
    };
    assert_eq!(said(&mut rig), ["failed"]);
    let first = node(&mut rig, "failed").info;
    assert_eq!(first.description.as_deref(), Some("Danger"));
    assert_eq!(
        node(&mut rig, "and 3 more").info.state.expanded,
        Some(false)
    );
    let more = rig.find("and 3 more");
    rig.click(more);
    assert_eq!(said(&mut rig), ["failed", "failed too", "late", "new"]);
    assert_eq!(node(&mut rig, "and 3 more").info.state.expanded, Some(true));
}

#[test]
fn a_bar_without_notices_has_no_height_and_keeps_the_page() {
    let mut rig = rig(App::default());
    let alone = node(&mut rig, "Details").bounds.y;
    assert_eq!(alone, 0.0);
    work(&mut rig);
    rig.app.notices = vec![(Kind::Info, "new")];
    rig.frame();
    assert_eq!(focused(&mut rig), "Work");
    assert!(node(&mut rig, "Details").bounds.y > 24.0);
    assert!(
        !nodes(&mut rig)
            .iter()
            .any(|node| node.info.label == "and 0 more")
    );
}

#[test]
fn the_keyboard_reaches_every_button_of_the_bar_also_in_a_narrow_window() {
    for width in [700.0, 260.0] {
        let mut rig = rig(App {
            notices: vec![(Kind::Info, "new"), (Kind::Warning, "late")],
            ..App::default()
        });
        rig.resize((width, 400.0));
        let mut seen = Vec::new();
        for _ in 0..4 {
            rig.named(Named::Tab);
            seen.push(focused(&mut rig));
        }
        seen.sort();
        assert_eq!(seen, ["Details", "Put away", "Show", "and 1 more"]);
    }
}

#[test]
fn a_kind_is_known_without_its_colour() {
    let mut icons = Kind::ALL.map(|kind| kind.icon().glyph()).to_vec();
    icons.sort_unstable();
    icons.dedup();
    assert_eq!(icons.len(), Kind::ALL.len());
    for colors in Colors::ALL {
        for kind in Kind::ALL {
            let contrast = kind.color(&colors).contrast(colors.get(Role::Surface));
            assert!(contrast >= crate::theme::TEXT, "{kind:?}");
        }
    }
}

#[test]
fn toasts_wait_for_each_other() {
    let mut rig = rig(App::default());
    say(&mut rig, "one", "undo one");
    wait(&mut rig, SECOND);
    say(&mut rig, "two", "undo two");
    assert_eq!(rig.app.toasts.shown(), Some("one"));
    assert_eq!(
        wait(&mut rig, SECOND),
        RedrawRequest::At(rig.now + STANDS - 2 * SECOND),
        "one frame, when its time is over"
    );
    wait(&mut rig, STANDS - 2 * SECOND);
    assert_eq!(rig.app.toasts.shown(), Some("two"));
    wait(&mut rig, STANDS - SECOND);
    assert_eq!(rig.app.toasts.shown(), Some("two"), "it has all its time");
    assert_eq!(wait(&mut rig, SECOND), RedrawRequest::Wait);
    assert_eq!(rig.app.toasts.shown(), None);
    assert!(rig.app.done.is_empty());
}

#[test]
fn a_late_event_does_not_meet_the_next_toast() {
    let mut toasts = Toasts::default();
    let now = Instant::now();
    toasts.push(Toast::new("one").action(Marked::parse("Undo"), 1), now);
    toasts.push(Toast::new("two").action(Marked::parse("Undo"), 2), now);
    let act = Event {
        toast: 0,
        does: Does::Act,
    };
    assert_eq!(toasts.update(act, now), Some(1));
    assert_eq!(toasts.update(act, now), None);
    assert_eq!(toasts.shown(), Some("two"));
    toasts.clear();
    assert_eq!(toasts.shown(), None);
    toasts.push(Toast::new("three"), now);
    assert_eq!(toasts.update(Event { toast: 1, ..act }, now), None);
    assert_eq!(toasts.shown(), Some("three"));
}

#[test]
fn the_time_stands_still_under_the_pointer() {
    let mut rig = rig(App::default());
    say(&mut rig, "one", "undo");
    wait(&mut rig, 5 * SECOND);
    let at = rig.find("one");
    rig.point(at);
    assert_eq!(wait(&mut rig, 60 * SECOND), RedrawRequest::Wait);
    assert_eq!(rig.app.toasts.shown(), Some("one"));
    rig.point(Point::ORIGIN);
    wait(&mut rig, 2 * SECOND);
    assert_eq!(rig.app.toasts.shown(), Some("one"), "3 seconds were left");
    wait(&mut rig, SECOND);
    assert_eq!(rig.app.toasts.shown(), None);
}

#[test]
fn the_pointer_that_leaves_the_window_lets_it_go() {
    let mut rig = rig(App::default());
    say(&mut rig, "one", "undo");
    let at = rig.find("one");
    rig.point(at);
    rig.point(Point::new(-1.0, -1.0));
    rig.send(Input::Mouse(mouse::Event::CursorLeft));
    wait(&mut rig, STANDS);
    assert_eq!(rig.app.toasts.shown(), None);
}

#[test]
fn a_toast_leaves_the_focus_where_it_is_and_waits_for_it() {
    let mut rig = rig(App::default());
    work(&mut rig);
    say(&mut rig, "one", "undo one");
    say(&mut rig, "two", "undo two");
    assert_eq!(focused(&mut rig), "Work");
    rig.write("u");
    assert_eq!(rig.app.text, "u");
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Undo");
    wait(&mut rig, 60 * SECOND);
    assert_eq!(rig.app.toasts.shown(), Some("one"));
    rig.named(Named::Enter);
    assert_eq!(rig.app.done, ["undo one"]);
    assert_eq!(rig.app.toasts.shown(), Some("two"));
    assert_eq!(focused(&mut rig), "Work", "it is not on the next Undo");
    wait(&mut rig, STANDS);
    assert_eq!(rig.app.toasts.shown(), None);
}

#[test]
fn the_work_goes_on_when_an_operation_takes_the_focus_from_a_toast() {
    use iced_core::widget::operation::focusable::{focus, focus_next, unfocus};
    let back = |leave: &dyn Fn(&mut Rig<App, Message>)| {
        let mut rig = rig(App::default());
        work(&mut rig);
        say(&mut rig, "one", "undo one");
        rig.named(Named::Tab);
        assert_eq!(focused(&mut rig), "Undo");
        leave(&mut rig);
        assert_eq!(focused(&mut rig), "Work");
    };
    back(&|rig| {
        rig.result::<()>(focus("nobody".into()));
    });
    back(&|rig| {
        rig.result::<()>(unfocus());
    });
    back(&|rig| {
        // After the last one iced gives it to nobody.
        for _ in 0..2 {
            rig.result::<()>(focus_next());
        }
    });
}

#[test]
fn a_letter_does_it_at_once_and_the_work_goes_on() {
    let mut rig = rig(App::default());
    work(&mut rig);
    say(&mut rig, "one", "undo one");
    alt_u(&mut rig);
    assert_eq!(rig.app.done, ["undo one"]);
    assert_eq!(rig.app.toasts.shown(), None);
    assert_eq!(focused(&mut rig), "Work");
    rig.write("on");
    assert_eq!(rig.app.text, "on");
}

#[test]
fn who_clicks_elsewhere_is_not_led_back() {
    let mut rig = rig(App::default());
    work(&mut rig);
    say(&mut rig, "one", "undo one");
    rig.named(Named::Tab);
    rig.click(Point::new(600.0, 200.0));
    assert_eq!(focused(&mut rig), "");
    wait(&mut rig, STANDS);
    assert_eq!(rig.app.toasts.shown(), None);
    assert_eq!(focused(&mut rig), "");
}

#[test]
fn an_unknown_length_moves_only_in_sight() {
    let next = |rig: &Rig<App, Message>| RedrawRequest::At(rig.now + Duration::from_millis(33));
    let mut rig = rig(App {
        progress: Some(Amount::Unknown),
        above: 900.0,
        ..App::default()
    });
    assert_eq!(wait(&mut rig, SECOND), RedrawRequest::Wait, "far below");
    rig.wheel(Point::new(100.0, 200.0), -99.0);
    let wish = wait(&mut rig, SECOND);
    assert_eq!(wish, next(&rig));
    for still in [Amount::Part(0.4), Amount::Part(f32::NAN), Amount::Done] {
        rig.app.progress = Some(still);
        assert_eq!(wait(&mut rig, SECOND), RedrawRequest::Wait, "{still:?}");
    }
    assert_eq!(rig.restless(), None);
}

#[test]
fn a_still_one_rests_and_is_told_from_every_share() {
    fn view((amount, still): &(Amount, bool)) -> Element<'_, ()> {
        Progress::new("Saving", *amount).still(*still).into()
    }
    let bar = |amount, still| {
        let mut rig = Rig::new((amount, still), view, |_, ()| Task::none(), (200.0, 40.0));
        let restless = rig.restless().is_some();
        let theme = crate::theme::Colors::LIGHT.theme("light");
        (restless, rig.picture(&theme, 2.0).1)
    };
    assert!(bar(Amount::Unknown, false).0, "it runs without a call");
    let (restless, dots) = bar(Amount::Unknown, true);
    assert!(!restless);
    for amount in [Amount::Part(0.0), Amount::Part(1.0), Amount::Done] {
        assert!(bar(amount, true).1 != dots, "{amount:?}");
        assert!(bar(amount, true) == bar(amount, false), "{amount:?}");
    }
}

#[test]
fn progress_says_what_it_is_and_can_be_cancelled() {
    let mut rig = rig(App {
        progress: Some(Amount::Part(0.4)),
        ..App::default()
    });
    let info = node(&mut rig, "Saving").info;
    assert_eq!(info.role, access::Role::Progress);
    assert_eq!(info.state.value.as_deref(), Some("2 minutes left"));
    let cancel = rig.find("Cancel");
    rig.click(cancel);
    assert_eq!(rig.app.done, ["cancel"]);
}

#[test]
fn a_badge_has_a_limit_and_tells_the_whole_number() {
    let mut rig = rig(App::default());
    for (count, shown) in [(0, None), (99, Some("99")), (100, Some("99+"))] {
        rig.app.count = count;
        let texts = rig.texts();
        let found = texts.iter().find(|(text, _)| text.starts_with("99"));
        assert_eq!(found.map(|(text, _)| text.as_str()), shown);
        let mut said = nodes(&mut rig).into_iter();
        let said = said.find(|node| node.info.label == "unread");
        let value = said.and_then(|node| node.info.state.value);
        assert_eq!(value, shown.map(|_| count.to_string()));
    }
}

#[test]
fn a_header_opens_and_closes_with_the_keyboard() {
    let mut rig = rig(App::default());
    let open = |rig: &mut Rig<App, Message>| {
        let state = node(rig, "Details").info.state.expanded;
        let inside = rig.texts().iter().any(|(text, _)| text == "Inside");
        assert_eq!(state, Some(inside));
        inside
    };
    assert!(!open(&mut rig));
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(open(&mut rig));
    assert_eq!(focused(&mut rig), "Details");
    rig.named(Named::Space);
    assert!(!open(&mut rig));
}

#[test]
fn the_button_of_an_empty_pane_is_reached_in_a_low_one() {
    let view = |(): &()| -> Element<'_, ()> {
        let button = Some((Marked::parse("Add"), ()));
        let pane = empty("Nothing here yet", button, Density::Normal);
        Window::new(container(pane)).into()
    };
    let mut rig = Rig::new((), view, |(), ()| Task::none(), (300.0, 50.0));
    assert!(!rig.texts().iter().any(|(text, _)| text == "Add"));
    rig.named(Named::Tab);
    rig.find("Add");
}

#[test]
fn a_bar_of_the_program_is_only_the_bar_and_says_the_same() {
    fn view(amount: &Amount) -> Element<'_, ()> {
        let look = crate::look::Progress::new(iced_widget::progress_bar::primary);
        let bar = Progress::new("Saving", *amount)
            .words("2 minutes left")
            .button(Marked::parse("Cancel"), ())
            .look(look.girth(6.0).length(90));
        container(bar).padding(10).into()
    }
    let blue = |amount| {
        let mut rig = Rig::new(amount, view, |_, ()| Task::none(), (200.0, 40.0));
        assert!(rig.texts().is_empty(), "{:?}", rig.texts());
        let node = rig.result(access::tree()).expect("a tree").swap_remove(0);
        assert_eq!(node.info.role, access::Role::Progress);
        assert_eq!(node.info.label, "Saving");
        assert_eq!(node.info.state.value.as_deref(), Some("2 minutes left"));
        assert_eq!((node.bounds.width, node.bounds.height), (90.0, 6.0));
        assert_eq!(rig.restless(), None);
        let theme = iced_core::Theme::Light;
        let fill = theme.palette().primary.into_rgba8();
        let (size, dots) = rig.picture(&theme, 1.0);
        let row = &dots[size.width as usize * 4 * 13..][..size.width as usize * 4];
        row.as_chunks::<4>()
            .0
            .iter()
            .filter(|dot| **dot == fill)
            .count()
    };
    assert_eq!(blue(Amount::Part(0.0)), 0);
    assert_eq!(blue(Amount::Unknown), 0);
    let half = blue(Amount::Part(0.5));
    assert!((43..=45).contains(&half), "{half}");
    assert!(blue(Amount::Done) >= 88);
}

#[cfg(feature = "ring")]
mod rings {
    use std::time::Duration;

    use iced_core::window::RedrawRequest;
    use iced_runtime::Task;
    use iced_widget::{column, scrollable, space};
    use rcubes_test::{Element, Rig};

    use crate::access::{self, Role};
    use crate::notice::{Amount, Ring, ring, spinner};
    use crate::theme::Colors;

    type Shown = Rig<Ring, ()>;

    fn rig(ring: Ring) -> Shown {
        fn view(ring: &Ring) -> Element<'_, ()> {
            ring.clone().into()
        }
        let mut rig = Rig::new(ring, view, |_, ()| Task::none(), (200.0, 30.0));
        rig.frame();
        rig
    }

    fn dots(rig: &mut Shown) -> Vec<u8> {
        rig.picture(&Colors::LIGHT.theme("light"), 2.0).1
    }

    #[test]
    fn a_spinner_goes_round_once_a_second() {
        let mut rig = rig(spinner("Loading"));
        let first = dots(&mut rig);
        for (after, same) in [(250, false), (500, false), (250, true)] {
            rig.now += Duration::from_millis(after);
            let RedrawRequest::At(next) = rig.frame() else {
                panic!("not as often as the screen can, and not never");
            };
            assert!(next - rig.now >= Duration::from_millis(30));
            assert_eq!(dots(&mut rig) == first, same, "{after}");
        }
    }

    #[test]
    fn only_a_spinner_in_sight_draws() {
        assert!(rig(spinner("Loading")).restless().is_some());
        let turned = [
            spinner("Loading").still(true),
            ring("Saving", Amount::Part(0.4)),
            ring("Saving", Amount::Done),
        ];
        for ring in turned {
            assert_eq!(rig(ring).restless(), None);
        }
        let view = |_: &()| -> Element<'_, ()> {
            let page = column![space().height(500), spinner("Loading")];
            scrollable(page).into()
        };
        let mut rig = Rig::new((), view, |(), ()| Task::none(), (200.0, 100.0));
        assert_eq!(rig.restless(), None, "below the end of the window");
        rig.wheel(iced_core::Point::new(20.0, 20.0), -100.0);
        assert!(rig.restless().is_some());
    }

    /// Each of them is another picture, also one that stands still and a share as long as its arc.
    #[test]
    fn they_are_told_from_each_other() {
        let shown = [
            spinner("").still(true),
            spinner(""),
            ring("", Amount::Part(0.75)),
            ring("", Amount::Part(0.0)),
            ring("", Amount::Part(1.0)),
            ring("", Amount::Done),
        ];
        let shown = shown.map(|ring| dots(&mut rig(ring)));
        for (at, one) in shown.iter().enumerate() {
            assert!(!shown[..at].contains(one), "{at}");
        }
        for (part, same) in [(f32::NAN, 3), (-1.0, 3), (7.0, 4)] {
            assert!(dots(&mut rig(ring("", Amount::Part(part)))) == shown[same]);
        }
    }

    #[test]
    fn the_words_are_told_also_when_they_do_not_show() {
        for alone in [false, true] {
            let mut shown = ring("Saving", Amount::Part(0.4)).words("40 %");
            if alone {
                shown = shown.alone();
            }
            let mut rig = rig(shown);
            assert_eq!(rig.texts().is_empty(), alone);
            let all = rig.result(access::tree()).unwrap_or_default();
            let [node] = all.as_slice() else {
                panic!("{all:?}");
            };
            assert_eq!(node.info.role, Role::Progress);
            assert_eq!(node.info.label, "Saving");
            assert_eq!(node.info.state.value.as_deref(), Some("40 %"));
        }
    }
}

#[test]
fn a_note_has_all_its_words_and_says_its_kind() {
    const WORDS: &str =
        "Locked while something plays. It opens again a short time after the last sound.";
    fn view(plain: &bool) -> Element<'_, ()> {
        let one = note(Kind::Warning, "Warning", WORDS);
        let one = if *plain { one.plain() } else { one };
        Window::new(column![one, space().height(1)]).into()
    }
    fn nodes(rig: &mut Rig<bool, ()>) -> Vec<Node> {
        rig.result(access::tree()).unwrap_or_default()
    }
    rcubes_test::load_font(crate::icon::FONT);
    let mut rig = Rig::new(false, view, |_, ()| Task::none(), (700.0, 400.0));
    let all = nodes(&mut rig);
    let [node] = &all[..] else {
        panic!("one thing to say: {all:?}");
    };
    assert_eq!(node.info.role, access::Role::Status);
    assert_eq!(node.info.label, WORDS);
    assert_eq!(node.info.description.as_deref(), Some("Warning"));
    let wide = node.bounds;
    rig.resize((160.0, 400.0));
    let narrow = nodes(&mut rig)[0].bounds;
    assert!(narrow.height > 2.0 * wide.height, "{wide:?} {narrow:?}");
    let with_sign = rig.texts().len();
    rig.app = true;
    rig.frame();
    assert_eq!(rig.texts().len(), with_sign - 1, "only the words");
    let all = [
        Colors::LIGHT,
        Colors::DARK,
        Colors::HIGH_CONTRAST,
        Colors::HIGH_CONTRAST_LIGHT,
    ];
    for colors in all {
        assert_eq!(rig.misfits(&colors.theme("test")), Vec::<String>::new());
    }
}

#[test]
fn a_list_opens_at_the_button_of_a_message() {
    use crate::float::Popover;
    use iced_runtime::Task;
    use iced_widget::text;

    let view = |open: &bool| -> rcubes_test::Element<'_, &'static str> {
        let open = *open;
        let choose = Notice::new(Kind::Info, "Information", "Two places fit");
        let other = Notice::new(Kind::Danger, "Error", "No network");
        let notices = [
            choose.action(Marked::parse("Choose"), "choose"),
            other.action(Marked::parse("Again"), "again"),
        ];
        let bar = Bar::new(notices).more(|_| "more".into(), true, "more");
        let bar = bar.at_action(move |message, button| match *message {
            "choose" => {
                let list = open.then(|| text("Berlin").into());
                Popover::new(button.expanded(open), "Places", list, "close").into()
            }
            _ => button.into(),
        });
        crate::focus::Window::new(bar).into()
    };
    let update = |open: &mut bool, message| {
        match message {
            "choose" => *open = true,
            "close" => *open = false,
            _ => {}
        }
        Task::none()
    };
    rcubes_test::load_font(crate::icon::FONT);
    let mut rig = rcubes_test::Rig::new(false, view, update, (700.0, 300.0));
    let again = rig.find("Again");
    rig.click(again);
    assert!(!rig.app);
    let choose = rig.find("Choose");
    rig.click(choose);
    rig.frame();
    let place = rig.find("Berlin");
    assert!(place.y > choose.y, "below the button");
    rig.named(iced_core::keyboard::key::Named::Escape);
    assert!(!rig.app);
}

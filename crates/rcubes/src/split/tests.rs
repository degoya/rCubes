use std::ops::RangeInclusive;
use std::time::Duration;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::widget::{Id, Operation};
use iced_core::{Color, Event, Length, Point, Rectangle, Size, Theme, touch, window};
use iced_runtime::Task;
use iced_widget::{button, row, space};
use rcubes_test::{Element, Rig};

use super::{At, Split};
use crate::access::{self, Node, Role};
use crate::focus::Window;
use crate::look::{self, Focus};

/// The least of both parts.
const LEAST: f32 = 240.0;

struct App {
    at: At,
    stacked: bool,
    usual: At,
    most: f32,
    least: f32,
    fixed: [Option<f32>; 2],
    shares: Option<RangeInclusive<f32>>,
    look: look::Split,
    changes: u32,
    ends: u32,
    pressed: u32,
}

impl App {
    fn new(at: At) -> Self {
        Self {
            at,
            stacked: false,
            usual: at,
            most: f32::INFINITY,
            least: LEAST,
            fixed: [None; 2],
            shares: None,
            look: look::Split::default(),
            changes: 0,
            ends: 0,
            pressed: 0,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Moved(At),
    Stored,
    Pressed,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Moved(at) => {
            app.at = at;
            app.changes += 1;
        }
        Message::Stored => app.ends += 1,
        Message::Pressed => app.pressed += 1,
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let part = |id: &'static str| {
        // no-keyboard: only to see who gets the pointer
        let inside = button(space().width(Length::Fill).height(Length::Fill));
        iced_widget::container(inside.on_press(Message::Pressed)).id(id)
    };
    let split = Split::new(
        "Files and preview",
        part("one"),
        part("two"),
        app.at,
        Message::Moved,
    );
    let split = split
        .least(app.least, app.least)
        .most(app.most, f32::INFINITY)
        .usual(app.usual)
        .on_end(Message::Stored)
        .look(app.look.clone());
    let split = if app.stacked { split.stacked() } else { split };
    let [before, behind] = app.fixed;
    let split = match before {
        Some(size) => split.before(part("before"), size),
        None => split,
    };
    let split = match behind {
        Some(size) => split.behind(part("behind"), size),
        None => split,
    };
    let split = match &app.shares {
        Some(shares) => split.shares(shares.clone()),
        None => split,
    };
    Window::new(split).into()
}

type Tested = Rig<App, Message>;

/// 1000 for the parts and 8 for the gap.
fn rig(app: App) -> Tested {
    let size = Size::new(1008.0, 1008.0);
    Rig::new(app, view, update, size)
}

fn border(rig: &mut Tested) -> Node {
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let mut all = nodes.into_iter();
    all.find(|node| node.info.role == Role::Splitter)
        .expect("a border")
}

fn place(rig: &mut Tested) -> Rectangle {
    border(rig).bounds
}

/// Presses at the middle of the border, goes `by` and lets go.
fn drag(rig: &mut Tested, by: f32) {
    let from = place(rig).center();
    rig.hold(from, Button::Left);
    rig.point(from + iced_core::Vector::new(by, 0.0));
    rig.let_go(Button::Left);
}

fn split(at: At, room: f32) -> f32 {
    let none = |()| space().into();
    let one: Element<'_, At> = none(());
    let split = Split::new("", one, none(()), at, |at| at).least(LEAST, LEAST);
    split.first(at, room)
}

#[test]
fn each_part_keeps_its_least() {
    assert_eq!(split(At::Share(0.612), 1000.0), 612.0);
    assert_eq!(split(At::Share(0.1), 1000.0), 240.0);
    assert_eq!(split(At::Share(0.9), 1000.0), 760.0);
    assert_eq!(split(At::First(300.0), 1000.0), 300.0);
    assert_eq!(split(At::Second(300.0), 1000.0), 700.0);
    assert_eq!(split(At::Second(3000.0), 1000.0), 240.0);
    // Too narrow for both: they share it as their least widths do.
    for at in [At::Share(0.3), At::First(900.0), At::Second(0.0)] {
        assert_eq!(split(at, 400.0), 200.0, "{at:?}");
    }
    assert_eq!(split(At::Share(f32::NAN), 1000.0), 500.0, "the middle");
    assert_eq!(split(At::First(f32::INFINITY), 1000.0), 500.0);
    assert_eq!(split(At::First(100.0), 0.0), 0.0);
}

#[test]
fn a_drag_moves_the_border_and_is_stored_once() {
    let mut rig = rig(App::new(At::Share(0.5)));
    assert_eq!(place(&mut rig).x, 500.0);
    let from = Point::new(502.0, 300.0);
    rig.hold(from, Button::Left);
    rig.let_go(Button::Left);
    assert_eq!((rig.app.changes, rig.app.ends), (0, 0), "nothing moved");

    // Elsewhere, or it would be a double click.
    rig.hold(Point::new(502.0, 700.0), Button::Left);
    rig.point(Point::new(560.0, 300.0));
    rig.point(Point::new(602.0, 300.0));
    assert_eq!(rig.app.at, At::Share(0.6));
    assert_eq!(rig.app.ends, 0, "still held");
    rig.point(Point::new(5000.0, 300.0));
    assert_eq!(rig.app.at, At::Share(0.76), "the other part keeps its own");
    rig.point(Point::new(602.0, 300.0));
    rig.let_go(Button::Left);
    assert_eq!((rig.app.at, rig.app.ends), (At::Share(0.6), 1));
    rig.point(Point::new(700.0, 300.0));
    assert_eq!(rig.app.at, At::Share(0.6), "let go");
    assert_eq!(rig.app.pressed, 0, "the parts get nothing of it");
}

#[test]
fn a_fixed_size_stays_when_the_window_changes() {
    for (at, first) in [(At::First(300.0), 300.0), (At::Second(300.0), 700.0)] {
        let mut rig = rig(App::new(at));
        assert_eq!(place(&mut rig).x, first);
        drag(&mut rig, 40.0);
        assert_eq!(place(&mut rig).x, first + 40.0);
        let stored = rig.app.at;
        assert_eq!(
            stored.value(),
            if first == 300.0 { 340.0 } else { 260.0 },
            "{stored:?}"
        );
        // A small window does not make it forget.
        rig.resize(Size::new(508.0, 400.0));
        assert!(place(&mut rig).x <= 260.0);
        assert_eq!(rig.app.at, stored);
        rig.resize(Size::new(1008.0, 400.0));
        assert_eq!(place(&mut rig).x, first + 40.0);
    }
}

#[test]
fn it_goes_no_farther_than_the_most() {
    let mut app = App::new(At::First(300.0));
    app.most = 400.0;
    let mut rig = rig(app);
    drag(&mut rig, 300.0);
    assert_eq!(rig.app.at, At::First(400.0));
}

#[test]
fn a_double_click_brings_it_back() {
    let mut rig = rig(App::new(At::Share(0.5)));
    drag(&mut rig, 100.0);
    assert_eq!((rig.app.at, rig.app.ends), (At::Share(0.6), 1));
    let at = place(&mut rig).center();
    rig.click(at);
    assert_eq!(rig.app.at, At::Share(0.6), "one click after a drag");
    rig.click(at);
    assert_eq!((rig.app.at, rig.app.ends), (At::Share(0.5), 2));
}

#[test]
fn a_finger_takes_it_beside_the_gap_and_a_second_one_does_not_disturb() {
    let mut rig = rig(App::new(At::Share(0.5)));
    let (one, two) = (touch::Finger(1), touch::Finger(2));
    let at = |x| Point::new(x, 300.0);
    let send = |rig: &mut Tested, event| rig.send(Event::Touch(event));
    let down = |id, position| touch::Event::FingerPressed { id, position };
    send(&mut rig, down(one, at(493.0)));
    let position = at(593.0);
    send(&mut rig, touch::Event::FingerMoved { id: one, position });
    assert_eq!(rig.app.at, At::Share(0.6));
    let position = at(900.0);
    send(&mut rig, touch::Event::FingerMoved { id: two, position });
    assert_eq!(rig.app.at, At::Share(0.6));
    let position = at(593.0);
    send(&mut rig, touch::Event::FingerLifted { id: one, position });
    assert_eq!((rig.app.ends, rig.app.pressed), (1, 0));
    // The mouse has the gap alone.
    rig.click(at(593.0));
    assert_eq!((rig.app.changes, rig.app.pressed), (1, 1));
}

#[test]
fn the_keys_move_it_and_rest_before_it_is_stored() {
    let mut rig = rig(App::new(At::First(300.0)));
    let go = |rig: &mut Tested, key, modifiers| {
        rig.press(Key::Named(key), modifiers);
        rig.app.at.value()
    };
    let none = Modifiers::empty();
    assert_eq!(go(&mut rig, Named::ArrowRight, none), 300.0, "no focus");
    rig.named(Named::Tab);
    assert!(border(&mut rig).focused);
    assert_eq!(go(&mut rig, Named::ArrowRight, none), 308.0);
    assert_eq!(go(&mut rig, Named::ArrowLeft, Modifiers::SHIFT), 307.0);
    assert_eq!(go(&mut rig, Named::PageDown, none), 387.0);
    assert_eq!(go(&mut rig, Named::PageUp, none), 307.0);
    assert_eq!(go(&mut rig, Named::ArrowUp, none), 307.0, "not this way");
    assert_eq!(go(&mut rig, Named::Home, none), 240.0);
    assert_eq!(go(&mut rig, Named::ArrowLeft, none), 240.0);
    assert_eq!(go(&mut rig, Named::End, none), 760.0);
    assert_eq!(go(&mut rig, Named::Delete, none), 300.0);
    assert_eq!(rig.app.ends, 1, "the key that did nothing came between");
    rig.frame();
    rig.now += Duration::from_millis(600);
    rig.frame();
    assert_eq!(rig.app.ends, 2, "one thing to undo");
    assert_eq!(border(&mut rig).info.state.value.as_deref(), Some("300"));
}

#[test]
fn the_keys_of_the_second_part_go_the_same_way() {
    let mut rig = rig(App::new(At::Second(300.0)));
    rig.named(Named::Tab);
    let x = place(&mut rig).x;
    rig.named(Named::ArrowRight);
    assert_eq!(place(&mut rig).x, x + 8.0);
    rig.named(Named::Home);
    assert_eq!(place(&mut rig).x, 240.0);
}

#[test]
fn a_share_moves_by_hundredths() {
    let mut rig = rig(App::new(At::Share(0.5)));
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.at, At::Share(0.51));
    rig.press(Key::Named(Named::ArrowLeft), Modifiers::SHIFT);
    assert_eq!(rig.app.at, At::Share(0.509));
    assert_eq!(border(&mut rig).info.state.value.as_deref(), Some("51 %"));
}

#[test]
fn escape_ends_a_drag_as_if_it_had_not_been() {
    let mut rig = rig(App::new(At::Share(0.5)));
    let from = place(&mut rig).center();
    rig.hold(from, Button::Left);
    rig.point(Point::new(650.0, 300.0));
    assert_ne!(rig.app.at, At::Share(0.5));
    rig.named(Named::Escape);
    assert_eq!(rig.app.at, At::Share(0.5));
    rig.point(Point::new(700.0, 300.0));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.at, At::Share(0.5));
}

#[test]
fn stacked_parts_go_up_and_down() {
    let mut app = App::new(At::First(300.0));
    app.stacked = true;
    let mut rig = rig(app);
    let at = place(&mut rig);
    assert_eq!((at.y, at.height, at.width), (300.0, 8.0, 1008.0));
    rig.hold(at.center(), Button::Left);
    rig.point(at.center() + iced_core::Vector::new(80.0, 25.0));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.at, At::First(325.0));
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.at, At::First(333.0));
}

#[test]
fn another_button_and_a_program_with_its_own_keys_leave_it_alone() {
    let mut app = App::new(At::Share(0.5));
    app.look = look::Split::new(|_, _| None).focus(Focus::Program);
    let mut rig = rig(app);
    let from = place(&mut rig).center();
    rig.hold(from, Button::Right);
    rig.point(Point::new(700.0, 300.0));
    rig.let_go(Button::Right);
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    assert!(!border(&mut rig).focused);
    assert_eq!(rig.app.changes, 0);
}

#[test]
fn the_parts_fill_their_room_and_the_border_is_walked_between_them() {
    use crate::focus::Stop;
    let update = |_: &mut (), _: Message| Task::none();
    let view = |(): &()| -> Element<'_, Message> {
        let stop = |label: &'static str| {
            let face = button(label).on_press(Message::Pressed);
            row![Stop::button(face, label, Some(Message::Pressed))]
        };
        let split = Split::new("Border", stop("A"), stop("B"), At::Share(0.5), |at| {
            Message::Moved(at)
        });
        Window::new(split).into()
    };
    let mut rig = Rig::new((), view, update, Size::new(408.0, 200.0));
    let mut order = Vec::new();
    for _ in 0..3 {
        rig.named(Named::Tab);
        let nodes = rig.result(access::tree()).unwrap_or_default();
        order.extend(nodes.into_iter().filter(|node| node.focused));
    }
    let order: Vec<_> = order.iter().map(|node| &*node.info.label).collect();
    assert_eq!(order, ["A", "Border", "B"]);
}

#[test]
fn it_is_drawn_only_when_something_changes() {
    let mut rig = rig(App::new(At::Share(0.5)));
    assert_eq!(rig.frame(), iced_core::window::RedrawRequest::Wait);
    let picture = |rig: &mut Tested| rig.picture(&Theme::Light, 1.0).1;
    let before = picture(&mut rig);
    let at = place(&mut rig).center();
    rig.point(at);
    assert_ne!(picture(&mut rig), before, "the line under the pointer");
}

#[test]
fn the_border_follows_its_own_finger_when_two_move_in_one_frame() {
    let mut rig = rig(App::new(At::Share(0.5)));
    let (one, two) = (touch::Finger(1), touch::Finger(2));
    let at = |x| Point::new(x, 300.0);
    let (id, position) = (one, at(504.0));
    rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
    let moves = [(one, at(604.0)), (two, at(900.0))];
    rig.together(
        &moves.map(|(id, position)| Event::Touch(touch::Event::FingerMoved { id, position })),
    );
    assert_eq!(rig.app.at, At::Share(0.6));
}

#[test]
fn what_does_not_move_the_border_is_not_told() {
    // Too narrow for both, and then stored where there is no room now.
    for (width, at) in [(408.0, At::First(300.0)), (1008.0, At::First(900.0))] {
        let mut rig = rig(App::new(at));
        rig.app.usual = At::First(500.0);
        rig.resize(Size::new(width, 1008.0));
        drag(&mut rig, 60.0);
        rig.named(Named::Tab);
        rig.named(Named::ArrowRight);
        rig.named(Named::End);
        assert_eq!((rig.app.at, rig.app.changes), (at, 0), "{width}");
        rig.named(Named::Delete);
        assert_eq!(rig.app.at, At::First(500.0), "that was asked for");
    }
}

#[test]
fn a_window_that_loses_the_keyboard_ends_a_drag() {
    let mut rig = rig(App::new(At::Share(0.5)));
    let from = place(&mut rig).center();
    rig.hold(from, Button::Left);
    rig.point(Point::new(604.0, 300.0));
    let at = rig.app.at;
    rig.send(Event::Window(window::Event::Unfocused));
    assert_eq!(rig.app.ends, 1);
    rig.point(Point::new(700.0, 300.0));
    assert_eq!((rig.app.at, rig.app.ends), (at, 1));
}

#[test]
fn escape_undoes_a_drag_in_a_dialog_and_leaves_it_open() {
    fn view(app: &App) -> Element<'_, Message> {
        let part = || space().width(Length::Fill).height(Length::Fill);
        let split = Split::new("Border", part(), part(), app.at, Message::Moved);
        let inside = iced_widget::container(split).height(200);
        let open = crate::layout::dialog("Parts", inside).close("Close", Message::Pressed);
        Window::new(crate::layout::over("A page", [open])).into()
    }
    rcubes_test::load_font(crate::icon::FONT);
    let mut rig = Rig::new(App::new(At::Share(0.5)), view, update, (800.0, 400.0));
    crate::clock::pass(crate::focus::PAUSE);
    let from = place(&mut rig).center();
    rig.hold(from, Button::Left);
    rig.point(from + iced_core::Vector::new(60.0, 0.0));
    assert_ne!(rig.app.at, At::Share(0.5));
    rig.named(Named::Escape);
    assert_eq!((rig.app.at, rig.app.pressed), (At::Share(0.5), 0));
    rig.named(Named::Escape);
    assert_eq!(rig.app.pressed, 1, "then it closes");
}

/// Where the two parts and what keeps its size lie: from where, and how long, in the order in which
/// they are seen.
fn spans(rig: &mut Tested) -> Vec<(f32, f32)> {
    #[derive(Default)]
    struct Found(Vec<Rectangle>);
    impl Operation for Found {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
            visit(self);
        }
        fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
            if ["one", "before", "behind", "two"]
                .map(Id::new)
                .iter()
                .any(|known| id == Some(known))
            {
                self.0.push(bounds);
            }
        }
    }
    let mut found = Found::default();
    rig.operate(&mut found);
    let stacked = rig.app.stacked;
    let span = |place: Rectangle| {
        if stacked {
            (place.y, place.height)
        } else {
            (place.x, place.width)
        }
    };
    found.0.into_iter().map(span).collect()
}

/// With 60 beside the gap the two parts share 940 of 1008.
#[test]
fn what_keeps_its_size_does_not_count_for_the_share() {
    for stacked in [false, true] {
        let shown = |fixed| {
            let mut app = App::new(At::Share(0.5));
            (app.fixed, app.stacked) = (fixed, stacked);
            let mut rig = rig(app);
            let grip = place(&mut rig);
            let grip = if stacked { grip.y } else { grip.x };
            (grip, spans(&mut rig))
        };
        let (grip, all) = shown([Some(60.0), None]);
        assert_eq!(grip, 530.0);
        assert_eq!(all, [(0.0, 470.0), (470.0, 60.0), (538.0, 470.0)]);
        let (grip, all) = shown([None, Some(60.0)]);
        assert_eq!(grip, 470.0);
        assert_eq!(all, [(0.0, 470.0), (478.0, 60.0), (538.0, 470.0)]);
        let (grip, all) = shown([Some(60.0), Some(40.0)]);
        assert_eq!(grip, 510.0);
        let wanted = [(0.0, 450.0), (450.0, 60.0), (518.0, 40.0), (558.0, 450.0)];
        assert_eq!(all, wanted);
    }
}

#[test]
fn a_part_of_so_many_dots_is_the_part_alone() {
    for (at, first) in [(At::First(300.0), 300.0), (At::Second(300.0), 640.0)] {
        for fixed in [[Some(60.0), None], [None, Some(60.0)]] {
            let mut app = App::new(at);
            app.fixed = fixed;
            let spans = spans(&mut rig(app));
            assert_eq!((spans[0].1, spans[2].1), (first, 940.0 - first), "{at:?}");
        }
    }
}

#[test]
fn what_keeps_its_size_gives_way_last() {
    // How long all four are at each width, and the gap is 8.
    for (width, wanted) in [
        (1108.0, [500.0, 60.0, 40.0, 500.0]),
        (508.0, [200.0, 60.0, 40.0, 200.0]),
        (108.0, [0.0, 60.0, 40.0, 0.0]),
        (58.0, [0.0, 30.0, 20.0, 0.0]),
        (8.0, [0.0; 4]),
        (5.0, [0.0; 4]),
    ] {
        for stacked in [false, true] {
            let mut app = App::new(At::Share(0.5));
            (app.fixed, app.stacked) = ([Some(60.0), Some(40.0)], stacked);
            let mut rig = rig(app);
            rig.resize(if stacked {
                Size::new(300.0, width)
            } else {
                Size::new(width, 300.0)
            });
            let spans = spans(&mut rig);
            let long: Vec<_> = spans.iter().map(|(_, long)| *long).collect();
            let close = long.iter().zip(wanted);
            let mut close = close.map(|(long, wanted)| (long - wanted).abs() < 0.01);
            assert!(close.all(|close| close), "{width}: {long:?}");
            let end = spans.iter().map(|(from, long)| from + long);
            assert!(
                end.fold(0.0, f32::max) <= width + 0.01,
                "{width}: {spans:?}"
            );
        }
    }
    // What is no size is none.
    for size in [f32::NAN, -5.0] {
        let mut app = App::new(At::Share(0.5));
        app.fixed = [Some(size), None];
        assert_eq!(place(&mut rig(app)).x, 500.0);
    }
    let mut app = App::new(At::Share(0.5));
    app.fixed = [None, Some(f32::INFINITY)];
    assert_eq!(spans(&mut rig(app))[1], (8.0, 1000.0));
}

#[test]
fn a_drag_goes_with_the_pointer_beside_what_keeps_its_size() {
    for fixed in [[Some(60.0), None], [None, Some(60.0)]] {
        let mut app = App::new(At::Share(0.5));
        app.fixed = fixed;
        let mut rig = rig(app);
        let x = place(&mut rig).x;
        drag(&mut rig, 94.0);
        assert_eq!((rig.app.at, rig.app.ends), (At::Share(0.6), 1));
        assert_eq!(place(&mut rig).x, x + 94.0);
        // Its buttons work, up to the gap.
        let bar = spans(&mut rig)[1];
        rig.click(Point::new(bar.0 + 1.0, 300.0));
        rig.click(Point::new(bar.0 + bar.1 - 1.0, 500.0));
        assert_eq!((rig.app.pressed, rig.app.changes), (2, 1));
    }
}

#[test]
fn a_finger_presses_the_buttons_at_the_gap_and_takes_the_border_from_the_other_side() {
    let mut app = App::new(At::Share(0.5));
    app.fixed = [None, Some(60.0)];
    let mut rig = rig(app);
    let tap = |rig: &mut Tested, from: f32, by: f32| {
        let (id, y) = (touch::Finger(1), 300.0);
        let position = Point::new(from, y);
        rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
        let position = Point::new(from + by, y);
        rig.send(Event::Touch(touch::Event::FingerMoved { id, position }));
        rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
    };
    // The gap is from 470 to 478.
    tap(&mut rig, 480.0, 0.0);
    assert_eq!((rig.app.pressed, rig.app.changes), (1, 0));
    tap(&mut rig, 463.0, 94.0);
    assert_eq!((rig.app.at, rig.app.pressed), (At::Share(0.6), 1));
}

#[test]
fn a_share_has_limits_for_the_pointer_the_finger_the_keys_and_whoever_asks() {
    for stacked in [false, true] {
        let mut app = App::new(At::Share(0.5));
        (app.least, app.shares, app.stacked) = (0.0, Some(0.1..=0.9), stacked);
        app.fixed = [None, Some(60.0)];
        let mut rig = rig(app);
        let to = |along: f32| {
            if stacked {
                Point::new(300.0, along)
            } else {
                Point::new(along, 300.0)
            }
        };
        let from = place(&mut rig).center();
        for (goal, share) in [(5000.0, 0.9), (-5000.0, 0.1)] {
            rig.hold(from, Button::Left);
            rig.point(to(goal));
            assert_eq!(rig.app.at, At::Share(share));
            rig.named(Named::Escape);
            rig.let_go(Button::Left);
            assert_eq!(rig.app.at, At::Share(0.5));

            let (id, position) = (touch::Finger(1), from);
            rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
            let position = to(goal);
            rig.send(Event::Touch(touch::Event::FingerMoved { id, position }));
            assert_eq!(rig.app.at, At::Share(share));
            rig.named(Named::Escape);
            rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
        }
        rig.named(Named::Tab);
        let arrow = if stacked {
            Named::ArrowDown
        } else {
            Named::ArrowRight
        };
        for (key, share, told) in [(Named::End, 0.9, "90 %"), (Named::Home, 0.1, "10 %")] {
            rig.named(key);
            assert_eq!(rig.app.at, At::Share(share));
            assert_eq!(border(&mut rig).info.state.value.as_deref(), Some(told));
        }
        rig.named(Named::PageUp);
        assert_eq!(rig.app.at, At::Share(0.1), "no farther");
        rig.named(arrow);
        assert_eq!(rig.app.at, At::Share(0.11));
        // One that was stored before there were limits.
        rig.app.at = At::Share(0.02);
        rig.frame();
        let node = border(&mut rig);
        assert_eq!(node.info.state.value.as_deref(), Some("10 %"));
        let at = if stacked {
            node.bounds.y
        } else {
            node.bounds.x
        };
        assert!((at - 94.0).abs() < 0.01, "{at}");
    }
}

#[test]
fn sizes_win_over_shares() {
    let first = |least: [f32; 2], shares, at, room| {
        let part = || -> Element<'_, At> { space().into() };
        let split = Split::new("", part(), part(), at, |at| at);
        let split = split.least(least[0], least[1]).shares(shares);
        split.first(at, room)
    };
    let low = At::Share(0.0);
    assert_eq!(first([50.0, 50.0], 0.25..=0.75, low, 1000.0), 250.0);
    assert_eq!(first([300.0, 50.0], 0.25..=0.75, low, 1000.0), 300.0);
    assert_eq!(first([50.0, 300.0], 0.75..=1.0, low, 1000.0), 700.0);
    assert_eq!(
        first([50.0, 50.0], 0.25..=0.75, At::First(900.0), 1000.0),
        750.0
    );
    assert_eq!(
        first([50.0, 50.0], 0.25..=0.75, At::Second(900.0), 1000.0),
        250.0
    );
    assert_eq!(
        first([300.0, 100.0], 0.1..=0.5, low, 200.0),
        150.0,
        "too small"
    );
    assert_eq!(first([0.0, 0.0], 0.1..=0.9, low, 0.0), 0.0);
    // Nonsense breaks nothing.
    let upside_down = RangeInclusive::new(0.75, 0.25);
    assert_eq!(first([0.0, 0.0], upside_down, low, 1000.0), 750.0);
    assert_eq!(first([0.0, 0.0], f32::NAN..=f32::NAN, low, 1000.0), 0.0);
    assert_eq!(
        first([0.0, 0.0], -3.0..=7.0, At::Share(2.0), 1000.0),
        1000.0
    );
}

/// The same with rows and columns of iced alone.
#[test]
fn it_looks_like_a_row_of_iced() {
    fn part(grey: f32) -> iced_widget::Container<'static, Message> {
        let color = Color::from_rgb(grey, grey, 0.5); // fixed-colour: to find it in the picture
        let words = iced_widget::text("Words that are cut");
        iced_widget::container(words)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| iced_widget::container::background(color))
    }
    fn view(app: &App) -> Element<'_, Message> {
        let [before, behind] = app.fixed.map(|size| size.unwrap_or(0.0));
        if app.changes == 0 {
            let split = Split::new("Border", part(0.1), part(0.9), app.at, Message::Moved);
            let split = split.look(app.look.clone());
            let split = if app.stacked { split.stacked() } else { split };
            let split = split.before(part(0.3), before).behind(part(0.6), behind);
            return split.into();
        }
        let long = [app.at.value(), before, 8.0, behind].map(Length::Fixed);
        let parts = [part(0.1), part(0.3), iced_widget::container(""), part(0.6)];
        let parts = parts.into_iter().zip(long);
        if app.stacked {
            let parts = parts.map(|(part, long)| part.height(long).into());
            iced_widget::Column::with_children(parts)
                .push(part(0.9))
                .into()
        } else {
            let parts = parts.map(|(part, long)| part.width(long).into());
            iced_widget::Row::with_children(parts)
                .push(part(0.9))
                .into()
        }
    }
    for stacked in [false, true] {
        let shown = |changes| {
            let mut app = App::new(At::First(90.0));
            app.look = look::Split::new(|_, _| None).focus(Focus::Program);
            (app.stacked, app.changes) = (stacked, changes);
            app.fixed = [Some(30.0), Some(44.0)];
            Rig::new(app, view, update, (300.0, 280.0)).picture(&Theme::Light, 1.0)
        };
        assert!(shown(0) == shown(1), "stacked: {stacked}");
    }
}

#[test]
fn the_buttons_at_the_border_are_walked_as_they_are_seen_and_keep_their_state() {
    use crate::focus::Stop;
    fn view(with: &[bool; 2]) -> Element<'_, Message> {
        let stop = |label: &'static str| {
            let face = button(label).on_press(Message::Pressed);
            row![Stop::button(face, label, Some(Message::Pressed))]
        };
        let at = At::Share(0.5);
        let mut split = Split::new("Border", stop("A"), stop("D"), at, Message::Moved);
        if with[0] {
            split = split.before(stop("B"), 60.0);
        }
        if with[1] {
            split = split.behind(stop("C"), 60.0);
        }
        Window::new(split).into()
    }
    let update = |_: &mut [bool; 2], _: Message| Task::none();
    let mut rig = Rig::new([true; 2], view, update, Size::new(408.0, 200.0));
    let focused = |rig: &mut Rig<[bool; 2], Message>| {
        let nodes = rig.result(access::tree()).unwrap_or_default();
        let node = nodes.into_iter().find(|node| node.focused);
        node.map_or_else(String::new, |node| node.info.label)
    };
    for wanted in ["A", "B", "Border", "C"] {
        rig.named(Named::Tab);
        assert_eq!(focused(&mut rig), wanted);
    }
    rig.app[0] = false;
    rig.frame();
    assert_eq!(focused(&mut rig), "C", "the other one went");
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "D");
    rig.app[1] = false;
    rig.frame();
    assert_eq!(focused(&mut rig), "D");
}

#[test]
fn the_keypad_moves_no_border_while_it_writes() {
    let mut rig = rig(App::new(At::First(300.0)));
    rig.named(Named::Tab);
    rig.named(Named::ArrowRight);
    for event in crate::focus::keypad::num_lock(Named::Delete, ",") {
        rig.send(event);
    }
    for event in crate::focus::keypad::num_lock(Named::Home, "7") {
        rig.send(event);
    }
    assert_eq!(rig.app.at.value(), 308.0);
}

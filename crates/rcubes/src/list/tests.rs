use std::cell::Cell;
use std::collections::BTreeSet;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::{Button, ScrollDelta};
use iced_core::{Event as Input, Length, Point, mouse, touch};
use iced_runtime::Task;
use iced_widget::{column, text};
use rcubes_test::{Element, Rig};

use super::{Arrows, Chosen, Event, Group, Keys, List};
use crate::access::{self, Node, Role};
use crate::focus::Window;
use crate::input;
use crate::look;

const ROW: f32 = 20.0;
/// Ten rows are in sight.
const SIZE: (f32, f32) = (200.0, 200.0);

thread_local! {
    /// How many rows the views have built.
    static BUILT: Cell<usize> = const { Cell::new(0) };
}

#[derive(Default)]
struct App {
    rows: Vec<u32>,
    chosen: Chosen<u32>,
    groups: Vec<Group>,
    buttons: bool,
    bare: bool,
    heard: Vec<Event<u32>>,
    pressed: Vec<u32>,
}

#[derive(Debug, Clone)]
enum Message {
    List(Event<u32>),
    Press(u32),
}

fn rows(count: u32) -> App {
    App {
        rows: (0..count).collect(),
        ..App::default()
    }
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::List(event) => {
            let keys = Keys::from(&app.rows[..]);
            app.chosen.follow(&event, Arrows::Choose, &keys);
            app.heard.push(event);
        }
        Message::Press(row) => app.pressed.push(row),
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let row = |at: usize| -> Element<'_, Message> {
        BUILT.set(BUILT.get() + 1);
        let key = app.rows[at];
        if app.buttons {
            input::button(format!("Play {key}"), Some(Message::Press(key))).into()
        } else {
            text(format!("Row {key}")).size(12).into()
        }
    };
    let name = |at: usize| format!("Row {}", app.rows[at]);
    let look = look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0);
    let mut list = List::new("Rows", Keys::from(&app.rows[..]), &app.chosen, name, row)
        .look(look.heading(ROW))
        .id("rows")
        .empty(text("Nothing here"));
    if !app.bare {
        list = list.on_event(Message::List);
    }
    if !app.groups.is_empty() {
        list = list.groups(&app.groups[..], |at| text(format!("Group {at}")).into());
    }
    Window::new(column![list]).into()
}

fn rig(app: App) -> Rig<App, Message> {
    Rig::new(app, view, update, SIZE)
}

/// The middle of the row that stands at this place, counted from the top of the window.
fn at(place: u16) -> Point {
    Point::new(50.0, (f32::from(place) + 0.5) * ROW)
}

fn nodes(rig: &mut Rig<App, Message>) -> Vec<Node> {
    rig.result(access::tree()).expect("a tree")
}

/// What stands at the top.
fn top(rig: &mut Rig<App, Message>) -> String {
    let rows = nodes(rig).into_iter();
    let mut rows = rows.filter(|node| node.info.role == Role::Row);
    let first = rows.find(|node| node.bounds.y + node.bounds.height > 0.0);
    first.expect("a row").info.label
}

fn pixels(y: f32) -> Input {
    let delta = ScrollDelta::Pixels { x: 0.0, y };
    Input::Mouse(mouse::Event::WheelScrolled { delta })
}

#[test]
fn only_the_rows_in_sight_are_built_however_many_there_are() {
    let mut most = Vec::new();
    for count in [100, 100_000] {
        let mut rig = rig(rows(count));
        rig.wheel(at(3), -10.0);
        BUILT.set(0);
        rig.frame();
        most.push(BUILT.get());
    }
    assert_eq!(most[0], most[1]);
    assert!(
        most[1] <= 2 * (10 + 1 + 2 * super::plan::OVERSCAN),
        "{most:?}"
    );
}

#[test]
fn clicks_choose_as_in_windows() {
    let mut rig = rig(rows(100));
    rig.click(at(2));
    assert_eq!(rig.app.chosen, Chosen::one(2));
    rig.send(Input::Keyboard(
        iced_core::keyboard::Event::ModifiersChanged(Modifiers::COMMAND),
    ));
    rig.click(at(4));
    assert_eq!(rig.app.chosen.marked(), &BTreeSet::from([2, 4]));
    rig.send(Input::Keyboard(
        iced_core::keyboard::Event::ModifiersChanged(Modifiers::SHIFT),
    ));
    rig.click(at(6));
    assert_eq!(rig.app.chosen.marked(), &BTreeSet::from([4, 5, 6]));
}

#[test]
fn a_double_click_opens_and_two_rows_make_none() {
    let mut rig = rig(rows(100));
    rig.click(at(2));
    rig.click(at(2));
    assert_eq!(rig.app.heard.last(), Some(&Event::Open(2)));
    rig.app.heard.clear();
    rig.click(at(4));
    rig.app.rows.remove(0);
    rig.click(at(4));
    let opened = rig
        .app
        .heard
        .iter()
        .any(|event| matches!(event, Event::Open(_)));
    assert!(!opened, "another row stands there now: {:?}", rig.app.heard);
}

#[test]
fn one_of_several_chosen_rows_is_chosen_alone_when_it_is_let_go() {
    let mut rig = rig(rows(100));
    rig.app.chosen.all(&Keys::from(&[1, 2, 3][..]));
    rig.hold(at(2), Button::Left);
    assert_eq!(rig.app.chosen.len(), 3, "it might be dragged");
    rig.let_go(Button::Left);
    assert_eq!(rig.app.chosen, Chosen::one(2));

    rig.app.chosen.all(&Keys::from(&[1, 2, 3][..]));
    rig.hold(at(3), Button::Left);
    rig.app.rows.remove(0);
    rig.let_go(Button::Left);
    assert_eq!(rig.app.chosen.len(), 3, "another row is under the pointer");
}

#[test]
fn a_right_click_is_about_the_chosen_rows_or_chooses_its_own() {
    let mut rig = rig(rows(100));
    rig.app.chosen.all(&Keys::from(&[1, 2][..]));
    let right = |rig: &mut Rig<_, _>, place| {
        rig.hold(at(place), Button::Right);
        rig.let_go(Button::Right);
    };
    right(&mut rig, 2);
    assert_eq!(rig.app.chosen.len(), 2);
    let menu = Event::Menu { key: 2, at: at(2) };
    assert_eq!(rig.app.heard, [menu]);
    right(&mut rig, 5);
    assert_eq!(rig.app.chosen, Chosen::one(5));
}

#[test]
fn the_keyboard_does_all_that_the_mouse_does() {
    let mut rig = rig(rows(100));
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.chosen, Chosen::one(0));
    rig.press(Key::Named(Named::ArrowDown), Modifiers::SHIFT);
    assert_eq!(rig.app.chosen.marked(), &BTreeSet::from([0, 1]));
    rig.press(Key::Named(Named::ArrowDown), Modifiers::COMMAND);
    rig.press(Key::Named(Named::ArrowDown), Modifiers::COMMAND);
    rig.press(Key::Named(Named::Space), Modifiers::COMMAND);
    assert_eq!(rig.app.chosen.marked(), &BTreeSet::from([0, 1, 3]));
    rig.press(Key::Character("a".into()), Modifiers::COMMAND);
    assert_eq!(rig.app.chosen.len(), 100);
    rig.named(Named::End);
    assert_eq!(rig.app.chosen, Chosen::one(99));
    rig.named(Named::PageUp);
    assert_eq!(rig.app.chosen, Chosen::one(90));
    rig.named(Named::Enter);
    assert_eq!(rig.app.heard.last(), Some(&Event::Open(90)));
    rig.press(Key::Named(Named::F10), Modifiers::SHIFT);
    let menu = rig.app.heard.last();
    assert!(
        matches!(menu, Some(Event::Menu { key: 90, .. })),
        "{menu:?}"
    );
}

#[test]
fn letters_lead_to_a_row_by_its_name() {
    let mut rig = rig(rows(100));
    rig.named(Named::Tab);
    for letter in ["R", "o", "w"] {
        rig.press(Key::Character(letter.into()), Modifiers::empty());
    }
    rig.named(Named::Space);
    rig.write("42");
    assert_eq!(rig.app.chosen, Chosen::one(42));
    assert!(
        nodes(&mut rig)
            .iter()
            .any(|node| node.focused && node.info.label == "Row 42")
    );
}

#[test]
fn the_list_scrolls_to_the_cursor_only_when_that_goes_somewhere() {
    let mut rig = rig(rows(100));
    rig.click(at(2));
    rig.wheel(at(3), -10.0);
    assert_eq!(top(&mut rig), "Row 30");
    rig.app.pressed.clear();
    rig.frame();
    assert_eq!(top(&mut rig), "Row 30", "the cursor may be out of sight");
    rig.named(Named::ArrowDown);
    assert_eq!(top(&mut rig), "Row 3");
}

#[test]
fn what_is_at_the_top_stays_there_when_rows_come_or_go_above() {
    let mut rig = rig(rows(100));
    rig.wheel(at(3), -10.0);
    rig.send(pixels(-7.0));
    let before = nodes(&mut rig);
    rig.app.rows.splice(0..0, 200..205);
    let place = |nodes: &[Node]| {
        let row = nodes.iter().find(|node| node.info.label == "Row 32");
        row.expect("in sight").bounds
    };
    assert_eq!(place(&nodes(&mut rig)), place(&before));
    rig.app.rows.drain(0..9);
    assert_eq!(place(&nodes(&mut rig)), place(&before));
    // At the very top what is new shows.
    rig.wheel(at(3), 99.0);
    rig.app.rows.insert(0, 300);
    assert_eq!(top(&mut rig), "Row 300");
}

#[test]
fn a_list_that_gets_shorter_than_it_is_scrolled_is_never_empty() {
    let mut rig = rig(rows(100));
    rig.wheel(at(3), -99.0);
    assert_eq!(top(&mut rig), "Row 90");
    rig.app.rows.truncate(15);
    assert_eq!(top(&mut rig), "Row 5");
    rig.app.rows.truncate(3);
    assert_eq!(top(&mut rig), "Row 0");
    rig.app.rows.clear();
    rig.frame();
    assert!(rig.texts().iter().any(|(text, _)| text == "Nothing here"));
}

#[test]
fn small_steps_of_a_touchpad_are_not_lost() {
    let mut rig = rig(rows(100));
    rig.point(at(3));
    for _ in 0..50 {
        rig.send(pixels(-0.4));
    }
    assert_eq!(top(&mut rig), "Row 1");
}

#[test]
fn a_finger_scrolls_and_taps() {
    let mut rig = rig(rows(100));
    let id = touch::Finger(1);
    let finger = |rig: &mut Rig<App, Message>, from: Point, to: Point| {
        let touch = |event| Input::Touch(event);
        rig.send(touch(touch::Event::FingerPressed { id, position: from }));
        rig.send(touch(touch::Event::FingerMoved { id, position: to }));
        rig.send(touch(touch::Event::FingerLifted { id, position: to }));
    };
    finger(&mut rig, at(8), at(3));
    assert_eq!(top(&mut rig), "Row 5");
    assert!(rig.app.heard.is_empty(), "scrolling chooses nothing");
    finger(&mut rig, at(1), at(1));
    assert_eq!(rig.app.chosen, Chosen::one(6));

    rig.app.buttons = true;
    finger(&mut rig, at(3), at(1));
    assert!(rig.app.pressed.is_empty(), "nor does it press a button");
    rig.app.heard.clear();
    let button = Point::new(20.0, at(1).y);
    finger(&mut rig, button, button);
    assert_eq!((&rig.app.pressed[..], rig.app.heard.len()), (&[8][..], 0));
}

#[test]
fn the_thumb_can_be_taken_and_leads_from_end_to_end() {
    let mut rig = rig(rows(100_000));
    let bar = |y| Point::new(194.0, y);
    rig.hold(bar(10.0), Button::Left);
    rig.point(bar(500.0));
    assert_eq!(top(&mut rig), "Row 99990");
    rig.point(bar(0.0));
    rig.let_go(Button::Left);
    assert_eq!(top(&mut rig), "Row 0");
    rig.click(bar(150.0));
    assert_eq!(top(&mut rig), "Row 10", "a page on");
    assert!(rig.app.heard.is_empty());
}

#[test]
fn a_finger_takes_the_bar_as_the_pointer_does() {
    let mut rig = rig(rows(100_000));
    let bar = |y| Point::new(194.0, y);
    let (one, two) = (touch::Finger(1), touch::Finger(2));
    let down = |id, position| Input::Touch(touch::Event::FingerPressed { id, position });
    let to = |id, position| Input::Touch(touch::Event::FingerMoved { id, position });
    let up = |id, position| Input::Touch(touch::Event::FingerLifted { id, position });
    rig.send(down(one, bar(10.0)));
    rig.send(to(one, bar(500.0)));
    assert_eq!(top(&mut rig), "Row 99990");
    // Neither a second finger nor the pointer changes anything.
    rig.send(down(two, at(3)));
    rig.send(to(two, at(1)));
    rig.send(up(two, at(1)));
    rig.point(bar(100.0));
    assert_eq!(top(&mut rig), "Row 99990");
    // Also beside the bar it is held, until it is lifted.
    rig.send(to(one, Point::new(20.0, 0.0)));
    assert_eq!(top(&mut rig), "Row 0");
    rig.send(up(one, Point::new(20.0, 0.0)));
    rig.send(to(one, bar(500.0)));
    assert_eq!(top(&mut rig), "Row 0");
    rig.send(down(one, bar(150.0)));
    rig.send(up(one, bar(150.0)));
    assert_eq!(top(&mut rig), "Row 10", "a page on");
    assert!(rig.app.heard.is_empty() && rig.app.chosen == Chosen::default());
}

#[test]
fn a_heading_folds_its_group_and_is_no_row() {
    let groups = vec![Group { start: 0, len: 2 }, Group { start: 2, len: 8 }];
    let mut rig = rig(App { groups, ..rows(10) });
    rig.click(at(3));
    assert_eq!(rig.app.heard, [Event::Fold(1)]);
    rig.click(at(4));
    assert_eq!(rig.app.chosen, Chosen::one(2));
}

#[test]
fn tab_leads_to_the_list_and_to_the_buttons_of_its_row_only() {
    let mut rig = rig(App {
        buttons: true,
        chosen: Chosen::one(3),
        ..rows(100)
    });
    rig.named(Named::Tab);
    let mut focused = || {
        rig.named(Named::Tab);
        let all = nodes(&mut rig).into_iter();
        let mut all = all.filter(|node| node.focused);
        all.next_back().map(|node| node.info.label)
    };
    assert_eq!(focused().as_deref(), Some("Play 3"));
    assert_eq!(focused().as_deref(), Some("Row 3"), "round to the list");
}

#[test]
fn each_row_says_what_it_is_and_which_of_all() {
    let mut rig = rig(App {
        chosen: Chosen::one(6),
        ..rows(100_000)
    });
    rig.frame();
    let all = nodes(&mut rig);
    assert_eq!(all[0].info.role, Role::List);
    let seven = all.iter().find(|node| node.info.label == "Row 6");
    let state = &seven.expect("in sight").info.state;
    assert_eq!(state.position, Some((7, 100_000)));
    assert_eq!(state.checked, Some(true));
}

#[test]
fn a_list_that_takes_no_events_still_scrolls() {
    let mut rig = rig(App {
        bare: true,
        ..rows(100)
    });
    rig.click(at(2));
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    rig.wheel(at(3), -1.0);
    assert_eq!(top(&mut rig), "Row 3");
    assert!(rig.app.heard.is_empty());
}

#[test]
fn a_list_at_rest_draws_nothing() {
    let mut rig = rig(rows(100));
    rig.click(at(2));
    rig.wheel(at(3), -3.0);
    rig.frame();
    assert_eq!(rig.restless(), None);
}

/// Prints how long a turn of the wheel takes, with the view, the layout and the picture.
/// `cargo test --release -p rcubes list::tests::measure -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn measure() {
    for count in [100, 10_000, 100_000, 1_000_000] {
        let mut rig = rig(rows(count));
        rig.picture(&iced_core::Theme::Light, 1.0);
        let start = std::time::Instant::now();
        for _ in 0..200 {
            rig.wheel(at(3), -1.0);
        }
        let turn = start.elapsed() / 200;
        let start = std::time::Instant::now();
        for _ in 0..20 {
            rig.picture(&iced_core::Theme::Light, 1.0);
        }
        println!(
            "{count:>9} rows: {turn:?} a turn, {:?} a picture",
            start.elapsed() / 20
        );
    }
}

#[test]
fn the_program_scrolls_it_as_a_scrollable_of_iced() {
    use iced_core::widget::operation::scrollable::{
        AbsoluteOffset, RelativeOffset, scroll_to, snap_to,
    };
    let mut rig = rig(rows(100_000));
    let half = RelativeOffset {
        x: None,
        y: Some(0.5),
    };
    let _: Option<()> = rig.result(snap_to("rows".into(), half));
    rig.frame();
    assert_eq!(top(&mut rig), "Row 49995");
    let place = AbsoluteOffset {
        x: None,
        y: Some(3.0 * ROW),
    };
    let _: Option<()> = rig.result(scroll_to("rows".into(), place));
    rig.frame();
    assert_eq!(top(&mut rig), "Row 3");
}

#[test]
fn with_the_style_of_a_scrollable_it_also_scrolls_like_one() {
    fn like_iced(app: &App) -> Element<'_, Message> {
        let row = |at: usize| text(format!("Row {at}")).size(12).into();
        let name = |at: usize| format!("Row {at}");
        let look = look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0);
        let look = look.scrollable(2.0, iced_widget::scrollable::default);
        let list = List::new("Rows", Keys::from(&app.rows[..]), &app.chosen, name, row);
        Window::new(column![list.look(look).on_event(Message::List)]).into()
    }
    let mut rig = Rig::new(rows(1_000), like_iced, update, SIZE);
    rig.wheel(at(1), -2.0);
    assert_eq!(top(&mut rig), "Row 6", "60 dots a notch");
    // Beside the thumb: it comes there at once, and it is held.
    rig.hold(Point::new(195.0, 100.0), Button::Left);
    rig.frame();
    assert_eq!(top(&mut rig), "Row 495");
    rig.point(Point::new(195.0, 500.0));
    rig.let_go(Button::Left);
    rig.frame();
    assert_eq!(top(&mut rig), "Row 990");
}

#[test]
fn a_click_is_about_the_row_that_was_pressed() {
    let mut rig = rig(rows(100));
    rig.click(at(3));
    // Others come above while the button is down.
    rig.hold(at(4), Button::Left);
    rig.app.rows.splice(0..0, 500..503);
    rig.frame();
    rig.let_go(Button::Left);
    assert_eq!(rig.app.chosen, Chosen::one(4));
}

fn touch(event: touch::Event) -> Input {
    Input::Touch(event)
}

/// A key as the real window sends it: also Tab and Escape have a text there.
fn pressed(key: Named, text: &str) -> Input {
    use iced_core::keyboard::{Event, Location, key};
    Input::Keyboard(Event::KeyPressed {
        key: Key::Named(key),
        modified_key: Key::Named(key),
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: Location::Standard,
        modifiers: Modifiers::empty(),
        text: Some(text.into()),
        repeat: false,
    })
}

// iced has a renderer that draws nothing only in a debug build.
#[cfg(debug_assertions)]
#[test]
fn what_stands_there_without_rows_outlives_a_second_layout() {
    use iced_core::widget::{Id, Operation};
    use iced_core::{Length, Rectangle, Size, Theme};
    use iced_runtime::user_interface::{Cache, UserInterface};

    struct Heights(Vec<f32>);
    impl Operation for Heights {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
            visit(self);
        }

        fn text(&mut self, _: Option<&Id>, bounds: Rectangle, _: &str) {
            self.0.push(bounds.height);
        }
    }
    for height in [Length::Fill, Length::Shrink] {
        let chosen = Chosen::<u32>::default();
        let nothing = iced_widget::container(text("Nothing here")).height(30);
        let row = |_: usize| text("").into();
        let list: List<'_, _, (), ()> =
            List::new("Rows", Keys::from(&[][..]), &chosen, |_| String::new(), row)
                .empty(nothing)
                .height(height);
        let list: iced_core::Element<'_, (), Theme, ()> = list.into();
        let size = Size::new(200.0, 200.0);
        let mut page = UserInterface::build(list, size, Cache::new(), &mut ());
        for width in [200.0, 150.0] {
            page = page.relayout(Size::new(width, 200.0), &mut ());
            let mut found = Heights(Vec::new());
            page.operate(&(), &mut found);
            assert_eq!(found.0.len(), 1, "{height:?}");
        }
    }
}

#[test]
fn a_list_as_high_as_its_content_shows_that_there_is_nothing() {
    fn low(app: &App) -> Element<'_, Message> {
        let row = |_: usize| text("").into();
        let keys = Keys::from(&app.rows[..]);
        let list = List::new("Rows", keys, &app.chosen, |_| String::new(), row);
        let list = list.empty(text("Nothing here").size(12));
        Window::new(column![list.height(iced_core::Length::Shrink)]).into()
    }
    let mut rig = Rig::new(rows(0), low, update, SIZE);
    let texts = rig.texts();
    assert_eq!(texts.len(), 1);
    assert!(texts[0].1.height > 10.0, "{texts:?}");
}

#[test]
fn a_tap_is_about_the_row_that_the_finger_went_down_on() {
    let mut rig = rig(rows(100));
    let (id, position) = (touch::Finger(1), at(4));
    rig.send(touch(touch::Event::FingerPressed { id, position }));
    rig.app.rows.splice(0..0, 500..503);
    rig.frame();
    rig.send(touch(touch::Event::FingerLifted { id, position }));
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
}

#[test]
fn a_field_in_another_row_gives_the_focus_back() {
    fn fields(app: &App) -> Element<'_, Message> {
        let row = |at: usize| {
            input::field(format!("Name {at}"), "")
                .on_input(|_| Message::Press(0))
                .look(look::Field::new(iced_widget::text_input::default).place(look::Place::Hidden))
                .into()
        };
        let look = look::List::new(|_, _| look::RowStyle::default()).row(40.0, 4.0);
        let keys = Keys::from(&app.rows[..]);
        let list = List::new("Rows", keys, &app.chosen, |at| format!("Row {at}"), row);
        let list = list.look(look).on_event(Message::List);
        Window::new(column![
            list,
            input::button("After", Some(Message::Press(9)))
        ])
        .into()
    }
    let mut app = rows(3);
    app.chosen = Chosen::one(0);
    let mut rig = Rig::new(app, fields, update, (200.0, 240.0));
    rig.click(Point::new(100.0, 100.0));
    let focused = |rig: &mut Rig<App, Message>| {
        let all = nodes(rig).into_iter().filter(|node| node.focused);
        all.map(|node| node.info.label).collect::<Vec<_>>()
    };
    assert_eq!(focused(&mut rig), ["Name 2"]);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), ["After"]);
}

#[test]
fn tab_and_escape_are_not_letters() {
    let mut rig = rig(rows(20));
    rig.named(Named::Tab);
    rig.write("r");
    let used = |rig: &mut Rig<App, Message>, key, text| {
        rig.send(pressed(key, text));
        let focused = nodes(rig).into_iter();
        let focused: Vec<_> = focused.filter(|node| node.focused).collect();
        focused.len()
    };
    rig.app.buttons = true;
    rig.frame();
    let before = nodes(&mut rig).into_iter().find(|node| node.focused);
    assert_ne!(used(&mut rig, Named::Tab, "\t"), 0);
    let after = nodes(&mut rig).into_iter().find(|node| node.focused);
    assert_ne!(
        before.map(|node| node.info.label),
        after.map(|node| node.info.label),
        "Tab goes on although a letter was just typed"
    );
}

#[test]
fn keys_do_nothing_to_a_row_that_a_filter_hides() {
    let mut rig = rig(rows(20));
    rig.named(Named::Tab);
    rig.app.chosen = Chosen::one(5);
    rig.app.rows.retain(|row| *row != 5);
    rig.named(Named::Enter);
    rig.named(Named::Space);
    rig.press(Key::Named(Named::Space), Modifiers::COMMAND);
    assert!(rig.app.heard.is_empty(), "{:?}", rig.app.heard);
}

#[test]
fn a_key_shows_the_row_of_the_cursor_also_when_it_is_there_already() {
    let mut rig = rig(rows(100));
    rig.click(at(0));
    rig.wheel(at(0), -10.0);
    assert_eq!(top(&mut rig), "Row 30");
    rig.named(Named::Home);
    rig.frame();
    assert_eq!(top(&mut rig), "Row 0");
}

#[test]
fn a_finger_elsewhere_is_not_for_the_list() {
    fn with_button(app: &App) -> Element<'_, Message> {
        let button = input::button("After", Some(Message::Press(9)));
        let row = |at: usize| text(format!("Row {at}")).size(12).into();
        let keys = Keys::from(&app.rows[..]);
        let list = List::new("Rows", keys, &app.chosen, |at| format!("Row {at}"), row);
        let list = list.on_event(Message::List).height(100);
        Window::new(column![list, button]).into()
    }
    let mut rig = Rig::new(rows(100), with_button, update, SIZE);
    let button = rig.find("After");
    let (one, two) = (touch::Finger(1), touch::Finger(2));
    rig.send(touch(touch::Event::FingerPressed {
        id: one,
        position: at(1),
    }));
    rig.send(touch(touch::Event::FingerPressed {
        id: two,
        position: button,
    }));
    rig.send(touch(touch::Event::FingerLifted {
        id: two,
        position: button,
    }));
    assert_eq!(rig.app.pressed, [9]);
}

#[test]
fn a_list_that_only_shows_leaves_the_clicks_to_what_is_around_it() {
    fn around(app: &App) -> Element<'_, Message> {
        let mut bare = view(app);
        bare = iced_widget::mouse_area(bare)
            .on_press(Message::Press(1))
            .into();
        bare
    }
    let app = App {
        bare: true,
        ..rows(100)
    };
    let mut rig = Rig::new(app, around, update, SIZE);
    rig.click(at(2));
    assert_eq!(rig.app.pressed, [1]);
}

#[test]
fn a_page_is_what_is_in_sight_whatever_the_heights_are() {
    fn mixed(app: &App) -> Element<'_, Message> {
        // The first row is low, all others are three times as high.
        let tall: &'static [u32] = Vec::leak(super::count_tall((0..100).map(|row| row > 0)));
        let row = |at: usize| text(format!("Row {at}")).size(12).into();
        let keys = Keys::from(&app.rows[..]);
        let list = List::new("Rows", keys, &app.chosen, |at| format!("Row {at}"), row);
        let list = list.heights(super::Heights::some_higher(20.0, 40.0, tall));
        Window::new(column![list.on_event(Message::List)]).into()
    }
    let mut rig = Rig::new(rows(100), mixed, update, SIZE);
    rig.click(Point::new(20.0, 10.0));
    rig.named(Named::PageDown);
    assert_eq!(rig.app.chosen, Chosen::one(3));
    rig.named(Named::PageDown);
    assert_eq!(rig.app.chosen, Chosen::one(5));
    rig.named(Named::PageUp);
    assert_eq!(rig.app.chosen, Chosen::one(3));
    rig.named(Named::PageUp);
    assert_eq!(rig.app.chosen, Chosen::one(0));
}

#[test]
fn whole_rows_also_at_the_end() {
    fn whole(app: &App) -> Element<'_, Message> {
        let row = |at: usize| text(format!("Row {at}")).size(12).into();
        let look = look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0);
        let keys = Keys::from(&app.rows[..]);
        let list = List::new("Rows", keys, &app.chosen, |at| format!("Row {at}"), row);
        let list = list.look(look.whole_rows()).on_event(Message::List);
        Window::new(column![list]).into()
    }
    let mut rig = Rig::new(rows(100), whole, update, (200.0, 190.0));
    rig.wheel(at(1), -100.0);
    // Nine whole rows fit. The rest below the last one stays free.
    assert_eq!(top(&mut rig), "Row 91");
    let first = rig.texts().remove(0).1;
    assert!(first.y >= 0.0 && first.y < ROW, "{first:?}");
}

#[test]
fn a_finger_finds_its_row_in_a_page_that_is_scrolled_itself() {
    fn deep(app: &App) -> Element<'_, Message> {
        let row = |at: usize| text(format!("Row {at}")).size(12).into();
        let look = look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0);
        let keys = Keys::from(&app.rows[..]);
        let list = List::new("Rows", keys, &app.chosen, |at| format!("Row {at}"), row);
        let list = list.look(look).on_event(Message::List).height(200);
        let page = column![iced_widget::space().height(300), list];
        Window::new(iced_widget::scrollable(page)).into()
    }
    let mut rig = Rig::new(rows(5), deep, update, SIZE);
    rig.wheel(at(1), -100.0);
    let (id, position) = (touch::Finger(1), at(2));
    rig.send(touch(touch::Event::FingerPressed { id, position }));
    rig.send(touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(rig.app.chosen, Chosen::one(2));
}

/// A list whose look says which part of a row is only for the eye, and when a click counts.
mod own {
    use super::*;

    struct Own {
        app: App,
        look: fn(look::List) -> look::List,
    }

    fn view(own: &Own) -> Element<'_, Message> {
        let rows = &own.app.rows;
        let look = look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0);
        List::new(
            "Rows",
            Keys::from(&rows[..]),
            &own.app.chosen,
            |at| format!("Row {}", rows[at]),
            |at| text(rows[at]).size(12).into(),
        )
        .look((own.look)(look))
        .on_event(Message::List)
        .into()
    }

    fn rig(look: fn(look::List) -> look::List) -> Rig<Own, Message> {
        let app = rows(5);
        let update = |own: &mut Own, message| update(&mut own.app, message);
        Rig::new(Own { app, look }, view, update, SIZE)
    }

    #[test]
    fn the_edge_of_a_row_chooses_nothing() {
        let mut rig = rig(|look| {
            look.edge(iced_core::Padding {
                top: 5.0,
                right: 10.0,
                bottom: 3.0,
                left: 37.0,
            })
        });
        let mut hears = |x, y| {
            rig.app.app.heard.clear();
            for button in [Button::Left, Button::Right] {
                rig.hold(Point::new(x, y), button);
                rig.let_go(button);
            }
            !rig.app.app.heard.is_empty()
        };
        for (x, y) in [(36.0, 30.0), (191.0, 30.0), (100.0, 24.0), (100.0, 38.0)] {
            assert!(!hears(x, y), "{x} {y}");
        }
        for (x, y) in [(38.0, 30.0), (189.0, 30.0), (100.0, 26.0), (100.0, 36.0)] {
            assert!(hears(x, y), "{x} {y}");
        }
    }

    #[test]
    fn a_click_can_count_when_the_button_comes_up() {
        let mut rig = rig(look::List::on_release);
        let click = |key, ctrl| Event::Click {
            key,
            ctrl,
            shift: false,
        };
        rig.hold(at(2), Button::Left);
        assert!(rig.app.app.heard.is_empty());
        rig.let_go(Button::Left);
        assert_eq!(rig.app.app.heard, [click(2, false)]);
        // Over another row it is no click.
        rig.hold(at(1), Button::Left);
        rig.point(at(3));
        rig.let_go(Button::Left);
        assert_eq!(rig.app.app.heard.len(), 1);
        rig.send(Input::Keyboard(
            iced_core::keyboard::Event::ModifiersChanged(Modifiers::COMMAND),
        ));
        rig.click(at(4));
        assert_eq!(rig.app.app.heard[1..], [click(4, true)]);
        assert_eq!(rig.app.app.chosen.marked(), &BTreeSet::from([2, 4]));
    }

    #[test]
    fn a_double_click_with_ctrl_or_shift_opens_where_the_program_wants_it() {
        let hears = |look, modifiers| {
            let mut rig = rig(look);
            rig.send(Input::Keyboard(
                iced_core::keyboard::Event::ModifiersChanged(modifiers),
            ));
            rig.click(at(2));
            rig.click(at(2));
            rig.click(at(3));
            rig.app.app.heard.clone()
        };
        for (held, ctrl, shift) in [
            (Modifiers::COMMAND, true, false),
            (Modifiers::SHIFT, false, true),
            (Modifiers::COMMAND | Modifiers::SHIFT, true, true),
        ] {
            let click = |key| Event::Click { key, ctrl, shift };
            let (two, three) = (click(2), click(3));
            let heard = hears(look::List::opens_held, held);
            let opened = [two.clone(), two.clone(), Event::Open(2), three.clone()];
            assert_eq!(heard, opened, "{held:?}");
            assert_eq!(hears(|look| look, held), [two.clone(), two, three]);
        }
        let heard = hears(look::List::opens_held, Modifiers::empty());
        let opened = |event: &&Event<u32>| matches!(event, Event::Open(_));
        assert_eq!(heard.iter().filter(opened).count(), 1);
        assert_eq!(heard.len(), 3, "without them as ever");
    }

    #[test]
    fn a_finger_and_a_double_click_are_as_before() {
        let mut rig = rig(look::List::on_release);
        let (id, position) = (touch::Finger(1), at(1));
        rig.send(Input::Touch(touch::Event::FingerPressed { id, position }));
        rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
        assert_eq!(rig.app.app.heard.len(), 1);
        assert_eq!(rig.app.app.chosen, Chosen::one(1));
        rig.click(at(3));
        rig.click(at(3));
        assert_eq!(rig.app.app.heard.last(), Some(&Event::Open(3)));
        // Ctrl on a keyboard beside the screen counts for the finger, too.
        rig.send(Input::Keyboard(
            iced_core::keyboard::Event::ModifiersChanged(Modifiers::COMMAND),
        ));
        let (id, position) = (touch::Finger(2), at(0));
        rig.send(Input::Touch(touch::Event::FingerPressed { id, position }));
        rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
        assert_eq!(rig.app.app.chosen.marked(), &BTreeSet::from([0, 3]));
    }
}

#[test]
fn a_list_tells_how_far_it_is_scrolled_with_the_event_that_scrolls_it() {
    #[derive(Default)]
    struct Told(Vec<(f32, f32)>);
    fn view(_: &Told) -> Element<'_, (f32, f32)> {
        static NOBODY: std::sync::LazyLock<Chosen<usize>> =
            std::sync::LazyLock::new(Chosen::default);
        let tall = super::count_tall((0..100).map(|row| row == 0)).into();
        let row = |_| iced_widget::space().into();
        List::new(
            "Rows",
            Keys::new(100, |at| at),
            &NOBODY,
            |_| String::new(),
            row,
        )
        .heights(super::Heights::some_higher_shared(20.0, 10.0, tall))
        .on_scroll(|to| (to.offset, to.height))
        .into()
    }
    let update = |app: &mut Told, told| {
        app.0.push(told);
        iced_runtime::Task::none()
    };
    let mut rig = Rig::new(Told::default(), view, update, SIZE);
    rig.frame();
    assert_eq!(rig.app.0, [(0.0, SIZE.1)]);
    let lines = |x, y| {
        Input::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x, y },
        })
    };
    rig.point(Point::new(20.0, 20.0));
    rig.send(lines(0.0, -1.0));
    assert_eq!(rig.app.0.len(), 2, "at once, and once");
    assert!(rig.app.0[1].0 > 0.0);
    rig.frame();
    rig.wheel(Point::new(20.0, 20.0), -999.0);
    rig.frame();
    let end = 100.0 * 20.0 + 10.0 - SIZE.1;
    assert_eq!(rig.app.0[2..], [(end, SIZE.1)]);
}

// On a Mac the system turns the wheel by itself, and the event says so.
#[cfg(not(target_os = "macos"))]
#[test]
fn a_list_that_scrolls_as_iced_goes_nowhere_with_shift() {
    fn view(app: &App) -> Element<'_, Message> {
        let look = crate::look::List::new(|_, _| crate::look::RowStyle::default())
            .row(20.0, 0.0)
            .scrollable(0.0, iced_widget::scrollable::default);
        let row = |at: usize| text(format!("Row {at}")).size(12).into();
        let keys = Keys::from(&app.rows[..]);
        let list = List::new("Rows", keys, &app.chosen, |at| format!("Row {at}"), row);
        Window::new(column![list.look(look).on_event(Message::List)]).into()
    }
    let mut rig = Rig::new(rows(100), view, update, SIZE);
    let at = Point::new(20.0, 10.0);
    rig.send(Input::Keyboard(
        iced_core::keyboard::Event::ModifiersChanged(Modifiers::SHIFT),
    ));
    rig.wheel(at, -3.0);
    rig.frame();
    rig.send(Input::Keyboard(
        iced_core::keyboard::Event::ModifiersChanged(Modifiers::empty()),
    ));
    rig.click(at);
    assert_eq!(rig.app.chosen, Chosen::one(0));
}

/// Fifty rows with room around them.
fn around<const ABOVE: i16, const BELOW: i16, const WHOLE: bool>(
    app: &App,
) -> Element<'_, Message> {
    let look = look::List::new(|_, _| look::RowStyle::default())
        .row(ROW, 0.0)
        .around(f32::from(ABOVE), f32::from(BELOW));
    let look = if WHOLE { look.whole_rows() } else { look };
    let row = |at: usize| text(format!("Row {at}")).size(12).into();
    let keys = Keys::from(&app.rows[..]);
    let list = List::new("Rows", keys, &app.chosen, |at| format!("Row {at}"), row);
    Window::new(column![list.look(look).on_event(Message::List)]).into()
}

fn place_of(rig: &mut Rig<App, Message>, name: &str) -> iced_core::Rectangle {
    let tree = rig.result(access::tree()).expect("a tree");
    let is = |node: &&Node| node.info.label == name;
    tree.iter().find(is).expect("in sight").bounds
}

#[test]
fn whole_rows_are_whole_whatever_is_said_about_the_room_around_them() {
    let mut rig = Rig::new(rows(50), around::<8, 0, true>, update, SIZE);
    rig.click(at(1));
    rig.named(Named::End);
    rig.frame();
    let last = place_of(&mut rig, "Row 49");
    assert_eq!(last.y + last.height, SIZE.1);
    for _ in 0..15 {
        rig.named(Named::ArrowUp);
    }
    rig.frame();
    assert_eq!(place_of(&mut rig, "Row 34").y, 0.0);
}

#[test]
fn the_first_row_is_shown_below_more_room_than_fits() {
    let mut rig = Rig::new(rows(50), around::<240, 0, false>, update, SIZE);
    rig.wheel(at(1), -99.0);
    rig.click(at(1));
    rig.named(Named::Home);
    rig.frame();
    let first = place_of(&mut rig, "Row 0");
    assert_eq!(first.y + first.height, SIZE.1);
}

#[test]
fn what_is_no_number_scrolls_nowhere() {
    use iced_core::widget::{Operation, operation::scrollable};
    use scrollable::{AbsoluteOffset, RelativeOffset};
    let mut rig = Rig::new(rows(50), around::<0, 0, false>, update, SIZE);
    struct Everywhere<F>(F);
    impl<F: FnMut(&mut dyn scrollable::Scrollable) + Send> Operation for Everywhere<F> {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
            visit(self);
        }
        fn scrollable(
            &mut self,
            _: Option<&iced_core::widget::Id>,
            _: iced_core::Rectangle,
            _: iced_core::Rectangle,
            _: iced_core::Vector,
            state: &mut dyn scrollable::Scrollable,
        ) {
            (self.0)(state);
        }
    }
    let nan = f32::NAN;
    let none = iced_core::Rectangle::default();
    rig.operate(&mut Everywhere(|list: &mut dyn scrollable::Scrollable| {
        list.scroll_to(AbsoluteOffset {
            x: None,
            y: Some(40.0),
        });
        list.snap_to(RelativeOffset {
            x: None,
            y: Some(nan),
        });
        list.scroll_to(AbsoluteOffset {
            x: None,
            y: Some(nan),
        });
        list.scroll_by(AbsoluteOffset { x: 0.0, y: nan }, none, none);
    }));
    rig.frame();
    assert_eq!(place_of(&mut rig, "Row 2").y, 0.0);
}

/// iced takes the wheel only where it scrolls something, so that what is around may scroll.
#[test]
fn a_turn_to_the_side_is_left_to_others() {
    let mut rig = Rig::new(rows(50), around::<0, 0, false>, update, SIZE).unused(|event| {
        let wheel = matches!(event, Input::Mouse(mouse::Event::WheelScrolled { .. }));
        wheel.then_some(Message::Press(7))
    });
    rig.point(at(1));
    let turn = |x, y| {
        let delta = ScrollDelta::Lines { x, y };
        Input::Mouse(mouse::Event::WheelScrolled { delta })
    };
    rig.send(turn(0.0, -1.0));
    assert!(rig.app.pressed.is_empty(), "it scrolls");
    rig.send(turn(-1.0, 0.0));
    assert_eq!(rig.app.pressed, [7]);
}

#[test]
fn what_stands_there_without_rows_leaves_the_room_around_them() {
    fn view(height: &Length) -> Element<'_, ()> {
        static CHOSEN: std::sync::LazyLock<Chosen<u32>> = std::sync::LazyLock::new(Chosen::default);
        let look = look::List::new(|_, _| look::RowStyle::default()).around(10.0, 4.0);
        let name = |_| String::new();
        let list = List::new("List", Keys::from(&[][..]), &CHOSEN, name, |_| {
            text("").into()
        });
        let nothing = text("Nothing here").size(20);
        let list = list.look(look).height(*height).empty(nothing);
        Window::new(iced_widget::column![list, text("End")]).into()
    }
    let looks = [(Length::Shrink, 10.0, 40.0), (100.0.into(), 40.0, 100.0)];
    for (height, top, end) in looks {
        let mut rig = Rig::new(height, view, |_, ()| Task::none(), (300.0, 200.0));
        let texts = rig.texts();
        let places: Vec<_> = texts.iter().map(|(_, place)| place.y).collect();
        assert_eq!(places, [top, end]);
    }
}

/// So many rows of 18.9, whose sum is no round number, and the list is as high as they are.
type Fitting = (usize, Chosen<usize>, Vec<super::Scrolled>);

fn fitting(app: &Fitting) -> Element<'_, Result<Event<usize>, super::Scrolled>> {
    let look = look::List::new(|_, _| look::RowStyle::default()).row(18.9, 4.0);
    let keys = Keys::new(app.0, |row| row);
    let name = |row| format!("Row {row}");
    let row = |row| {
        text(format!("Row {row}"))
            .size(12)
            .width(Length::Fill)
            .into()
    };
    let list = List::new("List", keys, &app.1, name, row).look(look);
    let list = list.height(Length::Shrink).on_event(Ok).on_scroll(Err);
    let page = column![list, iced_widget::space().height(1000)];
    Window::new(iced_widget::scrollable(page)).into()
}

#[test]
fn a_list_as_high_as_its_rows_has_no_bar_and_leaves_the_wheel_to_the_page() {
    let update = |app: &mut Fitting, message| {
        match message {
            Ok(event) => app
                .1
                .follow(&event, Arrows::Choose, &Keys::new(app.0, |row| row)),
            Err(scrolled) => app.2.push(scrolled),
        }
        Task::none()
    };
    let mut wrong = Vec::new();
    for count in 1..=200 {
        let app = (count, Chosen::one(0), Vec::new());
        let mut rig = Rig::new(app, fitting, update, (200.0, 300.0));
        let row = rig.texts()[0].1;
        let has_bar = row.width < 192.0;
        rig.wheel(Point::new(50.0, 8.0), -1.0);
        let is_taken = rig
            .texts()
            .iter()
            .any(|(text, at)| text == "Row 0" && at.y > 0.0);
        let more = |to: &super::Scrolled| to.total > to.height;
        let says_more = rig.app.2.iter().any(more);
        rig.named(Named::Tab);
        rig.named(Named::PageDown);
        let is_short = rig.app.1.cursor() != Some(&(count - 1));
        if has_bar || is_taken || says_more || is_short {
            wrong.push((count, has_bar, is_taken, says_more, is_short));
        }
    }
    assert!(wrong.is_empty(), "{} of 200: {wrong:?}", wrong.len());
}

/// Four kinds of lists that scroll themselves, in a page that is higher than the window.
fn deep(app: &App) -> (Element<'_, Message>, bool) {
    use crate::table::{Column, Table, Width};
    use crate::tree::{Level, Tree};
    let words = |at: usize| format!("Row {at}");
    let row = move |at: usize| text(words(at)).size(12).into();
    let keys = Keys::from(&app.rows[..]);
    let list: Element<'_, Message> = match app.pressed[0] {
        0 | 3 => List::new("Rows", keys, &app.chosen, words, row)
            .on_event(Message::List)
            .into(),
        1 => {
            let columns = vec![Column::new("Name", "Name", Width::REST)];
            Table::new("Rows", keys, &app.chosen, columns, words, move |at, _| {
                row(at)
            })
            .on_event(Message::List)
            .into()
        }
        _ => {
            let level = |_| Level {
                depth: 0,
                open: None,
            };
            Tree::new("Rows", keys, &app.chosen, level, words, row)
                .on_event(Message::List)
                .into()
        }
    };
    let space = || iced_widget::space().height(90);
    let list = iced_widget::container(list).height(220);
    (column![space(), list, space()].into(), app.pressed[0] == 3)
}

fn in_a_page(app: &App) -> Element<'_, Message> {
    match deep(app) {
        (page, false) => Window::new(iced_widget::scrollable(page)).into(),
        (page, true) => {
            let below = iced_widget::container("Page").height(Length::Fill);
            let dialog = crate::layout::dialog("Choose", page);
            Window::new(crate::layout::over(below, [dialog])).into()
        }
    }
}

#[test]
fn a_page_follows_the_row_of_a_list_that_scrolls_itself() {
    for kind in 0..4 {
        let mut app = rows(40);
        app.pressed = vec![kind];
        let mut rig = Rig::new(app, in_a_page, update, (300.0, 190.0));
        rig.named(Named::Tab);
        let seen = |rig: &mut Rig<App, Message>, row: usize| {
            let words = format!("Row {row}");
            let mut texts = rig.texts().into_iter();
            let height = texts.find(|(text, _)| *text == words);
            let height = height.map_or(0.0, |(_, place)| place.height);
            assert!(height > 10.0, "{words} of {kind}: {height}");
        };
        rig.named(Named::Home);
        for row in 1..40 {
            rig.named(Named::ArrowDown);
            seen(&mut rig, row);
        }
        for row in (0..39).rev() {
            rig.named(Named::ArrowUp);
            seen(&mut rig, row);
        }
        rig.named(Named::End);
        seen(&mut rig, 39);
        // Somebody looks elsewhere, and nothing brings the page back.
        rig.wheel(Point::new(150.0, 95.0), 100.0);
        rig.wheel(Point::new(150.0, 95.0), 100.0);
        let before = rig.texts();
        rig.frame();
        assert_eq!(rig.texts(), before, "{kind}");
    }
}

#[test]
fn a_page_that_is_moved_sideways_stays_there() {
    use iced_widget::scrollable::{Direction, Scrollbar};
    fn wide(app: &App) -> Element<'_, Message> {
        let row = |at: usize| text(format!("Row {at}")).size(12).into();
        let name = |at: usize| format!("Row {at}");
        let keys = Keys::from(&app.rows[..]);
        let list = List::new("Rows", keys, &app.chosen, name, row);
        let list = list.on_event(Message::List).width(600).height(400);
        let both = Direction::Both {
            vertical: Scrollbar::new(),
            horizontal: Scrollbar::new(),
        };
        let page = iced_widget::scrollable(column![text("Above"), list]);
        Window::new(page.id("page").direction(both)).into()
    }
    for count in [8, 100] {
        let mut rig = Rig::new(rows(count), wide, update, SIZE);
        rig.named(Named::Tab);
        rig.named(Named::ArrowDown);
        let place = iced_core::widget::operation::scrollable::AbsoluteOffset {
            x: Some(20.0),
            y: None,
        };
        let to = iced_core::widget::operation::scrollable::scroll_to("page".into(), place);
        let _: Option<()> = rig.result(to);
        rig.frame();
        let left = |rig: &mut Rig<App, Message>| {
            let mut texts = rig.texts().into_iter();
            let (_, place) = texts.find(|(text, _)| text == "Row 1").expect("a row");
            (place.x, place.width)
        };
        let before = left(&mut rig);
        rig.named(Named::ArrowDown);
        rig.named(Named::ArrowUp);
        assert_eq!(left(&mut rig), before);
    }
}

/// Who clicks where a row is told to be hits that row, whatever is scrolled.
mod told_places {
    use iced_core::widget::operation::scrollable::{AbsoluteOffset, scroll_to};
    use iced_widget::{container, scrollable, space};

    use super::*;
    use crate::table::{Column, Table, Width};
    use crate::tiles::Tiles;
    use crate::tree::{Level, Tree};

    #[derive(Debug, Clone, Copy)]
    enum Kind {
        List,
        Tiles { like_scrollable: bool },
        Table,
        Tree,
    }

    struct Page {
        kind: Kind,
        /// It stands in a page that scrolls.
        nested: bool,
        chosen: Chosen<usize>,
    }

    fn view(page: &Page) -> Element<'_, Event<usize>> {
        let keys = Keys::new(100, |at| at);
        let name = |at: usize| format!("Row {at}");
        let words = move |at: usize| text(name(at)).size(12);
        let chosen = &page.chosen;
        let block: Element<'_, _> = match page.kind {
            Kind::List => List::new("All", keys, chosen, name, move |at| words(at).into())
                .on_event(|event| event)
                .into(),
            Kind::Tiles { like_scrollable } => {
                let tile = move |at, _| words(at).into();
                let tiles = Tiles::new("All", keys, chosen, name, tile)
                    .on_event(|event| event)
                    .shape(look::Tiles::new(90.0, 20.0).gap(10.0).lead(12.0));
                if like_scrollable {
                    tiles.like_scrollable().into()
                } else {
                    tiles.into()
                }
            }
            Kind::Table => {
                let columns = vec![Column::new((), "Name", Width::REST)];
                let cell = move |at, (): &()| words(at).into();
                Table::new("All", keys, chosen, columns, name, cell)
                    .on_event(|event| event)
                    .into()
            }
            Kind::Tree => {
                let level = |_| Level {
                    depth: 0,
                    open: None,
                };
                Tree::new("All", keys, chosen, level, name, move |at| words(at).into())
                    .on_event(|event| event)
                    .into()
            }
        };
        if !page.nested {
            return Window::new(block).into();
        }
        let block = container(block).height(260);
        let all = iced_widget::column![space().height(100), block, space().height(600)];
        Window::new(scrollable(all).id("page")).into()
    }

    #[test]
    fn a_row_is_told_where_it_is_seen() {
        let kinds = [
            Kind::List,
            Kind::Tiles {
                like_scrollable: false,
            },
            Kind::Tiles {
                like_scrollable: true,
            },
            Kind::Table,
            Kind::Tree,
        ];
        for (kind, nested) in kinds
            .into_iter()
            .flat_map(|kind| [(kind, false), (kind, true)])
        {
            let page = Page {
                kind,
                nested,
                chosen: Chosen::default(),
            };
            let update = |page: &mut Page, event| {
                let keys = Keys::new(100, |at| at);
                page.chosen.follow(&event, Arrows::Choose, &keys);
                Task::none()
            };
            let mut rig = Rig::new(page, view, update, (300.0, 300.0));
            rig.wheel(Point::new(50.0, 200.0), -4.0);
            if nested {
                let to = AbsoluteOffset {
                    x: None,
                    y: Some(70.0),
                };
                let _: Option<()> = rig.result(scroll_to("page".into(), to));
                rig.frame();
            }
            let nodes = rig.result(access::tree()).expect("at once");
            let rows = nodes.iter().filter(|node| node.info.role == Role::Row);
            let near = rows.min_by(|one, other| {
                let far = |node: &Node| node.bounds.center().distance(Point::new(50.0, 160.0));
                far(one).total_cmp(&far(other))
            });
            let row = near.expect("a row");
            assert_ne!(row.info.label, "Row 0", "{kind:?}: it is scrolled");
            rig.click(row.bounds.center());
            let hit = rig.app.chosen.cursor().map(|at| format!("Row {at}"));
            let hit = hit.as_deref();
            assert_eq!(hit, Some(&*row.info.label), "{kind:?}, nested: {nested}");
        }
    }
}

mod many {
    //! A hundred thousand rows whose program finds a key by itself.

    use super::*;

    const COUNT: usize = 100_000;
    /// What comes above gets numbers from here on.
    const NEW: usize = 1_000_000;

    thread_local! {
        /// How often the list asked for a key.
        static ASKED: Cell<usize> = const { Cell::new(0) };
    }

    struct Many {
        above: usize,
        finds: bool,
        chosen: Chosen<usize>,
        moved: Vec<Event<usize>>,
    }

    impl Many {
        fn keys(&self) -> Keys<'_, usize> {
            let above = self.above;
            let keys = Keys::new(COUNT + above, move |row| {
                ASKED.set(ASKED.get() + 1);
                row.checked_sub(above).unwrap_or(NEW + row)
            });
            if !self.finds {
                return keys;
            }
            keys.found_by(move |key| Some(key.checked_sub(NEW).unwrap_or(key + above)))
        }
    }

    fn view(app: &Many) -> Element<'_, Event<usize>> {
        let look = look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0);
        let name = |row: usize| format!("Row {row}");
        let row = |row: usize| text(row).size(12).into();
        let list = List::new("Many", app.keys(), &app.chosen, name, row).look(look);
        Window::new(iced_widget::column![
            list.sortable().on_event(|event| event)
        ])
        .into()
    }

    fn update(app: &mut Many, event: Event<usize>) -> Task<Event<usize>> {
        let mut chosen = std::mem::take(&mut app.chosen);
        chosen.follow(&event, Arrows::Choose, &app.keys());
        app.chosen = chosen;
        app.moved.push(event);
        Task::none()
    }

    /// How often it was asked for a key while this was done.
    fn asked(
        rig: &mut Rig<Many, Event<usize>>,
        act: impl FnOnce(&mut Rig<Many, Event<usize>>),
    ) -> usize {
        ASKED.set(0);
        act(rig);
        ASKED.get()
    }

    #[test]
    fn a_list_whose_program_finds_the_keys_goes_over_all_rows_no_more() {
        for finds in [false, true] {
            let app = Many {
                above: 0,
                finds,
                chosen: Chosen::one(COUNT - 20),
                moved: Vec::new(),
            };
            let mut rig = Rig::new(app, view, update, SIZE);
            rig.wheel(at(3), -30_000.0);
            let few = |asked: usize, what: &str| {
                assert_eq!(asked < 2_000, finds, "{what}: {asked} keys, finds: {finds}");
            };
            let place = |rig: &mut Rig<Many, Event<usize>>| {
                let nodes = rig.result(access::tree()).expect("a tree").into_iter();
                let mut rows = nodes.filter(|node| node.info.role == Role::Row);
                rows.next().expect("a row").info.state.position
            };
            let before = place(&mut rig).expect("a place");
            let count = asked(&mut rig, |rig| {
                rig.app.above = 5;
                rig.frame();
            });
            few(count, "others come above");
            let after = (before.0 + 5, before.1 + 5);
            assert_eq!(place(&mut rig), Some(after), "it stays where it is");
            rig.click(at(1));
            few(
                asked(&mut rig, |rig| rig.named(Named::ArrowDown)),
                "an arrow",
            );
            let menu = |rig: &mut Rig<_, _>| rig.press(Key::Named(Named::F10), Modifiers::SHIFT);
            few(asked(&mut rig, menu), "the menu key");
            let shift = |rig: &mut Rig<_, _>| {
                rig.press(Key::Named(Named::ArrowDown), Modifiers::SHIFT);
            };
            few(asked(&mut rig, shift), "Shift and an arrow");
            let dragged = |rig: &mut Rig<_, _>| {
                rig.hold(at(1), Button::Left);
                rig.point(at(4));
                rig.let_go(Button::Left);
            };
            few(asked(&mut rig, dragged), "a row that is dragged");
            let last = rig.app.moved.last();
            assert!(matches!(last, Some(Event::Move { .. })), "{last:?}");
        }
    }
}

mod opened {
    //! What is held while a row is opened.

    use super::*;

    struct Own {
        app: App,
        tells: bool,
        held: bool,
    }

    fn view(own: &Own) -> Element<'_, Message> {
        let look = look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0);
        let look = if own.held { look.opens_held() } else { look };
        let name = |at: usize| format!("Row {at}");
        let row = |at: usize| text(at).size(12).into();
        let keys = Keys::from(&own.app.rows[..]);
        let list = List::new("Rows", keys, &own.app.chosen, name, row).look(look);
        let list = if own.tells {
            list.opens_with_keys()
        } else {
            list
        };
        Window::new(iced_widget::column![list.on_event(Message::List)]).into()
    }

    fn rig(tells: bool, held: bool) -> Rig<Own, Message> {
        let app = rows(100);
        let update = |own: &mut Own, message| super::update(&mut own.app, message);
        Rig::new(Own { app, tells, held }, view, update, SIZE)
    }

    fn opens(rig: &Rig<Own, Message>) -> Vec<Event<u32>> {
        let heard = rig.app.app.heard.iter();
        let is = |event: &&Event<u32>| matches!(event, Event::Open(_) | Event::OpenWith { .. });
        heard.filter(is).cloned().collect()
    }

    #[test]
    fn a_row_that_is_opened_with_ctrl_or_shift_says_so_on_wish() {
        for (held, ctrl, shift) in [
            (Modifiers::COMMAND, true, false),
            (Modifiers::SHIFT, false, true),
            (Modifiers::COMMAND | Modifiers::SHIFT, true, true),
        ] {
            let with = |key| Event::OpenWith { key, ctrl, shift };
            for (tells, look, opened) in [
                (true, false, vec![with(2)]),
                (true, true, vec![with(2)]),
                (false, true, vec![Event::Open(2)]),
                (false, false, vec![]),
            ] {
                let mut rig = rig(tells, look);
                let changed = iced_core::keyboard::Event::ModifiersChanged(held);
                rig.send(Input::Keyboard(changed));
                rig.click(at(2));
                rig.click(at(2));
                assert_eq!(opens(&rig), opened, "{held:?} {tells} {look}");
                let clicks = |event: &&Event<u32>| matches!(event, Event::Click { .. });
                assert_eq!(rig.app.app.heard.iter().filter(clicks).count(), 2);
            }
            for tells in [true, false] {
                let mut rig = rig(tells, false);
                rig.click(at(3));
                rig.press(Key::Named(Named::Enter), held);
                let opened = if tells { vec![with(3)] } else { vec![] };
                assert_eq!(opens(&rig), opened, "Enter with {held:?}");
            }
        }
    }

    #[test]
    fn nothing_is_told_after_the_opening_where_a_click_counts_when_it_is_over() {
        fn view(app: &App) -> Element<'_, Message> {
            let name = |at: usize| format!("Row {at}");
            let row = |at: usize| text(at).size(12).into();
            let look = look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0);
            let list = List::new("Rows", Keys::from(&app.rows[..]), &app.chosen, name, row);
            let list = list.look(look.on_release()).opens_with_keys();
            Window::new(iced_widget::column![list.on_event(Message::List)]).into()
        }
        for held in [Modifiers::COMMAND, Modifiers::SHIFT] {
            let mut rig = Rig::new(rows(100), view, super::update, SIZE);
            let changed = iced_core::keyboard::Event::ModifiersChanged(held);
            rig.send(Input::Keyboard(changed));
            rig.click(at(2));
            rig.click(at(2));
            let (key, ctrl) = (2, held == Modifiers::COMMAND);
            let shift = !ctrl;
            let told = [
                Event::Click { key, ctrl, shift },
                Event::OpenWith { key, ctrl, shift },
            ];
            assert_eq!(rig.app.heard, told);
            // The next click is one as ever.
            rig.click(at(4));
            assert_eq!(rig.app.heard.len(), 3);
        }
    }

    #[test]
    fn without_a_key_it_is_opened_as_ever() {
        let mut rig = rig(true, false);
        rig.click(at(2));
        rig.click(at(2));
        rig.named(Named::Enter);
        assert_eq!(opens(&rig), [Event::Open(2), Event::Open(2)]);
        assert_eq!(rig.app.app.heard.len(), 3, "one click and two openings");
    }
}

#[test]
fn an_event_may_give_no_message() {
    fn view(app: &App) -> Element<'_, Message> {
        let name = |at: usize| format!("Row {at}");
        let row = |at: usize| text(at).size(12).into();
        let look = look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0);
        let list = List::new("Rows", Keys::from(&app.rows[..]), &app.chosen, name, row);
        let told = |event| matches!(event, Event::Open(_)).then_some(Message::List(event));
        Window::new(column![list.look(look).on_event_maybe(told)]).into()
    }
    let mut rig = Rig::new(rows(100), view, update, SIZE);
    rig.app.chosen = Chosen::one(4);
    rig.click(at(2));
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.heard, []);
    assert_eq!(rig.app.chosen, Chosen::one(4));
    rig.named(Named::Enter);
    assert_eq!(rig.app.heard, [Event::Open(4)], "the list had the keyboard");
}

#[test]
fn a_notch_of_the_wheel_lays_the_rows_out_once() {
    use std::cell::Cell;
    thread_local!(static MADE: Cell<usize> = const { Cell::new(0) });
    fn view(top: &usize) -> Element<'_, usize> {
        static NOBODY: std::sync::LazyLock<Chosen<usize>> =
            std::sync::LazyLock::new(Chosen::default);
        let row = |_| {
            MADE.set(MADE.get() + 1);
            iced_widget::space().into()
        };
        let keys = Keys::new(1_000, |at| at);
        List::new("Rows", keys, &NOBODY, |_| String::new(), row)
            .top(*top, |row| row)
            .into()
    }
    let update = |top: &mut usize, row| {
        *top = row;
        iced_runtime::Task::none()
    };
    let mut rig = Rig::new(0, view, update, SIZE);
    rig.point(Point::new(20.0, 20.0));
    MADE.set(0);
    // The program builds its view anew, and nothing else has to. Further down, where rows lie above, too.
    rig.app = 100;
    rig.frame();
    let once = MADE.replace(0);
    rig.wheel(Point::new(20.0, 20.0), -1.0);
    assert!(rig.app > 100, "it was told");
    let more = MADE.replace(0);
    // Once for the event and once for the picture, as the rig builds the view for each.
    assert_eq!(more, 2 * once);
}

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::widget::Id;
use iced_core::widget::operation::focusable::{find_focused, focus};
use iced_core::widget::operation::scrollable::{AbsoluteOffset, scroll_to};
use iced_core::{Event as Input, Length, Point, Rectangle, Vector, touch, window};
use iced_runtime::Task;
use iced_widget::{button, column, opaque, scrollable, space, stack, text, text_input};
use rcubes_test::{Element, Rig};

mod ways;

use super::{Column, Dock, Event, Side, Wide, fit};
use crate::access::{self, Node, Role};
use crate::float::Select;
use crate::focus::{Area, Stop, Window};

/// The measures of a window with a list of places, two lists of files and a preview.
const LEAST: f32 = 488.0;
const LEFT: f32 = 240.0;
const RIGHT: f32 = 380.0;

struct App {
    left: bool,
    right: bool,
    first: Side,
    /// The width of a left column that can be moved.
    movable: Option<f32>,
    question: bool,
    /// Of the two fields of the main part and the one of the right column.
    texts: [String; 3],
    events: Vec<Event>,
    stored: u32,
    pressed: Vec<&'static str>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            left: true,
            right: true,
            first: Side::Right,
            movable: None,
            question: false,
            texts: Default::default(),
            events: Vec::new(),
            stored: 0,
            pressed: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Dock(Event),
    Width(f32),
    Stored,
    Text(usize, String),
    Press(&'static str),
    /// Closes the question and takes both columns away.
    Away,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Dock(event) => app.events.push(event),
        Message::Width(width) => app.movable = Some(width),
        Message::Stored => app.stored += 1,
        Message::Text(at, text) => app.texts[at] = text,
        Message::Press(what) => app.pressed.push(what),
        Message::Away => (app.question, app.left, app.right) = (false, false, false),
    }
    Task::none()
}

fn press<'a>(label: &'static str, message: Message) -> Element<'a, Message> {
    let shown = button(label).on_press(message.clone());
    Stop::button(shown, label, Some(message)).into()
}

fn view(app: &App) -> Element<'_, Message> {
    // The second field has no id, as most fields of a program.
    let one = text_input("", &app.texts[0]).on_input(|text| Message::Text(0, text));
    // no-label: only to see where the focus is
    let two = text_input("", &app.texts[1]).on_input(|text| Message::Text(1, text));
    let main = scrollable(column![
        one.id("one"),
        two,
        press("In the middle", Message::Press("middle")),
        space().width(Length::Fill).height(2000),
    ])
    .id("main");
    let home = button("Home").on_press(Message::Press("home"));
    let home = Stop::button(home, "Home", Some(Message::Press("home"))).id("home");
    let places = column![home, "Places below"];
    let left = app.left.then(|| {
        let left = Column::new("Places", places, app.movable.unwrap_or(LEFT));
        if app.movable.is_none() {
            return left;
        }
        left.movable("Places and files", 100.0..=400.0, Message::Width)
            .usual(LEFT)
            .on_end(Message::Stored)
    });
    let kinds = Select::new("Kind", vec!["Text", "Picture"], Some("Text"), |_| {
        Message::Press("kind")
    });
    // no-label: only to see where the focus is
    let search = text_input("", &app.texts[2]).on_input(|text| Message::Text(2, text));
    let larger = press("Larger", Message::Press("larger"));
    let preview = column![kinds, larger, search.id("search")];
    let right = app.right.then(|| Column::new("Preview", preview, RIGHT));
    let dock = Dock::new(main, LEAST)
        .left(left)
        .right(right)
        .gives_way(app.first)
        .on_event(Message::Dock);
    let question = app
        .question
        .then(|| opaque(Area::new(press("Away", Message::Away), "Question")));
    Window::new(stack![dock, question]).into()
}

type Tested = Rig<App, Message>;

fn rig(app: App, width: f32) -> Tested {
    Rig::new(app, view, update, (width, 400.0))
}

fn nodes(rig: &mut Tested) -> Vec<Node> {
    rig.result(access::tree()).unwrap_or_default()
}

fn place(rig: &mut Tested, label: &str) -> Option<Rectangle> {
    let mut all = nodes(rig).into_iter();
    let found = all.find(|node| node.info.label == label);
    found.map(|node| node.bounds)
}

fn stands(rig: &mut Tested) -> (bool, bool) {
    (
        place(rig, "Places").is_some(),
        place(rig, "Preview").is_some(),
    )
}

/// The label of the control with the focus, or the id of the field.
fn focused(rig: &mut Tested) -> String {
    let mut all = nodes(rig).into_iter().filter(|node| node.focused);
    if let Some(node) = all.next() {
        return node.info.label;
    }
    let field = rig.result(find_focused());
    field.map(|id| format!("{id:?}")).unwrap_or_default()
}

fn give(rig: &mut Tested, id: &'static str) {
    let _: Option<()> = rig.result(focus(Id::new(id)));
    rig.frame();
}

fn tab_to(rig: &mut Tested, label: &str) {
    for _ in 0..12 {
        rig.named(Named::Tab);
        if focused(rig) == label {
            return;
        }
    }
    panic!("Tab does not reach {label}");
}

fn width_of(rig: &mut Tested) -> f32 {
    place(rig, "Places").expect("a left column").width
}

fn widths(room: f32, left: bool, right: bool, first: Side) -> [Option<f32>; 2] {
    let fixed = |width| Wide {
        least: width,
        width,
    };
    let wanted = [left.then(|| fixed(LEFT)), right.then(|| fixed(RIGHT))];
    fit(room, (LEAST, 8.0), wanted, first)
}

#[test]
fn the_main_part_comes_first() {
    let (left, right) = (Some(LEFT), Some(RIGHT));
    for (room, wanted, stand) in [
        (1124.0, (true, true), [left, right]),
        (1123.0, (true, true), [left, None]),
        (736.0, (true, true), [left, None]),
        (735.0, (true, true), [None, None]),
        (736.0, (true, false), [left, None]),
        (876.0, (false, true), [None, right]),
        (875.0, (false, true), [None, None]),
        (5000.0, (false, false), [None, None]),
        (0.0, (true, true), [None, None]),
    ] {
        let found = widths(room, wanted.0, wanted.1, Side::Right);
        assert_eq!(found, stand, "{room} {wanted:?}");
    }
    // The other way round the right one stays.
    assert_eq!(widths(1123.0, true, true, Side::Left), [None, right]);
    assert_eq!(widths(875.0, true, true, Side::Left), [None, None]);
}

#[test]
fn nothing_stands_before_the_width_is_known() {
    let nothing = Some(Wide {
        least: 0.0,
        width: 0.0,
    });
    assert_eq!(
        fit(0.0, (0.0, 0.0), [nothing; 2], Side::Right),
        [None, None]
    );
}

#[test]
fn a_movable_column_becomes_narrow_before_one_goes() {
    let wide = |least, width| Some(Wide { least, width });
    let wanted = [wide(100.0, 200.0), wide(150.0, 300.0)];
    let fit = |room| fit(room, (400.0, 10.0), wanted, Side::Right);
    assert_eq!(fit(920.0), [Some(200.0), Some(300.0)]);
    assert_eq!(fit(820.0), [Some(200.0), Some(200.0)]);
    assert_eq!(fit(770.0), [Some(200.0), Some(150.0)]);
    assert_eq!(fit(700.0), [Some(130.0), Some(150.0)]);
    assert_eq!(fit(670.0), [Some(100.0), Some(150.0)]);
    assert_eq!(fit(669.0), [Some(200.0), None]);
    assert_eq!(fit(509.0), [None, None]);
}

#[test]
fn the_columns_stand_beside_the_main_part_with_a_gap() {
    let mut rig = rig(App::default(), 1200.0);
    let left = place(&mut rig, "Places").expect("a left column");
    let right = place(&mut rig, "Preview").expect("a right column");
    assert_eq!(left, Rectangle::new(Point::ORIGIN, [LEFT, 400.0].into()));
    let at = Point::new(1200.0 - RIGHT, 0.0);
    assert_eq!(right, Rectangle::new(at, [RIGHT, 400.0].into()));
    let middle = place(&mut rig, "In the middle").expect("the main part");
    assert_eq!(middle.x, LEFT + 8.0);
    let regions = nodes(&mut rig).into_iter();
    let regions = regions.filter(|node| node.info.role == Role::Region);
    assert_eq!(regions.count(), 2);
}

#[test]
fn a_narrow_window_takes_the_columns_away_and_a_wide_one_brings_them_back() {
    let mut rig = rig(App::default(), 1200.0);
    let shown = |left, right| Event::Shown { left, right };
    assert_eq!(rig.app.events, [shown(true, true)]);
    for (width, left, right) in [
        (1000.0, true, false),
        (700.0, false, false),
        (1124.0, true, true),
    ] {
        rig.app.events.clear();
        rig.resize((width, 400.0));
        assert_eq!(stands(&mut rig), (left, right), "{width}");
        assert_eq!(rig.app.events, [shown(left, right)]);
        assert!(rig.app.left && rig.app.right, "the wish stays");
    }
    rig.app.events.clear();
    rig.app.right = false;
    rig.frame();
    assert_eq!(rig.app.events, [shown(true, false)]);
    rig.resize((1100.0, 400.0));
    assert_eq!(rig.app.events.len(), 1, "nothing else is told");
    assert_eq!(rig.restless(), None);
}

#[test]
fn a_window_that_opens_narrow_tells_nothing() {
    let mut rig = rig(App::default(), 600.0);
    assert_eq!(stands(&mut rig), (false, false));
    assert_eq!(rig.app.events, []);
}

#[test]
fn the_main_part_keeps_its_scrolling_focus_and_caret() {
    let mut rig = rig(App::default(), 1200.0);
    give(&mut rig, "one");
    rig.write("ab");
    rig.named(Named::ArrowLeft);
    let down = AbsoluteOffset {
        x: None,
        y: Some(5.0),
    };
    let _: Option<()> = rig.result(scroll_to("main".into(), down));
    let before = place(&mut rig, "In the middle").expect("a button").y;
    rig.resize((700.0, 400.0));
    rig.write("c");
    rig.resize((1200.0, 400.0));
    rig.app.left = false;
    rig.frame();
    rig.write("d");
    assert_eq!(rig.app.texts[0], "acdb");
    let after = place(&mut rig, "In the middle").expect("a button").y;
    assert_eq!(after, before);
}

#[test]
fn a_column_that_goes_gives_the_keyboard_back() {
    // Also by the width alone.
    for narrow in [false, true] {
        let mut rig = rig(App::default(), 1200.0);
        give(&mut rig, "one");
        tab_to(&mut rig, "Larger");
        assert_eq!(
            rig.app.events.last(),
            Some(&Event::Focus(Some(Side::Right)))
        );
        if narrow {
            rig.resize((1000.0, 400.0));
        } else {
            rig.app.right = false;
            rig.frame();
        }
        rig.write("x");
        assert_eq!(focused(&mut rig), "In the middle", "where Tab came from");
        assert_eq!(rig.app.events.last(), Some(&Event::Focus(None)));
    }
}

#[test]
fn a_field_without_a_name_is_found_again_when_the_column_before_it_goes() {
    let mut rig = rig(App::default(), 1200.0);
    give(&mut rig, "one");
    rig.named(Named::Tab);
    rig.write("a");
    assert_eq!(rig.app.texts[1], "a");
    // Back over the first field into the left column.
    for _ in 0..2 {
        rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    }
    assert_eq!(focused(&mut rig), "Home");
    rig.app.left = false;
    rig.frame();
    rig.write("b");
    assert_eq!(rig.app.texts, ["b", "a", ""], "the last one that had it");

    let mut rig = self::rig(App::default(), 1200.0);
    let field = Point::new(400.0, 45.0);
    rig.click(field);
    rig.write("a");
    assert_eq!(rig.app.texts[1], "a");
    // The program itself leads into the column, past Tab.
    give(&mut rig, "home");
    assert_eq!(focused(&mut rig), "Home");
    rig.app.left = false;
    rig.frame();
    rig.write("b");
    assert_eq!(rig.app.texts, ["", "ab", ""]);
}

#[test]
fn a_column_that_had_the_keyboard_first_gives_it_to_the_main_part() {
    let mut rig = rig(App::default(), 1200.0);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Home");
    rig.app.left = false;
    rig.frame();
    rig.write("x");
    assert_eq!(rig.app.texts[0], "x");
}

#[test]
fn a_question_that_takes_the_column_away_gives_the_keyboard_to_the_work() {
    let mut rig = rig(App::default(), 1200.0);
    give(&mut rig, "one");
    tab_to(&mut rig, "Larger");
    rig.app.question = true;
    rig.frame();
    assert_eq!(focused(&mut rig), "Away");
    rig.named(Named::Enter);
    assert_eq!(stands(&mut rig), (false, false));
    assert_eq!(focused(&mut rig), "In the middle");
}

#[test]
fn a_question_that_leaves_the_column_keeps_both_ways_back() {
    let mut rig = rig(App::default(), 1200.0);
    give(&mut rig, "one");
    tab_to(&mut rig, "Larger");
    rig.app.question = true;
    rig.frame();
    rig.app.question = false;
    rig.frame();
    assert_eq!(focused(&mut rig), "Larger");
    rig.named(Named::Escape);
    assert_eq!(focused(&mut rig), "In the middle");
}

#[test]
fn escape_closes_what_is_open_and_then_leads_out() {
    let mut rig = rig(App::default(), 1200.0);
    give(&mut rig, "one");
    tab_to(&mut rig, "Kind");
    rig.named(Named::Enter);
    assert!(place(&mut rig, "Picture").is_some(), "the list is open");
    rig.named(Named::Escape);
    assert!(place(&mut rig, "Picture").is_none());
    assert_eq!(focused(&mut rig), "Kind");
    rig.named(Named::Escape);
    assert_eq!(focused(&mut rig), "In the middle");
    assert_eq!(stands(&mut rig), (true, true), "both are still there");
}

#[test]
fn a_click_into_a_column_and_a_field_there_lead_back_too() {
    for escapes in [false, true] {
        let mut rig = rig(App::default(), 1200.0);
        rig.click(Point::new(400.0, 45.0));
        rig.write("a");
        let larger = place(&mut rig, "Larger").expect("a button");
        let below = Vector::new(0.0, larger.height);
        rig.click(larger.center() + below);
        rig.write("s");
        assert_eq!(rig.app.texts, ["", "a", "s"]);
        if escapes {
            // The field gives up the focus by itself.
            rig.named(Named::Escape);
        } else {
            rig.app.right = false;
            rig.frame();
        }
        rig.write("b");
        assert_eq!(rig.app.texts, ["", "ab", "s"], "escapes: {escapes}");
    }
}

#[test]
fn a_click_into_the_main_part_leads_out() {
    let mut rig = rig(App::default(), 1200.0);
    tab_to(&mut rig, "Larger");
    rig.click(Point::new(400.0, 10.0));
    assert_eq!(rig.app.events.last(), Some(&Event::Focus(None)));
    // Who clicks where nothing is does not want to be led back later.
    tab_to(&mut rig, "Larger");
    rig.click(Point::new(400.0, 300.0));
    rig.app.right = false;
    rig.frame();
    assert_eq!(focused(&mut rig), "");
}

#[test]
fn a_column_without_room_is_really_gone() {
    let mut rig = rig(App::default(), 1200.0);
    let larger = place(&mut rig, "Larger").expect("a button").center();
    rig.hold(larger, Button::Left);
    rig.app.right = false;
    rig.frame();
    rig.let_go(Button::Left);
    rig.app.right = true;
    rig.frame();
    // It does not know of the button that went down before.
    rig.let_go(Button::Left);
    assert_eq!(rig.app.pressed.len(), 0);
    rig.resize((1000.0, 400.0));
    rig.click(Point::new(larger.x.min(990.0), larger.y));
    assert_eq!(rig.app.pressed.len(), 0);
    assert_eq!(place(&mut rig, "Larger"), None);
}

#[test]
fn the_border_moves_with_the_pointer_the_keyboard_and_one_finger() {
    let app = App {
        movable: Some(200.0),
        ..App::default()
    };
    let mut rig = rig(app, 1200.0);
    assert_eq!(width_of(&mut rig), 200.0);
    let grip = Point::new(204.0, 300.0);
    rig.hold(grip, Button::Left);
    rig.point(grip + Vector::new(50.0, 0.0));
    assert_eq!((width_of(&mut rig), rig.app.stored), (250.0, 0));
    rig.let_go(Button::Left);
    assert_eq!((rig.app.movable, rig.app.stored), (Some(250.0), 1));

    tab_to(&mut rig, "Places and files");
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.movable, Some(258.0));
    rig.named(Named::Home);
    assert_eq!(rig.app.movable, Some(100.0));
    rig.named(Named::Delete);
    assert_eq!(rig.app.movable, Some(LEFT));
    rig.named(Named::End);
    // 1200 without the right column, two gaps and the least of the main part.
    assert_eq!(rig.app.movable, Some(1200.0 - RIGHT - 16.0 - LEAST));

    // Beside the gap, where a finger still takes it. The button below does not hear of it.
    let from = Point::new(width_of(&mut rig) - 5.0, 10.0);
    let finger = |id, position| {
        let id = touch::Finger(id);
        Input::Touch(touch::Event::FingerPressed { id, position })
    };
    let moved = |id, position| {
        let id = touch::Finger(id);
        Input::Touch(touch::Event::FingerMoved { id, position })
    };
    let start = width_of(&mut rig);
    rig.send(finger(1, from));
    rig.send(finger(2, Point::new(700.0, 300.0)));
    rig.send(moved(2, Point::new(300.0, 300.0)));
    assert_eq!(width_of(&mut rig), start, "a second finger changes nothing");
    rig.send(moved(1, from - Vector::new(40.0, 0.0)));
    assert_eq!(width_of(&mut rig), start - 40.0);
    assert_eq!(rig.app.pressed.len(), 0);
}

#[test]
fn a_narrow_window_makes_a_movable_column_narrow_and_tells_nobody() {
    let app = App {
        movable: Some(300.0),
        right: false,
        ..App::default()
    };
    let mut rig = rig(app, 1200.0);
    rig.resize((LEAST + 8.0 + 150.0, 400.0));
    assert_eq!(width_of(&mut rig), 150.0);
    assert_eq!(rig.app.movable, Some(300.0));
    // The border lies where the column ends.
    let border = place(&mut rig, "Places and files").expect("a border");
    assert_eq!(border.x, 150.0);
    rig.resize((1200.0, 400.0));
    assert_eq!(width_of(&mut rig), 300.0);
}

#[test]
fn the_window_that_loses_the_keyboard_lets_the_border_go() {
    let app = App {
        movable: Some(200.0),
        ..App::default()
    };
    let mut rig = rig(app, 1200.0);
    rig.hold(Point::new(204.0, 300.0), Button::Left);
    rig.send(Input::Window(window::Event::Unfocused));
    rig.point(Point::new(300.0, 300.0));
    assert_eq!(rig.app.movable, Some(200.0));
}

#[test]
fn a_text_that_is_too_long_stays_in_its_column() {
    fn narrow(_: &App) -> Element<'_, Message> {
        let long =
            text("A name that is much longer than its column").wrapping(text::Wrapping::None);
        Dock::new("Files", 100.0)
            .left(Column::new("Places", long, 100.0))
            .into()
    }
    let mut rig: Tested = Rig::new(App::default(), narrow, update, (300.0, 40.0));
    let theme = crate::theme::Colors::LIGHT.theme("Light");
    let (size, dots) = rig.picture(&theme, 1.0);
    let row = |y: u32| {
        let from = ((y * size.width + 100) * 4) as usize;
        dots[from..from + 8 * 4].to_vec()
    };
    let ground = row(0);
    assert!(
        (0..size.height).all(|y| row(y) == ground),
        "the gap is empty"
    );
}

#[test]
fn nothing_sticks_out_of_the_corners_whatever_the_padding_is() {
    fn full(_: &App) -> Element<'_, Message> {
        let loud = iced_widget::container(space().width(Length::Fill).height(Length::Fill));
        Dock::new("Files", 100.0)
            .left(Column::new("Places", loud.style(black), 100.0))
            .look(crate::look::Dock::default().padding(0))
            .into()
    }
    fn black(_: &iced_core::Theme) -> iced_widget::container::Style {
        // fixed-colour: only to see it in the picture
        iced_widget::container::background(iced_core::Color::BLACK)
    }
    let mut rig: Tested = Rig::new(App::default(), full, update, (300.0, 60.0));
    let theme = crate::theme::Colors::LIGHT.theme("Light");
    let (size, dots) = rig.picture(&theme, 1.0);
    let is_black = |x: u32, y: u32| {
        let from = ((y * size.width + x) * 4) as usize;
        dots[from..from + 3].iter().all(|part| *part < 40)
    };
    assert!(is_black(50, 30), "the content is there");
    for (x, y) in [(3, 3), (96, 3), (3, 56), (96, 56), (2, 30), (50, 2)] {
        assert!(!is_black(x, y), "{x} {y}");
    }
}

/// The rig builds a new view for each event. iced keeps the one it has while nobody sends a message.
#[test]
fn escape_in_a_field_of_a_column_leads_back_at_once() {
    use iced_core::keyboard::{Event as Keys, Location, key};
    use iced_core::widget::Operation;
    use iced_core::widget::operation::{Outcome, black_box, focusable::is_focused};
    use iced_core::{Theme, clipboard, mouse};
    use iced_runtime::user_interface::{Cache, UserInterface};

    let field = |id: &'static str| {
        // no-label: only to see where the focus is
        text_input::<(), Theme, ()>("", "").id(id).on_input(|_| ())
    };
    let dock = Dock::new(field("work"), 100.0).left(Column::new("Search", field("search"), 100.0));
    let view: crate::Element<'_, (), ()> = Window::new(dock).into();
    let mut page = UserInterface::build(view, [300.0, 100.0].into(), Cache::new(), &mut ());
    for id in ["work", "search"] {
        page.operate(&(), &mut black_box(&mut focus::<()>(Id::new(id))));
    }
    let escape = Key::Named(Named::Escape);
    let escape = Input::Keyboard(Keys::KeyPressed {
        key: escape.clone(),
        modified_key: escape,
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: Location::Standard,
        modifiers: Modifiers::empty(),
        text: None,
        repeat: false,
    });
    let mut messages = Vec::new();
    let _ = page.update(
        &[escape],
        mouse::Cursor::Unavailable,
        &mut (),
        &mut clipboard::Null,
        &mut messages,
    );
    let mut asks = is_focused(Id::new("work"));
    page.operate(&(), &mut black_box(&mut asks));
    assert!(matches!(asks.finish(), Outcome::Some(true)));
}

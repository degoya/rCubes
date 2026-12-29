use iced_core::keyboard::key::{NativeCode, Physical};
use iced_core::keyboard::{self, Key, Location, Modifiers, key::Named};
use iced_core::{Event, Length, Point, Rectangle, Theme, Vector, touch};
use iced_runtime::Task;
use iced_widget::{column, container, scrollable};
use rcubes_test::{Element, Rig};

use super::{DAY, Offers, Time, Times, offers};
use crate::access::{self, Node, Role};
use crate::dock::{Column, Dock};
use crate::focus::{Stop, Window};
use crate::input::usual_field;
use crate::look::{self, MenuStyle};
use crate::{date, layout, time};

fn at(hour: u32, minute: u32) -> Time {
    Time::new(hour, minute).expect("a time")
}

fn german() -> Times {
    Times::new("HH:mm", ["AM", "PM"])
}

struct App {
    text: String,
    label: &'static str,
    times: Times,
    limits: (Time, Time),
    step: u32,
    begins: Option<Time>,
    enabled: bool,
    look: Option<look::Offers>,
    field_look: Option<look::Field>,
    /// The choice comes in a message of its own.
    own: bool,
    submits: bool,
    width: f32,
    /// So much stands above the field.
    above: f32,
    /// The page scrolls, with so much below the field.
    page: Option<f32>,
    log: Vec<String>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            text: "16:10".to_owned(),
            label: "Start",
            times: german(),
            limits: (Time::MIN, Time::MAX),
            step: 30,
            begins: None,
            enabled: true,
            look: None,
            field_look: None,
            own: false,
            submits: false,
            width: 200.0,
            above: 0.0,
            page: None,
            log: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Typed(String),
    Took(Time),
    Submitted,
    Other,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    let said = match message {
        Message::Typed(text) => {
            app.text.clone_from(&text);
            format!("typed {text}")
        }
        Message::Took(time) => {
            app.text = app.times.write(time);
            format!("took {}:{:02}", time.hour(), time.minute())
        }
        Message::Submitted => "submitted".to_owned(),
        Message::Other => "other".to_owned(),
    };
    app.log.push(said);
    Task::none()
}

fn offered(app: &App) -> Offers<'_, Message> {
    let mut offers = offers()
        .least(app.limits.0)
        .most(app.limits.1)
        .step(app.step);
    if let Some(time) = app.begins {
        offers = offers.at(time);
    }
    if app.own {
        offers = offers.on_choose(Message::Took);
    }
    match &app.look {
        Some(look) => offers.look(look.clone()),
        None => offers,
    }
}

fn view(app: &App) -> Element<'_, Message> {
    let mut field = time::field(app.label, &app.text, app.times.clone(), offered(app))
        .id("time")
        .width(app.width);
    if app.enabled {
        field = field.on_input(Message::Typed);
    }
    if app.submits {
        field = field.on_submit(Message::Submitted);
    }
    if let Some(look) = &app.field_look {
        field = field.look(look.clone());
    }
    let above = iced_widget::Space::new().height(app.above);
    let other = Stop::button(
        iced_widget::Space::new().width(80).height(30),
        "Other",
        Some(Message::Other),
    );
    let page = column![above, field, other].spacing(20);
    let page: Element<'_, Message> = match app.page {
        Some(below) => {
            let below = iced_widget::Space::new().height(below);
            scrollable(column![page, below].width(Length::Fill)).into()
        }
        None => page.into(),
    };
    Window::new(container(page).padding(10)).into()
}

type Tested = Rig<App, Message>;

fn rig_in(app: App, size: (f32, f32)) -> Tested {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new(app, view, update, size)
}

fn rig(app: App) -> Tested {
    rig_in(app, (400.0, 500.0))
}

fn log(rig: &mut Tested) -> Vec<String> {
    std::mem::take(&mut rig.app.log)
}

fn with_role(rig: &mut Tested, role: Role) -> Vec<Node> {
    let mut nodes = rig.result(access::tree()).unwrap_or_default();
    nodes.retain(|node| node.info.role == role);
    nodes
}

/// The entries of the open list, each with its place.
fn rows(rig: &mut Tested) -> Vec<Node> {
    with_role(rig, Role::ListItem)
}

fn labels(rig: &mut Tested) -> Vec<String> {
    let rows = rows(rig).into_iter();
    rows.map(|node| node.info.label).collect()
}

fn is_open(rig: &mut Tested) -> bool {
    !with_role(rig, Role::List).is_empty()
}

/// The entry with the keys.
fn cursor(rig: &mut Tested) -> Option<String> {
    let mut rows = rows(rig).into_iter();
    rows.find(|node| node.focused).map(|node| node.info.label)
}

fn ticked(rig: &mut Tested) -> Vec<String> {
    let rows = rows(rig).into_iter();
    let ticked = rows.filter(|node| node.info.state.checked == Some(true));
    ticked.map(|node| node.info.label).collect()
}

fn row(rig: &mut Tested, label: &str) -> Rectangle {
    let mut rows = rows(rig).into_iter();
    let found = rows.find(|node| node.info.label == label);
    found.expect("an entry").bounds
}

fn button(rig: &mut Tested) -> Rectangle {
    let label = rig.app.label;
    let mut all = with_role(rig, Role::Button).into_iter();
    all.find(|node| node.info.label == label)
        .expect("a button")
        .bounds
}

fn has_field(rig: &mut Tested) -> bool {
    let fields = with_role(rig, Role::Field);
    fields.iter().any(|node| node.focused)
}

/// The list of a field with this text, opened with a key.
fn opened(app: App) -> Tested {
    let mut rig = rig(app);
    rig.named(Named::Tab);
    rig.named(Named::F4);
    assert!(is_open(&mut rig));
    log(&mut rig);
    rig
}

fn text(text: &str) -> App {
    App {
        text: text.to_owned(),
        ..App::default()
    }
}

fn alt(key: Named) -> impl Fn(&mut Tested) {
    move |rig| rig.press(Key::Named(key), Modifiers::ALT)
}

/// A key that goes down, or that is held.
fn key(key: Named, repeat: bool) -> Event {
    let key = Key::Named(key);
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: Location::Standard,
        modifiers: Modifiers::empty(),
        text: None,
        repeat,
    })
}

fn finger(id: u64, position: Point) -> [Event; 3] {
    let id = touch::Finger(id);
    [
        touch::Event::FingerPressed { id, position },
        touch::Event::FingerMoved { id, position },
        touch::Event::FingerLifted { id, position },
    ]
    .map(Event::Touch)
}

#[test]
fn it_calculates_round_midnight() {
    assert_eq!(Time::new(24, 0), None);
    assert_eq!(Time::new(0, 60), None);
    assert_eq!((Time::MIN, Time::MAX), (at(0, 0), at(23, 59)));
    assert_eq!((at(17, 5).hour(), at(17, 5).minute()), (17, 5));
    for (from, minutes, to) in [
        (at(23, 30), 60, at(0, 30)),
        (at(0, 30), -60, at(23, 30)),
        (at(9, 0), 0, at(9, 0)),
        (at(9, 0), 3 * 1440 + 1, at(9, 1)),
        (at(12, 0), i32::MIN, at(9, 52)),
        (at(12, 0), i32::MAX, at(14, 7)),
    ] {
        assert_eq!(from.plus_minutes(minutes), to, "{from:?} {minutes}");
    }
    let day = |time: Time| time.is_between(at(8, 0), at(17, 0));
    let night = |time: Time| time.is_between(at(22, 0), at(6, 0));
    for (time, by_day, by_night) in [
        (at(8, 0), true, false),
        (at(17, 0), true, false),
        (at(17, 1), false, false),
        (at(22, 0), false, true),
        (at(0, 0), false, true),
        (at(6, 0), false, true),
        (at(6, 1), false, false),
    ] {
        assert_eq!((day(time), night(time)), (by_day, by_night), "{time:?}");
    }
    assert!(at(3, 0).is_between(Time::MIN, Time::MAX));
}

#[test]
fn the_list_begins_near_what_is_typed_and_goes_round_the_day() {
    let times = |typed| offers::<()>().times(typed);
    let list = times(Some(at(16, 10)));
    assert_eq!(list.len(), 48);
    assert_eq!(list[..2], [at(16, 0), at(16, 30)]);
    assert_eq!(list[15..17], [at(23, 30), at(0, 0)]);
    assert_eq!(list[47], at(15, 30));
    assert_eq!(times(None)[0], at(8, 0));
    assert_eq!(offers::<()>().at(at(12, 20)).times(None)[0], at(12, 0));
    // What the program says counts only without a time.
    let begins = offers::<()>().at(at(12, 0));
    assert_eq!(begins.times(Some(at(16, 10)))[0], at(16, 0));
}

#[test]
fn an_end_is_offered_from_its_start_on_and_in_order() {
    let list = offers::<()>().least(at(16, 15)).times(Some(at(17, 15)));
    assert_eq!((list[0], list.len()), (at(16, 15), 16));
    assert_eq!(list[15], at(23, 45));
    assert!(list.is_sorted());
}

#[test]
fn limits_and_steps_are_free() {
    let shift = offers::<()>().least(at(22, 0)).most(at(6, 0)).step(60);
    let list = shift.times(None);
    assert_eq!((list.len(), list[0]), (9, at(22, 0)));
    assert_eq!((list[2], list[8]), (at(0, 0), at(6, 0)), "over midnight");
    let quarters = offers::<()>().most(at(1, 10)).step(15).times(None);
    assert_eq!(quarters.last(), Some(&at(1, 0)));
    assert_eq!(quarters.len(), 5);
    assert_eq!(offers::<()>().step(1).times(None).len(), DAY as usize);
    assert_eq!(offers::<()>().step(0).times(None).len(), 48);
    let few = offers::<()>().step(u32::MAX);
    assert_eq!(few.times(Some(at(23, 0))), [Time::MIN]);
    let one = offers::<()>().least(at(9, 5)).most(at(9, 5));
    assert_eq!(one.times(None), [at(9, 5)]);
    // Seven hours do not fill a day: the last step is a short one.
    let odd = offers::<()>().step(420).times(Some(at(22, 0)));
    assert_eq!(odd, [at(21, 0), at(0, 0), at(7, 0), at(14, 0)]);
}

#[test]
fn keys_open_and_close_it() {
    for opens in [Named::F4, Named::ArrowDown, Named::ArrowUp] {
        let mut rig = rig(App::default());
        rig.named(Named::Tab);
        let press = |rig: &mut Tested| match opens {
            Named::F4 => rig.named(opens),
            _ => alt(opens)(rig),
        };
        press(&mut rig);
        assert!(is_open(&mut rig), "{opens:?}");
        let labels = labels(&mut rig);
        assert_eq!((labels.len(), &*labels[0]), (48, "16:00"));
        press(&mut rig);
        assert!(!is_open(&mut rig), "{opens:?}");
        press(&mut rig);
        rig.named(Named::Escape);
        assert!(!is_open(&mut rig) && has_field(&mut rig));
        assert!(log(&mut rig).is_empty());
        rig.write("5");
        assert_eq!(log(&mut rig), ["typed 16:105"], "the caret is at the end");
    }
    let mut rig = opened(App::default());
    rig.named(Named::Tab);
    assert!(!is_open(&mut rig) && !has_field(&mut rig), "it went on");
}

#[test]
fn the_keys_begin_on_the_typed_time_else_on_none() {
    let mut rig = opened(text("9"));
    assert_eq!(cursor(&mut rig).as_deref(), Some("09:00"));
    assert_eq!(ticked(&mut rig), ["09:00"]);
    let mut rig = opened(App::default());
    assert_eq!((cursor(&mut rig), ticked(&mut rig)), (None, vec![]));
    rig.named(Named::Enter);
    assert!(is_open(&mut rig), "there is nothing to take");
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowDown);
    assert_eq!(cursor(&mut rig).as_deref(), Some("16:30"));
    rig.named(Named::Enter);
    assert!(!is_open(&mut rig) && has_field(&mut rig));
    assert_eq!(log(&mut rig), ["typed 16:30"]);
    let mut rig = opened(App::default());
    for (key, wanted) in [
        (Named::End, "15:30"),
        (Named::Home, "16:00"),
        (Named::ArrowUp, "15:30"),
    ] {
        rig.named(key);
        assert_eq!(cursor(&mut rig).as_deref(), Some(wanted));
    }
}

#[test]
fn a_digit_leads_to_the_next_time_that_begins_with_it() {
    let mut rig = opened(text(""));
    for wanted in ["10:00", "10:30", "11:00"] {
        rig.press(Key::Character("1".into()), Modifiers::empty());
        assert_eq!(cursor(&mut rig).as_deref(), Some(wanted));
    }
    // In a menu with a letter for each entry it takes a time at once.
    let menu = look::Menu::new(MenuStyle::of).letters();
    let mut rig = opened(App {
        look: Some(look::Offers::new(menu)),
        ..text("")
    });
    rig.press(Key::Character("1".into()), Modifiers::empty());
    assert_eq!(log(&mut rig), ["typed 10:00"]);
}

#[test]
fn the_button_opens_it_below_the_field() {
    let mut rig = rig(App::default());
    let button = button(&mut rig);
    assert!(button.width >= 24.0 && button.height >= 24.0);
    rig.click(button.center());
    assert!(is_open(&mut rig));
    let list = with_role(&mut rig, Role::List)[0].bounds;
    let field = with_role(&mut rig, Role::Field)[0].bounds;
    assert_eq!((list.x, list.width), (field.x, field.width));
    assert!(list.y >= field.y + field.height);
    let place = row(&mut rig, "17:00");
    assert!(place.height >= 24.0);
    rig.click(place.center());
    assert!(!is_open(&mut rig) && has_field(&mut rig));
    assert_eq!(log(&mut rig), ["typed 17:00"]);
}

#[test]
fn a_click_beside_it_only_closes_it() {
    let mut rig = rig(App::default());
    let button = button(&mut rig).center();
    let other = with_role(&mut rig, Role::Button);
    let other = other.iter().find(|node| node.info.label == "Other");
    let other = other.expect("a button").bounds;
    rig.click(button);
    rig.click(Point::new(390.0, other.center_y()));
    assert!(!is_open(&mut rig) && has_field(&mut rig));
    assert!(log(&mut rig).is_empty());
}

/// Whoever clicks on the time that was typed short, or presses Space there, gets it written in full.
/// With Enter the text stays as it is.
#[test]
fn the_typed_time_is_written_in_full_by_a_click_and_by_space() {
    let mut rig = opened(text("9"));
    let place = row(&mut rig, "09:00").center();
    rig.click(place);
    assert_eq!(log(&mut rig), ["typed 09:00"]);
    let mut rig = opened(text("9"));
    rig.named(Named::Space);
    assert!(!is_open(&mut rig) && has_field(&mut rig));
    assert_eq!(log(&mut rig), ["typed 09:00"]);
    let mut rig = opened(text("9"));
    rig.named(Named::Enter);
    assert!(!is_open(&mut rig) && log(&mut rig).is_empty());
}

/// As with a number: nobody who scrolls a page may change a time by that.
#[test]
fn the_wheel_never_changes_the_time() {
    let mut rig = rig(App {
        page: Some(900.0),
        ..App::default()
    });
    let top = |rig: &mut Tested| button(rig).center();
    let before = top(&mut rig);
    rig.named(Named::Tab);
    rig.wheel(before, -1.0);
    rig.frame();
    assert!(log(&mut rig).is_empty());
    let after = top(&mut rig);
    assert!(after.y < before.y, "the page scrolls");
    rig.wheel(before, 1.0);
    // Over the open list the list scrolls, and the page stays.
    let at_field = top(&mut rig);
    rig.click(at_field);
    let place = row(&mut rig, "17:00");
    rig.wheel(place.center(), -1.0);
    assert!(row(&mut rig, "17:00").y < place.y);
    rig.wheel(Point::new(390.0, 490.0), -1.0);
    assert_eq!(top(&mut rig), at_field);
    assert!(log(&mut rig).is_empty() && is_open(&mut rig));
}

#[test]
fn one_finger_opens_scrolls_and_takes() {
    let mut rig = rig(App::default());
    let button = button(&mut rig).center();
    for event in finger(1, button) {
        rig.send(event);
    }
    assert!(is_open(&mut rig));
    let place = row(&mut rig, "18:00");
    let [down, ..] = finger(1, place.center());
    let [_, moved, up] = finger(1, place.center() - Vector::new(0.0, 60.0));
    for event in [down, moved, up] {
        rig.send(event);
    }
    assert!(is_open(&mut rig) && log(&mut rig).is_empty(), "it scrolled");
    let now = row(&mut rig, "18:00");
    assert!((now.y - place.y + 60.0).abs() < 1.0);
    for event in finger(1, now.center()) {
        rig.send(event);
    }
    assert!(!is_open(&mut rig) && has_field(&mut rig));
    assert_eq!(log(&mut rig), ["typed 18:00"]);
}

#[test]
fn it_stays_inside_narrow_and_low_windows() {
    for (size, above) in [
        ((130.0, 500.0), 0.0),
        ((400.0, 130.0), 0.0),
        ((400.0, 300.0), 200.0),
    ] {
        let mut rig = rig_in(
            App {
                above,
                width: size.0 - 20.0,
                ..App::default()
            },
            size,
        );
        rig.named(Named::Tab);
        rig.named(Named::F4);
        let list = with_role(&mut rig, Role::List)[0].bounds;
        let window = Rectangle::with_size(size.into());
        assert!(list.is_within(&window), "{size:?} {list:?}");
        assert!(list.height >= 40.0, "{size:?} {list:?}");
        // The time with the keys is in sight.
        for key in [Named::End, Named::Home] {
            rig.named(key);
            rig.frame();
            let rows = rows(&mut rig).into_iter();
            let at = rows.filter(|node| node.focused).map(|node| node.bounds);
            for at in at {
                assert!(at.is_within(&list), "{size:?} {key:?}");
            }
        }
    }
}

/// With limits the list does not begin at the typed time, which may be far down.
#[test]
fn the_typed_time_is_in_sight() {
    let app = || App {
        limits: (at(0, 30), Time::MAX),
        ..text("22:00")
    };
    let mut by_button = rig(app());
    let button = button(&mut by_button).center();
    by_button.click(button);
    for mut rig in [opened(app()), by_button] {
        rig.frame();
        let list = with_role(&mut rig, Role::List)[0].bounds;
        assert!(row(&mut rig, "22:00").is_within(&list));
        assert_eq!(cursor(&mut rig).as_deref(), Some("22:00"));
    }
}

#[test]
fn a_program_may_tell_a_chosen_time_from_a_typed_one() {
    let mut rig = opened(App {
        own: true,
        times: Times::new("h:mm tt", ["AM", "PM"]),
        ..text("9 pm")
    });
    assert_eq!(cursor(&mut rig).as_deref(), Some("9:00 PM"));
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["took 21:30"]);
    assert_eq!(rig.app.text, "9:30 PM");
    rig.write("x");
    assert_eq!(log(&mut rig), ["typed 9:30 PMx"]);
}

#[test]
fn a_program_may_have_the_whole_text_marked_when_it_closes() {
    let usual = look::Offers::new(look::Menu::new(MenuStyle::of));
    for (look, typed) in [(usual.clone(), "09:007"), (usual.marks_text(), "7")] {
        let mut rig = opened(App {
            look: Some(look),
            ..text("09:00")
        });
        rig.named(Named::Escape);
        rig.write("7");
        assert_eq!(log(&mut rig), [format!("typed {typed}")]);
    }
}

/// In the look of a program nothing has the ring before the pointer is on it.
#[test]
fn a_program_shows_only_the_tick_after_a_click() {
    let mut rig = rig(App {
        look: Some(look::Offers::new(look::Menu::new(MenuStyle::of))),
        ..text("9")
    });
    let button = button(&mut rig).center();
    rig.click(button);
    assert_eq!(cursor(&mut rig), None);
    assert_eq!(ticked(&mut rig), ["09:00"]);
    rig.named(Named::Escape);
    rig.named(Named::F4);
    assert_eq!(cursor(&mut rig).as_deref(), Some("09:00"));
}

#[test]
fn the_key_that_closed_it_does_nothing_more_while_it_is_held() {
    let mut rig = opened(App {
        submits: true,
        ..App::default()
    });
    rig.named(Named::ArrowDown);
    rig.send(key(Named::Enter, false));
    assert_eq!(log(&mut rig), ["typed 16:00"]);
    for _ in 0..3 {
        rig.send(key(Named::Enter, true));
    }
    assert!(log(&mut rig).is_empty() && !is_open(&mut rig));
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["submitted"]);
    // The same with the one that closes it at once: nothing else hears of it either.
    let mut rig = opened(App::default()).unused(|event| {
        let held = |key: &Key| *key == Key::Named(Named::F4);
        matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) if held(key))
            .then_some(Message::Other)
    });
    rig.send(key(Named::F4, false));
    rig.send(key(Named::F4, true));
    assert!(!is_open(&mut rig) && log(&mut rig).is_empty());
}

#[test]
fn a_disabled_field_does_not_open() {
    let mut rig = rig(App {
        enabled: false,
        ..App::default()
    });
    rig.named(Named::Tab);
    rig.named(Named::F4);
    rig.click(Point::new(195.0, 45.0));
    assert!(!is_open(&mut rig));
    // Also while it is open.
    let mut rig = opened(App::default());
    rig.app.enabled = false;
    rig.frame();
    assert!(!is_open(&mut rig));
}

#[test]
fn another_field_in_its_place_is_closed() {
    fn view(app: &App) -> Element<'_, Message> {
        let field = time::field(app.label, &app.text, app.times.clone(), offered(app));
        Window::new(field.on_input(Message::Typed)).into()
    }
    let mut rig = Rig::new(App::default(), view, update, (300.0, 400.0));
    rig.named(Named::Tab);
    rig.named(Named::F4);
    assert!(is_open(&mut rig));
    rig.app.label = "End";
    rig.frame();
    assert!(!is_open(&mut rig));
}

#[test]
fn whoever_does_not_see_it_hears_everything() {
    let mut rig = rig(text("9"));
    let of_button = |rig: &mut Tested| {
        let mut all = with_role(rig, Role::Button).into_iter();
        all.find(|node| node.info.label == "Start")
            .expect("a button")
    };
    assert_eq!(of_button(&mut rig).info.state.expanded, Some(false));
    rig.named(Named::Tab);
    rig.named(Named::F4);
    assert_eq!(of_button(&mut rig).info.state.expanded, Some(true));
    let list = with_role(&mut rig, Role::List);
    assert_eq!((list.len(), &*list[0].info.label), (1, "Start"));
    let rows = rows(&mut rig);
    assert!(rows[0].focused);
    assert_eq!(rows[0].info.state.checked, Some(true));
    assert_eq!(rows[1].info.state.checked, Some(false));
}

#[test]
fn nothing_is_made_before_it_opens() {
    use std::cell::Cell;
    thread_local! {
        static MADE: Cell<u32> = const { Cell::new(0) };
    }
    fn view(app: &App) -> Element<'_, Message> {
        let offers = offers().on_choose(|time| {
            MADE.set(MADE.get() + 1);
            Message::Took(time)
        });
        let field = time::field(app.label, &app.text, app.times.clone(), offers);
        Window::new(field.on_input(Message::Typed)).into()
    }
    let mut rig = Rig::new(App::default(), view, update, (300.0, 400.0));
    rig.named(Named::Tab);
    rig.write("5");
    assert_eq!(MADE.get(), 0);
    rig.named(Named::F4);
    assert!(MADE.get() >= 48);
}

#[test]
fn an_open_list_at_rest_asks_for_no_frame() {
    let mut rig = opened(text("9"));
    assert_eq!(rig.restless(), None);
    let _ = rig.picture(&Theme::Light, 1.0);
}

/// What is painted at the left edge of the field, where its frame is.
fn edge(rig: &mut Tested) -> Vec<u8> {
    let field = with_role(rig, Role::Field)[0].bounds;
    let (size, dots) = rig.picture(&Theme::Light, 1.0);
    let (left, y) = (field.x as usize - 4, field.center_y() as usize);
    let at = (y * size.width as usize + left) * 4;
    dots[at..at + 8 * 4].to_vec()
}

/// What is open has the keys, but whoever came from the field still sees where he is.
#[test]
fn the_field_keeps_its_frame_while_the_list_is_open() {
    for look in [None, Some(look::Field::new(usual_field))] {
        let mut rig = rig(App {
            field_look: look,
            ..App::default()
        });
        let button = button(&mut rig).center();
        let rest = edge(&mut rig);
        rig.click(button);
        rig.point(Point::new(1.0, 1.0));
        assert!(is_open(&mut rig));
        assert_eq!(edge(&mut rig), rest, "it had no keys before");
        rig.named(Named::Escape);
        let focused = edge(&mut rig);
        assert_ne!(focused, rest);
        for by_key in [true, false] {
            if by_key {
                rig.named(Named::F4);
            } else {
                rig.click(button);
                rig.point(Point::new(1.0, 1.0));
            }
            assert!(is_open(&mut rig));
            assert_eq!(edge(&mut rig), focused, "with a key: {by_key}");
            // To everybody else what is open has the keys, and nothing beside it.
            let all = rig.result(access::tree()).unwrap_or_default();
            let mut holds = all.iter().filter(|node| node.focused);
            assert!(holds.all(|node| node.info.role == Role::ListItem));
            rig.named(Named::Escape);
            assert_eq!(edge(&mut rig), focused);
        }
        rig.named(Named::F4);
        rig.named(Named::Tab);
        assert_eq!(edge(&mut rig), rest, "it went on");
    }
}

/// The keys and the names of both are the same, but one opens a list and the other a month.
#[test]
fn a_day_in_the_place_of_a_time_is_closed() {
    fn view(app: &App) -> Element<'_, Message> {
        let field = if app.own {
            let month = date::month("Due", None, date::Day::MIN, NoWords);
            date::field("Due", &app.text, date::Dates::new("dd.MM.yyyy"), month)
        } else {
            time::field("Due", &app.text, german(), offers())
        };
        Window::new(field.on_input(Message::Typed)).into()
    }
    rcubes_test::load_font(crate::icon::FONT);
    for day_first in [true, false] {
        let app = App {
            own: day_first,
            ..App::default()
        };
        let mut rig = Rig::new(app, view, update, (400.0, 500.0));
        let open = |rig: &mut Tested| {
            let button = with_role(rig, Role::Button).remove(0);
            button.info.state.expanded == Some(true)
        };
        rig.named(Named::Tab);
        rig.named(Named::F4);
        assert!(open(&mut rig));
        rig.app.own = !day_first;
        rig.frame();
        assert!(!open(&mut rig), "the day was first: {day_first}");
        rig.named(Named::Tab);
        rig.named(Named::F4);
        assert!(open(&mut rig));
    }
}

struct NoWords;

impl date::Words for NoWords {
    fn month(&self, _: date::Day) -> String {
        String::new()
    }

    fn day(&self, _: date::Day) -> String {
        String::new()
    }

    fn weekday(&self, _: date::Weekday) -> String {
        String::new()
    }

    fn previous(&self) -> String {
        String::new()
    }

    fn next(&self) -> String {
        String::new()
    }

    fn today(&self) -> String {
        String::new()
    }
}

#[test]
fn the_keys_that_opened_it_do_nothing_more_while_they_are_held() {
    for arrow in [Named::ArrowDown, Named::ArrowUp] {
        let mut rig = rig(text("9"));
        rig.named(Named::Tab);
        let held = |repeat| {
            let mut event = key(arrow, repeat);
            if let Event::Keyboard(keyboard::Event::KeyPressed { modifiers, .. }) = &mut event {
                *modifiers = Modifiers::ALT;
            }
            event
        };
        rig.send(held(false));
        for _ in 0..5 {
            rig.send(held(true));
        }
        assert!(is_open(&mut rig));
        assert_eq!(cursor(&mut rig).as_deref(), Some("09:00"));
        // Alone it goes on for as long as it is held.
        rig.send(key(Named::ArrowDown, true));
        assert_eq!(cursor(&mut rig).as_deref(), Some("09:30"));
    }
}

/// The program may begin the list at the time of its clock, which goes on.
#[test]
fn the_ring_stays_on_its_time_when_the_list_changes() {
    let mut rig = opened(App {
        begins: Some(at(9, 29)),
        ..text("")
    });
    rig.named(Named::ArrowDown);
    rig.named(Named::ArrowDown);
    assert_eq!(cursor(&mut rig).as_deref(), Some("09:30"));
    rig.app.begins = Some(at(9, 30));
    rig.frame();
    assert_eq!(cursor(&mut rig).as_deref(), Some("09:30"));
    // When its time is gone, it is nowhere, and Enter takes nothing.
    rig.app.limits.0 = at(10, 0);
    rig.frame();
    assert_eq!(cursor(&mut rig), None);
    rig.named(Named::Enter);
    assert!(log(&mut rig).is_empty());
}

/// Whether a time is to be seen in the open list.
fn sees(rig: &mut Tested, label: &str) -> bool {
    let list = with_role(rig, Role::List)[0].bounds;
    row(rig, label).is_within(&list)
}

#[test]
fn a_list_in_order_shows_the_nearest_time() {
    let day = |typed, begins| App {
        limits: (at(6, 0), at(20, 0)),
        begins,
        ..text(typed)
    };
    for (typed, begins, near) in [
        ("", Some(at(14, 0)), "14:00"),
        ("14:10", None, "14:00"),
        ("14:20", Some(at(7, 0)), "14:30"),
        ("23:00", None, "20:00"),
        ("5:00", None, "06:00"),
        // An end is offered from its start on, so nothing else counts without a time.
        ("", None, "06:00"),
    ] {
        let mut rig = opened(day(typed, begins));
        assert!(sees(&mut rig, near), "{typed} {begins:?}");
        assert_eq!((cursor(&mut rig), ticked(&mut rig)), (None, vec![]));
        rig.named(Named::ArrowDown);
        assert_eq!(cursor(&mut rig).as_deref(), Some(near), "{typed}");
    }
    let look = look::Offers::new(look::Menu::new(MenuStyle::of).highest(200.0));
    for (typed, begins, first) in [("14:10", None, true), ("", Some(at(14, 0)), false)] {
        let mut rig = opened(App {
            look: Some(look.clone()),
            ..day(typed, begins)
        });
        assert_eq!(sees(&mut rig, "06:00"), first, "{typed}");
        assert_eq!(sees(&mut rig, "14:00"), !first, "{typed}");
    }
}

#[test]
fn a_digit_finds_an_hour_without_its_zero() {
    let mut rig = opened(text(""));
    let press = |rig: &mut Tested, digit: &str| {
        rig.press(Key::Character(digit.into()), Modifiers::empty());
        cursor(rig).unwrap_or_default()
    };
    assert_eq!(press(&mut rig, "9"), "09:00");
    assert_eq!(press(&mut rig, "9"), "09:30");
    assert_eq!(press(&mut rig, "0"), "00:00");
    assert_eq!(press(&mut rig, "2"), "02:00");
}

#[test]
fn in_a_column_and_in_a_dialog_the_keyboard_comes_back_to_the_field() {
    fn view(app: &App) -> Element<'_, Message> {
        // no-keyboard: the stop goes round it
        let main = iced_widget::button("Main").on_press(Message::Other);
        let main = Stop::button(main, "Main", Some(Message::Other));
        let field = time::field(app.label, &app.text, german(), offers()).on_input(Message::Typed);
        if app.own {
            let dialog = layout::dialog("Meeting", field).close("Close", Message::Submitted);
            Window::new(layout::over(main, Some(dialog))).into()
        } else {
            let side = Column::new("Side", column![field], 250.0);
            Window::new(Dock::new(main, 100.0).right(side)).into()
        }
    }
    rcubes_test::load_font(crate::icon::FONT);
    for (own, closes) in [
        (false, Named::Enter),
        (false, Named::Escape),
        (true, Named::Enter),
        (true, Named::Escape),
    ] {
        let app = App {
            own,
            ..App::default()
        };
        let mut rig = Rig::new(app, view, update, (600.0, 400.0));
        for _ in 0..4 {
            if !has_field(&mut rig) {
                rig.named(Named::Tab);
            }
        }
        assert!(has_field(&mut rig));
        rig.named(Named::F4);
        rig.named(Named::ArrowDown);
        assert!(is_open(&mut rig) && !has_field(&mut rig));
        assert!(cursor(&mut rig).is_some(), "the keys are in the list");
        rig.named(closes);
        assert!(
            !is_open(&mut rig) && has_field(&mut rig),
            "{own} {closes:?}"
        );
        let wanted: &[&str] = match closes {
            Named::Enter => &["typed 16:00"],
            _ => &[],
        };
        assert_eq!(log(&mut rig), wanted);
        if own {
            rig.named(Named::Escape);
            assert_eq!(log(&mut rig), ["submitted"], "then it is for the dialog");
        }
    }
}

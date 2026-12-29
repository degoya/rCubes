use iced_core::keyboard::key::{NativeCode, Physical};
use iced_core::keyboard::{self, Key, Location, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::{Event, Length, Point, Rectangle, Theme, Vector, touch, window};
use iced_runtime::Task;
use iced_widget::{column, container};
use rcubes_test::{Element, Rig};

use super::{Dates, Day, Month, WeekRule, Weekday, Words};
use crate::access::{self, Node, Role};
use crate::dock::{Column, Dock};
use crate::focus::{Stop, Window};
use crate::input::usual_field;
use crate::look::{self, DayStyle, Focus};
use crate::{date, float};

fn day(year: i32, month: u32, day: u32) -> Day {
    Day::new(year, month, day).expect("a day")
}

/// Names that say which day they were made of.
pub(crate) struct Plain;

impl Words for Plain {
    fn month(&self, day: Day) -> String {
        format!("Month {}/{}", day.month(), day.year())
    }

    fn day(&self, day: Day) -> String {
        format!("{}-{}-{}", day.year(), day.month(), day.day())
    }

    fn weekday(&self, weekday: Weekday) -> String {
        format!("{weekday:?}")[..2].to_owned()
    }

    fn previous(&self) -> String {
        "Before".to_owned()
    }

    fn next(&self) -> String {
        "After".to_owned()
    }

    fn today(&self) -> String {
        "today".to_owned()
    }
}

struct App {
    /// A field, else the month alone.
    field: bool,
    window: bool,
    text: String,
    chosen: Option<Day>,
    at: Option<Day>,
    limits: (Day, Day),
    closed: Option<Weekday>,
    enabled: bool,
    first: Weekday,
    weeks: Option<WeekRule>,
    leave: bool,
    clear: bool,
    look: Option<look::Month>,
    field_look: Option<look::Field>,
    /// The field sends its choice in a message of its own.
    own: bool,
    /// The field gets the chosen day from the program as well.
    given: bool,
    reads: Option<fn(&str) -> Option<Day>>,
    submits: bool,
    /// Another field stands in the place of the first.
    label: &'static str,
    /// The whole window scrolls.
    scrolls: bool,
    log: Vec<String>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            field: false,
            window: true,
            text: "24.03.2027".to_owned(),
            chosen: Some(day(2027, 3, 24)),
            at: None,
            limits: (Day::MIN, Day::MAX),
            closed: None,
            enabled: true,
            first: Weekday::Monday,
            weeks: None,
            leave: false,
            clear: false,
            look: None,
            field_look: None,
            own: false,
            given: false,
            reads: None,
            submits: false,
            label: "Start",
            scrolls: false,
            log: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Took(Day),
    Shows(Day),
    Typed(String),
    Left,
    Submitted,
    Cancelled,
    Other,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    let words = |day| Plain.day(day);
    let said = match message {
        Message::Took(day) => {
            app.chosen = Some(day);
            format!("took {}", words(day))
        }
        Message::Shows(day) => format!("shows {}", words(day)),
        Message::Typed(text) => {
            app.text.clone_from(&text);
            format!("typed {text}")
        }
        Message::Left => "left".to_owned(),
        Message::Submitted => "submitted".to_owned(),
        Message::Cancelled => "cancelled".to_owned(),
        Message::Other => "other".to_owned(),
    };
    app.log.push(said);
    Task::none()
}

fn month(app: &App) -> Month<'_, Message> {
    let chosen = app.chosen.filter(|_| !app.field || app.given);
    let mut month = date::month(app.label, chosen, day(2027, 3, 9), Plain)
        .first(app.first)
        .least(app.limits.0)
        .most(app.limits.1);
    if let Some(at) = app.at {
        month = month.at(at);
    }
    if let Some(rule) = app.weeks {
        month = month.weeks(rule);
    }
    if let Some(weekday) = app.closed {
        month = month.closed(move |day| day.weekday() == weekday);
    }
    if let Some(look) = &app.look {
        month = month.look(look.clone());
    }
    if let Some(reads) = app.reads {
        month = month.reads(reads);
    }
    if app.own {
        month = month.on_choose(Message::Took);
    }
    if app.enabled && !app.field {
        month = month.on_choose(Message::Took).on_show(Message::Shows);
    }
    month
}

fn view(app: &App) -> Element<'_, Message> {
    let picker: Element<'_, Message> = if app.field {
        let dates = Dates::new("dd.MM.yyyy");
        let mut field = date::field(app.label, &app.text, dates, month(app)).width(200);
        if app.enabled {
            field = field.on_input(Message::Typed);
        }
        if app.leave {
            field = field.on_leave(Message::Left);
        }
        if app.submits {
            field = field
                .on_submit(Message::Submitted)
                .on_cancel(Message::Cancelled);
        }
        if let Some(look) = &app.field_look {
            field = field.look(look.clone());
        }
        if app.clear {
            field = field.clear("Empty", Message::Other);
        }
        field.into()
    } else {
        month(app).into()
    };
    // no-keyboard: the stop goes round it
    let below = iced_widget::button("Below").on_press(Message::Other);
    let below = Stop::button(below, "Below", Some(Message::Other));
    let all = column![picker, below].spacing(10);
    let all = container(all).padding(20).width(Length::Fill);
    let all: Element<'_, Message> = if app.scrolls {
        iced_widget::scrollable(all).into()
    } else {
        all.into()
    };
    if app.window {
        Window::new(all).into()
    } else {
        all
    }
}

type Tested = Rig<App, Message>;

fn rig(app: App) -> Tested {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new(app, view, update, (500.0, 400.0))
}

fn field() -> App {
    App {
        field: true,
        ..App::default()
    }
}

fn nodes(rig: &mut Tested, role: Role) -> Vec<Node> {
    let mut nodes = rig.result(access::tree()).unwrap_or_default();
    nodes.retain(|node| node.info.role == role);
    nodes
}

fn node(rig: &mut Tested, role: Role, label: &str) -> Node {
    let all = nodes(rig, role);
    let found = all.iter().find(|node| node.info.label == label);
    found
        .unwrap_or_else(|| panic!("no {label}: {all:?}"))
        .clone()
}

fn on(rig: &mut Tested, day: &str) -> Point {
    node(rig, Role::GridCell, day).bounds.center()
}

fn button(rig: &mut Tested, label: &str) -> Point {
    node(rig, Role::Button, label).bounds.center()
}

/// Where the keys are.
fn cursor(rig: &mut Tested) -> String {
    let mut cells = nodes(rig, Role::GridCell);
    cells.retain(|node| node.focused);
    assert!(cells.len() < 2);
    cells.pop().map(|node| node.info.label).unwrap_or_default()
}

fn title(rig: &mut Tested) -> String {
    let grid = nodes(rig, Role::Grid).pop();
    grid.and_then(|grid| grid.info.state.value)
        .unwrap_or_default()
}

fn log(rig: &mut Tested) -> Vec<String> {
    std::mem::take(&mut rig.app.log)
}

fn is_open(rig: &mut Tested) -> bool {
    let open = !nodes(rig, Role::Grid).is_empty();
    let button = node(rig, Role::Button, "Start");
    assert_eq!(button.info.state.expanded, Some(open));
    open
}

#[test]
fn a_month_has_six_weeks_from_the_first_weekday_on() {
    let mut rig = rig(App::default());
    let cells = nodes(&mut rig, Role::GridCell);
    assert_eq!(cells.len(), 42);
    assert_eq!(cells[0].info.label, "2027-3-1");
    assert_eq!(cells[41].info.label, "2027-4-11");
    assert_eq!(title(&mut rig), "Month 3/2027");
    assert_eq!(nodes(&mut rig, Role::Grid)[0].info.label, "Start");
    rig.app.first = Weekday::Sunday;
    rig.frame();
    let cells = nodes(&mut rig, Role::GridCell);
    assert_eq!(cells[0].info.label, "2027-2-28");
}

#[test]
fn the_ends_of_time_are_no_trouble() {
    for (end, wanted) in [(Day::MIN, 42), (Day::MAX, 33)] {
        let mut rig = rig(App {
            chosen: Some(end),
            weeks: Some(WeekRule::FourDays),
            ..App::default()
        });
        assert_eq!(nodes(&mut rig, Role::GridCell).len(), wanted);
        rig.picture(&Theme::Light, 1.0);
        rig.named(Named::Tab);
        for key in [
            Named::PageUp,
            Named::PageDown,
            Named::ArrowUp,
            Named::ArrowDown,
        ] {
            rig.named(key);
            rig.press(Key::Named(key), Modifiers::SHIFT);
        }
        rig.picture(&Theme::Light, 1.0);
    }
}

#[test]
fn the_keys_go_through_the_calendar() {
    let mut rig = rig(App::default());
    rig.named(Named::ArrowRight);
    assert!(log(&mut rig).is_empty(), "no focus");
    rig.named(Named::Tab);
    assert_eq!(cursor(&mut rig), "2027-3-24");
    let (none, shift) = (Modifiers::empty(), Modifiers::SHIFT);
    for (key, modifiers, wanted) in [
        (Named::ArrowRight, none, "2027-3-25"),
        (Named::ArrowDown, none, "2027-4-1"),
        (Named::ArrowLeft, none, "2027-3-31"),
        (Named::ArrowUp, none, "2027-3-24"),
        (Named::Home, none, "2027-3-1"),
        (Named::End, none, "2027-3-31"),
        // The shorter month ends earlier.
        (Named::PageUp, none, "2027-2-28"),
        (Named::PageDown, none, "2027-3-28"),
        (Named::PageDown, shift, "2028-3-28"),
        (Named::PageUp, shift, "2027-3-28"),
    ] {
        rig.press(Key::Named(key), modifiers);
        assert_eq!(cursor(&mut rig), wanted, "{key:?}");
        assert_eq!(log(&mut rig), [format!("shows {wanted}")]);
    }
    assert_eq!(rig.app.chosen, Some(day(2027, 3, 24)), "nothing is chosen");
    // Keys of the program stay with it.
    rig.press(Key::Named(Named::ArrowRight), Modifiers::CTRL);
    assert_eq!(cursor(&mut rig), "2027-3-28");
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["took 2027-3-28"]);
    rig.named(Named::ArrowRight);
    rig.named(Named::Space);
    assert_eq!(log(&mut rig), ["shows 2027-3-29", "took 2027-3-29"]);
    rig.named(Named::Tab);
    assert_eq!(cursor(&mut rig), "", "one Tab leaves it");
    assert!(node(&mut rig, Role::Button, "Below").focused);
}

#[test]
fn a_click_takes_a_day_when_the_button_comes_up() {
    let mut rig = rig(App::default());
    let (at, other) = (on(&mut rig, "2027-3-18"), on(&mut rig, "2027-3-19"));
    rig.hold(at, Button::Left);
    assert!(log(&mut rig).is_empty());
    rig.let_go(Button::Left);
    assert_eq!(log(&mut rig), ["shows 2027-3-18", "took 2027-3-18"]);
    rig.hold(at, Button::Left);
    rig.point(other);
    rig.let_go(Button::Left);
    assert!(log(&mut rig).is_empty());
    // One of the next month leads there.
    let at = on(&mut rig, "2027-4-2");
    rig.click(at);
    assert_eq!(title(&mut rig), "Month 4/2027");
    // The keys go on from there, without another Tab.
    log(&mut rig);
    rig.named(Named::ArrowRight);
    assert_eq!(log(&mut rig), ["shows 2027-4-3"]);
}

#[test]
fn a_look_may_take_it_when_the_button_goes_down() {
    let look = look::Month::new(DayStyle::of, |_| iced_core::Color::BLACK).on_press();
    let mut rig = rig(App {
        look: Some(look),
        ..App::default()
    });
    let at = on(&mut rig, "2027-3-18");
    rig.hold(at, Button::Left);
    assert_eq!(log(&mut rig), ["shows 2027-3-18", "took 2027-3-18"]);
    rig.let_go(Button::Left);
    assert!(log(&mut rig).is_empty());
}

#[test]
fn the_arrows_turn_the_page() {
    let mut rig = rig(App::default());
    let (before, after) = (button(&mut rig, "Before"), button(&mut rig, "After"));
    rig.click(after);
    rig.click(after);
    assert_eq!(title(&mut rig), "Month 5/2027");
    rig.click(before);
    assert_eq!(title(&mut rig), "Month 4/2027");
    let said = log(&mut rig);
    assert_eq!(
        said,
        ["shows 2027-4-24", "shows 2027-5-24", "shows 2027-4-24"]
    );
}

#[test]
fn one_finger_is_enough_and_a_second_changes_nothing() {
    let mut rig = rig(App::default());
    let (first, second) = (touch::Finger(1), touch::Finger(2));
    let (at, other) = (on(&mut rig, "2027-3-18"), on(&mut rig, "2027-3-19"));
    let down = |id, position| Event::Touch(touch::Event::FingerPressed { id, position });
    let up = |id, position| Event::Touch(touch::Event::FingerLifted { id, position });
    let lost = |id, position| Event::Touch(touch::Event::FingerLost { id, position });
    rig.send(down(first, at));
    rig.send(down(second, other));
    rig.send(up(second, other));
    assert!(log(&mut rig).is_empty());
    rig.send(up(first, at));
    assert_eq!(log(&mut rig), ["shows 2027-3-18", "took 2027-3-18"]);
    rig.together(&[down(first, other), down(second, at), up(first, other)]);
    assert_eq!(log(&mut rig), ["shows 2027-3-19", "took 2027-3-19"]);
    rig.send(up(second, at));
    rig.send(down(first, at));
    rig.send(lost(first, at));
    rig.send(up(first, at));
    rig.hold(at, Button::Left);
    rig.send(Event::Window(window::Event::Unfocused));
    rig.let_go(Button::Left);
    assert!(log(&mut rig).is_empty());
}

#[test]
fn it_goes_no_further_than_its_limits() {
    let mut rig = rig(App {
        limits: (day(2027, 3, 10), day(2027, 4, 5)),
        closed: Some(Weekday::Sunday),
        ..App::default()
    });
    let disabled = |rig: &mut Tested, day| node(rig, Role::GridCell, day).info.state.disabled;
    assert!(disabled(&mut rig, "2027-3-9"));
    assert!(!disabled(&mut rig, "2027-3-10"));
    assert!(disabled(&mut rig, "2027-3-14"), "a Sunday");
    assert!(!disabled(&mut rig, "2027-4-5"));
    assert!(disabled(&mut rig, "2027-4-6"));
    for day in ["2027-3-9", "2027-3-14", "2027-4-6"] {
        let at = on(&mut rig, day);
        rig.click(at);
    }
    let before = node(&mut rig, Role::Button, "Before");
    assert!(before.info.state.disabled);
    rig.click(before.bounds.center());
    assert!(log(&mut rig).is_empty());
    rig.named(Named::Home);
    assert_eq!(cursor(&mut rig), "2027-3-10");
    rig.named(Named::PageDown);
    assert_eq!(cursor(&mut rig), "2027-4-5");
    assert!(node(&mut rig, Role::Button, "After").info.state.disabled);
    rig.named(Named::ArrowLeft);
    assert_eq!(cursor(&mut rig), "2027-4-4");
    log(&mut rig);
    // The keys go over a closed day, but do not take it.
    rig.named(Named::Enter);
    assert!(log(&mut rig).is_empty());
    // Limits the wrong way round leave nothing to choose, and nothing breaks.
    rig.app.limits = (day(2027, 4, 5), day(2027, 3, 10));
    rig.frame();
    let cells = nodes(&mut rig, Role::GridCell);
    assert!(cells.iter().all(|node| node.info.state.disabled));
}

#[test]
fn it_goes_where_the_program_says_and_else_stays() {
    let mut rig = rig(App::default());
    let after = button(&mut rig, "After");
    rig.click(after);
    rig.app.text = "something else".to_owned();
    rig.frame();
    assert_eq!(title(&mut rig), "Month 4/2027");
    rig.app.chosen = Some(day(2027, 7, 1));
    rig.frame();
    assert_eq!(title(&mut rig), "Month 7/2027");
    rig.app.at = Some(day(2027, 9, 1));
    rig.frame();
    assert_eq!(title(&mut rig), "Month 9/2027");
    rig.app.chosen = None;
    rig.frame();
    assert_eq!(title(&mut rig), "Month 9/2027");
    let mut rig = self::rig(App {
        chosen: None,
        ..App::default()
    });
    assert_eq!(title(&mut rig), "Month 3/2027", "today");
}

#[test]
fn a_disabled_month_takes_nothing() {
    let mut rig = rig(App {
        enabled: false,
        ..App::default()
    });
    assert!(nodes(&mut rig, Role::Grid)[0].info.state.disabled);
    let (at, after) = (on(&mut rig, "2027-3-18"), button(&mut rig, "After"));
    rig.click(at);
    rig.click(after);
    rig.named(Named::Tab);
    assert!(node(&mut rig, Role::Button, "Below").focused);
    assert!(log(&mut rig).is_empty());
    assert_eq!(title(&mut rig), "Month 3/2027");
}

#[test]
fn a_program_may_keep_the_keyboard() {
    let look = look::Month::new(DayStyle::of, |_| iced_core::Color::BLACK).focus(Focus::Program);
    let mut rig = rig(App {
        look: Some(look),
        ..App::default()
    });
    rig.named(Named::Tab);
    assert!(node(&mut rig, Role::Button, "Below").focused);
    let at = on(&mut rig, "2027-3-18");
    rig.click(at);
    log(&mut rig);
    rig.named(Named::ArrowRight);
    assert!(log(&mut rig).is_empty());
}

#[test]
fn whoever_does_not_see_it_hears_everything() {
    let mut rig = rig(App::default());
    let today = node(&mut rig, Role::GridCell, "2027-3-9").info;
    assert_eq!(today.description.as_deref(), Some("today"));
    assert_eq!(today.state.checked, Some(false));
    let chosen = node(&mut rig, Role::GridCell, "2027-3-24").info;
    assert_eq!(chosen.description, None);
    assert_eq!(chosen.state.checked, Some(true));
    for name in ["Before", "After"] {
        assert!(!node(&mut rig, Role::Button, name).info.state.disabled);
    }
}

#[test]
fn what_can_be_clicked_is_large_enough() {
    let mut rig = rig(App {
        weeks: Some(WeekRule::FourDays),
        ..App::default()
    });
    let mut all = nodes(&mut rig, Role::GridCell);
    all.extend(nodes(&mut rig, Role::Button));
    for Node { bounds, info, .. } in all {
        assert!(
            bounds.width >= 24.0 && bounds.height >= 24.0,
            "{info:?} {bounds:?}"
        );
    }
}

#[test]
fn a_month_at_rest_asks_for_no_frame() {
    let mut rig = rig(App::default());
    let at = on(&mut rig, "2027-3-18");
    rig.point(at);
    rig.frame();
    assert_eq!(rig.frame(), window::RedrawRequest::Wait);
}

#[test]
fn a_field_opens_with_its_button() {
    for window in [true, false] {
        let mut rig = rig(App { window, ..field() });
        assert!(!is_open(&mut rig));
        let at = button(&mut rig, "Start");
        rig.click(at);
        assert!(is_open(&mut rig));
        assert_eq!(cursor(&mut rig), "2027-3-24");
        // The month has the keys at once.
        rig.named(Named::ArrowRight);
        assert_eq!(cursor(&mut rig), "2027-3-25");
        assert!(!node(&mut rig, Role::Field, "Start").focused);
        rig.write("7");
        assert!(log(&mut rig).is_empty(), "nothing is typed meanwhile");
        rig.named(Named::Enter);
        assert_eq!(log(&mut rig), ["typed 25.03.2027"]);
        assert!(!is_open(&mut rig));
        rig.write("0");
        assert_eq!(
            log(&mut rig),
            ["typed 25.03.20270"],
            "and has the keys again"
        );
    }
}

#[test]
fn a_click_on_a_day_takes_it_and_closes() {
    let mut rig = rig(field());
    let at = button(&mut rig, "Start");
    rig.click(at);
    let after = button(&mut rig, "After");
    rig.click(after);
    assert!(is_open(&mut rig));
    let at = on(&mut rig, "2027-4-6");
    rig.click(at);
    assert_eq!(log(&mut rig), ["typed 06.04.2027"]);
    assert!(!is_open(&mut rig));
}

/// Also the day that was typed short.
#[test]
fn enter_and_space_write_the_day_in_full() {
    for key in [Named::Enter, Named::Space] {
        let mut rig = rig(App {
            text: "9.3.27".to_owned(),
            ..field()
        });
        rig.named(Named::Tab);
        rig.named(Named::F4);
        assert_eq!(cursor(&mut rig), "2027-3-9");
        rig.named(key);
        assert!(!is_open(&mut rig));
        assert_eq!(log(&mut rig), ["typed 09.03.2027"], "{key:?}");
    }
}

#[test]
fn keys_open_and_close_a_field() {
    let mut rig = rig(field());
    rig.named(Named::F4);
    assert!(!is_open(&mut rig), "it has no focus");
    rig.named(Named::Tab);
    let (none, alt) = (Modifiers::empty(), Modifiers::ALT);
    for (open, close) in [
        ((Named::F4, none), (Named::Escape, none)),
        ((Named::ArrowDown, alt), (Named::ArrowUp, alt)),
        ((Named::ArrowUp, alt), (Named::F4, none)),
    ] {
        rig.press(Key::Named(open.0), open.1);
        assert!(is_open(&mut rig), "{open:?}");
        rig.press(Key::Named(close.0), close.1);
        assert!(!is_open(&mut rig), "{close:?}");
        assert!(node(&mut rig, Role::Field, "Start").focused);
    }
    rig.named(Named::F4);
    rig.named(Named::Tab);
    assert!(!is_open(&mut rig));
    assert!(node(&mut rig, Role::Button, "Below").focused);
    assert!(log(&mut rig).is_empty());
}

#[test]
fn a_click_beside_an_open_month_only_closes_it() {
    let mut rig = rig(field());
    let at = button(&mut rig, "Start");
    rig.click(at);
    rig.click(at);
    assert!(!is_open(&mut rig), "also with the button itself");
    rig.click(at);
    rig.click(Point::new(480.0, 390.0));
    assert!(!is_open(&mut rig));
    assert!(log(&mut rig).is_empty());
    rig.write("1");
    assert_eq!(log(&mut rig), ["typed 24.03.20271"]);
}

#[test]
fn it_begins_at_the_text_each_time() {
    let mut rig = rig(field());
    let at = button(&mut rig, "Start");
    rig.click(at);
    rig.named(Named::PageDown);
    rig.named(Named::Escape);
    rig.click(at);
    assert_eq!(cursor(&mut rig), "2027-3-24");
    rig.named(Named::Escape);
    rig.app.text = "1.5.".to_owned();
    rig.click(at);
    assert_eq!(cursor(&mut rig), "2027-5-1");
    rig.named(Named::Escape);
    rig.app.text = "soon".to_owned();
    rig.click(at);
    assert_eq!(cursor(&mut rig), "2027-3-9", "today");
    let cells = nodes(&mut rig, Role::GridCell);
    assert!(
        cells
            .iter()
            .all(|node| node.info.state.checked == Some(false))
    );
}

#[test]
fn its_button_does_not_leave_the_field() {
    let mut rig = rig(App {
        leave: true,
        clear: true,
        ..field()
    });
    let at = button(&mut rig, "Start");
    let clear = node(&mut rig, Role::Button, "Empty").bounds;
    assert!(!clear.contains(at), "each button has its place");
    rig.named(Named::Tab);
    rig.click(at);
    let day = on(&mut rig, "2027-3-18");
    rig.click(day);
    assert_eq!(log(&mut rig), ["typed 18.03.2027"]);
    rig.click(Point::new(480.0, 390.0));
    assert_eq!(log(&mut rig), ["left"]);
}

#[test]
fn a_disabled_field_does_not_open() {
    let mut rig = rig(App {
        enabled: false,
        ..field()
    });
    let field = node(&mut rig, Role::Field, "Start").bounds;
    let at = Point::new(field.x + field.width - 10.0, field.center_y());
    rig.click(at);
    rig.named(Named::Tab);
    rig.named(Named::F4);
    assert!(nodes(&mut rig, Role::Grid).is_empty());
    rig.app.enabled = true;
    rig.click(at);
    assert!(is_open(&mut rig));
    rig.app.enabled = false;
    rig.frame();
    assert!(nodes(&mut rig, Role::Grid).is_empty());
}

#[test]
fn a_low_window_scrolls_it() {
    let mut rig = rig(field());
    rig.resize((230.0, 170.0));
    let at = button(&mut rig, "Start");
    rig.click(at);
    let far = on(&mut rig, "2027-4-6");
    rig.wheel(Point::new(100.0, 110.0), -20.0);
    let near = on(&mut rig, "2027-4-6");
    assert!(near.y < far.y);
    assert!(Rectangle::with_size(rig.size()).contains(near), "{near:?}");
    rig.click(near);
    assert_eq!(log(&mut rig), ["typed 06.04.2027"]);
}

/// Its bar stands beside the days.
#[test]
fn in_a_low_window_the_month_is_wider_by_its_bar() {
    let [low, high] = [170.0, 600.0].map(|height| {
        let mut rig = rig(field());
        rig.resize((400.0, height));
        let at = button(&mut rig, "Start");
        rig.click(at);
        let card = nodes(&mut rig, Role::Dialog)[0].bounds.width;
        (card, nodes(&mut rig, Role::Grid)[0].bounds.width)
    });
    assert!((low.0 - high.0 - 12.0).abs() < 0.1, "{low:?} {high:?}");
    assert!((low.1 - high.1).abs() < 0.1, "{low:?} {high:?}");
}

#[test]
fn the_button_may_stand_beside_the_field() {
    let button_look = look::Button::new(|_, _| iced_widget::button::Style::default()).padding(6);
    let look = look::Month::new(DayStyle::of, |_| iced_core::Color::BLACK)
        .beside(button_look.clone(), button_look, 2.0)
        .card(look::Popover::default().gap(4.0));
    let mut rig = rig(App {
        look: Some(look),
        ..field()
    });
    let input = node(&mut rig, Role::Field, "Start").bounds;
    let button = node(&mut rig, Role::Button, "Start").bounds;
    assert!((button.x - input.x - input.width - 2.0).abs() < 0.01);
    assert!(
        (button.x + button.width - 220.0).abs() < 0.01,
        "within its width"
    );
    rig.click(button.center());
    let grid = nodes(&mut rig, Role::Grid)[0].bounds;
    let card = grid.position() - Vector::new(12.0, 12.0);
    assert!((card.x - button.x).abs() < 0.01);
    assert!((card.y - button.y - button.height - 4.0).abs() < 0.01);
}

#[test]
fn it_opens_in_a_popover_of_the_program() {
    fn view(app: &App) -> Element<'_, Message> {
        let panel = app.enabled.then(|| month(app).into());
        Window::new(float::Popover::new(
            iced_widget::text("Anchor"),
            "Go to",
            panel,
            Message::Left,
        ))
        .into()
    }
    let mut rig = Rig::new(App::default(), view, update, (500.0, 400.0));
    rig.named(Named::ArrowRight);
    assert_eq!(log(&mut rig), ["shows 2027-3-25"], "it gets the focus");
    rig.named(Named::Escape);
    assert_eq!(log(&mut rig), ["left"]);
}

fn down(id: u64, position: Point) -> Event {
    let id = touch::Finger(id);
    Event::Touch(touch::Event::FingerPressed { id, position })
}

fn moved(id: u64, position: Point) -> Event {
    let id = touch::Finger(id);
    Event::Touch(touch::Event::FingerMoved { id, position })
}

fn up(id: u64, position: Point) -> Event {
    let id = touch::Finger(id);
    Event::Touch(touch::Event::FingerLifted { id, position })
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

#[test]
fn a_day_and_an_arrow_under_two_fingers_leave_nothing_behind() {
    for arrow_first in [false, true] {
        for arrow_up_first in [false, true] {
            let mut rig = rig(App::default());
            let (at, arrow) = (on(&mut rig, "2027-3-18"), button(&mut rig, "After"));
            let day = (1, at);
            let arrow = (2, arrow);
            let order = |swapped| if swapped { [arrow, day] } else { [day, arrow] };
            for (finger, at) in order(arrow_first) {
                rig.send(down(finger, at));
            }
            for (finger, at) in order(arrow_up_first) {
                rig.send(up(finger, at));
            }
            let case = format!("{arrow_first} {arrow_up_first}");
            log(&mut rig);
            let at = on(&mut rig, "2027-4-2");
            rig.click(at);
            assert_eq!(rig.app.chosen, Some(day_of(2027, 4, 2)), "{case}");
            assert_eq!(log(&mut rig).last().unwrap(), "took 2027-4-2", "{case}");
        }
    }
    // While a day is held the arrows do nothing.
    let mut rig = rig(App::default());
    let (at, arrow) = (on(&mut rig, "2027-3-18"), button(&mut rig, "After"));
    rig.send(down(1, at));
    rig.send(down(2, arrow));
    rig.send(up(2, arrow));
    assert_eq!(title(&mut rig), "Month 3/2027");
    rig.send(up(1, at));
    assert_eq!(rig.app.chosen, Some(day_of(2027, 3, 18)));
}

fn day_of(year: i32, month: u32, of: u32) -> Day {
    day(year, month, of)
}

#[test]
fn the_day_in_the_text_goes_before_the_one_where_it_begins() {
    let mut rig = rig(App {
        at: Some(day(2027, 6, 5)),
        ..field()
    });
    let at = button(&mut rig, "Start");
    rig.click(at);
    assert_eq!(cursor(&mut rig), "2027-3-24");
    rig.named(Named::Escape);
    // Without one it begins there, and what is left out is that of there.
    for (text, wanted) in [("", "2027-6-5"), ("7", "2027-6-7"), ("7.8.", "2027-8-7")] {
        rig.app.text = text.to_owned();
        rig.click(at);
        assert_eq!(cursor(&mut rig), wanted, "{text}");
        rig.named(Named::Escape);
    }
}

#[test]
fn a_program_may_tell_a_chosen_day_from_a_typed_one() {
    let mut rig = rig(App {
        own: true,
        ..field()
    });
    rig.named(Named::Tab);
    rig.write("1");
    assert_eq!(log(&mut rig), ["typed 24.03.20271"]);
    rig.app.text = "24.03.2027".to_owned();
    rig.named(Named::F4);
    rig.named(Named::ArrowRight);
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["took 2027-3-25"]);
    assert!(!is_open(&mut rig));
    // Without a message for the text the field is disabled all the same.
    rig.app.enabled = false;
    rig.named(Named::F4);
    assert!(nodes(&mut rig, Role::Grid).is_empty());
}

#[test]
fn the_key_that_closed_it_does_nothing_more_while_it_is_held() {
    for (closes, says) in [(Named::Enter, "submitted"), (Named::Escape, "cancelled")] {
        let mut rig = rig(App {
            submits: true,
            ..field()
        });
        rig.named(Named::Tab);
        rig.named(Named::F4);
        rig.send(key(closes, false));
        assert!(!is_open(&mut rig));
        log(&mut rig);
        for _ in 0..3 {
            rig.send(key(closes, true));
        }
        assert!(log(&mut rig).is_empty(), "{closes:?}");
        // Pressed once more it counts.
        rig.named(closes);
        assert_eq!(log(&mut rig), [says]);
    }
}

#[test]
fn the_day_with_the_keys_stays_in_sight() {
    let sight = |rig: &mut Tested| {
        let mut cells = nodes(rig, Role::GridCell);
        cells.retain(|node| node.focused);
        let at = cells[0].bounds;
        let (window, end) = (rig.size(), at.y + at.height);
        assert!(at.y >= 0.0 && end <= window.height, "{at:?}");
    };
    for field in [true, false] {
        let mut rig = rig(App {
            field,
            scrolls: !field,
            ..App::default()
        });
        rig.resize((230.0, 170.0));
        rig.named(Named::Tab);
        if field {
            rig.named(Named::F4);
            sight(&mut rig);
        }
        for key in [
            Named::End,
            Named::ArrowDown,
            Named::Home,
            Named::PageDown,
            Named::End,
        ] {
            rig.named(key);
            sight(&mut rig);
        }
    }
}

#[test]
fn a_finger_that_moves_scrolls_and_takes_no_day() {
    let usual = look::Month::new(DayStyle::of, |_| iced_core::Color::BLACK);
    for look in [None, Some(usual.on_press())] {
        for field in [true, false] {
            let mut rig = rig(App {
                field,
                scrolls: !field,
                look: look.clone(),
                ..App::default()
            });
            rig.resize((300.0, 170.0));
            if field {
                rig.named(Named::Tab);
                rig.named(Named::F4);
            }
            let from = Point::new(100.0, 140.0);
            let before = on(&mut rig, "2027-3-24");
            rig.send(down(1, from));
            for y in [130.0, 110.0, 90.0] {
                rig.send(moved(1, Point::new(100.0, y)));
            }
            rig.send(up(1, Point::new(100.0, 90.0)));
            let after = on(&mut rig, "2027-3-24");
            assert!(after.y < before.y - 20.0, "{field} {before:?} {after:?}");
            assert!(log(&mut rig).is_empty(), "{field}");
            // A finger that only trembles takes it.
            let at = on(&mut rig, "2027-3-24");
            rig.send(down(1, at));
            rig.send(moved(1, at + Vector::new(2.0, 1.0)));
            rig.send(up(1, at + Vector::new(2.0, 1.0)));
            assert!(!log(&mut rig).is_empty(), "{field}");
        }
    }
}

#[test]
fn another_field_in_its_place_is_closed() {
    let mut rig = rig(field());
    let at = button(&mut rig, "Start");
    rig.click(at);
    rig.app.label = "End";
    rig.frame();
    assert!(nodes(&mut rig, Role::Grid).is_empty());
    let button = node(&mut rig, Role::Button, "End");
    assert_eq!(button.info.state.expanded, Some(false));
}

#[test]
fn what_opens_has_a_name() {
    let mut rig = rig(field());
    let at = button(&mut rig, "Start");
    rig.click(at);
    let dialogs = nodes(&mut rig, Role::Dialog);
    assert_eq!(dialogs.len(), 1);
    assert_eq!(dialogs[0].info.label, "Start");
}

/// A program may count in its closures, or ask something.
#[test]
fn no_message_is_made_before_somebody_chooses() {
    thread_local!(static MADE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
    fn count<T>(message: T) -> T {
        MADE.set(MADE.get() + 1);
        message
    }
    fn view(app: &App) -> Element<'_, Message> {
        let today = day(2027, 3, 9);
        let month = date::month("Alone", app.chosen, today, Plain);
        let month = month.on_choose(|day| count(Message::Took(day)));
        let inner = date::month("Start", None, today, Plain);
        let field = date::field("Start", &app.text, Dates::new("dd.MM.yyyy"), inner);
        let field = field.on_input(|text| count(Message::Typed(text)));
        Window::new(column![field, month]).into()
    }
    rcubes_test::load_font(crate::icon::FONT);
    let mut rig = Rig::new(App::default(), view, update, (500.0, 400.0));
    let after = button(&mut rig, "After");
    rig.click(after);
    rig.named(Named::ArrowRight);
    let at = button(&mut rig, "Start");
    rig.click(at);
    rig.named(Named::ArrowRight);
    assert_eq!(MADE.get(), 0);
    rig.named(Named::Enter);
    assert_eq!(MADE.get(), 1);
}

#[test]
fn a_program_may_have_the_whole_text_marked_when_it_closes() {
    let usual = look::Month::new(DayStyle::of, |_| iced_core::Color::BLACK);
    for (look, typed) in [(usual.clone(), "24.03.20277"), (usual.marks_text(), "7")] {
        for closes in [Named::Escape, Named::Enter] {
            let mut rig = rig(App {
                look: Some(look.clone()),
                ..field()
            });
            rig.named(Named::Tab);
            rig.named(Named::End);
            rig.named(Named::F4);
            rig.named(closes);
            log(&mut rig);
            rig.write("7");
            assert_eq!(log(&mut rig), [format!("typed {typed}")], "{closes:?}");
        }
        // Also when the field was empty before the choice.
        let mut rig = rig(App {
            look: Some(look),
            text: String::new(),
            ..field()
        });
        rig.named(Named::Tab);
        rig.named(Named::F4);
        rig.named(Named::Enter);
        log(&mut rig);
        rig.write("7");
        let all = ["typed 09.03.20277", "typed 7"][usize::from(typed == "7")];
        assert_eq!(log(&mut rig), [all]);
    }
}

/// The page moves along with the finger, so the finger stays on the day.
#[test]
fn a_finger_that_moved_a_little_takes_the_day_where_it_went_down() {
    for (from, by) in [(11.0, -6.0), (-11.0, 6.0), (11.0, 6.0), (-11.0, -6.0)] {
        let mut rig = rig(App {
            scrolls: true,
            ..App::default()
        });
        rig.resize((300.0, 170.0));
        rig.wheel(Point::new(100.0, 100.0), -1.0);
        let at = on(&mut rig, "2027-3-18") + Vector::new(0.0, from);
        assert!(at.y > 0.0 && at.y < 170.0, "{at:?}");
        rig.send(down(1, at));
        let at = at + Vector::new(0.0, by);
        rig.send(moved(1, at));
        rig.send(up(1, at));
        assert_eq!(rig.app.chosen, Some(day(2027, 3, 18)), "{from} {by}");
    }
}

#[test]
fn a_press_without_an_end_blocks_nothing() {
    let mut rig = rig(App::default());
    let (first, second) = (on(&mut rig, "2027-3-18"), on(&mut rig, "2027-3-19"));
    let after = button(&mut rig, "After");
    rig.hold(first, Button::Left);
    rig.click(after);
    assert_eq!(title(&mut rig), "Month 4/2027");
    rig.hold(first, Button::Left);
    log(&mut rig);
    rig.click(second);
    assert_eq!(log(&mut rig), ["shows 2027-4-16", "took 2027-4-16"]);
    // The same with a finger that comes again.
    rig.send(down(1, first));
    rig.send(down(1, second));
    rig.send(up(1, second));
    assert_eq!(log(&mut rig).last().unwrap(), "took 2027-4-16");
    rig.send(down(1, first));
    rig.send(down(1, after));
    rig.send(up(1, after));
    assert_eq!(title(&mut rig), "Month 5/2027");
}

/// Such as a day with a time behind it, which the program reads itself.
#[test]
fn the_day_of_the_program_counts_when_the_text_has_none() {
    let mut rig = rig(App {
        text: "24.03.2027 09:00".to_owned(),
        given: true,
        own: true,
        ..field()
    });
    let chosen = |rig: &mut Tested| {
        let mut cells = nodes(rig, Role::GridCell);
        cells.retain(|node| node.info.state.checked == Some(true));
        cells.pop().map(|node| node.info.label)
    };
    let at = button(&mut rig, "Start");
    rig.click(at);
    assert_eq!(cursor(&mut rig), "2027-3-24");
    assert_eq!(chosen(&mut rig).as_deref(), Some("2027-3-24"));
    rig.named(Named::Escape);
    // One in the text goes first.
    rig.app.text = "7.4.2027".to_owned();
    rig.click(at);
    assert_eq!(chosen(&mut rig).as_deref(), Some("2027-4-7"));
}

/// Such as a birthday, which may have no year.
#[test]
fn a_program_may_read_the_text_itself() {
    let whole = |text: &str| {
        let year = text.rsplit('.').next().filter(|year| year.len() == 4);
        year.and_then(|_| Dates::new("dd.MM.yyyy").read(text, Day::MIN))
    };
    for (text, wanted, is_chosen) in [
        ("12.04.", "2027-3-9", false),
        ("12.04.85", "2027-3-9", false),
        ("12.04.1985", "1985-4-12", true),
    ] {
        let mut rig = rig(App {
            text: text.to_owned(),
            reads: Some(whole),
            ..field()
        });
        let at = button(&mut rig, "Start");
        rig.click(at);
        assert_eq!(cursor(&mut rig), wanted, "{text}");
        let cells = nodes(&mut rig, Role::GridCell);
        let mut chosen = cells.iter().map(|node| node.info.state.checked);
        assert_eq!(chosen.any(|one| one == Some(true)), is_chosen, "{text}");
    }
}

/// The field gives up the focus while its month is open, but the keyboard stays with it.
#[test]
fn in_a_column_the_keyboard_comes_back_to_the_field() {
    fn view(app: &App) -> Element<'_, Message> {
        // no-keyboard: the stop goes round it
        let main = iced_widget::button("Main").on_press(Message::Other);
        let main = Stop::button(main, "Main", Some(Message::Other));
        let field = date::field("Start", &app.text, Dates::new("dd.MM.yyyy"), month(app));
        let field = field.on_input(Message::Typed);
        let side = Column::new("Side", column![field], 250.0);
        Window::new(Dock::new(main, 100.0).right(side)).into()
    }
    rcubes_test::load_font(crate::icon::FONT);
    for closes in [Named::Enter, Named::Escape] {
        let mut rig = Rig::new(field(), view, update, (600.0, 400.0));
        let focused = |rig: &mut Tested| {
            let mut nodes: Vec<Node> = rig.result(access::tree()).unwrap_or_default();
            nodes.retain(|node| node.focused);
            let labels = nodes.into_iter().map(|node| node.info.label);
            labels.collect::<Vec<_>>()
        };
        rig.named(Named::Tab);
        rig.named(Named::Tab);
        assert_eq!(focused(&mut rig), ["Start"]);
        rig.named(Named::F4);
        rig.named(Named::ArrowRight);
        assert!(is_open(&mut rig));
        assert!(!focused(&mut rig).contains(&"Main".to_owned()));
        rig.named(closes);
        assert!(!is_open(&mut rig));
        assert_eq!(focused(&mut rig), ["Start"], "{closes:?}");
    }
}

/// What is painted at the left edge of the field, where its frame is.
fn edge(rig: &mut Tested) -> Vec<u8> {
    let field = node(rig, Role::Field, "Start").bounds;
    let (size, dots) = rig.picture(&Theme::Light, 1.0);
    let (left, y) = (field.x as usize - 4, field.center_y() as usize);
    let at = (y * size.width as usize + left) * 4;
    dots[at..at + 8 * 4].to_vec()
}

/// What is open has the keys, but whoever came from the field still sees where he is.
#[test]
fn the_field_keeps_its_frame_while_the_month_is_open() {
    for look in [None, Some(look::Field::new(usual_field))] {
        let mut rig = rig(App {
            field_look: look,
            ..field()
        });
        let button = button(&mut rig, "Start");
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
            assert!(holds.all(|node| node.info.role == Role::GridCell));
            rig.named(Named::Escape);
            assert_eq!(edge(&mut rig), focused);
        }
        rig.named(Named::F4);
        rig.named(Named::Tab);
        assert_eq!(edge(&mut rig), rest, "it went on");
    }
}

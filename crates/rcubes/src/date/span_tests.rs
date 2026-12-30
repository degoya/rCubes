use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::{Event, Point, Vector, touch};
use iced_runtime::Task;
use iced_widget::{column, container};
use rcubes_test::{Element, Rig};

use super::tests::Plain;
use super::{Dates, Day, Month, SpanError, Weekday, month, span};
use crate::access::{self, Node, Role};
use crate::focus::Window;

fn day(year: i32, month: u32, day: u32) -> Day {
    Day::new(year, month, day).expect("a day")
}

struct App {
    /// Two fields, else a month alone.
    fields: bool,
    texts: [String; 2],
    chosen: [Option<Day>; 2],
    limits: (Day, Day),
    closed: Option<Weekday>,
    enabled: bool,
    wide: f32,
    sent: usize,
}

impl Default for App {
    fn default() -> Self {
        Self {
            fields: false,
            texts: ["15.03.2027", "24.03.2027"].map(str::to_owned),
            chosen: [None; 2],
            limits: (Day::MIN, Day::MAX),
            closed: None,
            enabled: true,
            wide: 320.0,
            sent: 0,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Took([Day; 2]),
    Typed([String; 2]),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    app.sent += 1;
    match message {
        Message::Took(days) => app.chosen = days.map(Some),
        Message::Typed(texts) => app.texts = texts,
    }
    Task::none()
}

fn dates() -> Dates {
    Dates::new("dd.MM.yyyy")
}

fn days(app: &App) -> Month<'_, Message> {
    let mut days = month("Trip", None, day(2027, 3, 9), Plain)
        .least(app.limits.0)
        .most(app.limits.1);
    if let Some(weekday) = app.closed {
        days = days.closed(move |day| day.weekday() == weekday);
    }
    days
}

fn view(app: &App) -> Element<'_, Message> {
    let content: Element<'_, Message> = if app.fields {
        let texts = app.texts.each_ref().map(String::as_str);
        let wrong = dates().span(texts, day(2027, 3, 9)).err();
        let wrong = wrong.map(|wrong| match wrong {
            SpanError::Backwards => "It ends before it begins.",
            _ => "No such day.",
        });
        let mut fields = span(["From", "To"], texts, dates(), || days(app))
            .error(wrong)
            .width(app.wide);
        if app.enabled {
            fields = fields.on_input(Message::Typed);
        }
        fields.into()
    } else {
        days(app).span(app.chosen, Message::Took).into()
    };
    Window::new(container(column![content]).padding(20)).into()
}

type Tested = Rig<App, Message>;

fn rig(app: App) -> Tested {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new(app, view, update, (500.0, 400.0))
}

fn fields(texts: [&str; 2]) -> Tested {
    rig(App {
        fields: true,
        texts: texts.map(str::to_owned),
        ..App::default()
    })
}

fn nodes(rig: &mut Tested, role: Role) -> Vec<Node> {
    let mut nodes = rig.result(access::tree()).unwrap_or_default();
    nodes.retain(|node| node.info.role == role);
    nodes
}

fn on(rig: &mut Tested, day: &str) -> Point {
    let cells = nodes(rig, Role::GridCell);
    let cell = cells.iter().find(|cell| cell.info.label == day);
    cell.unwrap_or_else(|| panic!("no {day}")).bounds.center()
}

fn click(rig: &mut Tested, day: &str) {
    let at = on(rig, day);
    rig.click(at);
}

/// The first and the last day that show as a part of the span, and how many there are.
fn shows(rig: &mut Tested) -> (String, String, usize) {
    let mut cells = nodes(rig, Role::GridCell);
    cells.retain(|cell| cell.info.state.checked == Some(true));
    let name = |cell: Option<&Node>| cell.map(|cell| cell.info.label.clone());
    (
        name(cells.first()).unwrap_or_default(),
        name(cells.last()).unwrap_or_default(),
        cells.len(),
    )
}

fn shown(first: &str, last: &str, count: usize) -> (String, String, usize) {
    (first.to_owned(), last.to_owned(), count)
}

#[test]
fn two_clicks_choose_a_span_in_any_order() {
    for clicks in [["2027-3-10", "2027-3-18"], ["2027-3-18", "2027-3-10"]] {
        let mut rig = rig(App::default());
        click(&mut rig, clicks[0]);
        assert_eq!(rig.app.sent, 0, "one day is no span yet");
        assert_eq!(shows(&mut rig), shown(clicks[0], clicks[0], 1));
        click(&mut rig, clicks[1]);
        assert_eq!(
            rig.app.chosen,
            [Some(day(2027, 3, 10)), Some(day(2027, 3, 18))]
        );
        assert_eq!(shows(&mut rig), shown("2027-3-10", "2027-3-18", 9));
        let grid = nodes(&mut rig, Role::Grid).remove(0);
        assert_eq!(
            grid.info.description.as_deref(),
            Some("2027-3-10 – 2027-3-18")
        );
    }
}

#[test]
fn one_day_is_a_span_too() {
    let mut rig = rig(App::default());
    click(&mut rig, "2027-3-10");
    click(&mut rig, "2027-3-10");
    assert_eq!(rig.app.chosen, [Some(day(2027, 3, 10)); 2]);
}

#[test]
fn the_pointer_shows_where_it_would_end() {
    let mut rig = rig(App::default());
    click(&mut rig, "2027-3-10");
    let there = on(&mut rig, "2027-3-13");
    rig.point(there);
    assert_eq!(shows(&mut rig), shown("2027-3-10", "2027-3-13", 4));
}

/// The keys go over the end of the year, and the month with the last day stays.
#[test]
fn the_keys_choose_a_span_over_the_end_of_a_year() {
    let mut rig = rig(App {
        chosen: [Some(day(2027, 12, 30)); 2],
        ..App::default()
    });
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig.named(Named::ArrowDown);
    assert_eq!(shows(&mut rig), shown("2027-12-30", "2028-1-6", 8));
    rig.named(Named::Space);
    assert_eq!(
        rig.app.chosen,
        [Some(day(2027, 12, 30)), Some(day(2028, 1, 6))]
    );
    let grid = nodes(&mut rig, Role::Grid).remove(0);
    assert_eq!(grid.info.state.value.as_deref(), Some("Month 1/2028"));
    // Backwards from there, over a whole month.
    rig.named(Named::Enter);
    rig.press(Key::Named(Named::PageUp), Modifiers::empty());
    rig.named(Named::Enter);
    assert_eq!(
        rig.app.chosen,
        [Some(day(2027, 12, 6)), Some(day(2028, 1, 6))]
    );
}

#[test]
fn escape_lets_go_of_the_first_day() {
    let mut rig = rig(App::default());
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    rig.named(Named::ArrowRight);
    rig.named(Named::Escape);
    assert_eq!(shows(&mut rig).2, 0);
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent, 0, "it begins anew");
}

#[test]
fn a_drag_from_one_day_to_another_is_a_span() {
    let mut rig = rig(App::default());
    let (from, to) = (on(&mut rig, "2027-3-18"), on(&mut rig, "2027-3-10"));
    rig.hold(from, Button::Left);
    rig.point(to);
    assert_eq!(shows(&mut rig).2, 9);
    rig.let_go(Button::Left);
    assert_eq!(
        rig.app.chosen,
        [Some(day(2027, 3, 10)), Some(day(2027, 3, 18))]
    );
}

#[test]
fn one_finger_taps_both_days() {
    let mut rig = rig(App::default());
    for day in ["2027-3-10", "2027-3-12"] {
        let position = on(&mut rig, day);
        rig.point(position);
        let id = touch::Finger(1);
        rig.send(Event::Touch(touch::Event::FingerPressed { id, position }));
        rig.send(Event::Touch(touch::Event::FingerLifted { id, position }));
    }
    assert_eq!(
        rig.app.chosen,
        [Some(day(2027, 3, 10)), Some(day(2027, 3, 12))]
    );
}

/// 14 and 21 March 2027 are Sundays.
#[test]
fn no_end_lies_on_a_closed_day_or_beyond_the_limits() {
    let mut rig = rig(App {
        limits: (day(2027, 3, 8), day(2027, 3, 26)),
        closed: Some(Weekday::Sunday),
        ..App::default()
    });
    for closed in ["2027-3-14", "2027-3-7", "2027-3-27"] {
        click(&mut rig, closed);
        assert_eq!(shows(&mut rig).2, 0, "{closed}");
    }
    click(&mut rig, "2027-3-12");
    click(&mut rig, "2027-3-21");
    assert_eq!(rig.app.sent, 0);
    click(&mut rig, "2027-3-16");
    assert_eq!(
        rig.app.chosen,
        [Some(day(2027, 3, 12)), Some(day(2027, 3, 16))],
        "a closed day may lie between them"
    );
}

#[test]
fn an_open_end_goes_on() {
    let mut rig = rig(App {
        chosen: [Some(day(2027, 3, 25)), None],
        ..App::default()
    });
    assert_eq!(shows(&mut rig), shown("2027-3-25", "2027-4-11", 18));
    rig.app.chosen = [None, Some(day(2027, 3, 3))];
    rig.frame();
    assert_eq!(shows(&mut rig), shown("2027-3-1", "2027-3-3", 3));
}

#[test]
fn the_first_field_opens_a_month_for_both_days() {
    let mut rig = fields(["", ""]);
    rig.named(Named::Tab);
    rig.named(Named::F4);
    rig.named(Named::Enter);
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.sent, 0);
    rig.named(Named::Enter);
    assert_eq!(rig.app.texts, ["09.03.2027", "16.03.2027"]);
    assert!(nodes(&mut rig, Role::Grid).is_empty(), "it closes");
    // The keyboard is in the first field again.
    rig.write("x");
    assert_eq!(rig.app.texts, ["09.03.2027x", "16.03.2027"]);
}

#[test]
fn the_second_field_keeps_the_first_day() {
    let mut rig = fields(["15.03.2027", "24.03.2027"]);
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::F4);
    assert_eq!(shows(&mut rig), shown("2027-3-15", "2027-3-24", 10));
    rig.named(Named::ArrowRight);
    rig.named(Named::Enter);
    assert_eq!(rig.app.texts, ["15.03.2027", "25.03.2027"]);
    // Before the first day the two change places.
    rig.named(Named::F4);
    click(&mut rig, "2027-3-3");
    assert_eq!(rig.app.texts, ["03.03.2027", "15.03.2027"]);
    // Escape changes nothing.
    rig.named(Named::F4);
    rig.named(Named::Escape);
    assert!(nodes(&mut rig, Role::Grid).is_empty());
    assert_eq!(rig.app.texts, ["03.03.2027", "15.03.2027"]);
}

#[test]
fn the_field_that_is_wrong_says_so() {
    for (texts, wanted) in [
        (["15.03.2027", "24.03.2027"], [false, false]),
        (["15.03.2027", ""], [false, false]),
        (["soon", "24.03.2027"], [true, false]),
        (["", "30.2.2027"], [false, true]),
        (["24.03.2027", "15.03.2027"], [true, true]),
    ] {
        let mut rig = fields(texts);
        let nodes = nodes(&mut rig, Role::Field);
        let wrong: Vec<_> = nodes.iter().map(|node| node.info.state.invalid).collect();
        assert_eq!(wrong, wanted, "{texts:?}");
        for node in nodes.iter().filter(|node| node.info.state.invalid) {
            assert!(node.info.description.is_some());
        }
    }
}

#[test]
fn in_a_narrow_place_they_stand_below_each_other() {
    for (wide, below) in [(320.0, false), (272.0, false), (270.0, true)] {
        let mut rig = rig(App {
            fields: true,
            wide,
            ..App::default()
        });
        let nodes = nodes(&mut rig, Role::Field);
        let [from, to] = [0, 1].map(|at| nodes[at].bounds);
        assert_eq!(to.y > from.y, below);
        assert!(from.width >= 128.0);
    }
}

#[test]
fn a_small_window_cuts_nothing_off() {
    for window in [(340.0, 420.0), (340.0, 300.0), (500.0, 220.0)] {
        let mut rig = fields(["09.03.2027", "16.03.2027"]);
        rig.named(Named::Tab);
        rig.resize(window);
        rig.named(Named::F4);
        rig.frame();
        assert!(!nodes(&mut rig, Role::Grid).is_empty());
        let faults = rig.misfits(&iced_core::Theme::Light);
        assert_eq!(faults, Vec::<String>::new(), "{window:?}");
    }
}

/// The month of a field lies on half dots, so what is drawn twice there gets darker.
#[test]
fn the_line_of_the_days_between_ends_at_the_ends() {
    for scale in [1.0, 1.5, 2.0] {
        let mut rig = fields(["09.03.2027", "17.03.2027"]);
        rig.named(Named::Tab);
        rig.named(Named::F4);
        rig.frame();
        let mut cells = nodes(&mut rig, Role::GridCell).into_iter();
        let last = cells.find(|cell| cell.info.label == "2027-3-17");
        let place = last.expect("the last day").bounds;
        let (size, dots) = rig.picture(&iced_core::Theme::Light, scale);
        let dot = |x: f32, y: usize| {
            let at = (y * size.width as usize + (x * scale) as usize) * 4;
            dots[at..at + 4].to_vec()
        };
        let top = (place.y * scale) as usize;
        for y in top..top + (6.0 * scale) as usize {
            let middle = dot(place.center_x() + 3.0, y);
            for x in [8.0, 10.0, 12.0] {
                assert_eq!(dot(place.x + x, y), middle, "{scale}: {x}, {y}");
            }
        }
    }
}

#[test]
fn a_disabled_one_opens_nothing() {
    let mut rig = rig(App {
        fields: true,
        enabled: false,
        ..App::default()
    });
    let field = nodes(&mut rig, Role::Field).remove(0);
    let button = Vector::new(field.bounds.width - 12.0, 14.0);
    rig.click(field.bounds.position() + button);
    rig.named(Named::F4);
    assert!(nodes(&mut rig, Role::Grid).is_empty());
    assert!(field.info.state.disabled);
}

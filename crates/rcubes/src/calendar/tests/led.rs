//! With a program that has the keys itself, writes the titles and hangs its cards there.

use iced_core::widget::operation::scrollable::{AbsoluteOffset, scroll_to};
use iced_core::{Event as Input, Length, Vector, touch};
use iced_widget::{Space, column};

use super::super::{Draft, Target, reveal};
use super::*;
use crate::float::Popover;
use crate::list::Scrolled;
use crate::look::{self, Focus};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Days(Event<u32>),
    To(Scrolled),
    Close,
    In,
    Lead(Moment),
}

struct Led {
    app: App,
    draft: Option<Draft<u32>>,
    card: Option<Target<u32>>,
    carried: Option<u32>,
    listed: Option<(Day, Day)>,
    keys: bool,
    to: Vec<Scrolled>,
    closed: usize,
}

impl Led {
    fn new(view: View) -> Self {
        Self {
            app: App::new(view),
            draft: None,
            card: None,
            carried: None,
            listed: None,
            keys: false,
            to: Vec::new(),
            closed: 0,
        }
    }
}

type Test = Rig<Led, Message>;

fn view(led: &Led) -> Element<'_, Message> {
    let app = &led.app;
    let entries = &app.entries;
    let days = super::super::calendar("Days", app.view, app.day, at(24, 11, 20), entries, Plain);
    let mut look = look::Calendar::usual();
    if !led.keys {
        look.focus = Focus::Program;
    }
    let mut days = days
        .id("days")
        .scroll_id("hours")
        .look(look)
        .chosen(app.chosen.clone())
        .writing(led.draft.clone())
        .carried(led.carried)
        .on_scroll(Message::To)
        .on_event(Message::Days);
    if let Some((first, last)) = led.listed {
        days = days.listed(first, last);
    }
    if let Some(at) = &led.card {
        let inside = button(text("Inside")).on_press(Message::In);
        let inside = Stop::button(inside, "Inside", Some(Message::In));
        let place = Space::new().width(Length::Fill).height(Length::Fill);
        let card = Popover::new(place, "Card", Some(inside.into()), Message::Close);
        days = days.hang(at.clone(), card);
    }
    let after = Stop::button(
        button(text("After")).on_press(Message::In),
        "After",
        Some(Message::In),
    );
    Window::new(column![days, after]).into()
}

fn update(led: &mut Led, message: Message) -> Task<Message> {
    match message {
        Message::Days(event) => {
            let _ = super::update(&mut led.app, Some(event));
        }
        Message::To(to) => led.to.push(to),
        Message::Close => {
            led.closed += 1;
            led.card = None;
        }
        Message::In => {}
        Message::Lead(to) => return reveal("days", to),
    }
    Task::none()
}

fn rig(led: Led) -> Test {
    let mut rig = Rig::new(led, view, update, (786.0, 640.0));
    rig.now = crate::clock::now();
    rig.frame();
    rig
}

/// The program changes something by itself, and the next picture shows it.
fn change(rig: &mut Test, with: impl FnOnce(&mut Led)) {
    with(&mut rig.app);
    rig.carry_out(Vec::new());
    rig.frame();
    rig.frame();
}

fn said(rig: &mut Test) -> Vec<Event<u32>> {
    std::mem::take(&mut rig.app.app.said)
}

fn node(rig: &mut Test, words: &str) -> Option<Node> {
    let nodes = rig.result(access::tree()).expect("the controls");
    nodes
        .into_iter()
        .find(|node| node.info.label.contains(words))
}

fn place(rig: &mut Test, words: &str) -> Rectangle {
    node(rig, words)
        .unwrap_or_else(|| panic!("no {words}"))
        .bounds
}

/// How it looks. The calendar draws its words itself.
fn seen(rig: &mut Test) -> Vec<u8> {
    rig.picture(&iced_core::Theme::Light, 1.0).1
}

fn lead(rig: &mut Test, to: Moment) {
    rig.carry_out(vec![Message::Lead(to)]);
    rig.frame();
    rig.frame();
}

#[test]
fn a_second_click_asks_the_program_for_the_title() {
    let mut rig = rig(Led::new(View::Week));
    let plan = place(&mut rig, "Plan").center();
    rig.click(plan);
    assert_eq!(said(&mut rig), [Event::Choose(Chosen::Events(vec![1]))]);
    rig.click(plan + Vector::new(20.0, 20.0));
    assert_eq!(said(&mut rig), [Event::Title(1)]);
    // What is locked stays so.
    let fixed = place(&mut rig, "Fixed").center();
    rig.click(fixed);
    rig.click(fixed + Vector::new(20.0, 5.0));
    assert!(!said(&mut rig).contains(&Event::Title(3)));
}

#[test]
fn the_title_that_the_program_writes_stands_in_the_event() {
    let mut rig = rig(Led::new(View::Week));
    let plan = place(&mut rig, "Plan").center();
    change(&mut rig, |led| led.app.chosen = Chosen::Events(vec![1]));
    let before = seen(&mut rig);
    let write = |rig: &mut Test, text: &str| {
        let text = text.to_owned();
        change(rig, |led| led.draft = Some(Draft::Name { key: 1, text }));
        seen(rig)
    };
    let less = write(&mut rig, "Anothe");
    let more = write(&mut rig, "Another");
    assert!(before != less && less != more);
    // The press keeps it, and the calendar takes no letter.
    rig.click(plan);
    assert_eq!(said(&mut rig), [Event::Field { double: false }]);
    rig.click(plan);
    assert_eq!(said(&mut rig), [Event::Field { double: true }]);
    rig.write("x");
    assert!(said(&mut rig).is_empty());
    // Beside it the writing ends, and the press does what it does.
    let call = place(&mut rig, "Call").center();
    rig.click(call);
    let chosen = Event::Choose(Chosen::Events(vec![2]));
    assert_eq!(said(&mut rig), [Event::Leave, chosen]);
    // Also beside the calendar.
    let after = place(&mut rig, "After").center();
    rig.click(after);
    assert_eq!(said(&mut rig), [Event::Leave]);
    change(&mut rig, |led| {
        led.draft = None;
        led.app.chosen = Chosen::Events(vec![1]);
    });
    rig.point(Point::ORIGIN);
    assert!(seen(&mut rig) == before);
}

#[test]
fn the_title_of_a_new_event_stands_in_its_hours() {
    let mut rig = rig(Led::new(View::Week));
    let slot = Slot::hours(day(22), 600, 660);
    let text = "Lunch".to_owned();
    change(&mut rig, |led| {
        led.app.chosen = Chosen::Slot(slot);
    });
    let before = seen(&mut rig);
    change(&mut rig, |led| led.draft = Some(Draft::New { slot, text }));
    assert!(seen(&mut rig) != before);
    let plan = place(&mut rig, "Plan");
    let here = Point::new(plan.x - 2.0 * 98.0 + 40.0, plan.y + 10.0);
    rig.click(here);
    rig.click(here);
    let title = "Lunch".to_owned();
    let all = [Event::Field { double: false }, Event::New { slot, title }];
    assert_eq!(said(&mut rig), all);
}

#[test]
fn a_calendar_with_the_keys_writes_by_itself() {
    let mut led = Led::new(View::Week);
    led.keys = true;
    let mut rig = rig(led);
    let before = seen(&mut rig);
    let text = "Another".to_owned();
    change(&mut rig, |led| {
        led.draft = Some(Draft::Name { key: 1, text })
    });
    assert!(seen(&mut rig) == before);
    let plan = place(&mut rig, "Plan").center();
    rig.click(plan);
    rig.click(plan + Vector::new(20.0, 20.0));
    rig.write("s");
    rig.named(Named::Enter);
    let title = "Plans".to_owned();
    assert_eq!(
        said(&mut rig).last(),
        Some(&Event::Rename { key: 1, title })
    );
}

#[test]
fn the_hours_follow_what_the_program_chooses() {
    let mut rig = rig(Led::new(View::Week));
    let before = place(&mut rig, "Plan").y;
    change(&mut rig, |led| {
        led.app.chosen = Chosen::Slot(Slot::hours(day(24), 23 * 60, 23 * 60 + 30));
    });
    let after = place(&mut rig, "Plan").y;
    assert!(after < before, "{after} {before}");
    // What the pointer chooses is in sight, and nothing moves.
    let plan = Point::new(place(&mut rig, "After").x + 300.0, 400.0);
    rig.click(plan);
    assert_eq!(place(&mut rig, "Plan").y, after);
}

#[test]
fn the_program_leads_to_an_hour_and_hears_where_it_is() {
    let mut rig = rig(Led::new(View::Week));
    let first = rig.app.to.last().copied().expect("where it is at first");
    assert!(first.offset > 0.0 && first.total > first.height);
    lead(&mut rig, at(24, 0, 0));
    assert_eq!(rig.app.to.last().map(|to| to.offset), Some(0.0));
    let plan = place(&mut rig, "Plan");
    lead(&mut rig, at(24, 10, 0));
    let to = rig.app.to.last().expect("another place").offset;
    assert!((place(&mut rig, "Plan").y - (plan.y - to)).abs() < 0.5);
    assert!((to - first.total * 10.0 / 24.0).abs() < 0.5, "{to}");
    // A day that does not show leads nowhere.
    lead(&mut rig, at(3, 0, 0));
    assert_eq!(rig.app.to.last().map(|to| to.offset), Some(to));
    // An operation of iced does it, too.
    let offset = AbsoluteOffset {
        x: None,
        y: Some(30.0),
    };
    rig.operate(&mut scroll_to::<()>("hours".into(), offset));
    rig.frame();
    assert_eq!(rig.app.to.last().map(|to| to.offset), Some(30.0));
}

#[test]
fn a_list_shows_the_days_that_the_program_says() {
    let mut led = Led::new(View::List);
    let far = Day::new(2029, 1, 5).expect("a day");
    let old = Day::new(2026, 2, 5).expect("a day");
    for number in 0..100 {
        let on = old.plus_days(number * 7);
        led.app.entries.push(entry(
            100 + number.unsigned_abs(),
            &format!("Week {number}."),
            moment(on, 9, 0),
            moment(on, 10, 0),
        ));
    }
    let (from, to) = (moment(far, 9, 0), moment(far, 10, 0));
    led.app.entries.push(entry(99, "Far", from, to));
    led.listed = Some((old, far));
    let mut rig = rig(led);
    for words in ["Week 0.", "Plan", "Far"] {
        assert!(node(&mut rig, words).is_some(), "{words}");
    }
    // To today, or the next day that has something.
    lead(&mut rig, at(23, 0, 0));
    let plan = place(&mut rig, "Plan").y;
    assert!((0.0..80.0).contains(&plan), "{plan}");
    change(&mut rig, |led| led.listed = None);
    assert!(node(&mut rig, "Far").is_none() && node(&mut rig, "Plan").is_some());
}

#[test]
fn a_card_hangs_at_an_event_and_goes_along() {
    let mut rig = rig(Led::new(View::Week));
    change(&mut rig, |led| led.card = Some(Target::Events(vec![1])));
    crate::clock::pass(crate::focus::PAUSE);
    let (plan, card) = (place(&mut rig, "Plan"), place(&mut rig, "Inside"));
    let near = Rectangle {
        x: plan.x - 20.0,
        y: plan.y - 60.0,
        width: plan.width + 40.0,
        height: plan.height + 120.0,
    };
    assert!(near.intersects(&card), "{plan:?} {card:?}");
    // The focus is inside, and Escape closes it.
    assert!(node(&mut rig, "Inside").is_some_and(|node| node.focused));
    lead(&mut rig, at(24, 9, 0));
    let (now, along) = (place(&mut rig, "Plan"), place(&mut rig, "Inside"));
    assert!((now.y - plan.y).abs() > 5.0);
    assert!(((now.y - plan.y) - (along.y - card.y)).abs() < 0.5);
    rig.named(Named::Escape);
    assert_eq!(rig.app.closed, 1);
    assert!(node(&mut rig, "Inside").is_none());
}

#[test]
fn a_card_finds_hours_days_and_what_has_no_room() {
    for view in [View::Week, View::Month, View::List, View::Days(3)] {
        let mut led = Led::new(view);
        for key in 50..70 {
            let title = format!("Many {key}");
            let (from, to) = (at(24, 15, 0), at(24, 16, 0));
            led.app.entries.push(entry(key, &title, from, to));
        }
        let mut rig = rig(led);
        for target in [
            Target::Events(vec![69]),
            Target::Slot(Slot::hours(day(24), 600, 630)),
            Target::Slot(Slot::day(day(24))),
            // It does not show at all.
            Target::Slot(Slot::day(day(2).plus_days(200))),
            Target::Events(vec![1000]),
        ] {
            change(&mut rig, |led| led.card = Some(target.clone()));
            let card = place(&mut rig, "Inside");
            let window = Rectangle::with_size(rig.size());
            assert!(card.is_within(&window), "{view:?} {target:?} {card:?}");
        }
        // It closes, and the view changes below it.
        change(&mut rig, |led| led.app.view = View::Month);
        change(&mut rig, |led| led.app.view = View::Week);
        change(&mut rig, |led| led.card = None);
        assert!(node(&mut rig, "Inside").is_none());
    }
}

#[test]
fn what_is_dragged_from_elsewhere_is_heard_over_the_days() {
    let mut rig = rig(Led::new(View::Week));
    let plan = place(&mut rig, "Plan");
    let ten = Point::new(plan.x + 40.0, plan.y + 2.0);
    rig.point(ten);
    assert!(said(&mut rig).is_empty(), "nothing is dragged");
    change(&mut rig, |led| led.carried = Some(30));
    let over = |minute| Event::Over {
        day: day(24),
        minute,
        calendar: None,
    };
    rig.point(ten + Vector::new(1.0, 0.0));
    assert_eq!(said(&mut rig), [over(Some(600))]);
    // In the same half an hour it says nothing new.
    rig.point(ten + Vector::new(3.0, 3.0));
    assert!(said(&mut rig).is_empty());
    rig.point(ten + Vector::new(3.0, plan.height / 4.0 + 2.0));
    assert_eq!(said(&mut rig), [over(Some(630))]);
    // Up into the whole days.
    let fair = place(&mut rig, "Fair").center();
    rig.point(fair - Vector::new(2.0 * 98.0, 0.0));
    assert_eq!(said(&mut rig), [over(None)]);
    let after = place(&mut rig, "After").center();
    rig.point(after);
    assert_eq!(said(&mut rig), [Event::Away]);
    // A finger does the same.
    let id = touch::Finger(1);
    let position = ten;
    rig.send(Input::Touch(touch::Event::FingerMoved { id, position }));
    assert_eq!(said(&mut rig), [over(Some(600))]);
    rig.send(Input::Mouse(iced_core::mouse::Event::CursorLeft));
    assert_eq!(said(&mut rig), [Event::Away]);
}

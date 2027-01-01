//! Fingers on a list whose rows are swiped, event by event. A row is 200 wide less the bar, so a swipe does
//! something from 96 on.

use iced_core::touch::{self, Finger};
use iced_core::{Color, Event as Input, Point, Theme};
use iced_runtime::Task;
use iced_widget::{column, text};
use rcubes_test::{Element, Rig};

use super::super::{Arrows, Chosen, Event, Keys, List};
use super::{Side, Swipe};
use crate::focus::Window;
use crate::icon::Icon;
use crate::input;
use crate::look;

const ROW: f32 = 40.0;
const ONE: Finger = Finger(1);
const TWO: Finger = Finger(2);

struct App {
    rows: Vec<u32>,
    chosen: Chosen<u32>,
    /// Swiping to the right does something.
    right: bool,
    /// Whether any swipe does.
    swipes: bool,
    buttons: bool,
    heard: Vec<Event<u32>>,
}

fn update(app: &mut App, event: Option<Event<u32>>) -> Task<Option<Event<u32>>> {
    if let Some(event) = event {
        let keys = Keys::from(&app.rows[..]);
        app.chosen.follow(&event, Arrows::Choose, &keys);
        app.heard.push(event);
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Option<Event<u32>>> {
    let row = |at: usize| -> Element<'_, Option<Event<u32>>> {
        if app.buttons {
            input::button(format!("Play {}", app.rows[at]), Some(None)).into()
        } else {
            text(app.rows[at].to_string()).into()
        }
    };
    let name = |at: usize| format!("Row {}", app.rows[at]);
    // fixed-colour: a style with colours that a test can find again
    let paint = |_: &Theme, status: look::SwipeStatus| look::SwipeStyle {
        ground: if status.ready { READY } else { FAR }.into(),
        sign: Color::BLACK,
        words: Color::BLACK,
    };
    let look = look::List::new(|_, _| look::RowStyle::default())
        .row(ROW, 4.0)
        .swipe(look::Swipe::new(paint));
    let mut list = List::new("Rows", Keys::from(&app.rows[..]), &app.chosen, name, row)
        .look(look)
        .on_event(Some);
    if app.swipes {
        list = list.swipes(|_, side| match side {
            Side::Left => Some(Swipe::new(Icon::Delete, "Delete").danger()),
            Side::Right => app.right.then(|| Swipe::new(Icon::Confirm, "Done")),
        });
    }
    Window::new(column![list]).into()
}

// fixed-colour: found again in a picture
const READY: Color = Color::from_rgb(1.0, 0.0, 0.0);
// fixed-colour: found again in a picture
const FAR: Color = Color::from_rgb(0.0, 1.0, 0.0);

type Own = Rig<App, Option<Event<u32>>>;

fn rig() -> Own {
    let app = App {
        rows: (0..50).collect(),
        chosen: Chosen::default(),
        right: true,
        swipes: true,
        buttons: false,
        heard: Vec::new(),
    };
    Rig::new(app, view, update, (212.0, 200.0))
}

fn down(rig: &mut Own, id: Finger, x: f32, y: f32) {
    let position = Point::new(x, y);
    rig.send(Input::Touch(touch::Event::FingerPressed { id, position }));
}

fn to(rig: &mut Own, id: Finger, x: f32, y: f32) {
    let position = Point::new(x, y);
    rig.send(Input::Touch(touch::Event::FingerMoved { id, position }));
}

fn up(rig: &mut Own, id: Finger, x: f32, y: f32) {
    let position = Point::new(x, y);
    rig.send(Input::Touch(touch::Event::FingerLifted { id, position }));
}

/// One finger through these points, and what came of it.
fn way(rig: &mut Own, points: &[(f32, f32)]) -> Vec<Event<u32>> {
    let (first, last) = (points[0], points[points.len() - 1]);
    down(rig, ONE, first.0, first.1);
    for (x, y) in &points[1..] {
        to(rig, ONE, *x, *y);
    }
    up(rig, ONE, last.0, last.1);
    std::mem::take(&mut rig.app.heard)
}

fn swiped(key: u32, side: Side) -> Vec<Event<u32>> {
    vec![Event::Swiped { key, side }]
}

#[test]
fn a_swipe_is_told_when_the_finger_is_lifted_far_enough() {
    let mut rig = rig();
    down(&mut rig, ONE, 180.0, 60.0);
    to(&mut rig, ONE, 150.0, 62.0);
    to(&mut rig, ONE, 60.0, 64.0);
    assert!(rig.app.heard.is_empty(), "the finger is still down");
    up(&mut rig, ONE, 60.0, 64.0);
    assert_eq!(rig.app.heard, swiped(1, Side::Left));
    rig.app.heard.clear();
    let right = way(&mut rig, &[(20.0, 100.0), (60.0, 100.0), (130.0, 100.0)]);
    assert_eq!(right, swiped(2, Side::Right));
    assert!(rig.app.chosen.is_empty(), "nothing is chosen by it");
}

#[test]
fn too_short_back_or_down_on_the_way_does_nothing() {
    let mut rig = rig();
    for points in [
        &[(180.0, 60.0), (150.0, 60.0), (100.0, 60.0)][..],
        &[(180.0, 60.0), (40.0, 60.0), (150.0, 60.0)],
        // Past where it began is no swipe to the other side.
        &[(90.0, 60.0), (40.0, 60.0), (199.0, 60.0)],
        &[(180.0, 60.0), (60.0, 60.0), (60.0, 160.0)],
        &[(180.0, 20.0), (150.0, 50.0), (60.0, 60.0)],
    ] {
        assert_eq!(way(&mut rig, points), [], "{points:?}");
    }
}

#[test]
fn up_and_down_scrolls_as_ever_and_never_becomes_a_swipe() {
    let mut rig = rig();
    assert_eq!(
        way(&mut rig, &[(180.0, 180.0), (180.0, 100.0), (20.0, 100.0)]),
        []
    );
    let tapped = way(&mut rig, &[(100.0, 20.0)]);
    assert!(
        matches!(tapped[..], [Event::Click { key: 2, .. }]),
        "{tapped:?}"
    );
}

#[test]
fn a_second_finger_or_a_lost_one_ends_it() {
    let mut rig = rig();
    down(&mut rig, ONE, 180.0, 60.0);
    to(&mut rig, ONE, 60.0, 60.0);
    down(&mut rig, TWO, 100.0, 100.0);
    to(&mut rig, ONE, 40.0, 60.0);
    up(&mut rig, ONE, 40.0, 60.0);
    up(&mut rig, TWO, 100.0, 100.0);
    assert_eq!(rig.app.heard, []);
    down(&mut rig, ONE, 180.0, 60.0);
    to(&mut rig, ONE, 60.0, 60.0);
    let (id, position) = (ONE, Point::new(60.0, 60.0));
    rig.send(Input::Touch(touch::Event::FingerLost { id, position }));
    up(&mut rig, ONE, 60.0, 60.0);
    assert_eq!(rig.app.heard, []);
}

#[test]
fn it_stays_with_its_row_when_others_come_and_ends_when_that_goes() {
    let mut rig = rig();
    down(&mut rig, ONE, 180.0, 60.0);
    to(&mut rig, ONE, 60.0, 60.0);
    rig.app.rows.insert(0, 99);
    up(&mut rig, ONE, 60.0, 60.0);
    assert_eq!(rig.app.heard, swiped(1, Side::Left));
    rig.app.heard.clear();
    // The second one now is row 0.
    down(&mut rig, ONE, 180.0, 60.0);
    to(&mut rig, ONE, 60.0, 60.0);
    rig.app.rows.remove(1);
    up(&mut rig, ONE, 60.0, 60.0);
    assert_eq!(rig.app.heard, []);
}

#[test]
fn a_side_that_does_nothing_shows_nothing_and_scrolls_nothing() {
    let mut rig = rig();
    rig.app.right = false;
    let points = [(20.0, 60.0), (150.0, 60.0), (150.0, 10.0)];
    assert_eq!(way(&mut rig, &points), []);
    let tapped = way(&mut rig, &[(100.0, 20.0)]);
    assert!(
        matches!(tapped[..], [Event::Click { key: 0, .. }]),
        "{tapped:?}"
    );
}

#[test]
fn a_button_in_the_row_is_not_pressed_by_a_swipe() {
    let mut rig = rig();
    rig.app.buttons = true;
    let heard = way(&mut rig, &[(180.0, 60.0), (60.0, 60.0)]);
    assert_eq!(heard, swiped(1, Side::Left));
}

/// Which colour a point of the window has.
fn color(rig: &mut Own, x: usize, y: usize) -> [u8; 3] {
    let (size, dots) = rig.picture(&Theme::Light, 1.0);
    let at = (y * size.width as usize + x) * 4;
    [dots[at], dots[at + 1], dots[at + 2]]
}

#[test]
fn a_strip_grows_below_the_finger_and_says_when_it_is_far_enough() {
    let mut rig = rig();
    let (ready, before) = ([255, 0, 0], [0, 255, 0]);
    down(&mut rig, ONE, 180.0, 60.0);
    to(&mut rig, ONE, 160.0, 60.0);
    // 20 wide, from the right edge of the rows at 200.
    assert_eq!(color(&mut rig, 198, 42), before);
    assert_ne!(color(&mut rig, 170, 42), before);
    assert_ne!(color(&mut rig, 198, 38), before, "only this row");
    to(&mut rig, ONE, 60.0, 60.0);
    assert_eq!(color(&mut rig, 100, 42), ready);
    up(&mut rig, ONE, 60.0, 60.0);
    assert_ne!(color(&mut rig, 100, 42), ready);
}

#[test]
fn without_swipes_a_finger_that_goes_sideways_scrolls_as_before() {
    let mut rig = rig();
    rig.app.swipes = false;
    assert_eq!(way(&mut rig, &[(180.0, 100.0), (60.0, 60.0)]), []);
    let tapped = way(&mut rig, &[(100.0, 20.0)]);
    assert!(
        matches!(tapped[..], [Event::Click { key: 1, .. }]),
        "{tapped:?}"
    );
}

#[test]
fn words_on_a_colour_of_its_own_can_be_read() {
    let look = look::Swipe::default();
    // fixed-colour: the lightest and the darkest that somebody may choose
    for own in [Color::WHITE, Color::BLACK] {
        let status = look::SwipeStatus {
            ready: true,
            color: Some(own),
            ..look::SwipeStatus::default()
        };
        let style = look.paint.style(&Theme::Light, status);
        let words = crate::theme::rgb(style.words);
        assert!(words.contrast(crate::theme::rgb(own)) > 4.5);
    }
    assert_eq!(look.threshold(400.0).round(), 120.0);
    assert_eq!(
        (look.threshold(200.0), look.threshold(900.0)),
        (96.0, 160.0)
    );
    assert_eq!(look.threshold(100.0), 80.0, "still to be reached");
}

/// Two lists beside each other.
fn two(app: &App) -> Element<'_, Option<Event<u32>>> {
    let list = |label: &'static str| {
        let name = |at: usize| format!("Row {at}");
        let row = |at: usize| text(at.to_string()).into();
        List::new(label, Keys::from(&app.rows[..]), &app.chosen, name, row)
            .look(look::List::new(|_, _| look::RowStyle::default()).row(ROW, 4.0))
            .on_event(Some)
            .swipes(|_, _| Some(Swipe::new(Icon::Delete, "Delete")))
    };
    Window::new(iced_widget::row![list("one"), list("two")]).into()
}

#[test]
fn two_fingers_swipe_nothing_wherever_the_second_one_is() {
    let beside = || Rig::new(rig().app, two, update, (424.0, 200.0));
    for (mut rig, x) in [(beside(), 300.0), (rig(), 208.0)] {
        down(&mut rig, ONE, 180.0, 60.0);
        down(&mut rig, TWO, x, 100.0);
        to(&mut rig, ONE, 60.0, 60.0);
        up(&mut rig, ONE, 60.0, 60.0);
        assert_eq!(rig.app.heard, [], "before, {x}");
        up(&mut rig, TWO, x, 100.0);
        rig.app.heard.clear();
        // And then one swipes again.
        let all = way(&mut rig, &[(180.0, 60.0), (60.0, 60.0)]);
        assert_eq!(all.len(), 1, "{x}");
    }
}

#[test]
fn a_swipe_that_a_second_finger_ends_is_not_told() {
    let beside = || Rig::new(rig().app, two, update, (424.0, 200.0));
    for (mut rig, x) in [(beside(), 300.0), (rig(), 208.0)] {
        down(&mut rig, ONE, 180.0, 60.0);
        to(&mut rig, ONE, 60.0, 60.0);
        down(&mut rig, TWO, x, 100.0);
        up(&mut rig, ONE, 60.0, 60.0);
        assert_eq!(rig.app.heard, [], "{x}");
    }
}

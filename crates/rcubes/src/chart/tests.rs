use std::cell::Cell;
use std::time::Instant;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::{Point, Theme};
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::scale::{Scale, each};
use super::{Chart, Form, Series, Values, chart};
use crate::access::{self, Node, Role};
use crate::focus::Window;

thread_local! {
    /// How many parts were painted.
    pub(super) static PAINTED: Cell<usize> = const { Cell::new(0) };
}

const FORMS: [Form; 4] = [Form::Lines, Form::Areas, Form::Bars, Form::Stacked];

struct App {
    form: Form,
    rows: Vec<Values>,
    hidden: Vec<usize>,
    last: Option<usize>,
    range: bool,
    bare: bool,
}

impl App {
    fn new(form: Form, rows: Vec<Values>) -> Self {
        Self {
            form,
            rows,
            hidden: Vec::new(),
            last: None,
            range: false,
            bare: false,
        }
    }
}

fn view(app: &App) -> Element<'_, usize> {
    let series = app.rows.iter().enumerate().map(|(at, values)| {
        let name = ["Rain", "Sun", "Wind"][at % 3];
        Series::new(name, values).shown(!app.hidden.contains(&at))
    });
    let mut chart: Chart<'_, usize> = chart("Weather", app.form, series)
        .names(|day| format!("Day {day}"))
        .on_toggle(|at| at);
    if let Some(last) = app.last {
        chart = chart.last(last);
    }
    if app.range {
        chart = chart.range(0.0..=10.0);
    }
    if app.bare {
        chart = chart.bare().height(30);
    }
    Window::new(chart).into()
}

type Tested = Rig<App, usize>;

fn rig(app: App) -> Tested {
    let update = |app: &mut App, at: usize| {
        if app.hidden.contains(&at) {
            app.hidden.retain(|hidden| *hidden != at);
        } else {
            app.hidden.push(at);
        }
        Task::none()
    };
    Rig::new(app, view, update, (600.0, 300.0))
}

fn two(form: Form) -> Tested {
    let rain = Values::new([3.0, 7.0, f64::NAN, 5.0]);
    let sun = Values::new([1.0, 2.0, 4.0, 8.0]);
    rig(App::new(form, vec![rain, sun]))
}

fn told(rig: &mut Tested) -> Node {
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let mut nodes = nodes.into_iter();
    let found = nodes.find(|node| node.info.role == Role::Image);
    found.expect("the chart")
}

fn value(rig: &mut Tested) -> String {
    told(rig).info.state.value.unwrap_or_default()
}

fn picture(rig: &mut Tested) -> Vec<u8> {
    rig.picture(&Theme::Light, 1.0).1
}

/// How many parts one picture paints.
fn painted(rig: &mut Tested) -> usize {
    PAINTED.set(0);
    let _ = picture(rig);
    PAINTED.get()
}

#[test]
fn numbers_beside_the_chart_are_round() {
    let numbers = |low, high, count| Scale::round(low, high, count).numbers().collect::<Vec<_>>();
    assert_eq!(numbers(0.0, 8.0, 4), [0.0, 2.0, 4.0, 6.0, 8.0]);
    assert_eq!(numbers(3.0, 97.0, 5), [0.0, 20.0, 40.0, 60.0, 80.0, 100.0]);
    assert_eq!(numbers(-7.0, 12.0, 4), [-10.0, -5.0, 0.0, 5.0, 10.0, 15.0]);
    let small = Scale::round(0.0012, 0.0019, 4);
    assert_eq!(small.words(0.0014), "0.0014");
    // Nothing can break it.
    for (low, high) in [
        (0.0, 0.0),
        (5.0, 5.0),
        (-5.0, -5.0),
        (9.0, 1.0),
        (f64::MIN, f64::MAX),
        (f64::MIN_POSITIVE, f64::MIN_POSITIVE),
        (1e300, 1e300),
        (1e16, 1e16 + 2.0),
    ] {
        for scale in [Scale::round(low, high, 5), Scale::exact(low, high, 5)] {
            assert!(
                scale.low < scale.high && scale.step > 0.0,
                "{low} {high} {scale:?}"
            );
            assert!(scale.numbers().count() <= 101);
            assert!(scale.below(low).is_finite(), "{low} {high} {scale:?}");
            assert!(!scale.words(low).is_empty());
        }
    }
}

#[test]
fn words_below_the_chart_have_room() {
    assert_eq!(each(50.0, 12, |_| 40.0), 1);
    assert_eq!(each(50.0, 12, |_| 90.0), 2);
    assert_eq!(each(0.01, 100_000, |_| 90.0), 10_000);
    assert_eq!(each(0.0001, 7, |_| 90.0), 10);
}

#[test]
fn old_values_go_and_the_others_keep_their_numbers() {
    let mut values = Values::new([]).most(10);
    for number in 0..100 {
        values.push(f64::from(number));
        assert!(values.end() - values.first() <= 20);
    }
    assert_eq!(values.end(), 100);
    assert!(values.first() <= 90);
    assert_eq!(values.get(95), Some(95.0));
    assert_eq!(values.get(0), None);
    assert_eq!(values.get(100), None);
    assert_eq!(values.ends(94, 97), Some((94.0, 96.0)));
}

#[test]
fn the_keyboard_goes_from_value_to_value_and_tells_them() {
    let mut rig = two(Form::Lines);
    assert_eq!(value(&mut rig), "Day 3: Rain 5, Sun 8", "the newest");
    let about = told(&mut rig).info.description;
    assert_eq!(about.as_deref(), Some("Rain, Sun, 1 – 8"));
    for _ in 0..3 {
        rig.named(Named::Tab);
    }
    assert!(told(&mut rig).focused);
    let mut go = |key| {
        rig.named(key);
        value(&mut rig)
    };
    assert_eq!(go(Named::ArrowRight), "Day 0: Rain 3, Sun 1");
    assert_eq!(go(Named::ArrowRight), "Day 1: Rain 7, Sun 2");
    assert_eq!(
        go(Named::ArrowRight),
        "Day 2: Rain –, Sun 4",
        "a gap is no 0"
    );
    assert_eq!(go(Named::End), "Day 3: Rain 5, Sun 8");
    assert_eq!(go(Named::PageUp), "Day 0: Rain 3, Sun 1");
    assert_eq!(go(Named::ArrowLeft), "Day 0: Rain 3, Sun 1");
    let with = picture(&mut rig);
    rig.named(Named::Escape);
    assert_ne!(picture(&mut rig), with, "the card is gone");
    assert_eq!(rig.restless(), None);
}

#[test]
fn the_pointer_shows_the_value_next_to_it() {
    for form in FORMS {
        let mut rig = two(form);
        let without = picture(&mut rig);
        rig.point(Point::new(300.0, 150.0));
        let with = picture(&mut rig);
        assert_ne!(without, with, "{form:?}");
        rig.point(Point::new(302.0, 160.0));
        assert_eq!(picture(&mut rig), with, "{form:?}: still the same value");
        rig.point(Point::new(300.0, 5.0));
        assert_eq!(picture(&mut rig), without, "{form:?}");
    }
}

#[test]
fn a_name_in_the_legend_hides_its_series() {
    let mut rig = two(Form::Bars);
    let sun = rig.find("Sun");
    rig.click(sun);
    assert_eq!(rig.app.hidden, [1]);
    assert_eq!(value(&mut rig), "Day 3: Rain 5");
    // The keyboard goes on from where somebody clicked.
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    rig.named(Named::Space);
    assert_eq!(rig.app.hidden, [1, 0]);
    // Nothing to show is no reason to fail.
    assert_eq!(value(&mut rig), "Day 3: ");
    let _ = picture(&mut rig);
    rig.point(Point::new(300.0, 150.0));
    let _ = picture(&mut rig);
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let checked = nodes.iter().filter_map(|node| node.info.state.checked);
    assert_eq!(checked.collect::<Vec<_>>(), [false, false]);
}

#[test]
fn a_running_chart_paints_only_what_is_new() {
    let wave = |at: usize| (at as f64 / 9.0).sin() * 4.0 + 5.0;
    let mut app = App::new(
        Form::Lines,
        vec![Values::new((0..3000).map(wave)).most(2000)],
    );
    (app.last, app.range) = (Some(1000), true);
    let mut rig = rig(app);
    assert!(painted(&mut rig) >= 3);
    assert_eq!(painted(&mut rig), 0, "nothing is new");
    let mut most = 0;
    for from in (3000..3600).step_by(20) {
        for at in from..from + 20 {
            rig.app.rows[0].push(wave(at));
        }
        rig.frame();
        most = most.max(painted(&mut rig));
    }
    assert!(most <= 2, "{most} parts for a few values");
    // What was painted bit by bit looks as if painted at once.
    let grown = picture(&mut rig);
    rig.app.rows[0] = rig.app.rows[0].clone();
    rig.frame();
    assert!(painted(&mut rig) >= 3);
    assert_eq!(picture(&mut rig), grown);
}

#[test]
fn other_numbers_are_painted_anew() {
    let mut rig = two(Form::Lines);
    let was = picture(&mut rig);
    rig.app.rows[1] = Values::new([8.0, 4.0, 2.0, 1.0]);
    rig.frame();
    assert_ne!(picture(&mut rig), was);
    // Two that go on in different ways from the same beginning.
    let mut other = rig.app.rows[1].clone();
    rig.app.rows[1].push(3.0);
    rig.frame();
    let one = picture(&mut rig);
    other.push(6.0);
    rig.app.rows[1] = other;
    rig.frame();
    assert_ne!(picture(&mut rig), one);
}

#[test]
fn series_differ_without_their_colours() {
    let same = || Values::new([4.0; 6]);
    for form in FORMS {
        let mut pictures = Vec::new();
        for number in 0..8 {
            let rows: Vec<_> = (0..8).map(|_| same()).collect();
            let mut app = App::new(form, rows);
            app.hidden = (0..8).filter(|at| *at != number).collect();
            let grey = |app: &App| -> Element<'static, usize> {
                let values: &'static Values = Box::leak(Box::new(Values::new([4.0; 6])));
                let color = crate::theme::Rgb([90, 90, 90]);
                let series = (0..8).map(|at| {
                    Series::new("", values)
                        .color(color)
                        .shown(!app.hidden.contains(&at))
                });
                Window::new(Element::new(super::widget::Plot::new(chart(
                    "", app.form, series,
                ))))
                .into()
            };
            let mut rig = Rig::new(app, grey, |_, _| Task::none(), (300.0, 200.0));
            pictures.push(picture(&mut rig));
        }
        for one in 0..8 {
            for other in 0..one {
                assert_ne!(pictures[one], pictures[other], "{form:?} {one} {other}");
            }
        }
    }
}

#[test]
fn odd_numbers_and_sizes_break_nothing() {
    let all = [f64::NAN, f64::INFINITY, f64::MAX, f64::MIN, -0.0, 1e-320];
    let rows = [
        vec![],
        vec![f64::NAN; 3],
        vec![5.0],
        all.to_vec(),
        (0..5000).map(|at| f64::from(at % 7) - 3.0).collect(),
    ];
    for form in FORMS {
        for row in &rows {
            for bare in [false, true] {
                let other = Values::new([1.0, -2.0]);
                let mut app = App::new(form, vec![Values::new(row.clone()), other]);
                app.bare = bare;
                let mut rig = rig(app);
                for size in [(600.0, 300.0), (40.0, 20.0), (1.0, 1.0)] {
                    rig.resize(size);
                    rig.frame();
                    let _ = picture(&mut rig);
                    rig.point(Point::new(size.0 / 2.0, size.1 * 0.7));
                    let _ = picture(&mut rig);
                    let _ = value(&mut rig);
                }
            }
        }
    }
}

#[test]
fn a_chart_for_a_row_is_no_stop() {
    let mut app = App::new(Form::Lines, vec![Values::new([1.0, 4.0, 2.0])]);
    app.bare = true;
    let mut rig = rig(app);
    rig.named(Named::Tab);
    assert!(!told(&mut rig).focused);
    assert_eq!(value(&mut rig), "Day 2: 2");
    assert!(rig.texts().is_empty());
}

#[test]
#[ignore = "a measurement"]
fn a_hundred_thousand_values() {
    let wave = |at: u32| (f64::from(at) / 900.0).sin() * 4.0 + f64::from(at % 17) / 9.0;
    for form in FORMS {
        let rows = (0..3)
            .map(|_| Values::new((0..100_000).map(wave)))
            .collect();
        let mut rig = rig(App::new(form, rows));
        rig.resize((1600.0, 600.0));
        for what in ["first", "again", "new value"] {
            if what == "new value" {
                rig.app.rows[0].push(3.0);
            }
            let from = Instant::now();
            rig.frame();
            let laid = from.elapsed();
            PAINTED.set(0);
            let _ = picture(&mut rig);
            let parts = PAINTED.get();
            println!(
                "{form:?} {what}: view {laid:?}, picture {:?}, {parts} parts",
                from.elapsed()
            );
        }
    }
}

#[test]
fn no_word_lies_on_another() {
    fn view(app: &App) -> Element<'_, usize> {
        let series = [Series::new("Rain", &app.rows[0])];
        let chart: Chart<'_, usize> = chart("Weather", app.form, series);
        Window::new(chart.names(|day| format!("Wednesday {day}"))).into()
    }
    for form in FORMS {
        let app = App::new(
            form,
            vec![Values::new([3.0, 7.0, 5.0, 4.0, 1.0, 2.0, 6.0, 8.0])],
        );
        let mut rig = Rig::new(app, view, |_, _| Task::none(), (600.0, 300.0));
        for wide in (110..900).step_by(9) {
            rig.resize((wide as f32, 300.0));
            rig.frame();
            let misfits = rig.misfits(&Theme::Light);
            assert!(misfits.is_empty(), "{form:?} {wide}: {misfits:?}");
        }
    }
}

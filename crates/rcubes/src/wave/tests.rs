use iced_core::keyboard::key::Named;
use iced_core::mouse::Button;
use iced_core::{Event as Input, Length, Point as At, Theme, touch, window};
use iced_runtime::Task;
use iced_widget::{column, container};
use rcubes_test::{Element, Rig};

use super::{Beats, Hold, Mark, Peaks, Span, running, whole};
use crate::focus::Window;
use crate::theme::{Colors, Rgb, Role};

/// 100 seconds, and only the one from 50 to 51 is loud.
fn loud_once() -> Peaks {
    let point = |at: usize| {
        if (10_000..10_200).contains(&at) {
            [255, 200, 120, 60]
        } else {
            [0; 4]
        }
    };
    Peaks::new(200.0, (0..20_000).map(point))
}

struct App {
    peaks: Peaks,
    at: f64,
    view: f64,
    span: Option<Span>,
    marks: bool,
    beats: Option<Beats<'static>>,
    holds: Vec<Hold>,
    marked: Vec<usize>,
    seeks: Vec<f64>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            peaks: loud_once(),
            at: 50.0,
            view: 8.0,
            span: None,
            marks: false,
            beats: None,
            holds: Vec::new(),
            marked: Vec::new(),
            seeks: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Hold(Hold),
    View(f64),
    Mark(usize),
    Seek(f64),
}

type Tested = Rig<App, Message>;

const RED: Rgb = Rgb([200, 30, 30]);

fn view(app: &App) -> Element<'_, Message> {
    let mark = |at, words: &str| Mark {
        at,
        color: RED,
        words: words.into(),
    };
    let marks = if app.marks {
        vec![mark(48.0, "In"), mark(48.1, "Out"), mark(90.0, "Far")]
    } else {
        Vec::new()
    };
    let mut near = running("Near", &app.peaks, app.at)
        .view(app.view)
        .span(app.span)
        .marks(marks.clone())
        .on_mark(Message::Mark)
        .on_hold(Message::Hold)
        .on_view(2.0..=32.0, Message::View);
    if let Some(beats) = app.beats {
        near = near.beats(beats);
    }
    let all = whole("All", &app.peaks, app.at)
        .words("50 of 100")
        .marks(marks)
        .on_seek(Message::Seek);
    Window::new(container(column![near, all].width(400).spacing(8))).into()
}

fn rig(app: App) -> Tested {
    let update = |app: &mut App, message| {
        match message {
            Message::Hold(hold) => app.holds.push(hold),
            Message::View(view) => app.view = view,
            Message::Mark(mark) => app.marked.push(mark),
            Message::Seek(at) => app.seeks.push(at),
        }
        Task::none()
    };
    Rig::new(app, view, update, (400.0, 140.0))
}

fn line(rig: &mut Tested, y: usize) -> Vec<Rgb> {
    let (size, dots) = rig.picture(&Theme::Dark, 1.0);
    let at = |x: usize| (y * size.width as usize + x) * 4;
    (0..400)
        .map(|x| Rgb([dots[at(x)], dots[at(x) + 1], dots[at(x) + 2]]))
        .collect()
}

fn ground() -> Rgb {
    Colors::of(&Theme::Dark).get(Role::Surface)
}

#[test]
fn the_sound_runs_below_a_place_that_stays() {
    // 50 points are a second, and the moment is at 200.
    for (at, from) in [(50.0, 200), (49.0, 250), (52.5, 75)] {
        let mut rig = rig(App {
            at,
            ..App::default()
        });
        let line = line(&mut rig, 80);
        let loud = |x: usize| line[x] != ground();
        assert!(!loud(from - 6) && loud(from + 6), "{at}");
        assert!(loud(from + 44) && !loud(from + 56), "{at}");
        assert_eq!(line[200], Colors::of(&Theme::Dark).get(Role::Text));
    }
}

#[test]
fn a_moved_picture_is_the_same_as_a_new_one() {
    let mut moved = rig(App {
        at: 47.0,
        ..App::default()
    });
    moved.picture(&Theme::Dark, 1.0);
    for step in 0..40 {
        moved.app.at = 47.0 + f64::from(step) * 0.14;
        moved.frame();
        let mut new = rig(App {
            at: moved.app.at,
            ..App::default()
        });
        assert!(
            moved.picture(&Theme::Dark, 1.0) == new.picture(&Theme::Dark, 1.0),
            "{step}"
        );
    }
}

#[test]
fn a_sound_that_grows_shows_more() {
    let mut rig = rig(App {
        peaks: Peaks::new(200.0, vec![[0; 4]; 10_000]),
        ..App::default()
    });
    assert_eq!(line(&mut rig, 80)[230], ground());
    rig.app.peaks.push(vec![[255; 4]; 400]);
    rig.frame();
    assert_ne!(line(&mut rig, 80)[230], ground());
}

#[test]
fn a_hand_holds_it_like_a_record() {
    let mut rig = rig(App::default());
    rig.hold(At::new(300.0, 50.0), Button::Left);
    rig.point(At::new(250.0, 90.0));
    rig.point(At::new(275.0, 400.0));
    rig.let_go(Button::Left);
    rig.point(At::new(100.0, 50.0));
    let wanted = [Hold::Start, Hold::By(1.0), Hold::By(-0.5), Hold::End];
    assert_eq!(rig.app.holds, wanted);
    rig.app.holds.clear();
    rig.hold(At::new(300.0, 50.0), Button::Left);
    rig.send(Input::Window(window::Event::Unfocused));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.holds, [Hold::Start, Hold::End]);
}

#[test]
fn a_finger_holds_it_too() {
    let mut rig = rig(App::default());
    let id = touch::Finger(4);
    let start = At::new(300.0, 50.0);
    rig.point(start);
    for event in [
        touch::Event::FingerPressed {
            id,
            position: start,
        },
        touch::Event::FingerMoved {
            id: touch::Finger(5),
            position: At::ORIGIN,
        },
        touch::Event::FingerMoved {
            id,
            position: At::new(350.0, 50.0),
        },
        touch::Event::FingerLifted {
            id,
            position: At::new(350.0, 50.0),
        },
    ] {
        rig.send(Input::Touch(event));
    }
    assert_eq!(rig.app.holds, [Hold::Start, Hold::By(-1.0), Hold::End]);
}

#[test]
fn the_wheel_asks_for_more_or_less_within_the_ends() {
    let mut rig = rig(App::default());
    let over = At::new(100.0, 50.0);
    rig.wheel(over, 4.0);
    assert_eq!(rig.app.view, 4.0);
    rig.wheel(over, 40.0);
    assert_eq!(rig.app.view, 2.0);
    rig.wheel(over, -90.0);
    assert_eq!(rig.app.view, 32.0);
}

#[test]
fn a_click_on_a_flag_says_which_and_holds_nothing() {
    let mut rig = rig(App {
        marks: true,
        ..App::default()
    });
    let texts: Vec<_> = rig.texts().into_iter().map(|(text, _)| text).collect();
    assert_eq!(texts, ["In", "Out"], "the far one is not in view");
    rig.click(At::new(102.0, 6.0));
    // The second one stands over the first.
    rig.click(At::new(110.0, 6.0));
    assert_eq!(rig.app.marked, [0, 1]);
    assert!(rig.app.holds.is_empty());
    rig.click(At::new(110.0, 60.0));
    assert_eq!(rig.app.holds.len(), 2);
}

#[test]
fn a_whole_one_goes_to_a_place() {
    let mut rig = rig(App::default());
    // Four points are a second.
    rig.hold(At::new(40.0, 120.0), Button::Left);
    rig.point(At::new(80.0, 10.0));
    rig.point(At::new(-50.0, 10.0));
    rig.let_go(Button::Left);
    assert_eq!(rig.app.seeks, [10.0, 20.0, 0.0]);
    rig.app.seeks.clear();
    rig.named(Named::Tab);
    for key in [
        Named::ArrowRight,
        Named::ArrowLeft,
        Named::PageUp,
        Named::PageDown,
        Named::Home,
        Named::End,
    ] {
        rig.named(key);
    }
    assert_eq!(rig.app.seeks, [51.0, 49.0, 60.0, 40.0, 0.0, 100.0]);
}

#[test]
fn beats_too_close_to_each_other_give_way() {
    let count = |rig: &mut Tested| {
        let line = line(rig, 40);
        let lines = line.windows(2);
        lines
            .filter(|two| two[0] == ground() && two[1] != ground())
            .count()
    };
    // Far from the loud second: only the place and the lines of the bars are there.
    let even = Beats::Even {
        first: 0.0,
        long: 0.5,
        bar: 4,
    };
    for (view, bars) in [(8.0, 4), (32.0, 16)] {
        let mut rig = rig(App {
            at: 20.9,
            view,
            beats: Some(even),
            ..App::default()
        });
        assert_eq!(count(&mut rig), 1 + bars, "{view}");
    }
    let mut dense = rig(App {
        at: 20.9,
        beats: Some(Beats::Even {
            first: 0.0,
            long: 1e-9,
            bar: 4,
        }),
        ..App::default()
    });
    assert!(count(&mut dense) <= 1 + 400 / 8);
    const EACH: &[(f64, bool)] = &[(1.0, true), (19.0, true), (20.0, false), (22.0, true)];
    let mut own = rig(App {
        at: 20.9,
        beats: Some(Beats::Each(EACH)),
        ..App::default()
    });
    assert_eq!(count(&mut own), 1 + 2);
}

#[test]
fn a_span_that_is_off_shows_only_its_ends() {
    let selection = Colors::of(&Theme::Dark).get(Role::Selection);
    for on in [true, false] {
        let mut rig = rig(App {
            at: 20.0,
            span: Some(Span {
                from: 21.0,
                to: 22.0,
                on,
            }),
            ..App::default()
        });
        let line = line(&mut rig, 40);
        let accent = Colors::of(&Theme::Dark).accent_text();
        assert_eq!([line[250], line[299]], [accent; 2]);
        assert_eq!(line[275], if on { selection } else { ground() });
    }
}

#[test]
fn it_can_have_one_colour_of_its_own() {
    fn view(peaks: &Peaks) -> Element<'_, ()> {
        let red = Rgb([240, 150, 150]);
        running("Near", peaks, 50.0).plain().tint(red).into()
    }
    let mut rig = Rig::new(loud_once(), view, |_, ()| Task::none(), (400.0, 96.0));
    let (size, dots) = rig.picture(&Theme::Dark, 1.0);
    let at = (20 * size.width as usize + 230) * 4;
    assert_eq!(dots[at..at + 3], [240, 150, 150]);
}

#[test]
fn at_rest_nothing_is_painted() {
    let mut rig = rig(App {
        marks: true,
        ..App::default()
    });
    assert_eq!(rig.restless(), None);
}

#[test]
fn an_empty_sound_does_no_harm() {
    let mut rig = rig(App {
        peaks: Peaks::new(200.0, []),
        at: f64::NAN,
        ..App::default()
    });
    rig.picture(&Theme::Dark, 1.0);
    rig.click(At::new(200.0, 120.0));
    assert_eq!(rig.app.seeks, [0.0]);
}

/// Two decks as in a program: two running ones and two whole ones, then four running ones.
#[test]
#[ignore = "it measures"]
fn many_run_at_once() {
    use std::time::Instant;
    fn view(at: &f64) -> Element<'_, ()> {
        thread_local! {
            static SONG: &'static Peaks = Box::leak(Box::new(Peaks::new(
                200.0,
                (0..144_000_usize).map(|at| {
                    let wave = |by: usize| ((at * by) % 200 + 40) as u8;
                    [255, wave(7), wave(13), wave(29)]
                }),
            )));
        }
        let song = SONG.with(|song| *song);
        let beats = Beats::Even {
            first: 0.1,
            long: 0.5,
            bar: 4,
        };
        let near = || running("Near", song, *at).beats(beats).height(110.0);
        let all = || whole("All", song, *at);
        column![near(), near(), all(), all(), near(), near()].into()
    }
    let started = Instant::now();
    let update = |_: &mut f64, ()| Task::none();
    let mut rig: Rig<f64, ()> = Rig::new(100.0, view, update, (1200.0, 520.0));
    rig.picture(&Theme::Dark, 1.0);
    println!("the first picture: {:?}", started.elapsed());
    for (what, step) in [("moving", 1.0 / 60.0), ("standing", 0.0)] {
        let (mut most, start) = (0.0_f64, Instant::now());
        for _ in 0..300 {
            let one = Instant::now();
            rig.app += step;
            rig.frame();
            most = most.max(one.elapsed().as_secs_f64() * 1000.0);
        }
        println!(
            "{what}, view and layout: {:?}, longest {most:.2} ms",
            start.elapsed() / 300
        );
    }
    let empty = |_: &()| -> Element<'_, ()> { column![].into() };
    let mut nothing: Rig<(), ()> = Rig::new((), empty, |(), ()| Task::none(), (1200.0, 520.0));
    let start = Instant::now();
    for _ in 0..60 {
        nothing.picture(&Theme::Dark, 1.0);
    }
    println!("an empty picture: {:?}", start.elapsed() / 60);
    let start = Instant::now();
    for _ in 0..60 {
        rig.app += 1.0 / 60.0;
        rig.frame();
        rig.picture(&Theme::Dark, 1.0);
    }
    println!(
        "with a picture by the processor: {:?}",
        start.elapsed() / 60
    );
}

type Look = fn(super::Wave<'static, ()>) -> super::Wave<'static, ()>;

/// The colours along a column at the second 2 of a sound that is always the same.
fn heights(look: Look) -> Vec<Rgb> {
    fn view((peaks, look): &(&'static Peaks, Look)) -> Element<'static, ()> {
        container(look(running("Near", peaks, 4.0))).into()
    }
    let peaks = Peaks::new(100.0, (0..800).map(|_| [128, 128, 60, 30]));
    let app = (&*Box::leak(Box::new(peaks)), look);
    let mut rig = Rig::new(app, view, |_, ()| Task::none(), (400.0, 200.0));
    let (size, dots) = rig.picture(&Theme::Dark, 1.0);
    let at = |y: usize| (y * size.width as usize + 100) * 4;
    (0..200)
        .map(|y| Rgb([dots[at(y)], dots[at(y) + 1], dots[at(y) + 2]]))
        .collect()
}

#[test]
fn it_is_as_high_as_the_program_says() {
    let sound = |column: &[Rgb]| column.iter().filter(|dot| **dot != ground()).count();
    let usual = heights(|wave| wave.height(200.0));
    let filled = heights(|wave| wave.height(Length::Fill));
    assert_eq!(usual, filled);
    assert!((98..=102).contains(&sound(&usual)), "{}", sound(&usual));
    // Half as loud is a quarter as high.
    let curved = heights(|wave| wave.height(200.0).curve(|loud| loud * loud));
    assert!((48..=52).contains(&sound(&curved)), "{}", sound(&curved));
}

#[test]
fn each_band_can_have_its_colour() {
    const BANDS: [Rgb; 3] = [
        Rgb([250, 130, 130]),
        Rgb([60, 200, 90]),
        Rgb([240, 240, 120]),
    ];
    let column = heights(|wave| wave.height(200.0).bands(BANDS));
    for band in BANDS {
        assert!(column.contains(&band), "{band:?}");
    }
}

#[test]
fn a_pin_and_the_flags_stand_at_the_lower_edge() {
    let mut plain = heights(|wave| wave.height(200.0));
    let pinned = heights(|wave| wave.height(200.0).pin(Some((2.0, RED))));
    assert_eq!(plain[..190], pinned[..190]);
    assert_ne!(plain[199], pinned[199]);
    fn mark() -> Mark {
        Mark {
            at: 1.9,
            color: RED,
            words: "1".into(),
        }
    }
    let above = heights(|wave| wave.height(200.0).marks([mark()]));
    let below = heights(|wave| wave.height(200.0).marks([mark()]).flags_below());
    plain.truncate(5);
    assert_ne!(above[..5], plain[..]);
    assert_eq!(below[..5], plain[..]);
    assert_ne!(below[195], ground());
}

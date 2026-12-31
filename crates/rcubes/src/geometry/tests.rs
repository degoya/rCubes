//! Without a window: a system made up here answers what the keeper asks.

use std::time::Instant;

use iced_core::event::Status;
use iced_runtime::futures::futures::StreamExt;
use iced_runtime::futures::futures::executor::block_on;
use iced_runtime::{Action as Asked, window as system};

use super::*;

const SCREEN: Size = Size::new(1920.0, 1080.0);
const SIZE: Size = Size::new(1400.0, 900.0);
const KEPT: Geometry = Geometry {
    size: SIZE,
    at: Some(Point::new(300.0, 60.0)),
    maximized: false,
};

/// A window, and what was done to it.
#[derive(Clone, Copy)]
struct Fake {
    size: Size,
    at: Option<Point>,
    maximized: bool,
    minimized: Option<bool>,
    mode: window::Mode,
    screen: Option<Size>,
}

const WINDOW: Fake = Fake {
    size: SIZE,
    at: Some(Point::new(300.0, 60.0)),
    maximized: false,
    minimized: Some(false),
    mode: window::Mode::Windowed,
    screen: Some(SCREEN),
};

impl Fake {
    /// Runs a task as iced would, and gives back what comes of it.
    fn run(&mut self, task: Task<Event>) -> Vec<Event> {
        let mut all = Vec::new();
        let Some(mut steps) = task::into_stream(task) else {
            return all;
        };
        while let Some(step) = block_on(steps.next()) {
            match step {
                Asked::Output(event) => all.push(event),
                Asked::Window(system::Action::GetMode(_, to)) => _ = to.send(self.mode),
                Asked::Window(system::Action::GetMinimized(_, to)) => _ = to.send(self.minimized),
                Asked::Window(system::Action::GetMaximized(_, to)) => _ = to.send(self.maximized),
                Asked::Window(system::Action::GetPosition(_, to)) => _ = to.send(self.at),
                Asked::Window(system::Action::GetSize(_, to)) => _ = to.send(self.size),
                Asked::Window(system::Action::GetMonitorSize(_, to)) => _ = to.send(self.screen),
                Asked::Window(system::Action::Resize(_, size)) => self.size = size,
                Asked::Window(system::Action::Move(_, at)) => self.at = Some(at),
                other => panic!("{other:?}"),
            }
        }
        all
    }

    /// What the keeper saves when it hears this, with all that follows.
    fn tell(&mut self, keeper: &mut Keeper, event: Event) -> Vec<Geometry> {
        let (mut events, mut saved) = (vec![event], Vec::new());
        while let Some(event) = events.pop() {
            match keeper.update(event) {
                Action::None => {}
                Action::Run(task) => events.extend(self.run(task)),
                Action::Save(geometry) => saved.push(geometry),
            }
        }
        saved
    }

    /// What is saved after the window has moved and rests now.
    fn rests(&mut self, keeper: &mut Keeper, window: window::Id) -> Vec<Geometry> {
        let what = What::Rested(keeper.stirs);
        self.tell(keeper, Event { window, what })
    }
}

fn hear(window: window::Id, event: window::Event) -> Option<Event> {
    heard(Input::Window(event), Status::Ignored, window)
}

fn moved(window: window::Id) -> Event {
    hear(window, window::Event::Moved(Point::ORIGIN)).expect("a keeper hears that")
}

#[test]
fn as_text_and_back() {
    let full = Geometry {
        maximized: true,
        ..KEPT
    };
    let left = Geometry {
        at: Some(Point::new(-8.0, 0.0)),
        ..KEPT
    };
    for (geometry, text) in [
        (Geometry::new(SIZE), "1400 900"),
        (KEPT, "1400 900 300 60"),
        (full, "1400 900 300 60 maximized"),
        (left, "1400 900 -8 0"),
    ] {
        assert_eq!(geometry.to_string(), text);
        assert_eq!(text.parse(), Ok(geometry));
    }
}

#[test]
fn a_text_that_says_nothing_is_no_geometry() {
    for wrong in [
        "",
        "1400",
        "1400 900 300",
        "1400 900 300 60 5",
        "0 900",
        "1400 -900",
        "NaN 900",
        "1400 99999",
        "99999999999999 900",
        "maximized",
        "1400 900 full",
        "{\"width\": 1400}",
    ] {
        assert_eq!(wrong.parse::<Geometry>(), Err(()), "{wrong}");
    }
    // A minimized window on Windows. The size is still good.
    assert_eq!("1400 900 -32000 -32000".parse(), Ok(Geometry::new(SIZE)));
}

#[test]
fn it_opens_as_it_was() {
    let settings = Geometry {
        maximized: true,
        ..KEPT
    }
    .settings();
    assert_eq!((settings.size, settings.maximized), (SIZE, true));
    let window::Position::SpecificWith(asks) = settings.position else {
        panic!("{:?}", settings.position);
    };
    assert_eq!(asks(SIZE, SCREEN), Point::new(300.0, 60.0));

    let first = Geometry::new(SIZE).settings();
    assert!(matches!(first.position, window::Position::Centered));
    assert!(!first.maximized);
}

#[test]
fn two_windows_that_open_together_keep_their_places() {
    let [one, two] = [("700 500 10 20", 700.0), ("701 500 30 40", 701.0)].map(|(text, width)| {
        let settings = text.parse::<Geometry>().expect("a geometry").settings();
        let window::Position::SpecificWith(asks) = settings.position else {
            panic!("{:?}", settings.position);
        };
        (asks, Size::new(width, 500.0))
    });
    assert_eq!(two.0(two.1, SCREEN), Point::new(30.0, 40.0));
    assert_eq!(one.0(one.1, SCREEN), Point::new(10.0, 20.0));
    // Said only once: another one of this size goes to the middle.
    assert_eq!(one.0(one.1, SCREEN), Point::new(610.0, 274.0));
}

#[test]
fn values_that_cannot_be_open_a_usual_window() {
    let usual = window::Settings::default().size;
    for (width, height) in [(f32::NAN, 900.0), (1400.0, f32::INFINITY), (0.0, 0.0)] {
        let at = Some(Point::new(f32::NAN, 0.0));
        let settings = Geometry {
            at,
            ..Geometry::new(Size::new(width, height))
        }
        .settings();
        assert_eq!(settings.size, usual);
        assert!(matches!(settings.position, window::Position::Centered));
    }
    let smallest = Size::new(640.0, 400.0);
    for (width, wanted) in [(10.0, 640.0), (f32::NAN, 640.0), (900.0, 900.0)] {
        let geometry = Geometry::new(Size::new(width, 500.0)).at_least(smallest);
        assert_eq!(geometry.size, Size::new(wanted, 500.0));
    }
}

#[test]
fn it_goes_where_its_title_can_be_taken_hold_of() {
    for (x, y) in [(300.0, 60.0), (-8.0, 0.0), (1500.0, 700.0), (-1200.0, 40.0)] {
        let at = Point::new(x, y);
        assert_eq!(placed(Some(at), SIZE, SCREEN), at);
    }
    let middle = placed(None, SIZE, SCREEN);
    assert_eq!(middle, Point::new(260.0, 74.0));
    for (x, y) in [
        (2500.0, 60.0),
        (1860.0, 60.0),
        (-1360.0, 60.0),
        (300.0, -40.0),
        (300.0, 1070.0),
        // A bar of the system may cover this much.
        (300.0, 1000.0),
    ] {
        assert_eq!(placed(Some(Point::new(x, y)), SIZE, SCREEN), middle);
    }
    let large = Size::new(2400.0, 1300.0);
    assert_eq!(placed(KEPT.at, large, SCREEN), Point::ORIGIN);
}

#[test]
fn it_hears_of_places_and_sizes_only() {
    let id = window::Id::unique();
    assert!(hear(id, window::Event::Resized(SIZE)).is_some());
    assert_eq!(moved(id).window(), id);
    let (position, size) = (None, SIZE);
    assert!(hear(id, window::Event::Opened { position, size }).is_some());
    for other in [window::Event::Focused, window::Event::CloseRequested] {
        assert_eq!(hear(id, other), None);
    }
}

#[test]
fn many_steps_are_told_once_and_only_when_it_rests() {
    let id = window::Id::unique();
    let mut keeper = Keeper::new(Geometry::new(SIZE));
    let mut window = WINDOW;
    let Action::Run(wait) = keeper.update(moved(id)) else {
        panic!("it waits for the rest");
    };
    for _ in 0..50 {
        assert!(matches!(keeper.update(moved(id)), Action::None));
    }
    let start = Instant::now();
    let [rested] = window.run(wait).try_into().expect("one event");
    assert!(start.elapsed() >= REST);
    // It has moved on meanwhile, so it waits again.
    let Action::Run(wait) = keeper.update(rested) else {
        panic!("not yet");
    };
    let [rested] = window.run(wait).try_into().expect("one event");
    assert!(matches!(rested.what, What::Rested(_)), "it only waited");
    assert_eq!(window.tell(&mut keeper, rested), [KEPT]);
    assert_eq!(keeper.geometry(), KEPT);
    // The next step begins anew, and what is the same is not told.
    assert!(matches!(keeper.update(moved(id)), Action::Run(_)));
    assert_eq!(window.rests(&mut keeper, id), []);
}

#[test]
fn a_maximized_one_keeps_what_it_goes_back_to() {
    let id = window::Id::unique();
    let mut keeper = Keeper::new(KEPT);
    let mut window = Fake {
        size: SCREEN,
        at: Some(Point::new(-8.0, -8.0)),
        maximized: true,
        ..WINDOW
    };
    let full = Geometry {
        maximized: true,
        ..KEPT
    };
    assert_eq!(window.rests(&mut keeper, id), [full]);
    let mut window = WINDOW;
    assert_eq!(window.rests(&mut keeper, id), [KEPT]);
}

#[test]
fn a_minimized_one_and_a_full_screen_are_not_kept() {
    let id = window::Id::unique();
    let mut keeper = Keeper::new(KEPT);
    let away = Some(Point::new(-32_000.0, -32_000.0));
    for mut window in [
        Fake {
            at: away,
            size: Size::new(160.0, 28.0),
            minimized: Some(true),
            ..WINDOW
        },
        Fake {
            size: SCREEN,
            mode: window::Mode::Fullscreen,
            ..WINDOW
        },
        Fake {
            size: Size::ZERO,
            ..WINDOW
        },
        // A system that does not say that it is minimized.
        Fake {
            at: away,
            minimized: None,
            ..WINDOW
        },
    ] {
        assert_eq!(window.rests(&mut keeper, id), []);
        assert_eq!(keeper.geometry(), KEPT);
    }
}

#[test]
fn without_a_place_the_size_alone_is_kept() {
    let id = window::Id::unique();
    let mut wayland = Fake {
        size: Size::new(1000.4, 700.0),
        at: None,
        minimized: None,
        ..WINDOW
    };
    let mut keeper = Keeper::new(Geometry::new(SIZE));
    let saved = wayland.rests(&mut keeper, id);
    assert_eq!(saved, [Geometry::new(Size::new(1000.0, 700.0))]);
    // One from another session stays.
    let mut keeper = Keeper::new(KEPT);
    let saved = wayland.rests(&mut keeper, id);
    assert_eq!(saved.first().map(|saved| saved.at), Some(KEPT.at));
}

#[test]
fn one_that_is_larger_than_the_screen_is_made_to_fit() {
    let id = window::Id::unique();
    let opened = |size| {
        hear(
            id,
            window::Event::Opened {
                position: None,
                size,
            },
        )
        .expect("heard")
    };
    let large = Size::new(2400.0, 900.0);
    let cut = |maximized, screen| {
        let mut keeper = Keeper::new(Geometry { maximized, ..KEPT });
        let mut window = Fake {
            size: large,
            screen,
            ..WINDOW
        };
        assert_eq!(window.tell(&mut keeper, opened(large)), []);
        window.size
    };
    assert_eq!(cut(false, Some(SCREEN)), Size::new(1920.0, 900.0));
    assert_eq!(cut(false, None), large, "the system names no screen");
    assert_eq!(
        cut(true, Some(SCREEN)),
        large,
        "or it would fill it no more"
    );
}

/// iced counts from the corner of the main screen, and what is saved counts from that of all screens.
#[test]
fn it_comes_back_to_its_place_on_a_screen_that_does_not_begin_at_zero() {
    for (width, saved, corner, wanted) in [
        // The middle first, because this is beyond the width of a screen.
        (811.0, (2020.0, 100.0), (1920.0, 0.0), (2020.0, 100.0)),
        // iced has moved it by the corner.
        (812.0, (300.0, 1300.0), (0.0, 1080.0), (300.0, 1300.0)),
        (813.0, (1950.0, 60.0), (1900.0, 0.0), (1950.0, 60.0)),
        (814.0, (-1500.0, 60.0), (-1920.0, 0.0), (-1500.0, 60.0)),
        (815.0, (300.0, 60.0), (0.0, 0.0), (300.0, 60.0)),
        // A bar of the system or the frame moves it a little. That is no other screen.
        (816.0, (300.0, 0.0), (0.0, 32.0), (300.0, 32.0)),
        // The other screen may be gone, so it stays on the main one.
        (817.0, (300.0, 60.0), (1920.0, 0.0), (2220.0, 60.0)),
        (818.0, (5000.0, 60.0), (1920.0, 0.0), (2471.0, 274.0)),
    ] {
        let size = Size::new(width, 500.0);
        let geometry = Geometry {
            at: Some(Point::new(saved.0, saved.1)),
            ..Geometry::new(size)
        };
        let window::Position::SpecificWith(asks) = geometry.settings().position else {
            panic!("it has a place");
        };
        let at = asks(size, SCREEN) + iced_core::Vector::new(corner.0, corner.1);
        let mut window = Fake {
            size,
            at: Some(at),
            ..WINDOW
        };
        let opened = window::Event::Opened {
            position: Some(at),
            size,
        };
        let opened = hear(window::Id::unique(), opened).expect("heard");
        window.tell(&mut Keeper::new(geometry), opened);
        let at = window.at.expect("a place");
        assert!((at.x - wanted.0).abs() < 1.0, "{saved:?} {at:?}");
        assert!((at.y - wanted.1).abs() < 1.0, "{saved:?} {at:?}");
    }
}

#[test]
fn a_tiny_one_is_large_enough_to_be_found() {
    let settings = "1 1".parse::<Geometry>().expect("a geometry").settings();
    assert!(settings.size.width >= HOLD && settings.size.height >= TITLE);
}

#[test]
fn other_windows_change_nothing() {
    let [main, dialog] = [window::Id::unique(), window::Id::unique()];
    let mut window = Fake {
        size: Size::new(500.0, 300.0),
        ..WINDOW
    };
    let mut first = Keeper::new(KEPT);
    assert!(matches!(first.update(moved(main)), Action::Run(_)));
    let mut named = Keeper::new(KEPT).window(main);
    for keeper in [&mut first, &mut named] {
        assert_eq!(window.rests(keeper, dialog), []);
        assert_eq!(window.rests(keeper, main).len(), 1);
    }
}

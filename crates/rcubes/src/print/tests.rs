use std::cell::Cell;
use std::rc::Rc;

use iced_core::keyboard::{self, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::{Event as Input, Font, Point, Size, Theme};
use iced_runtime::Task;
use iced_widget::canvas::Text;
use iced_widget::row;
use rcubes_test::{Element, Rig};

use super::{
    Changed, Event, Form, Margins, Pages, Paper, Preview, Sent, Setup, Words, Zoom, lines, preview,
    settings,
};
use crate::access;
use crate::board::{self, Plan};
use crate::focus::Window;
use crate::input::Separators;

type Renderer = iced_widget::Renderer;

struct App {
    seen: Preview,
    /// How often a page was painted.
    painted: Rc<Cell<usize>>,
    form: Option<Form>,
    prints: usize,
}

#[derive(Debug, Clone)]
enum Message {
    Seen(Event),
    Form(Changed),
    Print,
}

const WORDS: Words<'static> = Words {
    paper: "Paper",
    orientation: "Orientation",
    orientations: ["Portrait", "Landscape"],
    margins: ["Top (mm)", "Right (mm)", "Bottom (mm)", "Left (mm)"],
    pages: ["From page", "To page"],
    copies: "Copies",
    print: "Print",
    no_number: "This is no number.",
    beyond: "This is not possible here.",
};

fn at(x: f32, y: f32) -> Point {
    Point::new(x, y)
}

fn view(app: &App) -> Element<'_, Message> {
    let painted = app.painted.clone();
    let pages = preview("Letter", &app.seen, Message::Seen)
        .shows_margins(true)
        .paint(move |sheet, frame| {
            painted.set(painted.get() + 1);
            frame.fill_text(Text {
                content: format!("Page {}", sheet.page),
                position: sheet.content.position(),
                size: 12.0.into(),
                font: Font::DEFAULT,
                ..Text::default()
            });
        });
    let form = app.form.as_ref();
    let form =
        form.map(|form| settings(form, app.seen.count(), WORDS, Message::Form, Message::Print));
    let form = form.map(|form| iced_widget::container(form).width(280));
    Window::new(row![pages].push(form)).into()
}

type Tested = Rig<App, Message>;

fn rig(count: usize) -> Tested {
    let app = App {
        seen: Preview::new(Setup::new(Paper::A4), count),
        painted: Rc::default(),
        form: None,
        prints: 0,
    };
    let update = |app: &mut App, message| {
        match message {
            Message::Seen(event) => app.seen.update(event),
            Message::Form(changed) => {
                if let Some(form) = &mut app.form {
                    form.update(changed);
                    if let Some(setup) = form.setup(app.seen.count()) {
                        app.seen.change(setup, app.seen.count());
                    }
                }
            }
            Message::Print => app.prints += 1,
        }
        Task::none()
    };
    let mut rig = Rig::new(app, view, update, (800.0, 600.0));
    rig.frame();
    rig.frame();
    rig
}

fn cells(rig: &mut Tested) -> Vec<String> {
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let cells = nodes
        .into_iter()
        .filter(|node| node.info.role == access::Role::GridCell);
    cells.map(|node| node.info.label).collect()
}

fn picture(rig: &mut Tested) -> Vec<u8> {
    rig.picture(&Theme::Light, 1.0).1
}

fn percent(rig: &Tested) -> f32 {
    rig.app.seen.percent().expect("known by now").round()
}

#[test]
fn paper_has_its_size_in_points() {
    let near = |one: Size, two: (f32, f32)| {
        assert!((one.width - two.0).abs() < 0.1, "{one:?} {two:?}");
        assert!((one.height - two.1).abs() < 0.1, "{one:?} {two:?}");
    };
    let mut setup = Setup::new(Paper::A4);
    near(setup.page(), (595.28, 841.89));
    near(Setup::new(Paper::LETTER).page(), (612.0, 792.0));
    setup.landscape = true;
    near(setup.page(), (841.89, 595.28));
    setup.margins = Margins {
        top: 10.0,
        right: 20.0,
        bottom: 30.0,
        left: 25.4,
    };
    let content = setup.content();
    assert!((content.x - 72.0).abs() < 0.01 && (content.y - 28.35).abs() < 0.01);
    near(content.size(), (841.89 - 72.0 - 56.69, 595.28 - 113.39));
    for odd in [f32::NAN, f32::INFINITY, -5.0, 1e9] {
        setup.margins = Margins::all(odd);
        let content = setup.content();
        assert!(
            content.width >= 1.0
                && content.is_within(&iced_core::Rectangle::with_size(setup.page()))
        );
        setup.paper = Paper::new("Odd", odd, odd);
        assert!(setup.page().width >= 36.0 && setup.page().width < 20_000.0);
    }
}

#[test]
fn a_page_is_seen_as_a_whole_and_turned_with_the_keys() {
    let mut rig = rig(5);
    // 600 less the room at both ends, for 1122.5 points of A4.
    assert_eq!(percent(&rig), 47.0);
    assert_eq!(cells(&mut rig), ["Page 1 of 5"]);
    rig.named(Named::Tab);
    let first = picture(&mut rig);
    rig.named(Named::PageDown);
    assert_ne!(picture(&mut rig), first);
    assert_eq!((rig.app.seen.page(), percent(&rig)), (2, 47.0));
    // Nothing to move, so an arrow turns the page, too.
    rig.named(Named::ArrowRight);
    assert_eq!(rig.app.seen.page(), 3);
    rig.named(Named::End);
    rig.named(Named::PageDown);
    assert_eq!(rig.app.seen.page(), 5);
    assert_eq!(cells(&mut rig), ["Page 5 of 5"]);
    rig.named(Named::Home);
    rig.named(Named::PageUp);
    assert_eq!(rig.app.seen.page(), 1);
    // It grows with the window.
    rig.resize((1200.0, 1200.0));
    rig.frame();
    assert_eq!(percent(&rig), 100.0);
    assert_eq!(rig.app.seen.zoom(), Zoom::Whole);
    assert_eq!(rig.restless(), None);
}

#[test]
fn an_arrow_moves_a_large_page_to_its_end_first() {
    let mut rig = rig(3);
    rig.named(Named::Tab);
    rig.write("2");
    rig.frame();
    // 800 less the room, for 793.7 points.
    assert_eq!((rig.app.seen.zoom(), percent(&rig)), (Zoom::Wide, 92.0));
    let mut presses = 0;
    while rig.app.seen.page() == 1 && presses < 50 {
        rig.named(Named::ArrowDown);
        presses += 1;
    }
    assert!((5..12).contains(&presses), "{presses}");
    assert_eq!(rig.app.seen.zoom(), Zoom::Wide, "it only moved");
    rig.write("+");
    assert!(matches!(rig.app.seen.zoom(), Zoom::At(zoom) if zoom > 1.1));
    rig.write("1");
    rig.frame();
    assert_eq!((rig.app.seen.zoom(), percent(&rig)), (Zoom::Whole, 47.0));
}

#[test]
fn two_pages_and_all_of_them() {
    let mut rig = rig(5);
    rig.app.seen.lay(Pages::Two);
    rig.frame();
    assert_eq!(cells(&mut rig), ["Page 1 of 5", "Page 2 of 5"]);
    assert_eq!((rig.app.seen.back(), rig.app.seen.next()), (None, Some(3)));
    rig.app.seen.go(4);
    assert_eq!(
        (rig.app.seen.back(), rig.app.seen.next()),
        (Some(1), Some(5))
    );
    rig.app.seen.go(5);
    rig.frame();
    assert_eq!(cells(&mut rig), ["Page 5 of 5"]);
    assert_eq!((rig.app.seen.back(), rig.app.seen.next()), (Some(3), None));
    rig.app.seen.lay(Pages::All);
    rig.app.seen.set_zoom(Zoom::At(1.0));
    rig.app.seen.go(1);
    rig.frame();
    // The others are out of sight, and the keys lead there.
    assert_eq!(cells(&mut rig), ["Page 1 of 5"]);
    // The page goes along with the wheel.
    for _ in 0..12 {
        rig.wheel(at(400.0, 300.0), -2.0);
    }
    let page = rig.app.seen.page();
    assert!((2..=3).contains(&page), "{page}");
}

#[test]
fn the_wheel_turns_a_page_that_is_seen_as_a_whole() {
    let mut rig = rig(3);
    rig.wheel(at(400.0, 300.0), -1.0);
    assert_eq!(rig.app.seen.page(), 2);
    // A smooth one comes in small steps.
    for _ in 0..3 {
        rig.wheel(at(400.0, 300.0), -0.3);
    }
    assert_eq!(rig.app.seen.page(), 2);
    rig.wheel(at(400.0, 300.0), -0.3);
    assert_eq!(rig.app.seen.page(), 3);
    rig.wheel(at(400.0, 300.0), 1.0);
    assert_eq!(rig.app.seen.page(), 2);
    let command = keyboard::Event::ModifiersChanged(Modifiers::COMMAND);
    rig.send(Input::Keyboard(command));
    rig.wheel(at(400.0, 300.0), 2.0);
    assert_eq!((rig.app.seen.page(), percent(&rig)), (2, 73.0));
}

#[test]
fn the_pointer_moves_the_page_but_not_out_of_sight() {
    let mut rig = rig(3);
    rig.app.seen.set_zoom(Zoom::At(2.0));
    rig.app.seen.go(1);
    rig.frame();
    let middle = |rig: &Tested| {
        let size = Size::new(800.0, 600.0);
        let sheets = (rig.app.seen.whole(), true);
        Plan::new(rig.app.seen.view(), size, sheets, (0.1, 5.0)).middle
    };
    let before = middle(&rig);
    let pull = |rig: &mut Tested, to: Point| {
        rig.hold(at(400.0, 300.0), Button::Left);
        rig.point(at(410.0, 310.0));
        rig.point(to);
        rig.let_go(Button::Left);
    };
    pull(&mut rig, at(500.0, 900.0));
    pull(&mut rig, at(300.0, 900.0));
    let there = middle(&rig);
    assert!(
        there.distance(before) < 0.01,
        "at its upper edge already: {there:?}"
    );
    pull(&mut rig, at(400.0, 100.0));
    let there = middle(&rig);
    assert!((there.y - before.y - 100.0).abs() < 0.01, "{there:?}");
}

#[test]
fn only_pages_in_sight_are_painted() {
    let mut rig = rig(1_000);
    rig.app.seen.lay(Pages::All);
    for (zoom, most) in [(1.0, 2), (0.1, 6)] {
        rig.app.seen.set_zoom(Zoom::At(zoom));
        rig.app.seen.go(500);
        rig.frame();
        rig.app.painted.set(0);
        let _ = picture(&mut rig);
        let painted = rig.app.painted.get();
        assert!((1..=most).contains(&painted), "{zoom}: {painted}");
        assert_eq!(rig.app.seen.page(), 500);
    }
}

#[test]
fn lines_end_at_the_same_words_at_each_size() {
    let text = "The pond was quiet in the evening, and nobody had seen the heron for a week. \
                Somebody had left the gate open.\n\nDonaudampfschifffahrtsgesellschaftskapitän";
    let wanted = lines::<Renderer>(text, 200.0, 12.0, Font::DEFAULT);
    assert!(wanted.len() > 5, "{wanted:?}");
    let again: String = wanted.concat();
    let bare = |text: &str| text.replace([' ', '\n'], "");
    assert_eq!(bare(&again), bare(text));
    for scale in [0.3, 0.77, 1.5, 3.0] {
        let there = lines::<Renderer>(text, 200.0 * scale, 12.0 * scale, Font::DEFAULT);
        assert_eq!(there, wanted, "{scale}");
    }
    let set = (
        12.0.into(),
        Font::DEFAULT,
        iced_core::text::Shaping::Advanced,
    );
    for line in &wanted {
        let wide = crate::float::paint::width::<Renderer>(line, set);
        assert!(wide <= 201.0, "{line}: {wide}");
    }
    assert_eq!(
        lines::<Renderer>("ab", 0.0, 12.0, Font::DEFAULT),
        ["a", "b"]
    );
    assert_eq!(
        lines::<Renderer>("", 100.0, 12.0, Font::DEFAULT),
        Vec::<String>::new()
    );
}

#[test]
fn the_settings_say_what_to_print() {
    let mut rig = rig(12);
    let setup = Setup {
        pages: Some(2..=4),
        margins: Margins::all(12.7),
        ..Setup::new(Paper::A4)
    };
    rig.app.form = Some(Form::new(&setup, Separators::ENGLISH));
    let form = |rig: &Tested| rig.app.form.clone().expect("a form");
    assert_eq!(form(&rig).setup(12), Some(setup.clone()));
    rig.frame();
    assert_eq!(rig.misfits(&Theme::Light), Vec::<String>::new());
    let press = |rig: &mut Tested, words: &str| {
        let place = rig.find(words);
        rig.click(place);
        rig.frame();
    };
    press(&mut rig, "Landscape");
    assert!(rig.app.seen.setup().landscape);
    press(&mut rig, "Print");
    assert_eq!(rig.app.prints, 1);
    let mut wrong = form(&rig);
    let change = |form: &mut Form, change| form.update(Changed(change));
    use super::form::Change;
    for (bad, good) in [
        (Change::Page(0, "5".into()), Change::Page(0, String::new())),
        (Change::Page(1, "13".into()), Change::Page(1, String::new())),
        (
            Change::Margin(3, "300".into()),
            Change::Margin(3, "10".into()),
        ),
        (
            Change::Margin(0, "wide".into()),
            Change::Margin(0, "10".into()),
        ),
        (Change::Copies("1.5".into()), Change::Copies("2".into())),
        (Change::Copies("0".into()), Change::Copies("2".into())),
    ] {
        change(&mut wrong, bad.clone());
        assert_eq!(wrong.setup(12), None, "{bad:?}");
        change(&mut wrong, good);
        assert!(wrong.setup(12).is_some());
    }
    let last = wrong.setup(12).expect("all is right");
    assert_eq!((last.pages, last.copies), (None, 2));
    change(&mut wrong, Change::Page(0, "x".into()));
    rig.app.form = Some(wrong);
    rig.frame();
    press(&mut rig, "Print");
    assert_eq!(rig.app.prints, 1, "it is disabled");
}

#[test]
fn a_document_without_pages_breaks_nothing() {
    let mut rig = rig(0);
    rig.named(Named::Tab);
    for key in [Named::PageDown, Named::End, Named::Home, Named::ArrowUp] {
        rig.named(key);
    }
    for pages in [Pages::One, Pages::Two, Pages::All] {
        rig.app.seen.lay(pages);
        rig.frame();
        let _ = picture(&mut rig);
        assert_eq!(cells(&mut rig).len(), 0, "{pages:?}");
        assert_eq!((rig.app.seen.next(), rig.app.seen.back()), (None, None));
    }
    rig.app.form = Some(Form::new(rig.app.seen.setup(), Separators::GERMAN));
    assert_eq!(rig.app.form.as_ref().and_then(|form| form.setup(0)), None);
}

#[test]
#[ignore = "a measurement"]
fn how_long_a_picture_of_a_thousand_pages_takes() {
    let mut rig = rig(1_000);
    rig.resize((1600.0, 900.0));
    for (pages, zoom) in [
        (Pages::One, Zoom::Whole),
        (Pages::Two, Zoom::Whole),
        (Pages::All, Zoom::At(1.0)),
        (Pages::All, Zoom::At(0.1)),
    ] {
        rig.app.seen.lay(pages);
        rig.app.seen.set_zoom(zoom);
        rig.app.seen.go(500);
        rig.frame();
        let _ = picture(&mut rig);
        let start = std::time::Instant::now();
        for _ in 0..20 {
            rig.frame();
        }
        let laid = start.elapsed() / 20;
        let start = std::time::Instant::now();
        for _ in 0..10 {
            let _ = picture(&mut rig);
        }
        println!(
            "{pages:?} {zoom:?}: view {laid:?}, picture {:?}",
            start.elapsed() / 10
        );
    }
}

/// A page whose content is red all over.
fn red(app: &App) -> Element<'_, Message> {
    let pages = preview("Letter", &app.seen, Message::Seen).paint(|sheet, frame| {
        let (at, size) = (sheet.content.position(), sheet.content.size());
        frame.fill_rectangle(at, size, iced_core::Color::from_rgb8(255, 0, 0));
    });
    Window::new(pages).into()
}

#[test]
fn what_is_painted_lies_on_its_page() {
    for (pages, page) in [(Pages::One, 2), (Pages::Two, 2), (Pages::All, 3)] {
        let mut app = App {
            seen: Preview::new(Setup::new(Paper::A4), 5),
            painted: Rc::default(),
            form: None,
            prints: 0,
        };
        app.seen.lay(pages);
        app.seen.go(page);
        let mut rig = Rig::new(
            app,
            red,
            |_: &mut App, _: Message| Task::none(),
            (800.0, 600.0),
        );
        rig.frame();
        let seen = &rig.app.seen;
        let plan = Plan::new(
            seen.view(),
            Size::new(800.0, 600.0),
            (seen.whole(), true),
            (0.1, 5.0),
        );
        let place = plan.place(seen.place(page));
        let content = seen.setup().content();
        let zoom = place.width / seen.setup().page().width;
        let dots = picture(&mut rig);
        let is_red = |x: f32, y: f32| {
            let from = (y as usize * 800 + x as usize) * 4;
            dots[from..from + 3] == [255, 0, 0]
        };
        let (left, top) = (place.x + content.x * zoom, place.y + content.y * zoom);
        let right = left + content.width * zoom;
        let bottom = top + content.height * zoom;
        for (x, y, wanted) in [
            (left + 3.0, top + 3.0, true),
            (right - 3.0, bottom - 3.0, true),
            (left - 3.0, top + 20.0, false),
            (left + 20.0, top - 3.0, false),
            (right + 3.0, bottom - 20.0, false),
            (right - 20.0, bottom + 3.0, false),
        ] {
            assert_eq!(is_red(x, y), wanted, "{pages:?} {x} {y}");
        }
    }
}

#[test]
fn as_wide_as_there_is_room_also_after_scrolling() {
    for pages in [Pages::One, Pages::Two, Pages::All] {
        let mut rig = rig(5);
        rig.app.seen.lay(pages);
        rig.app.seen.set_zoom(Zoom::Wide);
        rig.frame();
        rig.frame();
        let before = percent(&rig);
        let top = |rig: &Tested, size: Size| {
            let sheets = (rig.app.seen.whole(), true);
            Plan::new(rig.app.seen.view(), size, sheets, (0.1, 5.0))
                .seen()
                .y
        };
        rig.wheel(at(400.0, 300.0), -2.0);
        let was = top(&rig, Size::new(800.0, 600.0));
        rig.resize((500.0, 600.0));
        rig.frame();
        rig.frame();
        assert_eq!(rig.app.seen.zoom(), Zoom::Wide);
        let after = percent(&rig);
        let share = (500.0 - 72.0) / (800.0 - 72.0);
        assert!((after - before * share).abs() <= 1.0, "{pages:?} {after}");
        if pages == Pages::All {
            // The edge above the page keeps its size on the screen, the lines stay.
            let is = top(&rig, Size::new(500.0, 600.0));
            let edge = 36.0 * 100.0 * (1.0 / after - 1.0 / before);
            assert!((is + edge - was).abs() < 2.0, "{was} {is} {edge}");
        }
    }
}

#[test]
fn another_document_is_told_its_size_too() {
    let mut rig = rig(3);
    let before = percent(&rig);
    rig.app.seen = Preview::new(Setup::new(Paper::A4), 7);
    rig.frame();
    rig.frame();
    assert_eq!(rig.app.seen.percent().map(f32::round), Some(before));
}

#[test]
fn a_late_choice_stays_within_the_pages() {
    let mut seen = Preview::new(Setup::new(Paper::A4), 100);
    seen.lay(Pages::All);
    seen.change(Setup::new(Paper::A4), 3);
    seen.update(Event(Sent::Board(board::Event::Choose(vec![90]))));
    assert_eq!((seen.page(), seen.next()), (3, None));
}

#[test]
fn a_text_without_a_size_breaks_nothing() {
    for size in [0.0, -3.0, f32::NAN, f32::INFINITY] {
        let _ = lines::<Renderer>("a b", 100.0, size, Font::DEFAULT);
    }
}

#[test]
fn a_page_is_told_with_its_number_among_all() {
    let mut rig = rig(12);
    rig.app.seen.go(5);
    rig.frame();
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let cells = nodes
        .into_iter()
        .filter(|node| node.info.role == access::Role::GridCell);
    let places: Vec<_> = cells.map(|node| node.info.state.position).collect();
    assert_eq!(places, [Some((5, 12))]);
}

#[test]
fn what_writes_a_pdf_comes_only_with_its_feature() {
    let file = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"));
    let file = file.expect("the file of the package").replace("\r\n", "\n");
    let part = |name: &str| {
        let (_, rest) = file.split_once(&format!("[{name}]\n")).expect(name);
        rest.split("\n[").next().unwrap_or_default()
    };
    for package in ["krilla", "open"] {
        let line = part("dependencies")
            .lines()
            .find(|line| line.split([' ', '.']).next() == Some(package));
        assert!(
            line.is_some_and(|line| line.contains("optional = true")),
            "{package}"
        );
        // `krilla?/…` only adds to what is there already.
        let brings = |line: &&str| {
            [
                format!("\"dep:{package}\""),
                format!("\"{package}\""),
                format!("\"{package}/"),
            ]
            .iter()
            .any(|name| line.contains(name))
        };
        let features: Vec<_> = part("features").lines().filter(brings).collect();
        assert!(
            features.len() == 1 && features[0].starts_with("pdf = "),
            "{features:?}"
        );
    }
    let with_pdf = |line: &str| line.contains("\"pdf\"") || line.starts_with("default");
    assert!(!part("features").lines().any(with_pdf));
}

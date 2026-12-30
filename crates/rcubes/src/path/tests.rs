use std::time::{Duration, Instant};

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_core::touch::{self, Finger};
use iced_core::{Border, Color, Event, Font, Length, Point, Rectangle, Theme, Vector, window};
use iced_runtime::Task;
use iced_widget::{column, container, scrollable, space, text};
use rcubes_test::{Element, Rig};

use super::{PathBar, Step};
use crate::access::{self, Node, Role};
use crate::focus::Window;
use crate::input::field;
use crate::look::{self, Focus, PathStyle, StepStyle, Tooltip};
use crate::text::measured;
use crate::theme::{Colors, Density, Role as Colour, TEXT};

const PATH: [&str; 6] = ["/", "data", "anna", "letters", "2026", "spring"];

struct App {
    steps: Vec<&'static str>,
    width: f32,
    active: Option<bool>,
    typed: Option<String>,
    edits: bool,
    /// Going somewhere changes the steps.
    goes: bool,
    below: Vec<&'static str>,
    side: bool,
    look: Option<look::PathBar>,
    /// The look of the field.
    typing: Option<look::Field>,
    log: Vec<String>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            steps: PATH.to_vec(),
            width: 700.0,
            active: None,
            typed: None,
            edits: true,
            goes: false,
            below: Vec::new(),
            side: false,
            look: None,
            typing: None,
            log: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Go(usize),
    Edit,
    Type(String),
    Enter,
    Cancel,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    app.log.push(match &message {
        Message::Go(at) => format!("go {}", app.steps[*at]),
        other => format!("{other:?}"),
    });
    match message {
        Message::Go(at) if app.goes => app.steps.truncate(at + 1),
        Message::Go(_) => {}
        Message::Edit => {
            app.typed = Some(app.steps.join("/"));
            return iced_runtime::widget::operation::focus("typed");
        }
        Message::Type(typed) => app.typed = Some(typed),
        Message::Enter | Message::Cancel => app.typed = None,
    }
    Task::none()
}

fn bar(app: &App) -> PathBar<'_, usize, Message, iced_widget::Renderer> {
    let steps = app.steps.iter().enumerate();
    let steps = steps.map(|(at, name)| Step::new(*name, at)).collect();
    let typing = app.typed.as_deref().map(|typed| {
        let field = field("Path", typed)
            .id("typed")
            .on_input(Message::Type)
            .on_submit(Message::Enter)
            .on_cancel(Message::Cancel);
        match &app.typing {
            Some(look) => field.look(look.clone()),
            None => field,
        }
    });
    let mut bar = PathBar::new("Folder", steps, Message::Go)
        .typing(typing)
        .below(app.below.iter().copied())
        .id("bar");
    if app.edits {
        bar = bar.on_edit("Type a path", Message::Edit);
    }
    if app.side {
        bar = bar.side(container(text("side")).width(100));
    }
    if let Some(active) = app.active {
        bar = bar.active(active);
    }
    if let Some(look) = &app.look {
        bar = bar.look(look.clone());
    }
    bar
}

fn view(app: &App) -> Element<'_, Message> {
    let bar = container(bar(app)).width(app.width);
    let all = column![bar, text("under it")];
    Window::new(container(all).padding(20).width(Length::Fill)).into()
}

type Tested = Rig<App, Message>;

fn rig(app: App) -> Tested {
    rcubes_test::load_font(crate::icon::FONT);
    Rig::new(app, view, update, (800.0, 300.0))
}

fn nodes(rig: &mut Tested, role: Role) -> Vec<Node> {
    let mut nodes = rig.result(access::tree()).unwrap_or_default();
    nodes.retain(|node| node.info.role == role);
    nodes
}

fn node(rig: &mut Tested, label: &str) -> Node {
    let mut nodes = nodes(rig, Role::Button);
    nodes.retain(|node| node.info.label == label);
    assert_eq!(nodes.len(), 1, "{label}: {nodes:?}");
    nodes.remove(0)
}

fn on(rig: &mut Tested, label: &str) -> Point {
    node(rig, label).bounds.center()
}

/// The names that show, as they are drawn.
fn shown(rig: &mut Tested) -> Vec<String> {
    let steps = nodes(rig, Role::Button);
    let mut names: Vec<_> = steps.iter().map(|node| node.info.label.clone()).collect();
    names.retain(|name| name != "Type a path");
    names
}

/// The one that the keyboard is on.
fn focused(rig: &mut Tested) -> Option<String> {
    let mut nodes = rig.result(access::tree()).unwrap_or_default();
    nodes.retain(|node| node.focused);
    nodes.pop().map(|node| node.info.label)
}

fn log(rig: &mut Tested) -> Vec<String> {
    std::mem::take(&mut rig.app.log)
}

fn right(place: Rectangle) -> f32 {
    place.x + place.width
}

/// The look that the description of the first program with this block asks for.
fn plain() -> look::PathBar {
    let color = |theme: &Theme, role| Color::from(Colors::of(theme).get(role));
    look::PathBar::new(
        move |theme, _| PathStyle {
            ground: Some(color(theme, Colour::Surface).into()),
            border: Border::default(),
            line: color(theme, Colour::Border),
            sign: color(theme, Colour::TextMuted),
            below: color(theme, Colour::TextMuted),
            mark: None,
        },
        move |theme, status| StepStyle {
            text: if status.active {
                Colors::of(theme).accent_text().into()
            } else {
                color(theme, Colour::TextMuted)
            },
            ..StepStyle::default()
        },
    )
    .text(13)
    .below(2.0, 12, None)
    .on_press()
    .focus(Focus::Program)
}

#[test]
fn every_step_leads_to_its_folder_also_the_last_one() {
    let mut rig = rig(App::default());
    assert_eq!(shown(&mut rig), PATH);
    for name in PATH {
        let at = on(&mut rig, name);
        rig.hold(at, Button::Left);
        assert!(log(&mut rig).is_empty());
        rig.let_go(Button::Left);
        assert_eq!(log(&mut rig), [format!("go {name}")]);
    }
    // Let go elsewhere it is no click.
    let (from, to) = (on(&mut rig, "data"), on(&mut rig, "anna"));
    rig.hold(from, Button::Left);
    rig.point(to);
    rig.let_go(Button::Left);
    // What stands between two steps does nothing, nor do the right button and the wheel.
    let gap = node(&mut rig, "data").bounds;
    rig.click(Point::new(right(gap) + 3.0, gap.center_y()));
    rig.hold(from, Button::Right);
    rig.let_go(Button::Right);
    rig.wheel(from, -3.0);
    assert!(log(&mut rig).is_empty());
}

#[test]
fn a_look_may_open_when_the_button_goes_down() {
    let mut rig = rig(App {
        look: Some(plain()),
        ..App::default()
    });
    let at = on(&mut rig, "anna");
    rig.hold(at, Button::Left);
    assert_eq!(log(&mut rig), ["go anna"]);
    rig.let_go(Button::Left);
    assert!(log(&mut rig).is_empty());
    let free = on(&mut rig, "Type a path");
    rig.hold(free, Button::Left);
    assert_eq!(log(&mut rig), ["Edit"]);
}

#[test]
fn as_few_steps_go_as_possible_and_come_back() {
    let mut rig = rig(App::default());
    let mut before = PATH.len();
    let mut seen = Vec::new();
    let widths = (110..=700_u16).rev();
    for width in widths.clone().chain(widths.rev()) {
        rig.app.width = f32::from(width);
        rig.frame();
        let names = shown(&mut rig);
        assert_eq!(names.last().map(String::as_str), Some("spring"));
        assert!(PATH.ends_with(&names.iter().map(String::as_str).collect::<Vec<_>>()));
        assert!(names.len().abs_diff(before) <= 2, "{width}");
        before = names.len();
        seen.push(names.len());
        let last = node(&mut rig, "spring").bounds;
        assert!(right(last) <= 20.0 + rig.app.width - 12.0 - 24.0 + 0.1);
    }
    let (down, up) = seen.split_at(seen.len() / 2);
    assert!(
        down.iter().eq(up.iter().rev()),
        "the same in both directions"
    );
    assert_eq!((down[0], down[down.len() - 1]), (6, 2));
}

#[test]
fn the_dots_lead_to_the_last_hidden_one_and_up_again_and_again() {
    let mut rig = rig(App {
        width: 210.0,
        goes: true,
        ..App::default()
    });
    assert_eq!(shown(&mut rig), ["letters", "2026", "spring"]);
    let mut went = Vec::new();
    while rig.app.steps.len() > 3 {
        let first = nodes(&mut rig, Role::Button)[0].bounds;
        rig.click(first.center());
        went.extend(log(&mut rig));
    }
    assert_eq!(went, ["go letters", "go data"]);
    assert_eq!(shown(&mut rig), ["/", "data"]);
}

#[test]
fn the_open_one_stays_and_loses_its_middle() {
    let long = "Photographs of the garden in spring";
    let mut rig = rig(App {
        steps: vec!["/", "data", long],
        width: 200.0,
        ..App::default()
    });
    assert_eq!(shown(&mut rig), ["data", long]);
    let place = node(&mut rig, long).bounds;
    assert!(
        right(place) <= 20.0 + 200.0 - 12.0 - 24.0 + 0.1,
        "{place:?}"
    );
    assert!(place.width > 60.0);
    // One step alone has no dots before it.
    rig.app.steps = vec![long];
    rig.frame();
    assert_eq!(shown(&mut rig), [long]);
    assert_eq!(node(&mut rig, long).bounds.x, 20.0 + 12.0);
    let theme = Colors::LIGHT.theme("light");
    assert!(rig.misfits(&theme).is_empty());
}

#[test]
fn next_to_no_room_is_that_of_the_open_one() {
    let theme = Colors::LIGHT.theme("light");
    let mut rig = rig(App::default());
    for width in 50..110_u16 {
        rig.app.width = f32::from(width);
        rig.frame();
        let names = shown(&mut rig);
        assert_eq!(names.last().map(String::as_str), Some("spring"), "{width}");
        assert_eq!(rig.misfits(&theme), [""; 0], "{width}");
        let place = node(&mut rig, "spring").bounds;
        assert!(
            right(place) <= 20.0 + rig.app.width - 12.0 + 0.1,
            "{width}: {place:?}"
        );
    }
    // The keyboard is on what shows, whatever it was on.
    rig.named(Named::Tab);
    rig.named(Named::Home);
    assert_eq!(focused(&mut rig).as_deref(), Some("2026"));
    rig.app.width = 50.0;
    rig.frame();
    assert_eq!(shown(&mut rig), ["spring"]);
    assert_eq!(focused(&mut rig).as_deref(), Some("spring"));
}

#[test]
fn a_click_behind_the_steps_lets_somebody_type() {
    let mut rig = rig(App {
        below: vec!["24 items"],
        ..App::default()
    });
    let under = rig.find("under it");
    let count = rig.find("24 items");
    let free = node(&mut rig, "Type a path").bounds;
    rig.click(Point::new(right(free) - 1.0, free.y + 1.0));
    assert_eq!(log(&mut rig), ["Edit"]);
    assert!(nodes(&mut rig, Role::Path).is_empty());
    assert_eq!(focused(&mut rig).as_deref(), Some("Path"));
    assert_eq!((rig.find("under it"), rig.find("24 items")), (under, count));
    rig.write("/x");
    assert_eq!(
        rig.app.typed.as_deref(),
        Some("//data/anna/letters/2026/spring/x")
    );
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig).last().map(String::as_str), Some("Enter"));
    rig.carry_out(vec![Message::Edit]);
    rig.named(Named::Escape);
    assert_eq!(log(&mut rig), ["Edit", "Cancel"]);
    assert_eq!(shown(&mut rig), PATH);
}

#[test]
fn the_field_moves_nothing_in_any_look() {
    let looks = Density::ALL.map(look::PathBar::usual);
    let own = [plain(), plain().text(17).step([3, 4]), plain().text(20)];
    for look in looks.into_iter().chain(own) {
        let mut rig = rig(App {
            look: Some(look),
            below: vec!["24 items"],
            ..App::default()
        });
        let places = |rig: &mut Tested| (rig.find("under it"), rig.find("24 items"));
        let before = places(&mut rig);
        rig.carry_out(vec![Message::Edit]);
        assert_eq!(focused(&mut rig).as_deref(), Some("Path"));
        assert_eq!(places(&mut rig), before);
        rig.named(Named::Escape);
        assert_eq!(places(&mut rig), before);
    }
}

#[test]
fn a_field_may_have_its_label_before_it_and_fonts_of_its_own() {
    let mono = Font::MONOSPACE;
    let look = look::Field::new(iced_widget::text_input::default)
        .padding([1, 4])
        .text(13)
        .font(mono)
        .label(13)
        .label_font(mono)
        .place(look::Place::Beside(Length::Shrink, 8.0));
    let mut rig = rig(App {
        look: Some(plain()),
        typing: Some(look),
        ..App::default()
    });
    rig.carry_out(vec![Message::Edit]);
    let label = rig.texts().into_iter().find(|(text, _)| text == "Path");
    let label = label.expect("a label that is seen").1;
    let field = nodes(&mut rig, Role::Field)[0].bounds;
    assert_eq!(label.x, 20.0 + 12.0);
    assert!(
        (field.x - right(label) - 8.0).abs() < 0.02,
        "{label:?} {field:?}"
    );
    assert!(
        (field.height - (13.0 * 1.3 + 2.0)).abs() < 0.02,
        "{field:?}"
    );
    assert!(
        (right(field) - (20.0 + 700.0 - 12.0)).abs() < 0.02,
        "{field:?}"
    );
    assert!((label.center_y() - field.center_y()).abs() < 0.6);
}

/// It loads the font of the icons, at any time. All tests have the same fonts, and with a new one
/// every text is measured again.
fn another_test_begins() {
    let loads = std::thread::spawn(|| rcubes_test::load_font(crate::icon::FONT));
    loads.join().expect("a font");
}

#[test]
fn a_frame_without_a_change_measures_nothing() {
    let long = "a very long name of a folder ".repeat(20);
    let long: &'static str = long.leak();
    for steps in [PATH.to_vec(), vec!["/", "data", long], vec![long]] {
        let mut rig = rig(App {
            steps,
            width: 210.0,
            below: vec!["1,204 items in this folder", "1,204 items without any room"],
            ..App::default()
        });
        measured();
        another_test_begins();
        rig.frame();
        assert_eq!(measured(), 0, "the first frame has it already");
        rig.app.width = 180.0;
        rig.frame();
        measured();
        rig.frame();
        assert_eq!(measured(), 0);
        rig.app.below = vec!["1,205 items in this folder without room"];
        rig.frame();
        assert!(measured() > 0);
        rig.frame();
        assert_eq!(measured(), 0);
    }
}

#[test]
fn the_ground_may_have_corners() {
    let theme = Colors::LIGHT.theme("light");
    // The dots in the corners of the ground, the upper ones first.
    let corners = |look: look::PathBar| {
        let mut rig = rig(App {
            look: Some(look.line(0.0)),
            ..App::default()
        });
        let under = rig.texts().into_iter().find(|(text, _)| text == "under it");
        let bottom = under.expect("the text below").1.y;
        let (size, dots) = rig.picture(&theme, 1.0);
        [
            (20, 20),
            (719, 20),
            (20, bottom as u32 - 1),
            (719, bottom as u32 - 1),
        ]
        .map(|(x, y)| {
            let at = (y * size.width + x) as usize * 4;
            let ground = Color::from(Colors::LIGHT.get(Colour::Surface)).into_rgba8();
            dots[at..at + 4] == ground
        })
    };
    let round = look::PathBar::new(
        |theme, active| PathStyle {
            border: Border::default().rounded(iced_core::border::top(6)),
            ..PathStyle::of(theme, active)
        },
        |_, _| StepStyle::default(),
    )
    .text(13)
    .padding([10.0, 12.0]);
    // 13 points of text are 16.9 high, so the lower edge lies on no whole dot.
    let round = round.step(iced_core::Padding::ZERO.bottom(0.1));
    assert_eq!(corners(round), [false, false, true, true]);
    let square = look::PathBar::usual(Density::Normal);
    assert_eq!(corners(square), [true; 4]);
}

#[test]
fn the_keyboard_leaves_the_free_room_with_it() {
    let mut rig = rig(App::default());
    rig.named(Named::Tab);
    rig.named(Named::End);
    assert_eq!(focused(&mut rig).as_deref(), Some("Type a path"));
    rig.app.edits = false;
    rig.frame();
    assert_eq!(focused(&mut rig).as_deref(), Some("spring"));
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["go spring"]);
}

#[test]
fn a_row_without_a_path_is_as_high_and_takes_the_click() {
    for look in [None, Some(plain())] {
        let mut rig = rig(App {
            look,
            ..App::default()
        });
        let under = rig.find("under it");
        rig.app.steps.clear();
        rig.frame();
        assert_eq!(rig.find("under it"), under);
        let free = on(&mut rig, "Type a path");
        rig.click(free);
        assert_eq!(log(&mut rig), ["Edit"]);
    }
}

#[test]
fn without_a_field_the_free_room_does_nothing() {
    let mut rig = rig(App {
        edits: false,
        ..App::default()
    });
    rig.click(Point::new(700.0, 38.0));
    assert!(log(&mut rig).is_empty());
    rig.app.steps.clear();
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), None, "nothing to go to");
}

#[test]
fn the_keyboard_goes_through_what_shows() {
    let mut rig = rig(App {
        width: 210.0,
        goes: true,
        ..App::default()
    });
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig).as_deref(), Some("spring"));
    let mut way = Vec::new();
    for key in [
        Named::ArrowRight,
        Named::ArrowRight,
        Named::Home,
        Named::ArrowLeft,
        Named::ArrowRight,
        Named::End,
    ] {
        rig.named(key);
        way.extend(focused(&mut rig));
    }
    assert_eq!(
        way,
        [
            "Type a path",
            "Type a path",
            "letters",
            "letters",
            "2026",
            "Type a path"
        ]
    );
    assert!(log(&mut rig).is_empty());
    // On the dots Enter walks up.
    rig.named(Named::Home);
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["go letters"]);
    assert_eq!(focused(&mut rig).as_deref(), Some("data"));
    rig.named(Named::Space);
    assert_eq!(log(&mut rig), ["go data"]);
    assert_eq!(focused(&mut rig).as_deref(), Some("data"), "what is open");
    rig.named(Named::End);
    rig.named(Named::Enter);
    assert_eq!(log(&mut rig), ["Edit"]);
}

#[test]
fn keys_that_are_not_its_own_go_on() {
    let mut rig = rig(App::default());
    rig.named(Named::Tab);
    for (key, modifiers) in [
        (Named::ArrowUp, Modifiers::empty()),
        (Named::ArrowLeft, Modifiers::CTRL),
        (Named::Enter, Modifiers::ALT),
        (Named::Escape, Modifiers::empty()),
    ] {
        rig.press(Key::Named(key), modifiers);
        assert_eq!(focused(&mut rig).as_deref(), Some("spring"), "{key:?}");
    }
    assert!(log(&mut rig).is_empty());
    // A program that has the keyboard itself.
    let mut rig = self::rig(App {
        look: Some(plain()),
        ..App::default()
    });
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(log(&mut rig).is_empty());
    assert_eq!(focused(&mut rig), None);
    assert_eq!(shown(&mut rig), PATH, "it still says what it is");
}

#[test]
fn only_the_first_finger_counts() {
    for look in [None, Some(plain())] {
        let at_once = look.is_some();
        let mut rig = rig(App {
            look,
            ..App::default()
        });
        let (data, anna) = (on(&mut rig, "data"), on(&mut rig, "anna"));
        let down = |id, position| {
            Event::Touch(touch::Event::FingerPressed {
                id: Finger(id),
                position,
            })
        };
        let up = |id, position| {
            Event::Touch(touch::Event::FingerLifted {
                id: Finger(id),
                position,
            })
        };
        rig.send(down(1, data));
        assert_eq!(rig.app.log.len(), usize::from(at_once));
        rig.send(down(2, anna));
        rig.send(up(2, anna));
        assert_eq!(rig.app.log.len(), usize::from(at_once));
        rig.send(up(1, data));
        assert_eq!(log(&mut rig), ["go data"]);
        rig.send(down(1, data));
        rig.send(up(1, anna));
        assert_eq!(rig.app.log.len(), usize::from(at_once), "let go elsewhere");
    }
}

#[test]
fn what_is_held_can_be_given_up() {
    let mut rig = rig(App::default());
    let at = on(&mut rig, "data");
    rig.hold(at, Button::Left);
    rig.named(Named::Escape);
    rig.let_go(Button::Left);
    rig.hold(at, Button::Left);
    rig.send(Event::Window(window::Event::Unfocused));
    rig.let_go(Button::Left);
    assert!(log(&mut rig).is_empty());
    // Other steps under the pointer are not what somebody pressed.
    rig.app.width = 210.0;
    rig.frame();
    let dots = nodes(&mut rig, Role::Button)[0].bounds.center();
    rig.hold(dots, Button::Left);
    rig.app.steps.truncate(5);
    rig.frame();
    assert_eq!(shown(&mut rig)[0], "anna", "they lead elsewhere now");
    rig.let_go(Button::Left);
    assert!(log(&mut rig).is_empty());
}

#[test]
fn hints_say_what_does_not_show() {
    let long = "Photographs of the garden in spring";
    let mut rig = rig(App {
        steps: vec!["/", "data", long],
        width: 200.0,
        ..App::default()
    });
    let hint = |rig: &mut Tested| {
        rig.now += Duration::from_millis(500);
        rig.frame();
        let hints = nodes(rig, Role::Tooltip);
        hints
            .iter()
            .map(|node| node.info.label.clone())
            .collect::<Vec<_>>()
    };
    for name in ["data", long] {
        let at = on(&mut rig, name);
        rig.point(at);
        rig.frame();
        assert_eq!(hint(&mut rig), [name]);
    }
    rig.point(Point::new(500.0, 200.0));
    assert!(hint(&mut rig).is_empty());
    // With the keyboard, too.
    rig.named(Named::Tab);
    rig.frame();
    assert_eq!(hint(&mut rig), [long]);
    rig.named(Named::ArrowLeft);
    rig.frame();
    assert_eq!(hint(&mut rig), ["data"]);
    // What shows whole needs none.
    rig.app.width = 700.0;
    rig.named(Named::ArrowRight);
    rig.frame();
    assert!(hint(&mut rig).is_empty());
}

#[test]
fn the_line_below_takes_the_longest_text_with_room() {
    let texts = ["1,204 items, 310 GB free", "1,204 items"];
    let mut rig = rig(App {
        steps: vec!["/"],
        below: texts.to_vec(),
        ..App::default()
    });
    let theme = Colors::LIGHT.theme("light");
    let mut widths = Vec::new();
    for width in [700.0, 160.0, 70.0] {
        rig.app.width = width;
        rig.frame();
        let told = nodes(&mut rig, Role::Status);
        assert_eq!(told.len(), 1);
        assert_eq!(told[0].info.label, texts[0], "it always says all of it");
        assert!(told[0].bounds.width <= width - 24.0 + 0.5);
        assert_eq!(rig.misfits(&theme), [""; 0]);
        widths.push(told[0].bounds.width);
    }
    assert!(widths[0] > widths[1] && widths[1] > widths[2], "{widths:?}");
    assert!(widths[1] > 60.0, "the second text is whole: {widths:?}");
}

#[test]
fn what_stands_at_the_right_takes_its_room() {
    let mut rig = rig(App {
        width: 320.0,
        ..App::default()
    });
    let all = shown(&mut rig).len();
    rig.app.side = true;
    rig.frame();
    assert!(shown(&mut rig).len() < all);
    let free = node(&mut rig, "Type a path").bounds;
    assert_eq!(right(free), 20.0 + 320.0 - 12.0 - 100.0 - 12.0);
    rig.app.look = Some(look::PathBar::usual(Density::Normal).gap(8.0));
    rig.frame();
    let free = node(&mut rig, "Type a path").bounds;
    assert_eq!(right(free), 20.0 + 320.0 - 12.0 - 100.0 - 8.0);
}

#[test]
fn a_program_gets_the_measures_it_asks_for() {
    let mut rig = rig(App {
        look: Some(plain()),
        below: vec!["24 items"],
        ..App::default()
    });
    // iced sets a line 1.3 times as high as its text.
    let (line, note) = (13.0 * 1.3, 12.0 * 1.3);
    let near = |one: f32, other: f32| assert!((one - other).abs() < 0.02, "{one} {other}");
    let root = node(&mut rig, "/").bounds;
    near(root.x, 20.0 + 12.0);
    near(root.y, 20.0 + 7.0);
    near(root.height, line);
    let texts = rig.texts();
    let name = |wanted: &str| {
        let found = texts.iter().find(|(text, _)| text == wanted);
        found.expect("a name").1
    };
    near(name("/").x, root.x + 4.0);
    near(right(name("/")) + 4.0, right(root));
    near(name("24 items").y, 20.0 + 7.0 + line + 2.0);
    near(
        name("under it").y,
        20.0 + 7.0 + line + 2.0 + note + 7.0 + 1.0,
    );
    // The sign has the same room everywhere, also behind the root.
    let steps: Vec<_> = nodes(&mut rig, Role::Button);
    let gaps = steps[..6]
        .windows(2)
        .map(|two| two[1].bounds.x - right(two[0].bounds));
    let gaps: Vec<_> = gaps.collect();
    assert!(gaps[0] > 4.0);
    gaps.iter().for_each(|gap| near(*gap, gaps[0]));
}

#[test]
fn a_root_that_ends_with_the_sign_has_none_behind_it() {
    let mut rig = rig(App {
        steps: vec!["/", "data", "anna"],
        look: Some(plain().sign("/", 0.0).step(0).root_ends()),
        ..App::default()
    });
    let steps = nodes(&mut rig, Role::Button);
    assert_eq!(right(steps[0].bounds), steps[1].bounds.x);
    assert!(right(steps[1].bounds) < steps[2].bounds.x);
}

#[test]
fn nothing_to_click_is_too_small() {
    for density in Density::ALL {
        let mut rig = rig(App {
            steps: vec!["/", "a", "i"],
            look: Some(look::PathBar::usual(density)),
            ..App::default()
        });
        for width in [700.0, 110.0] {
            rig.app.width = width;
            rig.frame();
            for node in nodes(&mut rig, Role::Button) {
                let size = node.bounds.size();
                assert!(size.width >= 24.0 && size.height >= 24.0, "{node:?}");
            }
        }
    }
}

#[test]
fn it_says_where_one_is() {
    let mut rig = rig(App {
        width: 210.0,
        active: Some(false),
        ..App::default()
    });
    let all = nodes(&mut rig, Role::Path);
    assert_eq!(all[0].info.label, "Folder");
    assert_eq!(all[0].info.state.checked, Some(false));
    let steps = nodes(&mut rig, Role::Button);
    let told: Vec<_> = steps[..3]
        .iter()
        .map(|node| (node.info.state.position, node.info.state.checked))
        .collect();
    assert_eq!(
        told,
        [
            (Some((4, 6)), Some(false)),
            (Some((5, 6)), Some(false)),
            (Some((6, 6)), Some(true)),
        ]
    );
}

#[test]
fn the_names_can_be_read_in_every_look() {
    let look = look::PathBar::usual(Density::Normal);
    for colors in Colors::ALL {
        let theme = colors.theme("any");
        let ground = colors.get(Colour::Surface);
        let muted = Color::from(colors.get(Colour::TextMuted));
        let step = |active, hovered| {
            look.step.style(
                &theme,
                look::StepStatus {
                    active,
                    hovered,
                    ..look::StepStatus::default()
                },
            )
        };
        assert_eq!(step(false, false).text, muted);
        assert_eq!(step(true, false).text, colors.accent_text().into());
        assert!(colors.accent_text().contrast(ground) >= TEXT);
        assert!(colors.get(Colour::TextMuted).contrast(ground) >= TEXT);
        // Under the pointer it has a ground, so not only the colour of the name changes.
        assert!(step(true, true).ground.is_some());
        // The active side has a mark besides its colour, and one side alone has none.
        let mark = |active| look.bar.style(&theme, active).mark.is_some();
        assert_eq!(
            [Some(true), Some(false), None].map(mark),
            [true, false, false]
        );
    }
}

#[test]
fn the_active_side_moves_nothing() {
    let mut rig = rig(App::default());
    let mut places = Vec::new();
    for active in [None, Some(true), Some(false)] {
        rig.app.active = active;
        rig.frame();
        places.push(rig.texts());
    }
    assert!(places[0] == places[1] && places[1] == places[2]);
}

#[test]
fn a_finger_finds_its_step_in_what_is_scrolled() {
    fn long(app: &App) -> Element<'_, Message> {
        let all = column![space().height(400), bar(app), space().height(400)];
        Window::new(scrollable(all)).into()
    }
    let mut rig = Rig::new(App::default(), long, update, (800.0, 300.0));
    rig.wheel(Point::new(100.0, 100.0), -4.0);
    let at = on(&mut rig, "anna");
    assert!(at.y > 0.0 && at.y < 300.0, "{at:?}");
    let id = Finger(1);
    rig.send(Event::Touch(touch::Event::FingerPressed {
        id,
        position: at,
    }));
    rig.send(Event::Touch(touch::Event::FingerLifted {
        id,
        position: at,
    }));
    assert_eq!(log(&mut rig), ["go anna"]);
}

#[test]
fn it_rests_and_a_very_deep_path_stays_quick() {
    let mut rig = rig(App {
        steps: vec!["a folder with a name"; 1000],
        width: 300.0,
        look: Some(plain().tip(Tooltip::default())),
        ..App::default()
    });
    assert_eq!(rig.restless(), None);
    // The tests of one process share the fonts of iced. Each of the thousand names would wait there for
    // the other tests, sixty times as long as the work takes. So a process of its own measures.
    if std::env::var_os("MEASURES").is_none() {
        let me = std::env::current_exe().expect("a test is a program");
        let name = "path::tests::it_rests_and_a_very_deep_path_stays_quick";
        let mut alone = std::process::Command::new(me);
        let alone = alone.args([name, "--exact", "--nocapture"]);
        let run = alone.env("MEASURES", "1").output().expect("it runs again");
        let words = String::from_utf8_lossy(&run.stdout);
        assert!(
            run.status.success(),
            "{words}{}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert!(words.contains("for each event with 1000 steps"), "{words}");
        println!("{words}");
        return;
    }
    let begin = Instant::now();
    for _ in 0..10 {
        rig.point(Point::new(60.0, 35.0));
        rig.point(Point::new(200.0, 35.0));
    }
    let each = begin.elapsed() / 20;
    println!("{each:?} for each event with 1000 steps");
    assert!(each < Duration::from_millis(200), "{each:?}");
}

#[test]
fn the_ring_and_the_ground_stay_inside() {
    let mut rig = rig(App {
        steps: vec!["/", "data"],
        ..App::default()
    });
    let theme = Colors::DARK.theme("dark");
    let still = rig.picture(&theme, 1.0).1;
    rig.named(Named::Tab);
    let (size, ringed) = rig.picture(&theme, 1.0);
    let place = node(&mut rig, "data").bounds;
    let mut changed = 0;
    for (at, (one, other)) in still.chunks(4).zip(ringed.chunks(4)).enumerate() {
        if one != other {
            let at = u32::try_from(at).expect("a small picture");
            let at = Point::new((at % size.width) as f32, (at / size.width) as f32);
            assert!(
                place.expand(1.0).contains(at + Vector::new(0.5, 0.5)),
                "{at:?}"
            );
            changed += 1;
        }
    }
    assert!(changed > 20, "there is a ring");
    // Without a border there is nothing to paint.
    assert_eq!(StepStyle::default().border, Border::default());
}

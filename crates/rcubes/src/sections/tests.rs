use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button, Interaction};
use iced_core::{
    Border, Color, Event as Input, Font, Length, Point, Rectangle, Shadow, Theme, Vector, font,
    touch, window,
};
use iced_runtime::Task;
use iced_widget::{Column, button, container, scrollable, text};
use rcubes_test::{Element, Rig};
use std::time::Duration;

use super::{Event, Part, Row, Section, Sections};
use crate::access::{self, Node, tree};
use crate::focus::Window;
use crate::icon::{Glyph, Icon};
use crate::layout::beneath;
use crate::list::{Chosen, Place};
use crate::look;
use crate::text::Cut;
use crate::theme::{Colors, Density, Role};

const ROW: f32 = 24.0;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Bar(Event<&'static str, u32>),
    Eject,
}

struct App {
    /// Title, whether it is open, and its rows.
    sections: Vec<(&'static str, Option<bool>, Vec<u32>)>,
    current: Vec<u32>,
    cursor: Chosen<Part<&'static str, u32>>,
    movable: bool,
    /// Whether the button of row 1 does something.
    ejects: bool,
    program: bool,
    plain: bool,
    /// The button acts when the mouse goes down.
    presses: bool,
    heard: Vec<Message>,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    if let Message::Bar(event) = &message {
        app.cursor = Chosen::one(event.part());
        match event {
            Event::Fold { section, open } => {
                let one = app.sections.iter_mut().find(|one| one.0 == *section);
                one.expect("a section").1 = Some(*open);
            }
            Event::Move { section, place } => {
                place.bring(&mut app.sections, &[*section], |one| one.0);
            }
            _ => {}
        }
    }
    app.heard.push(message);
    Task::none()
}

fn row(app: &App, key: u32) -> Row<u32, Message> {
    let row = Row::new(key, format!("Row {key}")).current(app.current.contains(&key));
    match key {
        1 => row
            .note("3 GB")
            .button(Icon::Close, "Eject", app.ejects.then_some(Message::Eject)),
        9 => row.label(),
        7 => row.icon(Icon::Folder),
        8 => row.icon(Icon::Folder).label(),
        11 => Row::new(11, "A name that is far too long for this column")
            .inner()
            .cut(Cut::Middle),
        6 => row.icon(Icon::Folder).note("1 GB").hint("A hint"),
        12 => row.hint("A hint with more words than have room beside each other"),
        5 => Row::new(5, "A name that is far too long for this column")
            .icon(Icon::Folder)
            .note("7 GB")
            .inner(),
        _ => row,
    }
}

fn view(app: &App) -> Element<'_, Message> {
    let sections = app.sections.iter().map(|(title, open, rows)| {
        let rows = rows.iter().map(|key| row(app, *key)).collect();
        let section = Section::new(*title, *title, rows);
        match open {
            Some(open) => section.open(*open),
            None => section,
        }
    });
    let mut bar = Sections::new("Places", sections, &app.cursor)
        .density(Density::Compact)
        .on_event(Message::Bar)
        .empty("Nothing here");
    if app.movable {
        bar = bar.movable();
    }
    if app.program {
        let list = look::List::new(|_, _| look::RowStyle::default())
            .row(ROW, 8.0)
            .heading(ROW)
            .padding(4.0, 4.0)
            .focus(look::Focus::Program);
        bar = bar.look(look::Sections::new(list, |_, _| look::RowStyle::default()));
    }
    if app.plain {
        let look = plain();
        bar = bar.look(if app.presses {
            look.button_on_press()
        } else {
            look
        });
    }
    Window::new(bar).into()
}

/// The paint of a row as described: no change under the pointer, the current one with a frame.
fn plain_row(theme: &Theme, status: look::RowStatus) -> look::RowStyle {
    let color = |role| Color::from(Colors::of(theme).get(role));
    look::RowStyle {
        ground: status.chosen.then(|| color(Role::Selection).into()),
        text: Some(color(Role::Text)),
        border: if status.chosen {
            Border::default()
                .rounded(4)
                .width(1)
                .color(color(Role::Accent))
        } else {
            Border::default()
        },
        pill: None,
    }
}

/// The paint of a heading as described, with words in this colour.
fn plain_heading(ink: Role) -> impl Fn(&Theme, look::RowStatus) -> look::RowStyle {
    move |theme, status| {
        let colors = Colors::of(theme);
        let is_lit = status.held || status.goal;
        look::RowStyle {
            // The held one itself is no goal.
            ground: (status.goal && !status.held)
                .then(|| Color::from(colors.get(Role::Selection)).into()),
            text: Some(if is_lit {
                colors.accent_text().into()
            } else {
                colors.get(ink).into()
            }),
            ..look::RowStyle::default()
        }
    }
}

/// What both hints of the original have in common: at once, 4 below the line of text, up to the edge of the
/// window, and there as long as the pointer is.
fn plain_tip(corners: f32) -> look::Tooltip {
    // The card of the values is that of dialogs and lies higher.
    let (down, blur, light, dark) = if corners > 6.0 {
        (8.0, 24.0, 0.2, 0.5)
    } else {
        (4.0, 12.0, 0.16, 0.45)
    };
    let card = move |theme: &Theme| {
        let colors = Colors::of(theme);
        let is_dark = theme.extended_palette().is_dark;
        container::Style {
            text_color: Some(colors.get(Role::Text).into()),
            background: Some(Color::from(colors.get(Role::Surface)).into()),
            border: Border::default()
                .rounded(corners)
                .width(1)
                .color(Color::from(colors.get(Role::Border))),
            shadow: Shadow {
                color: Color::BLACK.scale_alpha(if is_dark { dark } else { light }),
                offset: Vector::new(0.0, down),
                blur_radius: blur,
            },
            ..container::Style::default()
        }
    };
    look::Tooltip::new(card)
        .widest(f32::INFINITY)
        .edge(0.0)
        .gap(4.0)
        .delay(Duration::ZERO)
        .pointer_only()
        .stays()
}

/// The hint of a row in the side bar.
fn row_tip() -> look::Tooltip {
    plain_tip(6.0).text(12).padding([9, 13])
}

/// The hint that shows a whole value, on the card of dialogs.
fn value_tip() -> look::Tooltip {
    plain_tip(8.0).text(13).padding(6)
}

/// The side bar with exactly the values of its description.
fn plain() -> look::Sections {
    let list = look::List::new(plain_row)
        .row(24.0, 8.0)
        // A line of 12 with 4 above and below.
        .heading(12.0 * 1.3 + 8.0)
        .padding(0.0, 4.0)
        .around(4.0, 4.0)
        .scrollable(-10.0, scrollable::default)
        .focus(look::Focus::Program);
    let button = |_: &Theme, _| button::Style::default();
    look::Sections::new(list, plain_heading(Role::TextMuted))
        .text(13, 12)
        .heading_text(12, None)
        .sign_letters('▾', '▸')
        .icon(13, 22.0)
        .gap(6.0)
        .indent(16.0)
        .clipped()
        .button(look::Button::new(button).padding(2).text(13).icon(13, 0.0))
        .tip(row_tip())
        .whole_tip(value_tip())
        .tip_on_name()
        .bar_gap(2.0)
}

const BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..Font::with_name("Fira Sans")
};

/// The inspector with exactly the values of its description.
fn plain_facts() -> look::Sections {
    let gap = look::Line {
        below: 2.0,
        ..look::Line::default()
    };
    let list = look::List::new(plain_row)
        .row(13.0 * 1.3 + 2.0, 8.0)
        .heading(24.0 + 2.0)
        .around(4.0, 4.0 - 2.0)
        .line(gap, |_| Color::TRANSPARENT)
        .scrollable(-10.0, scrollable::default)
        .focus(look::Focus::Program);
    let sign = |code| Glyph { code, font: BOLD };
    look::Sections::new(list, plain_heading(Role::Text))
        .text(13, 12)
        .heading_text(13, Some(BOLD))
        .signs(sign('▾'), sign('▸'), 13)
        .sign_room(16.0, 4.0)
        .sign_color(|theme| Colors::of(theme).accent_text().into())
        .label(112.0, 8.0)
        .label_stays()
        .tip(value_tip())
}

fn app() -> App {
    App {
        sections: vec![
            ("A", Some(true), vec![1, 2]),
            ("B", Some(true), vec![3]),
            ("None", Some(true), vec![]),
            ("C", Some(true), vec![9, 4]),
        ],
        current: Vec::new(),
        cursor: Chosen::default(),
        movable: true,
        ejects: true,
        program: false,
        plain: false,
        presses: false,
        heard: Vec::new(),
    }
}

/// `A` with 1 and 2, `B` with 3, and `C` with the label 9 and with 4.
fn rig() -> Rig<App, Message> {
    Rig::new(app(), view, update, (240.0, 300.0))
}

/// The middle of the line of this number.
fn at(line: u8) -> Point {
    Point::new(100.0, 4.0 + (f32::from(line) + 0.5) * ROW)
}

const A: u8 = 0;
const B: u8 = 3;
const C: u8 = 5;

fn heard(rig: &mut Rig<App, Message>) -> Vec<Message> {
    std::mem::take(&mut rig.app.heard)
}

fn fold(section: &'static str, open: bool) -> Message {
    Message::Bar(Event::Fold { section, open })
}

fn moved(section: &'static str, place: Place<&'static str>) -> Message {
    Message::Bar(Event::Move { section, place })
}

fn open(section: &'static str, key: u32) -> Message {
    Message::Bar(Event::Open { section, key })
}

fn order(rig: &Rig<App, Message>) -> Vec<&'static str> {
    rig.app.sections.iter().map(|one| one.0).collect()
}

/// Longer than a heading has to be held.
fn wait(rig: &mut Rig<App, Message>) {
    rig.now += Duration::from_millis(420);
    rig.frame();
}

/// Holds a heading until it is picked up.
fn pick_up(rig: &mut Rig<App, Message>, line: u8) {
    rig.hold(at(line), Button::Left);
    wait(rig);
}

fn finger(rig: &mut Rig<App, Message>, id: u64, event: &str, position: Point) {
    let id = touch::Finger(id);
    rig.send(Input::Touch(match event {
        "down" => touch::Event::FingerPressed { id, position },
        "move" => touch::Event::FingerMoved { id, position },
        _ => touch::Event::FingerLifted { id, position },
    }));
}

#[test]
fn a_click_folds_when_the_button_comes_up_on_the_same_heading() {
    let mut rig = rig();
    rig.hold(at(A), Button::Left);
    assert_eq!(heard(&mut rig), []);
    rig.let_go(Button::Left);
    assert_eq!(heard(&mut rig), [fold("A", false)]);
    // Its rows are gone, so B stands below it.
    rig.click(at(1));
    assert_eq!(heard(&mut rig), [fold("B", false)]);
    // A second click right after it is no double click.
    rig.click(at(1));
    assert_eq!(heard(&mut rig), [fold("B", true)]);
    rig.hold(at(A), Button::Left);
    rig.point(at(1));
    rig.let_go(Button::Left);
    assert_eq!(heard(&mut rig), [], "let go on another spot too early");
}

#[test]
fn without_moving_a_press_folds_at_once() {
    let mut rig = rig();
    rig.app.movable = false;
    rig.frame();
    rig.hold(at(A), Button::Left);
    assert_eq!(heard(&mut rig), [fold("A", false)]);
    rig.let_go(Button::Left);
    rig.click(at(A));
    assert_eq!(heard(&mut rig), [fold("A", true)], "also right after it");
}

#[test]
fn a_section_without_rows_is_not_shown_and_keeps_its_place() {
    let mut rig = rig();
    assert!(!rig.texts().iter().any(|(text, _)| text == "None"));
    rig.app.sections[2].2.push(7);
    rig.frame();
    assert!(rig.find("None").y > at(4).y);
    for section in &mut rig.app.sections {
        section.2.clear();
    }
    rig.frame();
    let texts: Vec<_> = rig.texts().into_iter().map(|(text, _)| text).collect();
    assert_eq!(texts, ["Nothing here"]);
}

#[test]
fn a_press_opens_a_row_but_no_label_and_a_right_click_only_asks_for_a_menu() {
    let mut rig = rig();
    rig.hold(at(2), Button::Left);
    assert_eq!(heard(&mut rig), [open("A", 2)], "when the button goes down");
    rig.let_go(Button::Left);
    rig.click(at(6));
    assert_eq!(heard(&mut rig), [], "a label");
    rig.hold(at(4), Button::Right);
    let part = Part::Row("B", 3);
    let menu = Event::Menu { part, at: at(4) };
    assert_eq!(heard(&mut rig), [Message::Bar(menu)]);
}

#[test]
fn the_button_of_a_row_never_opens_the_row() {
    for ejects in [true, false] {
        let mut rig = rig();
        rig.app.ejects = ejects;
        rig.frame();
        let button = Point::new(240.0 - 4.0 - 8.0 - 12.0, at(1).y);
        let wanted = if ejects { vec![Message::Eject] } else { vec![] };
        rig.click(button);
        assert_eq!(heard(&mut rig), wanted);
        finger(&mut rig, 1, "down", button);
        finger(&mut rig, 1, "up", button);
        assert_eq!(heard(&mut rig), wanted, "with a finger");
    }
}

#[test]
fn a_held_section_takes_the_place_of_the_one_it_is_let_go_on() {
    let mut rig = rig();
    pick_up(&mut rig, A);
    rig.point(at(B));
    assert_eq!(heard(&mut rig), [], "nothing moves before it is let go");
    rig.let_go(Button::Left);
    assert_eq!(heard(&mut rig), [moved("A", Place::After("B"))]);
    assert_eq!(order(&rig), ["B", "A", "None", "C"]);
    // Now B has the lines 0 and 1, A has 2 to 4.
    pick_up(&mut rig, C);
    rig.point(at(0));
    rig.let_go(Button::Left);
    assert_eq!(heard(&mut rig), [moved("C", Place::Before("B"))]);
    assert_eq!(order(&rig), ["C", "B", "A", "None"]);
}

#[test]
fn a_held_section_goes_nowhere_when_it_is_let_go_elsewhere() {
    let mut rig = rig();
    for to in [at(1), at(A), Point::new(100.0, 280.0)] {
        pick_up(&mut rig, A);
        rig.point(to);
        rig.let_go(Button::Left);
        assert_eq!(heard(&mut rig), [], "{to:?}");
    }
    let escape = |rig: &mut Rig<App, Message>| rig.named(Named::Escape);
    let leave = |rig: &mut Rig<App, Message>| rig.send(Input::Mouse(mouse::Event::CursorLeft));
    let away = |rig: &mut Rig<App, Message>| rig.send(Input::Window(window::Event::Unfocused));
    for ends in [escape, leave, away] {
        pick_up(&mut rig, A);
        ends(&mut rig);
        rig.point(at(B));
        rig.let_go(Button::Left);
        assert_eq!(heard(&mut rig), []);
    }
    // Also before it is picked up.
    rig.hold(at(A), Button::Left);
    leave(&mut rig);
    wait(&mut rig);
    rig.point(at(B));
    rig.let_go(Button::Left);
    assert_eq!(heard(&mut rig), []);
}

#[test]
fn a_finger_folds_scrolls_and_moves_and_a_second_one_changes_nothing() {
    let mut rig = rig();
    finger(&mut rig, 1, "down", at(A));
    finger(&mut rig, 1, "up", at(A));
    assert_eq!(heard(&mut rig), [fold("A", false)]);
    finger(&mut rig, 1, "down", at(A));
    finger(&mut rig, 1, "up", at(A));
    heard(&mut rig);

    finger(&mut rig, 1, "down", at(A));
    wait(&mut rig);
    finger(&mut rig, 1, "move", at(B));
    finger(&mut rig, 2, "down", at(C));
    finger(&mut rig, 2, "up", at(C));
    assert_eq!(heard(&mut rig), []);
    finger(&mut rig, 1, "up", at(B));
    assert_eq!(heard(&mut rig), [moved("A", Place::After("B"))]);

    // One that goes on scrolls and picks up nothing.
    finger(&mut rig, 1, "down", at(0));
    finger(&mut rig, 1, "move", at(1));
    wait(&mut rig);
    finger(&mut rig, 1, "up", at(2));
    assert_eq!(heard(&mut rig), []);
    // Resting on a row is no press.
    finger(&mut rig, 1, "down", at(1));
    wait(&mut rig);
    assert_eq!(heard(&mut rig), []);
}

#[test]
fn the_keyboard_reaches_everything() {
    let mut rig = rig();
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    let go = |part| Message::Bar(Event::Go(part));
    assert_eq!(heard(&mut rig), [go(Part::Heading("A"))]);
    rig.named(Named::Enter);
    assert_eq!(heard(&mut rig), [fold("A", false)]);
    rig.named(Named::ArrowRight);
    assert_eq!(heard(&mut rig), [fold("A", true)]);
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    let row = Part::Row("A", 1);
    assert_eq!(heard(&mut rig), [go(row), open("A", 1)]);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert_eq!(heard(&mut rig), [Message::Eject], "the button in the row");
    rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
    // Out of the row to its heading, which then closes.
    rig.named(Named::ArrowLeft);
    rig.named(Named::ArrowLeft);
    assert_eq!(heard(&mut rig), [go(Part::Heading("A")), fold("A", false)]);
    rig.write("b");
    assert_eq!(heard(&mut rig), [go(Part::Heading("B"))]);
}

#[test]
fn alt_and_the_arrows_move_a_section_and_no_row() {
    let mut rig = rig();
    rig.app.cursor = Chosen::one(Part::Heading("B"));
    rig.named(Named::Tab);
    let alt = |rig: &mut Rig<App, Message>, key| rig.press(Key::Named(key), Modifiers::ALT);
    alt(&mut rig, Named::ArrowUp);
    assert_eq!(heard(&mut rig), [moved("B", Place::Before("A"))]);
    alt(&mut rig, Named::ArrowUp);
    assert_eq!(heard(&mut rig), [], "it is the first");
    alt(&mut rig, Named::End);
    assert_eq!(heard(&mut rig), [moved("B", Place::After("C"))]);
    alt(&mut rig, Named::Home);
    assert_eq!(order(&rig), ["B", "A", "None", "C"]);
    heard(&mut rig);
    rig.app.cursor = Chosen::one(Part::Row("A", 1));
    alt(&mut rig, Named::ArrowDown);
    assert_eq!(heard(&mut rig), []);
}

#[test]
fn a_fixed_heading_neither_folds_nor_moves_and_is_no_goal() {
    let mut rig = rig();
    rig.app.sections[1].1 = None;
    rig.frame();
    rig.click(at(B));
    assert_eq!(heard(&mut rig), []);
    pick_up(&mut rig, A);
    rig.point(at(B));
    rig.let_go(Button::Left);
    pick_up(&mut rig, B);
    rig.point(at(A));
    rig.let_go(Button::Left);
    assert_eq!(heard(&mut rig), []);
}

#[test]
fn the_pointer_and_the_colours_say_what_is_held_and_where_it_goes() {
    let mut rig = rig();
    let theme = Colors::DARK.theme("any");
    let ground: Color = Colors::DARK.get(Role::Selection).into();
    let dot = |rig: &mut Rig<App, Message>, line: u8| {
        let (size, dots) = rig.picture(&theme, 1.0);
        let place = at(line);
        let start = (place.y as usize * size.width as usize + place.x as usize) * 4;
        Color::from_rgb8(dots[start], dots[start + 1], dots[start + 2])
    };
    rig.point(at(A));
    assert_eq!(rig.interaction(), Interaction::Pointer);
    rig.point(at(6));
    assert_eq!(rig.interaction(), Interaction::default(), "a label");
    pick_up(&mut rig, A);
    assert_eq!(rig.interaction(), Interaction::Grabbing);
    rig.point(at(B));
    assert_eq!(rig.interaction(), Interaction::Grabbing);
    assert_eq!(dot(&mut rig, B), ground);
    assert_ne!(dot(&mut rig, A), ground);
    rig.point(at(1));
    assert_eq!(rig.interaction(), Interaction::Pointer, "as at rest");
    assert_ne!(dot(&mut rig, B), ground);
    rig.point(at(6));
    assert_eq!(rig.interaction(), Interaction::default());
}

#[test]
fn several_rows_can_be_current_and_are_said_to_be() {
    let mut rig = rig();
    rig.app.current = vec![2, 3];
    rig.app.cursor = Chosen::one(Part::Heading("A"));
    let nodes: Vec<Node> = rig.result(tree()).expect("the controls");
    let on = |node: &&Node| node.info.state.checked == Some(true);
    let on: Vec<_> = nodes
        .iter()
        .filter(on)
        .map(|node| &*node.info.label)
        .collect();
    assert_eq!(on, ["Row 2", "Row 3"]);
    let of = |label: &str| {
        let node = nodes.iter().find(|node| node.info.label == label);
        let state = node.expect("a node").info.state.clone();
        (state.level, state.expanded)
    };
    assert_eq!(of("A"), (Some(1), Some(true)));
    assert_eq!(of("Row 1: 3 GB"), (Some(2), None));
    // A press on one of them counts at once like any other.
    rig.hold(at(2), Button::Left);
    assert_eq!(heard(&mut rig), [open("A", 2)]);
}

#[test]
fn a_program_may_keep_the_keyboard() {
    let mut rig = rig();
    rig.app.program = true;
    rig.frame();
    rig.click(at(2));
    assert_eq!(heard(&mut rig), [open("A", 2)]);
    rig.named(Named::ArrowDown);
    rig.named(Named::Tab);
    rig.named(Named::ArrowDown);
    assert_eq!(heard(&mut rig), []);
}

#[test]
fn ten_thousand_rows_are_as_quick_as_ten() {
    let mut app = app();
    app.sections[0].2 = (10..10_010).collect();
    let mut rig = Rig::new(app, view, update, (240.0, 300.0));
    assert!(rig.texts().len() < 60, "only those in sight are built");
    rig.app.cursor = Chosen::one(Part::Heading("C"));
    rig.frame();
    assert!(rig.texts().iter().any(|(text, _)| text == "C"));
}

#[test]
fn a_held_section_scrolls_the_list_at_its_edge_to_reach_the_others() {
    let mut app = app();
    app.sections[0].2 = (10..30).collect();
    let mut rig = Rig::new(app, view, update, (240.0, 300.0));
    pick_up(&mut rig, A);
    rig.point(Point::new(100.0, 295.0));
    for _ in 0..200 {
        rig.now += Duration::from_millis(16);
        rig.frame();
    }
    let goal = rig.find("C");
    rig.point(goal);
    rig.let_go(Button::Left);
    assert_eq!(heard(&mut rig), [moved("A", Place::After("C"))]);
}

type Facts = (Option<bool>, f32);

fn inspector(app: &Facts) -> Element<'_, bool> {
    static CURSOR: std::sync::LazyLock<Chosen<Part<u8, String>>> =
        std::sync::LazyLock::new(Chosen::default);
    let preview = (0..60).map(|line| text(format!("Line {line}")).into());
    let preview = scrollable(Column::with_children(preview)).width(Length::Fill);
    let facts = app.0.map(|open| {
        let rows = (0..12).map(|at| Row::fact(format!("Label {at}"), format!("Value {at}")));
        let few = vec![Row::fact("Rights", "rw")];
        let sections = [
            Section::new(0, "All", rows.take(app.1 as usize).collect()).open(open),
            Section::new(1, "Rights", few).open(open),
            Section::new(2, "Nothing", vec![]).open(open),
        ];
        let facts = Sections::facts("Facts", sections, &CURSOR).density(Density::Compact);
        facts
            .on_event(|event| matches!(event, Event::Fold { open: true, .. }))
            .into()
    });
    Window::new(beneath(preview, facts)).into()
}

fn facts(rig: &mut Rig<Facts, bool>) -> Option<f32> {
    let nodes: Vec<Node> = rig.result(tree()).expect("the controls");
    let list = nodes.iter().find(|node| node.info.label == "Facts");
    list.map(|node| node.bounds.height)
}

#[test]
fn facts_are_as_high_as_they_need_and_never_more_than_a_third_or_288() {
    let update = |app: &mut Facts, open| {
        app.0 = Some(open);
        Task::none()
    };
    let mut rig = Rig::new((Some(false), 3.0), inspector, update, (300.0, 900.0));
    // 4 above and below, two headings of 24 and 2 between them.
    assert_eq!(facts(&mut rig), Some(58.0));
    rig.app.0 = Some(true);
    rig.frame();
    assert_eq!(facts(&mut rig), Some(58.0 + 4.0 * 19.0));
    rig.app.1 = 12.0;
    rig.frame();
    assert_eq!(facts(&mut rig), Some(288.0));
    rig.resize((300.0, 600.0));
    assert_eq!(facts(&mut rig), Some(200.0));
    let y = 600.0 - 200.0 + 4.0 + 12.0;
    rig.hold(Point::new(100.0, y), Button::Left);
    assert_eq!(rig.app.0, Some(false), "when the button goes down");
}

#[test]
fn in_a_narrow_column_the_label_leaves_half_to_the_value() {
    let update = |_: &mut Facts, _| Task::none();
    let mut rig = Rig::new((Some(true), 3.0), inspector, update, (100.0, 600.0));
    let texts = rig.texts();
    let value = texts.iter().find(|(text, _)| text.starts_with("rw"));
    // Half of what is left between the sides of 8 and the gap of 8.
    assert_eq!(value.expect("the value").1.x, 8.0 + 38.0 + 8.0);
}

#[test]
fn what_the_facts_are_about_stays_where_it_is_when_they_come_and_go() {
    let update = |_: &mut Facts, _| Task::none();
    let mut rig = Rig::new((None, 3.0), inspector, update, (300.0, 600.0));
    assert_eq!(facts(&mut rig), None);
    let start = rig.find("Line 12");
    rig.wheel(Point::new(50.0, 50.0), -3.0);
    let before = rig.find("Line 12");
    assert!(before.y < start.y);
    for facts in [Some(true), None] {
        rig.app.0 = facts;
        rig.frame();
        assert_eq!(rig.find("Line 12"), before);
    }
}

#[test]
fn every_look_can_be_read() {
    for colors in Colors::ALL {
        let theme: Theme = colors.theme("any");
        let mut rig = rig();
        rig.app.current = vec![2];
        assert_eq!(rig.misfits(&theme), Vec::<String>::new());
    }
}

/// The place of a text, or of a line by its label.
#[track_caller]
fn stands(place: Rectangle, wanted: (f32, f32), height: f32) {
    let found = (place.x, place.y, place.height);
    let near = |one: f32, two: f32| (one - two).abs() < 0.02;
    let is_there = near(found.0, wanted.0) && near(found.1, wanted.1) && near(found.2, height);
    assert!(is_there, "{found:?} and not {wanted:?} with {height}");
}

fn text_at<A, M: Send + 'static>(rig: &mut Rig<A, M>, wanted: &str) -> Rectangle {
    let texts = rig.texts();
    let found = texts.iter().find(|(text, _)| text == wanted);
    found
        .unwrap_or_else(|| panic!("no {wanted:?} in {texts:?}"))
        .1
}

fn node<A, M: Send + 'static>(rig: &mut Rig<A, M>, wanted: impl Fn(&Node) -> bool) -> Node {
    let nodes: Vec<Node> = rig.result(tree()).expect("the controls");
    nodes.into_iter().find(wanted).expect("such a control")
}

/// `A` with 1 and the long name 5, `B` closed, in the look of the description.
fn plain_rig() -> Rig<App, Message> {
    let mut app = app();
    app.plain = true;
    app.current = vec![2];
    app.sections = vec![
        ("A", Some(true), vec![1, 5, 2]),
        ("B", Some(false), vec![3]),
    ];
    Rig::new(app, view, update, (240.0, 300.0))
}

#[test]
fn a_look_can_have_exactly_the_measures_of_the_described_side_bar() {
    let mut rig = plain_rig();
    let line = 12.0 * 1.3;
    // The heading with its sign, one space and the title as one text.
    stands(
        node(&mut rig, |one| one.info.label == "A").bounds,
        (4.0, 4.0),
        23.6,
    );
    stands(text_at(&mut rig, "▾ A"), (12.0, 8.0), line);
    let row = 27.6;
    stands(
        node(&mut rig, |one| one.info.label == "Row 1: 3 GB").bounds,
        (4.0, row),
        24.0,
    );
    stands(text_at(&mut rig, "Row 1"), (12.0, row + 3.55), 16.9);
    let note = text_at(&mut rig, "3 GB");
    stands(note, (note.x, row + 4.2), line);
    // The room at the side, the button with 2 round its sign in a line of 13, and the gap.
    let button = node(&mut rig, |one| one.info.label == "Eject").bounds;
    stands(button, (button.x, row + (24.0 - 20.9) / 2.0), 20.9);
    assert!((button.x + button.width - 228.0).abs() < 0.02);
    assert!((note.x + note.width + 6.0 - button.x).abs() < 0.02);
    // The inner row is 16 further right, and its name does not reach its note.
    let name = text_at(&mut rig, "A name that is far too long for this column");
    assert!((name.x - 56.0).abs() < 0.02, "{name:?}");
    let note = text_at(&mut rig, "7 GB");
    assert!((note.x + note.width - 228.0).abs() < 0.02, "{note:?}");
    stands(text_at(&mut rig, "▸ B"), (12.0, row + 72.0 + 4.0), line);
}

#[test]
fn a_look_can_have_exactly_the_paint_and_the_hint_of_the_described_side_bar() {
    let mut rig = plain_rig();
    let theme = Colors::LIGHT.theme("any");
    let color = |role| Color::from(Colors::LIGHT.get(role));
    let note = text_at(&mut rig, "7 GB");
    let (size, dots) = rig.picture(&theme, 1.0);
    let dot = |x: usize, y: usize| {
        let at = (y * size.width as usize + x) * 4;
        Color::from_rgb8(dots[at], dots[at + 1], dots[at + 2])
    };
    // The third row is the current one: 75.6 to 99.6.
    assert_eq!(dot(150, 87), color(Role::Selection));
    assert_eq!(dot(4, 87), color(Role::Accent), "its frame");
    // The long name ends at the gap before its note.
    let edge = note.x as usize;
    let ground = color(Role::Background);
    let is_clear = |x: usize| (53..74).all(|y| dot(x, y) == ground);
    assert!((edge - 5..edge).all(is_clear));
    assert!(
        (edge - 20..edge - 6).any(|x| !is_clear(x)),
        "up to its edge"
    );
}

/// The hint that shows now.
fn tip<A, M: Send + 'static>(rig: &mut Rig<A, M>) -> Option<Node> {
    let nodes: Vec<Node> = rig.result(tree()).expect("the controls");
    let is_tip = |one: &Node| one.info.role == access::Role::Tooltip;
    nodes.into_iter().find(is_tip)
}

#[test]
fn a_look_can_have_exactly_the_hints_of_the_described_side_bar() {
    let mut rig = plain_rig();
    rig.app.sections[0].2 = vec![6, 1, 11, 12];
    rig.frame();
    let line = 13.0 * 1.3;
    let row = |at: f32| 27.6 + at * 24.0;
    let mid = |at: f32| row(at) + 12.0;
    rig.point(Point::new(60.0, mid(0.0)));
    // It shows in the first frame, 4 below the line of text.
    let hint = tip(&mut rig).expect("the hint");
    assert_eq!(hint.info.label, "A hint");
    let below = |at: f32| row(at) + (24.0 - line) / 2.0 + line + 4.0;
    stands(hint.bounds, (hint.bounds.x, below(0.0)), 33.6);
    // The name has the room between the symbol and the note.
    let name = (12.0 + 22.0 + 6.0, text_at(&mut rig, "1 GB").x - 6.0);
    let middle = f32::midpoint(name.0, name.1);
    assert!((hint.bounds.center_x() - middle).abs() < 0.02);
    rig.hold(Point::new(60.0, mid(0.0)), Button::Left);
    rig.let_go(Button::Left);
    rig.write("x");
    assert!(tip(&mut rig).is_some(), "it stays");
    // Not over the symbol, the note, or above the line.
    for (x, y) in [(20.0, mid(0.0)), (220.0, mid(0.0)), (60.0, row(0.0) + 1.0)] {
        rig.point(Point::new(x, y));
        assert!(tip(&mut rig).is_none(), "at {x}, {y}");
    }

    // The button has its own, 4 below it and as near to the edge of the window as there is.
    let button = node(&mut rig, |one| one.info.label == "Eject").bounds;
    rig.point(button.center());
    let hint = tip(&mut rig).expect("the hint of the button");
    stands(hint.bounds, (hint.bounds.x, button.y + 20.9 + 4.0), 33.6);
    let right = (button.center_x() + hint.bounds.width / 2.0).min(240.0);
    assert!((hint.bounds.x + hint.bounds.width - right).abs() < 0.02);

    // What is cut in the middle has the card of the values.
    rig.resize((275.0, 300.0));
    rig.point(Point::new(60.0, mid(2.0)));
    let hint = tip(&mut rig).expect("the whole name");
    stands(hint.bounds, (hint.bounds.x, below(2.0)), line + 12.0);

    // On one line, however long.
    rig.resize((500.0, 300.0));
    rig.point(Point::new(60.0, mid(3.0)));
    let hint = tip(&mut rig).expect("the long hint");
    stands(hint.bounds, (hint.bounds.x, below(3.0)), 33.6);
    assert!(hint.bounds.width > 300.0 && hint.bounds.x >= 0.0);
}

#[test]
fn a_look_can_scroll_as_the_described_side_bar() {
    let mut rig = plain_rig();
    rig.app.sections[0].2 = (20..60).collect();
    rig.frame();
    let width = |rig: &mut Rig<App, Message>| node(rig, |one| one.info.label == "Row 23").bounds;
    let before = width(&mut rig);
    assert_eq!(before.width, 232.0, "the bar takes no room");
    rig.wheel(at(4), -1.0);
    rig.now += Duration::from_secs(1);
    rig.frame();
    let after = width(&mut rig);
    assert!(
        (before.y - after.y - 60.0).abs() < 0.02,
        "{before:?} {after:?}"
    );
    // The room above the first heading has gone with it: a row stands at the very edge.
    let first = |rig: &mut Rig<App, Message>| {
        let nodes: Vec<Node> = rig.result(tree()).expect("the controls");
        let rows = nodes
            .into_iter()
            .filter(|one| one.info.role == access::Role::Row);
        rows.map(|one| one.bounds.y).fold(f32::INFINITY, f32::min)
    };
    assert!(first(&mut rig) < 0.0);
}

fn described(app: &Facts) -> Element<'_, bool> {
    static CURSOR: std::sync::LazyLock<Chosen<Part<u8, String>>> =
        std::sync::LazyLock::new(Chosen::default);
    let open = app.0.unwrap_or_default();
    let rows = vec![
        Row::fact("Size", "2 KiB"),
        Row::fact("Name", "a name that is far too long for its room.txt"),
    ];
    let sections = [
        Section::new(0, "General", rows).open(open),
        Section::new(1, "Rights", vec![Row::fact("Owner", "anna")]).open(false),
    ];
    let facts = Sections::facts("Facts", sections, &CURSOR).look(plain_facts());
    Window::new(Column::new().push(facts.on_event(|_| true))).into()
}

#[test]
fn a_look_can_have_exactly_the_measures_of_the_described_inspector() {
    let update = |_: &mut Facts, _| Task::none();
    let mut rig = Rig::new((Some(true), 0.0), described, update, (300.0, 300.0));
    let line = 13.0 * 1.3;
    let title = (24.0 - line) / 2.0;
    stands(text_at(&mut rig, "General"), (28.0, 4.0 + title), line);
    let sign = text_at(&mut rig, "▾");
    assert!((sign.x - 8.0).abs() < 0.02, "at the left: {sign:?}");
    let first = 4.0 + 24.0 + 2.0;
    stands(text_at(&mut rig, "Size"), (8.0, first), line);
    stands(text_at(&mut rig, "2 KiB"), (128.0, first), line);
    let second = first + line + 2.0;
    stands(text_at(&mut rig, "Name"), (8.0, second), line);
    let rights = second + line + 2.0;
    stands(text_at(&mut rig, "Rights"), (28.0, rights + title), line);
    text_at(&mut rig, "▸");
    let all = node(&mut rig, |one| one.info.label == "Facts").bounds;
    stands(all, (0.0, 0.0), rights + 24.0 + 4.0);

    rig.point(Point::new(200.0, second + 8.0));
    let tip = node(&mut rig, |one| one.info.role == access::Role::Tooltip);
    assert_eq!(
        tip.info.label,
        "a name that is far too long for its room.txt"
    );
    stands(tip.bounds, (tip.bounds.x, second + line + 4.0), line + 12.0);
    // In the middle of the value it would reach beyond the window.
    assert!((tip.bounds.x + tip.bounds.width - 300.0).abs() < 0.02);
    // The label keeps its width.
    rig.resize((180.0, 300.0));
    assert!((text_at(&mut rig, "2 KiB").x - 128.0).abs() < 0.02);
}

#[test]
fn only_the_headings_of_the_described_inspector_are_bold() {
    let theme = Colors::LIGHT.theme("any");
    let update = |_: &mut Facts, _| Task::none();
    let mut facts = Rig::new((Some(true), 0.0), described, update, (300.0, 300.0));
    assert_eq!(facts.weight(&theme, "General"), Some(700));
    assert_eq!(facts.weight(&theme, "Size"), Some(400));
    let mut bar = plain_rig();
    assert_eq!(bar.weight(&theme, "▾ A"), Some(400));
}

#[test]
fn the_words_for_nothing_follow_the_look_whichever_comes_first() {
    fn view(look_first: &bool) -> Element<'_, ()> {
        static CURSOR: std::sync::LazyLock<Chosen<Part<u8, u8>>> =
            std::sync::LazyLock::new(Chosen::default);
        let bar = Sections::new("Places", [], &CURSOR);
        let look = plain().text(13, 20);
        let bar = if *look_first {
            bar.look(look).empty("Nothing")
        } else {
            bar.empty("Nothing").look(look)
        };
        Window::new(Column::new().push(bar)).into()
    }
    for look_first in [true, false] {
        let mut rig = Rig::new(look_first, view, |_, ()| Task::none(), (240.0, 300.0));
        let place = text_at(&mut rig, "Nothing");
        // 4 round the rows, then 6 above and 10 at the side.
        stands(place, (14.0, 10.0), 20.0 * 1.3);
    }
}

#[test]
fn what_is_quiet_and_the_line_above_the_facts_can_have_colours_of_the_program() {
    const RED: Color = Color::from_rgb(1.0, 0.0, 0.0);
    const BLUE: Color = Color::from_rgb(0.0, 0.0, 1.0);
    fn view(own: &bool) -> Element<'_, ()> {
        static CURSOR: std::sync::LazyLock<Chosen<Part<u8, String>>> =
            std::sync::LazyLock::new(Chosen::default);
        let look = if *own {
            plain_facts().quiet(|_| RED)
        } else {
            plain_facts()
        };
        let section = Section::new(0, "General", vec![Row::fact("IIII", "2")]);
        let facts = Sections::facts("Facts", [section], &CURSOR).look(look);
        let line = if *own { BLUE } else { Color::BLACK };
        crate::layout::beneath_line(text("Preview"), Some(facts.into()), move |_| line)
    }
    let theme = Colors::LIGHT.theme("any");
    for own in [true, false] {
        let mut rig = Rig::new(own, view, |_, ()| Task::none(), (300.0, 300.0));
        let dots = rig.picture(&theme, 1.0).1;
        let reddish = |dot: &[u8]| dot[0] > 200 && dot[1] < 100 && dot[2] < 100;
        assert_eq!(dots.chunks(4).any(reddish), own);
        let blue = dots.chunks(4).filter(|dot| dot[..3] == [0, 0, 255]).count();
        assert_eq!(
            blue,
            if own { 300 } else { 0 },
            "one line over the full width"
        );
    }
}

/// Many frames in which nothing else happens.
fn rest(rig: &mut Rig<App, Message>) {
    for _ in 0..60 {
        rig.now += Duration::from_millis(16);
        rig.frame();
    }
}

#[test]
fn a_heading_held_still_at_an_edge_scrolls_nothing_away() {
    for (rows, turns) in [(10, 0.0), (20, -7.0)] {
        for by_finger in [false, true] {
            let mut app = app();
            app.sections[0].2 = (20..20 + rows).collect();
            app.sections[1].2 = (50..80).collect();
            let mut rig = Rig::new(app, view, update, (240.0, 300.0));
            while turns < 0.0
                && !rig
                    .texts()
                    .iter()
                    .any(|(text, at)| text == "B" && at.y < 40.0)
            {
                rig.wheel(at(5), -0.5);
                rig.now += Duration::from_secs(1);
                rig.frame();
            }
            let place = rig.find("B");
            assert!(!(60.0..240.0).contains(&place.y), "near an edge: {place:?}");
            heard(&mut rig);
            let hold = |rig: &mut Rig<App, Message>| {
                if by_finger {
                    finger(rig, 1, "down", place);
                } else {
                    rig.hold(place, Button::Left);
                }
                wait(rig);
                rest(rig);
            };
            let end = |rig: &mut Rig<App, Message>, at| {
                if by_finger {
                    finger(rig, 1, "up", at);
                } else {
                    rig.let_go(Button::Left);
                }
            };
            hold(&mut rig);
            assert_eq!(rig.find("B"), place);
            end(&mut rig, place);
            assert_eq!(heard(&mut rig), []);

            // Once it was moved, the edge scrolls.
            hold(&mut rig);
            let on = place - iced_core::Vector::new(10.0, 0.0);
            if by_finger {
                finger(&mut rig, 1, "move", on);
            } else {
                rig.point(on);
            }
            rest(&mut rig);
            assert!(
                !rig.texts()
                    .iter()
                    .any(|(text, at)| text == "B" && at.contains(place))
            );
            end(&mut rig, on);
        }
    }
}

#[test]
fn a_heading_that_is_fixed_meanwhile_is_let_go() {
    let mut rig = rig();
    pick_up(&mut rig, A);
    rig.app.sections[0].1 = None;
    rig.frame();
    rig.app.sections[0].1 = Some(true);
    rig.frame();
    rig.point(at(B));
    assert_eq!(rig.interaction(), Interaction::Pointer);
    rig.let_go(Button::Left);
    assert_eq!(heard(&mut rig), []);
}

#[test]
fn all_of_a_row_that_opens_has_the_hand_but_not_its_button() {
    let mut rig = rig();
    let beside = Point::new(232.0, at(1).y);
    rig.point(beside);
    assert_eq!(rig.interaction(), Interaction::Pointer);
    let button = Point::new(216.0, at(1).y);
    rig.point(button);
    assert_eq!(rig.interaction(), Interaction::Pointer, "its own");
    rig.app.ejects = false;
    rig.frame();
    rig.point(button);
    assert_eq!(rig.interaction(), Interaction::Idle, "it does nothing");
    rig.click(beside);
    assert_eq!(heard(&mut rig), [open("A", 1)]);
}

#[test]
fn only_the_name_of_a_label_is_quiet() {
    let mut app = app();
    app.plain = true;
    app.sections = vec![("A", Some(true), vec![7, 8])];
    rcubes_test::load_font(crate::icon::FONT);
    let mut rig = Rig::new(app, view, update, (240.0, 300.0));
    let theme = Colors::LIGHT.theme("any");
    let (size, dots) = rig.picture(&theme, 1.0);
    // The darkest dot of a row between two places.
    let darkest = |top: usize, from: usize, to: usize| {
        let all = (top..top + 24).flat_map(|y| (from..to).map(move |x| (x, y)));
        let lights = all.map(|(x, y)| dots[(y * size.width as usize + x) * 4]);
        lights.min().expect("some dots")
    };
    assert!(darkest(28, 12, 34) < 100, "the symbol is drawn");
    assert_eq!(darkest(28, 12, 34), darkest(52, 12, 34), "the symbol");
    assert!(darkest(28, 40, 100) + 20 < darkest(52, 40, 100), "the name");
}

#[test]
fn the_look_says_when_the_button_acts() {
    for presses in [true, false] {
        let mut app = app();
        (app.plain, app.presses) = (true, presses);
        let mut rig = Rig::new(app, view, update, (240.0, 300.0));
        let place = node(&mut rig, |one| one.info.label == "Eject")
            .bounds
            .center();
        rig.hold(place, Button::Left);
        let now = heard(&mut rig);
        rig.let_go(Button::Left);
        let then = heard(&mut rig);
        let wanted = (vec![Message::Eject], vec![]);
        assert_eq!(if presses { (now, then) } else { (then, now) }, wanted);
        finger(&mut rig, 1, "down", place);
        assert_eq!(heard(&mut rig), [], "a finger may scroll");
        finger(&mut rig, 1, "up", place);
        assert_eq!(heard(&mut rig), [Message::Eject]);

        // While its work goes on nothing happens, and it looks the same.
        let theme = Colors::LIGHT.theme("any");
        rig.point(Point::new(100.0, 200.0));
        let before = rig.picture(&theme, 1.0);
        rig.app.ejects = false;
        rig.frame();
        assert!(rig.picture(&theme, 1.0) == before);
        rig.click(place);
        assert_eq!(heard(&mut rig), []);
    }
}

#[test]
fn a_row_can_be_shortened_where_others_are_cut_at_the_edge() {
    let mut rig = plain_rig();
    rig.app.sections[0].2 = vec![5, 11];
    rig.frame();
    let whole = "A name that is far too long for this column";
    rig.point(Point::new(100.0, 40.0));
    assert!(tip(&mut rig).is_none(), "cut at the edge");
    rig.point(Point::new(100.0, 64.0));
    assert_eq!(tip(&mut rig).expect("a hint").info.label, whole);
}

#[test]
fn what_is_below_is_as_high_as_whole_dots() {
    fn view(_: &()) -> Element<'_, ()> {
        static CURSOR: std::sync::LazyLock<Chosen<Part<u8, String>>> =
            std::sync::LazyLock::new(Chosen::default);
        let section = Section::new(0, "General", vec![Row::fact("Size", "2")]);
        let facts = Sections::facts("Facts", [section], &CURSOR).look(plain_facts());
        beneath(text("Preview"), Some(facts.into()))
    }
    for (height, top) in [(900.0, 849.0), (100.0, 67.0)] {
        let mut rig = Rig::new((), view, |(), ()| Task::none(), (300.0, height));
        let facts = node(&mut rig, |one| one.info.label == "Facts").bounds;
        // 4 + 24 + 2 + 16.9 + 4 = 50.9, or the third of 100.
        assert_eq!(facts.y, top);
    }
}

/// So many facts in the first section and two in the second, below a preview, in the exact look.
fn many(count: &usize) -> Element<'_, ()> {
    static CURSOR: std::sync::LazyLock<Chosen<Part<u8, String>>> =
        std::sync::LazyLock::new(Chosen::default);
    let long = "a long value that never has room beside its label.txt";
    let fact = |at| {
        Row::fact(
            format!("Label {at}"),
            if at == 1 { long } else { "24.12.2026" },
        )
    };
    let sections = [(0, "General", *count), (1, "Rights", 2)]
        .map(|(key, title, count)| Section::new(key, title, (0..count).map(fact).collect()));
    let facts = Sections::facts("Facts", sections, &CURSOR).look(plain_facts());
    beneath(iced_widget::space(), Some(facts.into()))
}

/// Whether there is a scroll bar at the right edge of the window, 10 wide.
fn has_bar(rig: &mut Rig<usize, ()>) -> bool {
    let theme = Colors::LIGHT.theme("any");
    let (size, dots) = rig.picture(&theme, 1.0);
    let width = size.width as usize;
    // Below the line above the facts.
    let last = (size.height as usize - 10) * width + width - 5;
    dots[last * 4..last * 4 + 3] != dots[..3]
}

#[test]
fn facts_that_fit_have_no_bar() {
    let wrong = (0..=10).filter(|count| {
        let mut rig = Rig::new(*count, many, |_, ()| Task::none(), (300.0, 900.0));
        has_bar(&mut rig)
    });
    assert_eq!(wrong.collect::<Vec<_>>(), Vec::<usize>::new());
    let mut rig = Rig::new(12, many, |_, ()| Task::none(), (300.0, 400.0));
    assert!(has_bar(&mut rig));
}

#[test]
fn what_ends_at_the_right_keeps_away_from_the_scroll_bar() {
    let end = |height| {
        let mut rig = Rig::new(12, many, |_, ()| Task::none(), (300.0, height));
        let value = text_at(
            &mut rig,
            "a long value that never has room beside its label.txt",
        );
        value.x + value.width
    };
    assert!(
        (274.0..=292.0).contains(&end(900.0)),
        "no bar: {}",
        end(900.0)
    );
    assert!(
        (262.0..=282.0).contains(&end(400.0)),
        "a bar: {}",
        end(400.0)
    );

    let mut rig = plain_rig();
    let button = |rig: &mut Rig<App, Message>| {
        let button = node(rig, |one| one.info.label == "Eject").bounds;
        button.x + button.width
    };
    assert!((button(&mut rig) - 228.0).abs() < 0.02, "no bar");
    rig.app.sections[0].2.extend(20..60);
    rig.frame();
    assert!((button(&mut rig) - 228.0).abs() < 0.02, "it stays");
    let note = text_at(&mut rig, "7 GB");
    assert!((note.x + note.width - 228.0).abs() < 0.02);
}

#[test]
fn the_texts_of_a_program_are_as_wide_as_iced_sets_them() {
    const WORDS: &str = "24.12.2026 To AVA. Yo.";
    let mut iced = Rig::new(
        (),
        |()| Column::with_children([13, 12].map(|size| text(WORDS).size(size).into())).into(),
        |(), ()| Task::none(),
        (400.0, 300.0),
    );
    let wanted: Vec<_> = iced.texts().iter().map(|(_, at)| at.width).collect();
    let mut facts = Rig::new(
        (),
        |()| {
            static CURSOR: std::sync::LazyLock<Chosen<Part<u8, String>>> =
                std::sync::LazyLock::new(Chosen::default);
            let row = Row::fact("Label", WORDS);
            let section = Section::new(0, "General", vec![row]);
            Sections::facts("Facts", [section], &CURSOR)
                .look(plain_facts())
                .into()
        },
        |(), ()| Task::none(),
        (400.0, 300.0),
    );
    let near = |found: Rectangle, wanted: f32| (found.width - wanted).abs() < 0.01;
    assert!(near(text_at(&mut facts, WORDS), wanted[0]));
    let mut bar = Rig::new(
        (),
        |()| {
            static CURSOR: std::sync::LazyLock<Chosen<Part<u8, u8>>> =
                std::sync::LazyLock::new(Chosen::default);
            let row = Row::new(0, "Name").note(WORDS);
            let section = Section::new(0, "Places", vec![row]);
            Sections::new("Places", [section], &CURSOR)
                .look(plain())
                .into()
        },
        |(), ()| Task::none(),
        (400.0, 300.0),
    );
    assert!(near(text_at(&mut bar, WORDS), wanted[1]));
}

#[test]
fn the_cards_of_the_described_hints_have_their_corners_and_shadows() {
    for (colors, dark) in [(Colors::LIGHT, false), (Colors::DARK, true)] {
        let theme = colors.theme("any");
        let of = |tip: look::Tooltip| {
            let card = tip.paint.style(&theme, ());
            let shadow = card.shadow;
            assert_eq!(card.border.width, 1.0);
            assert_eq!(card.border.color, Color::from(colors.get(Role::Border)));
            let numbers = [shadow.offset.y, shadow.blur_radius, shadow.color.a];
            (card.border.radius.top_left, numbers)
        };
        let (row, value) = if dark { (0.45, 0.5) } else { (0.16, 0.2) };
        assert_eq!(of(row_tip()), (6.0, [4.0, 12.0, row]));
        assert_eq!(of(value_tip()), (8.0, [8.0, 24.0, value]));
    }
}

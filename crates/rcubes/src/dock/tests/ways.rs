//! The ways of the keyboard and of the pointer when something in the window changes on the way.

use iced_widget::container;

use super::{
    App, Area, Button, Column, Dock, Element, Event, Input, Key, Length, Message as Usual,
    Modifiers, Named, Point, Rectangle, Rig, Side, Stop, Task, Vector, Window, access, button,
    column, opaque, rig, space, stack, stands, text_input, touch,
};
use crate::float::Popover;

struct Way {
    left: bool,
    right: bool,
    /// The buttons of the main part, with one of them out of sight.
    main: Vec<&'static str>,
    /// Two fields without an id before the dock, in its main part or behind it.
    fields: Option<usize>,
    texts: [String; 2],
    /// The buttons of the right column.
    column: Vec<&'static str>,
    /// Something is open: at the first button of the column, or over the whole window.
    panel: bool,
    question: bool,
    events: Vec<Event>,
    pressed: Vec<&'static str>,
    unused: usize,
}

impl Default for Way {
    fn default() -> Self {
        Self {
            left: false,
            right: true,
            main: vec!["Top", "Second"],
            fields: None,
            texts: Default::default(),
            column: vec!["Change", "Other"],
            panel: false,
            question: false,
            events: Vec::new(),
            pressed: Vec::new(),
            unused: 0,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Dock(Event),
    Text(usize, String),
    Press(&'static str),
    Close,
    Unused,
}

fn update(way: &mut Way, message: Message) -> Task<Message> {
    match message {
        Message::Dock(event) => way.events.push(event),
        Message::Text(at, text) => way.texts[at] = text,
        Message::Press("Change") => way.column[0] = "Changed",
        Message::Press("Open") => way.panel = true,
        Message::Press(what) => way.pressed.push(what),
        Message::Close => (way.panel, way.question) = (false, false),
        Message::Unused => way.unused += 1,
    }
    Task::none()
}

fn press<'a>(label: &'static str) -> Element<'a, Message> {
    let shown = button(label).on_press(Message::Press(label));
    Stop::button(shown, label, Some(Message::Press(label))).into()
}

fn view(way: &Way) -> Element<'_, Message> {
    let fields = |place| {
        (way.fields == Some(place)).then(|| {
            let field = |at: usize| {
                // no-label: only to see where the focus is
                text_input("", &way.texts[at]).on_input(move |text| Message::Text(at, text))
            };
            column![field(0), field(1)]
        })
    };
    let main = column![
        column(way.main.iter().copied().map(press)),
        fields(1),
        space().width(Length::Fill).height(2000),
    ];
    let mut buttons = way.column.iter().copied().map(press);
    let first = buttons.next().map(|first| {
        let panel = way.panel.then(|| press("Inside"));
        Popover::new(first, "Panel", panel, Message::Close)
    });
    let right = column![first, column(buttons)];
    let dock = Dock::new(iced_widget::scrollable(main), 100.0)
        .left(way.left.then(|| Column::new("Left", press("Home"), 100.0)))
        .right(way.right.then(|| Column::new("Right", right, 100.0)))
        .on_event(Message::Dock);
    let page = column![fields(0), container(dock).height(200), fields(2)];
    let question = way
        .question
        .then(|| opaque(Area::new(press("Yes"), "Question")));
    Window::new(stack![page, question]).into()
}

type Tested = Rig<Way, Message>;

fn open(way: Way) -> Tested {
    let rig = Rig::new(way, view, update, (500.0, 400.0));
    rig.unused(|event| {
        let escape = matches!(event, Input::Keyboard(key) if matches!(
            key,
            iced_core::keyboard::Event::KeyPressed { key: Key::Named(Named::Escape), .. }
        ));
        escape.then_some(Message::Unused)
    })
}

fn place(rig: &mut Tested, label: &str) -> Rectangle {
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let found = nodes.into_iter().find(|node| node.info.label == label);
    found.expect("it is in the view").bounds
}

fn focused(rig: &mut Tested) -> String {
    let nodes = rig.result(access::tree()).unwrap_or_default();
    let found = nodes.into_iter().find(|node| node.focused);
    found.map(|node| node.info.label).unwrap_or_default()
}

fn tab_to(rig: &mut Tested, label: &str) {
    for _ in 0..12 {
        rig.named(Named::Tab);
        if focused(rig) == label {
            return;
        }
    }
    panic!("Tab does not reach {label}");
}

fn told(rig: &Tested) -> Option<Option<Side>> {
    let focus = |event: &Event| match event {
        Event::Focus(side) => Some(*side),
        Event::Shown { .. } => None,
    };
    rig.app.events.iter().rev().find_map(focus)
}

#[test]
fn a_main_part_without_a_stop_gets_the_keyboard_back() {
    let bare = || {
        let main = Vec::new();
        open(Way {
            main,
            ..Way::default()
        })
    };
    let mut rig = bare();
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Change");
    rig.named(Named::Escape);
    assert_eq!((focused(&mut rig), told(&rig)), (String::new(), Some(None)));
    assert_eq!(rig.app.unused, 0, "the key is used");
    rig.named(Named::Escape);
    assert_eq!(rig.app.unused, 1, "now it is that of the program");

    for (modifiers, way) in [
        (Modifiers::empty(), ["Change", "Other", "", "Change"]),
        (Modifiers::SHIFT, ["Other", "Change", "", "Other"]),
    ] {
        let mut rig = bare();
        for expected in way {
            rig.press(Key::Named(Named::Tab), modifiers);
            assert_eq!(focused(&mut rig), expected);
            let side = (!expected.is_empty()).then_some(Side::Right);
            assert_eq!(told(&rig), Some(side));
        }
    }

    // A column with one stop alone, and what stands below the dock is not the main part.
    let mut rig = open(Way {
        main: Vec::new(),
        column: vec!["Other"],
        ..Way::default()
    });
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(told(&rig), Some(None));
    let mut rig = open(Way {
        main: Vec::new(),
        fields: Some(2),
        ..Way::default()
    });
    rig.named(Named::Tab);
    rig.named(Named::Escape);
    rig.write("x");
    assert_eq!(rig.app.texts, ["", ""]);
}

#[test]
fn a_field_without_a_name_is_the_same_wherever_the_columns_are() {
    for fields in 0..3 {
        for left in [false, true] {
            let mut rig = open(Way {
                left,
                main: Vec::new(),
                fields: Some(fields),
                ..Way::default()
            });
            // The program knows no name, so Tab leads there.
            let before = usize::from(left && fields > 0);
            let column = if fields == 2 { 2 } else { 0 };
            for _ in 0..=before + column {
                rig.named(Named::Tab);
            }
            rig.write("a");
            assert_eq!(rig.app.texts, ["a", ""], "{fields} {left}");
            if fields == 2 {
                rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
            } else {
                // Over the second field.
                tab_to(&mut rig, "Change");
            }
            let expected = if fields == 2 { ["ab", ""] } else { ["a", "b"] };
            (rig.app.left, rig.app.right) = (false, false);
            rig.frame();
            rig.write("b");
            assert_eq!(rig.app.texts, expected, "{fields} {left}");
        }
    }
}

#[test]
fn the_main_part_has_the_keyboard_when_the_control_of_before_is_gone() {
    for question in [false, true] {
        let mut rig = open(Way::default());
        tab_to(&mut rig, "Second");
        tab_to(&mut rig, "Change");
        rig.app.main = vec!["Top"];
        rig.frame();
        if question {
            rig.app.question = true;
            rig.frame();
            assert_eq!(focused(&mut rig), "Yes");
            rig.app.question = false;
        }
        rig.app.right = false;
        rig.frame();
        assert_eq!(focused(&mut rig), "Top", "question: {question}");
    }
    // Both in one step.
    let mut rig = open(Way::default());
    tab_to(&mut rig, "Second");
    tab_to(&mut rig, "Change");
    (rig.app.question, rig.app.right) = (true, false);
    rig.frame();
    rig.app.question = false;
    rig.frame();
    assert_eq!(focused(&mut rig), "Second");
}

#[test]
fn a_column_that_goes_does_not_scroll_the_main_part() {
    for goes in [false, true] {
        let mut rig = open(Way::default());
        tab_to(&mut rig, "Top");
        rig.wheel(Point::new(50.0, 100.0), -10.0);
        rig.frame();
        let before = place(&mut rig, "Top");
        rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
        assert_eq!(told(&rig), Some(Some(Side::Right)));
        if goes {
            rig.app.right = false;
            rig.frame();
            assert_eq!(focused(&mut rig), "Top");
            assert_eq!(seen(&mut rig), 0, "{before:?}");
        } else {
            rig.named(Named::Escape);
            assert_eq!(focused(&mut rig), "Top");
            assert_eq!(seen(&mut rig), 1, "Escape shows where it is");
        }
    }
}

/// How many of the words of the first button are in sight: a click there finds it or not.
fn seen(rig: &mut Tested) -> usize {
    let before = rig.app.pressed.len();
    rig.click(Point::new(20.0, 10.0));
    rig.app.pressed.len() - before
}

#[test]
fn the_keyboard_stays_in_a_column_that_changes() {
    let mut rig = open(Way::default());
    tab_to(&mut rig, "Change");
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "Changed", "the same place");
    assert_eq!(told(&rig), Some(Some(Side::Right)));
    rig.named(Named::Enter);
    assert_eq!(rig.app.pressed, ["Changed"]);

    // The last one goes: the one beside it has the keyboard.
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Other");
    rig.app.column.pop();
    rig.frame();
    assert_eq!(focused(&mut rig), "Changed");
    // One that is only elsewhere now keeps it.
    rig.app.column = vec!["Before", "Changed"];
    rig.frame();
    assert_eq!(focused(&mut rig), "Changed");
    // The way back is still that of before.
    rig.named(Named::Escape);
    assert_eq!(focused(&mut rig), "Second");

    // A column that has nothing left for it gives it back.
    tab_to(&mut rig, "Changed");
    rig.app.column.clear();
    rig.frame();
    assert_eq!(focused(&mut rig), "Second");
    assert_eq!(told(&rig), Some(None));
}

#[test]
fn a_column_that_changed_below_a_question_gets_the_keyboard_back() {
    let mut rig = open(Way::default());
    tab_to(&mut rig, "Change");
    rig.app.question = true;
    rig.frame();
    (rig.app.question, rig.app.column[0]) = (false, "Changed");
    rig.frame();
    assert_eq!(focused(&mut rig), "Changed");
    rig.named(Named::Escape);
    assert_eq!(focused(&mut rig), "Second");
}

#[test]
fn what_a_column_opened_is_part_of_it() {
    let mut rig = open(Way {
        column: vec!["Open", "Other"],
        ..Way::default()
    });
    tab_to(&mut rig, "Open");
    rig.app.events.clear();
    rig.named(Named::Enter);
    assert_eq!(focused(&mut rig), "Inside");
    rig.frame();
    assert_eq!(rig.app.events, [], "the column keeps the keyboard");
    rig.named(Named::Escape);
    assert_eq!(focused(&mut rig), "Open");
    rig.frame();
    assert_eq!(rig.app.events, []);
    rig.named(Named::Escape);
    assert_eq!(rig.app.events, [Event::Focus(None)]);
    // From the main part it is not that of a column.
    rig.app.events.clear();
    rig.app.question = true;
    rig.frame();
    assert_eq!(focused(&mut rig), "Yes");
    assert_eq!(rig.app.events, []);
    rig.app.question = false;
    rig.frame();
    // The column goes with what it opened.
    tab_to(&mut rig, "Open");
    rig.named(Named::Enter);
    rig.app.right = false;
    rig.frame();
    assert_eq!(focused(&mut rig), "Second");
    assert_eq!(told(&rig), Some(None));
}

#[test]
fn a_move_ends_when_its_column_goes() {
    for (by_width, by_keys) in [(false, false), (true, false), (false, true)] {
        let app = App {
            movable: Some(200.0),
            right: false,
            ..App::default()
        };
        let mut rig = rig(app, 1200.0);
        if by_keys {
            super::tab_to(&mut rig, "Places and files");
            rig.named(Named::ArrowRight);
        } else {
            let grip = Point::new(204.0, 300.0);
            rig.hold(grip, Button::Left);
            rig.point(grip + Vector::new(50.0, 0.0));
        }
        assert_eq!(rig.app.stored, 0);
        if by_width {
            rig.resize((500.0, 400.0));
        } else {
            rig.app.left = false;
            rig.frame();
        }
        assert_eq!(stands(&mut rig), (false, false));
        assert_eq!(rig.app.stored, 1, "{by_width} {by_keys}");
        rig.let_go(Button::Left);
        rig.app.left = true;
        rig.resize((1300.0, 400.0));
        assert_eq!(rig.app.stored, 1);
        // Without a change there is nothing to store.
        rig.app.left = false;
        rig.frame();
        assert_eq!(rig.app.stored, 1);
    }
}

#[test]
fn one_border_after_the_other() {
    struct Two([f32; 2]);
    fn both(two: &Two) -> Element<'_, (usize, f32)> {
        let column = |side: usize| {
            let label = ["Left", "Right"][side];
            let column = Column::new(label, label, two.0[side]);
            column.movable(label, 50.0..=300.0, move |width| (side, width))
        };
        Dock::new("Files", 100.0)
            .left(column(0))
            .right(column(1))
            .into()
    }
    let update = |two: &mut Two, (side, width): (usize, f32)| {
        two.0[side] = width;
        Task::none()
    };
    let grips = [Point::new(104.0, 100.0), Point::new(396.0, 100.0)];
    for first in [0, 1] {
        let mut rig = Rig::new(Two([100.0; 2]), both, update, (500.0, 200.0));
        let down = |id, position| {
            let id = touch::Finger(id);
            Input::Touch(touch::Event::FingerPressed { id, position })
        };
        let moved = |id, position| {
            let id = touch::Finger(id);
            Input::Touch(touch::Event::FingerMoved { id, position })
        };
        rig.send(down(1, grips[first]));
        rig.send(down(2, grips[1 - first]));
        rig.send(moved(2, Point::new(250.0, 100.0)));
        assert_eq!(rig.app.0, [100.0; 2], "first: {first}");
        rig.send(moved(1, Point::new(250.0, 100.0)));
        assert_eq!(rig.app.0[1 - first], 100.0);
        assert!(rig.app.0[first] > 200.0);
    }
}

#[test]
fn nothing_is_pressed_where_nothing_is_drawn() {
    fn full(_: &App) -> Element<'_, Usual> {
        let all = button(space().width(Length::Fill).height(Length::Fill));
        Dock::new("Files", 100.0)
            .left(Column::new(
                "Places",
                all.on_press(Usual::Press("all")),
                100.0,
            ))
            .look(crate::look::Dock::default().padding(0))
            .into()
    }
    let mut rig = Rig::new(App::default(), full, super::update, (300.0, 60.0));
    for at in [(2.0, 30.0), (98.0, 30.0), (50.0, 2.0), (50.0, 58.0)] {
        rig.click(at.into());
        assert_eq!(rig.app.pressed.len(), 0, "{at:?}");
    }
    rig.click(Point::new(50.0, 30.0));
    assert_eq!(rig.app.pressed, ["all"]);
}

#[test]
fn a_look_may_let_the_content_come_close_to_the_edge() {
    use iced_core::{Border, Color};
    use iced_widget::container::Style;

    fn full(_: &App) -> Element<'_, Usual> {
        let loud = button(space().width(Length::Fill).height(Length::Fill));
        // fixed-colour: only to see it in the picture
        let loud = loud.style(|_, _| button::Style::default().with_background(Color::BLACK));
        // fixed-colour: the same
        let look = crate::look::Dock::new(|_, _| Style {
            border: Border::default().rounded(6).width(1),
            ..Style::default().background(Color::WHITE)
        });
        Dock::new("Files", 100.0)
            .left(Column::new(
                "Places",
                loud.on_press(Usual::Press("all")),
                100.0,
            ))
            .look(look.padding(1).inset(1.0))
            .into()
    }
    let mut rig = Rig::new(App::default(), full, super::update, (300.0, 60.0));
    let theme = crate::theme::Colors::LIGHT.theme("Light");
    let (size, dots) = rig.picture(&theme, 1.0);
    let black = |x: u32, y: u32| {
        let from = ((y * size.width + x) * 4) as usize;
        dots[from..from + 3].iter().all(|part| *part < 40)
    };
    assert!(black(1, 30) && black(98, 30) && black(50, 1));
    rig.click(Point::new(1.5, 30.0));
    assert_eq!(rig.app.pressed.len(), 1);
    rig.click(Point::new(0.5, 30.0));
    assert_eq!(rig.app.pressed.len(), 1);
}

#[test]
fn the_program_may_light_an_edge_and_the_look_knows_the_side() {
    use iced_core::Color;
    use iced_widget::container::Style;

    struct Lit(Option<Side>);
    fn both(lit: &Lit) -> Element<'_, ()> {
        let look = crate::look::Dock::new(|_, status| {
            // fixed-colour: only to tell them apart in the picture
            Style::default().background(match (status.side, status.focused) {
                (Side::Left, false) => Color::from_rgb8(10, 0, 0),
                (Side::Left, true) => Color::from_rgb8(20, 0, 0),
                (Side::Right, false) => Color::from_rgb8(30, 0, 0),
                (Side::Right, true) => Color::from_rgb8(40, 0, 0),
            })
        });
        let column = |side| Column::new("Places", "", 100.0).active(lit.0 == Some(side));
        Dock::new("Files", 100.0)
            .left(column(Side::Left))
            .right(column(Side::Right))
            .look(look)
            .into()
    }
    for (lit, expected) in [
        (None, [10, 30]),
        (Some(Side::Left), [20, 30]),
        (Some(Side::Right), [10, 40]),
    ] {
        let mut rig = Rig::new(Lit(lit), both, |_, ()| Task::none(), (400.0, 60.0));
        let theme = crate::theme::Colors::LIGHT.theme("Light");
        let (size, dots) = rig.picture(&theme, 1.0);
        let red = |x: u32| dots[((30 * size.width + x) * 4) as usize];
        assert_eq!([red(50), red(350)], expected);
    }
}

#[test]
fn what_is_dragged_in_a_column_goes_on_outside() {
    fn slide(_: &App) -> Element<'_, Usual> {
        let slider = iced_widget::slider(0.0..=100.0, 50.0, Usual::Width);
        Dock::new("Files", 100.0)
            .left(Column::new("Places", slider, 100.0))
            .into()
    }
    let mut rig = Rig::new(App::default(), slide, super::update, (300.0, 60.0));
    rig.hold(Point::new(50.0, 16.0), Button::Left);
    rig.point(Point::new(250.0, 40.0));
    assert_eq!(rig.app.movable, Some(100.0));
}

#[test]
fn a_control_that_gives_up_the_keyboard_itself_does_not_get_it_back() {
    use crate::float::Combo;
    use crate::look;

    struct Filter {
        kinds: Vec<String>,
        kind: Option<String>,
    }
    fn view(filter: &Filter) -> Element<'_, String> {
        let press = |label: &'static str| {
            let message = String::new();
            Stop::button(button(label), label, Some(message))
        };
        let field = look::Field::new(iced_widget::text_input::default);
        let list = look::Menu::new(look::MenuStyle::of);
        let kind = Combo::new("Kind", &filter.kinds, filter.kind.clone(), |kind| kind)
            .look(look::Combo::new(field, list).eager());
        let right = column![kind, press("Other")];
        let dock = Dock::new(column![press("Top"), press("Second")], 100.0);
        Window::new(dock.right(Column::new("Right", right, 200.0))).into()
    }
    let update = |filter: &mut Filter, kind: String| {
        filter.kind = Some(kind);
        Task::none()
    };
    let named = |rig: &mut Rig<Filter, String>, label: &str| {
        let nodes = rig.result(access::tree()).unwrap_or_default();
        nodes.into_iter().find(|node| node.info.label == label)
    };
    for key in [Named::Enter, Named::Escape] {
        let filter = Filter {
            kinds: ["Text", "Picture"].map(str::to_owned).to_vec(),
            kind: None,
        };
        let mut rig = Rig::new(filter, view, update, (500.0, 400.0));
        for _ in 0..3 {
            rig.named(Named::Tab);
        }
        let open = |rig: &mut Rig<Filter, String>| {
            named(rig, "Kind").and_then(|node| node.info.state.expanded)
        };
        assert_eq!(open(&mut rig), Some(true));
        rig.named(Named::ArrowDown);
        rig.named(key);
        assert_eq!(rig.app.kind.is_some(), key == Named::Enter);
        for _ in 0..3 {
            assert_eq!(open(&mut rig), Some(false), "{key:?}");
            rig.frame();
        }
        let second = named(&mut rig, "Second").expect("a button");
        assert!(second.focused, "{key:?}");
    }
}

#[test]
fn a_place_of_a_column_is_only_in_that_column() {
    struct Both {
        columns: [Vec<&'static str>; 2],
        stand: [bool; 2],
        question: bool,
    }
    fn view(both: &Both) -> Element<'_, usize> {
        let press = |label: &'static str, side: usize| -> Element<'_, usize> {
            Stop::button(button(label), label, Some(side)).into()
        };
        let part = |side: usize| {
            let buttons = both.columns[side].iter().map(|label| press(label, side));
            let content = column(buttons);
            both.stand[side].then(|| Column::new(["Left", "Right"][side], content, 100.0))
        };
        let dock = Dock::new(press("Main", 2), 100.0)
            .left(part(0))
            .right(part(1));
        let question = both
            .question
            .then(|| opaque(Area::new(press("Yes", 3), "Question")));
        Window::new(stack![dock, question]).into()
    }
    let update = |both: &mut Both, side: usize| {
        match side {
            0 | 1 => both.stand[side] = false,
            3 => (both.question, both.stand[1]) = (false, false),
            _ => {}
        }
        Task::none()
    };
    let open = || {
        let both = Both {
            columns: [vec!["Close"], vec!["Close", "Other"]],
            stand: [true; 2],
            question: false,
        };
        let mut rig = Rig::new(both, view, update, (500.0, 200.0));
        for _ in 0..3 {
            rig.named(Named::Tab);
        }
        rig
    };
    let place = |rig: &mut Rig<Both, usize>| {
        let nodes = rig.result(access::tree()).unwrap_or_default();
        let on = nodes.into_iter().find(|node| node.focused);
        on.map(|node| (node.info.label, node.bounds.x > 300.0))
    };
    let main = Some(("Main".to_owned(), false));
    let mut rig = open();
    assert_eq!(place(&mut rig), Some(("Close".to_owned(), true)));
    rig.named(Named::Enter);
    assert_eq!(rig.app.stand, [true, false]);
    assert_eq!(place(&mut rig), main);
    rig.named(Named::Enter);
    assert_eq!(rig.app.stand, [true, false]);

    // It goes with a question.
    let mut rig = open();
    rig.app.question = true;
    rig.frame();
    rig.named(Named::Enter);
    assert_eq!(rig.app.stand, [true, false]);
    assert_eq!(place(&mut rig), main);

    // Another order in the same column, and then the control is gone.
    let mut rig = open();
    rig.app.columns[1] = vec!["Other", "Close"];
    rig.frame();
    assert_eq!(place(&mut rig), Some(("Close".to_owned(), true)));
    rig.app.columns[1] = vec!["Other"];
    rig.frame();
    assert_eq!(place(&mut rig), Some(("Other".to_owned(), true)));
}

#[test]
fn a_tap_into_a_list_of_a_column_knows_the_way_back() {
    use crate::list::{Chosen, Keys, List};

    #[derive(Default)]
    struct Rows(Chosen<usize>, bool);
    fn view(rows: &Rows) -> Element<'_, usize> {
        let press = |label: &'static str| Stop::button(button(label), label, Some(0));
        let list = List::new(
            "Rows",
            Keys::new(5, |row| row),
            &rows.0,
            |row| row.to_string(),
            |row| iced_widget::text(row).into(),
        );
        let right = (!rows.1).then(|| Column::new("Right", list.on_event(|_| 0), 100.0));
        let main = column![press("Top"), press("Second")];
        Window::new(Dock::new(main, 100.0).right(right)).into()
    }
    let at = Point::new(450.0, 20.0);
    let touch = |event: fn(touch::Finger, Point) -> touch::Event| {
        Input::Touch(event(touch::Finger(1), Point::new(450.0, 20.0)))
    };
    for goes in [false, true] {
        let mut rig = Rig::new(Rows::default(), view, |_, _| Task::none(), (500.0, 200.0));
        let on = |rig: &mut Rig<Rows, usize>| {
            let nodes = rig.result(access::tree()).unwrap_or_default();
            let on = nodes.into_iter().find(|node| node.focused);
            on.map(|node| node.info.label).unwrap_or_default()
        };
        rig.named(Named::Tab);
        rig.named(Named::Tab);
        assert_eq!(on(&mut rig), "Second");
        rig.point(at);
        rig.send(touch(|id, position| touch::Event::FingerPressed {
            id,
            position,
        }));
        rig.send(touch(|id, position| touch::Event::FingerLifted {
            id,
            position,
        }));
        assert_ne!(on(&mut rig), "Second");
        if goes {
            rig.app.1 = true;
            rig.frame();
        } else {
            rig.named(Named::Escape);
        }
        assert_eq!(on(&mut rig), "Second", "goes: {goes}");
    }
}

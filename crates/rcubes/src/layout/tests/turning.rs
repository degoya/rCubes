//! Steps, and the wizard that turns from one page to the next.

use iced_core::touch;
use iced_core::widget::operation::{Focusable, Operation};
use iced_core::{Rectangle, widget::Id};

use super::{left, nodes, wait};
use crate::access::{Info, Role};
use crate::input::{checkbox, field};
use crate::layout::{Step, Steps, Wizard, over, question, steps, wizard};
use crate::theme::{Colors, Density};
use iced_core::Length;
use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::{Event, Point, mouse};
use iced_runtime::Task;
use iced_widget::{column, container, space, text};
use rcubes_test::{Element, Rig, load_font};

const NAMES: [&str; 4] = ["Welcome", "Folder", "Options", "Check"];

#[derive(Default)]
struct App {
    step: usize,
    name: String,
    beside: String,
    copies: bool,
    asks: bool,
    left: bool,
    page: bool,
    fault: bool,
    sent: Vec<Message>,
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Next,
    Back,
    To(usize),
    Name(String),
    Beside(String),
    Copies(bool),
    Answer,
    Finish,
    Cancel,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message.clone() {
        Message::Next => app.step += 1,
        Message::Back => app.step -= 1,
        Message::To(step) => app.step = step,
        Message::Name(name) => app.name = name,
        Message::Beside(words) => app.beside = words,
        Message::Copies(copies) => app.copies = copies,
        Message::Answer => {
            app.asks = false;
            app.step += 1;
        }
        Message::Finish | Message::Cancel => {}
    }
    app.sent.push(message);
    Task::none()
}

fn all(app: &App) -> Steps<Message> {
    let all = NAMES.into_iter().enumerate().map(|(at, name)| {
        let step = Step::new(name).on_press(Message::To(at));
        if app.fault && at == 1 {
            step.fault("The folder is gone")
        } else if at < app.step {
            step.done("done")
        } else {
            step
        }
    });
    let place = format!("Step {} of {}", app.step + 1, NAMES.len());
    steps("New project", all, app.step, place)
}

fn shown(app: &App) -> Wizard<'_, Message> {
    let page: Element<'_, Message> = match app.step {
        0 => text("This leads through it.").into(),
        1 => column![
            field("Name", &app.name).on_input(Message::Name),
            space().height(400),
            "The end",
        ]
        .into(),
        2 => column![
            field("Name", &app.beside).on_input(Message::Beside),
            checkbox("Copies", app.copies, Some(Message::Copies(!app.copies))),
        ]
        .into(),
        _ => text("All is there.").into(),
    };
    let missing = app.step == 1 && app.name.is_empty();
    let mut shown = wizard(all(app), page)
        .back("Back", (app.step > 0).then_some(Message::Back))
        .cancel("Cancel", Message::Cancel)
        .missing(missing.then(|| "Give it a name.".to_owned()));
    if app.step < 3 {
        shown = shown.next("Next", Some(Message::Next));
    } else {
        shown = shown.finish("Finish", Some(Message::Finish));
    }
    if app.left { shown.at_left() } else { shown }
}

fn view(app: &App) -> Element<'_, Message> {
    let (page, open): (Element<'_, Message>, Option<Element<'_, Message>>) = if app.page {
        let beside = field("Beside", &app.beside).on_input(Message::Beside);
        let page = column![beside, shown(app)].spacing(8);
        (container(page).padding(8).into(), None)
    } else {
        let dialog = shown(app)
            .dialog("New project")
            .close("Close", Message::Cancel);
        (
            space().width(Length::Fill).height(Length::Fill).into(),
            Some(dialog.into()),
        )
    };
    let asks = app.asks.then(|| {
        let buttons = crate::layout::Buttons::new().accept("Yes", Some(Message::Answer));
        question("Go on?", "It was changed.")
            .buttons(buttons)
            .into()
    });
    crate::focus::Window::new(over(page, open.into_iter().chain(asks))).into()
}

fn rig(app: App) -> Rig<App, Message> {
    load_font(crate::icon::FONT);
    Rig::new(app, view, update, (800.0, 600.0))
}

/// Everything that has the focus, stops and fields of iced alike.
#[derive(Default)]
struct Count(usize);

impl Operation<usize> for Count {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation<usize>)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        self.0 += usize::from(state.is_focused());
    }

    fn finish(&self) -> iced_core::widget::operation::Outcome<usize> {
        iced_core::widget::operation::Outcome::Some(self.0)
    }
}

fn focused(rig: &mut Rig<App, Message>) -> String {
    let label = super::focused(rig);
    let count = rig.result(Count::default()).unwrap_or_default();
    assert_eq!(count, usize::from(!label.is_empty()), "{label}");
    label
}

fn info(rig: &mut Rig<App, Message>, role: Role, label: &str) -> Option<Info> {
    let all = nodes(rig).into_iter().map(|node| node.info);
    let mut all = all.filter(|info| info.role == role && info.label == label);
    let first = all.next();
    assert!(all.next().is_none(), "only one {label}");
    first
}

fn click(rig: &mut Rig<App, Message>, role: Role, label: &str) {
    let node = nodes(rig)
        .into_iter()
        .find(|node| node.info.role == role && node.info.label == label);
    rig.click(node.expect(label).bounds.center());
}

fn tab_to(rig: &mut Rig<App, Message>, label: &str) {
    for _ in 0..12 {
        if focused(rig) == label {
            return;
        }
        rig.named(Named::Tab);
    }
    panic!("Tab does not reach {label}");
}

#[test]
fn the_keyboard_goes_into_each_page() {
    for page in [false, true] {
        let mut rig = rig(App {
            page,
            name: "Letters".into(),
            ..App::default()
        });
        if page {
            assert_eq!(focused(&mut rig), "", "nothing begins by itself");
        } else {
            assert_eq!(focused(&mut rig), "Welcome", "the heading");
        }
        tab_to(&mut rig, "Next");
        rig.named(Named::Enter);
        assert_eq!((rig.app.step, focused(&mut rig)), (1, "Name".into()));
        rig.write("!");
        assert!(rig.app.name.contains('!') && rig.app.name.contains("Letters"));
        wait();
        click(&mut rig, Role::Button, "Next");
        assert_eq!((rig.app.step, focused(&mut rig)), (2, "Name".into()));
        rig.write("b");
        assert_eq!(rig.app.beside, "b", "the field of the new page");
        tab_to(&mut rig, "Next");
        rig.named(Named::Enter);
        assert_eq!((rig.app.step, focused(&mut rig)), (3, "Check".into()));
        // Back with a step that is done.
        wait();
        click(&mut rig, Role::Step, "Folder");
        assert_eq!((rig.app.step, focused(&mut rig)), (1, "Name".into()));
        assert!(rig.app.name.contains("Letters"), "what was typed is there");
        tab_to(&mut rig, "Back");
        rig.named(Named::Space);
        assert_eq!((rig.app.step, focused(&mut rig)), (0, "Welcome".into()));
    }
}

#[test]
fn enter_on_a_heading_goes_on_and_only_there() {
    let mut rig = rig(App::default());
    rig.named(Named::Space);
    assert_eq!(rig.app.step, 0);
    rig.named(Named::Enter);
    assert_eq!((rig.app.step, focused(&mut rig)), (1, "Name".into()));
    rig.named(Named::Enter);
    assert_eq!(rig.app.step, 1, "a field answers to the program");
    // A page with controls has them alone for Tab.
    for _ in 0..12 {
        rig.named(Named::Tab);
        assert_ne!(focused(&mut rig), "Folder");
    }
    rig.app.step = 3;
    rig.frame();
    assert_eq!(focused(&mut rig), "Check");
    rig.named(Named::Enter);
    assert_eq!(rig.app.sent, [Message::Next, Message::Finish]);
}

#[test]
fn a_held_key_turns_one_page() {
    let mut rig = rig(App::default());
    let press = |repeat| {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Enter),
            modified_key: Key::Named(Named::Enter),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Enter),
            location: keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat,
        })
    };
    rig.app.step = 2;
    rig.frame();
    tab_to(&mut rig, "Next");
    rig.send(press(false));
    for _ in 0..5 {
        rig.send(press(true));
    }
    assert_eq!(rig.app.sent, [Message::Next], "not Finish on the heading");
}

#[test]
fn the_second_click_of_a_double_click_does_not_turn_on() {
    let mut rig = rig(App {
        step: 2,
        ..App::default()
    });
    wait();
    let node = nodes(&mut rig).into_iter();
    let mut next = node.filter(|node| node.info.label == "Next");
    let next = next.next_back();
    let at = next.unwrap().bounds.center();
    rig.click(at);
    rig.click(at);
    let id = touch::Finger(0);
    rig.send(Event::Touch(touch::Event::FingerPressed {
        id,
        position: at,
    }));
    rig.send(Event::Touch(touch::Event::FingerLifted {
        id,
        position: at,
    }));
    assert_eq!(rig.app.sent, [Message::Next]);
    wait();
    rig.click(at);
    assert_eq!(rig.app.sent, [Message::Next, Message::Finish]);
}

#[test]
fn what_is_missing_disables_next_and_is_said() {
    let mut rig = rig(App {
        step: 1,
        ..App::default()
    });
    let next = info(&mut rig, Role::Button, "Next").unwrap();
    assert!(next.state.disabled);
    assert_eq!(next.description.as_deref(), Some("Give it a name."));
    assert!(info(&mut rig, Role::Status, "Give it a name.").is_some());
    assert!(super::seen(&mut rig, "Give it a name."));
    let back = info(&mut rig, Role::Button, "Back").unwrap();
    assert_eq!((back.state.disabled, back.description), (false, None));
    wait();
    click(&mut rig, Role::Button, "Next");
    assert_eq!(rig.app.sent, []);
    let before = left(&mut rig, "Next");
    tab_to(&mut rig, "Name");
    rig.write("a");
    assert!(!info(&mut rig, Role::Button, "Next").unwrap().state.disabled);
    assert_eq!(info(&mut rig, Role::Status, "Give it a name."), None);
    assert_eq!(left(&mut rig, "Next"), before);
    assert_eq!(focused(&mut rig), "Name", "the page is still the same");
    rig.write("b");
    assert_eq!(rig.app.name, "ab");
}

/// "Overwrite?" stands above the wizard, and its answer turns the page.
#[test]
fn a_page_that_turned_below_a_question_has_the_keyboard_after_it() {
    let mut rig = rig(App {
        step: 1,
        name: "a".into(),
        ..App::default()
    });
    tab_to(&mut rig, "Next");
    rig.app.asks = true;
    rig.frame();
    assert_eq!(focused(&mut rig), "Yes");
    rig.named(Named::Enter);
    assert_eq!((rig.app.step, focused(&mut rig)), (2, "Name".into()));
    // The page turns first, and the question goes later.
    rig.app.asks = true;
    rig.frame();
    rig.app.step = 3;
    rig.frame();
    assert_eq!(focused(&mut rig), "Yes");
    rig.app.asks = false;
    rig.frame();
    assert_eq!(focused(&mut rig), "Check");
}

#[test]
fn a_page_that_turns_by_itself_does_not_take_the_focus_from_elsewhere() {
    let mut rig = rig(App {
        page: true,
        ..App::default()
    });
    tab_to(&mut rig, "Beside");
    rig.app.step = 2;
    rig.frame();
    assert_eq!(focused(&mut rig), "Beside");
    rig.write("x");
    assert_eq!(rig.app.beside, "x");
}

#[test]
fn a_new_page_begins_at_its_top() {
    let mut rig = rig(App {
        step: 1,
        name: "a".into(),
        ..App::default()
    });
    let theme = Colors::LIGHT.theme("light");
    let top = rig.picture(&theme, 1.0).1;
    rig.wheel(Point::new(400.0, 300.0), -100.0);
    assert_ne!(rig.picture(&theme, 1.0).1, top);
    rig.app.step = 2;
    rig.frame();
    rig.app.step = 1;
    rig.frame();
    assert!(rig.picture(&theme, 1.0).1 == top);
}

#[test]
fn escape_and_the_cross_leave_it() {
    for step in [0, 1] {
        let mut rig = rig(App {
            step,
            ..App::default()
        });
        rig.named(Named::Escape);
        assert_eq!(rig.app.sent, [Message::Cancel]);
        wait();
        click(&mut rig, Role::Button, "Close");
        assert_eq!(rig.app.sent.len(), 2);
    }
}

#[test]
fn a_step_says_what_it_is() {
    let mut rig = rig(App {
        step: 2,
        fault: true,
        ..App::default()
    });
    let all = info(&mut rig, Role::Steps, "New project").unwrap();
    assert_eq!(all.state.value.as_deref(), Some("Step 3 of 4"));
    let step = |rig: &mut _, name| info(rig, Role::Step, name).unwrap().state;
    let done = step(&mut rig, "Welcome");
    assert_eq!(done.value.as_deref(), Some("done"));
    assert_eq!((done.position, done.checked), (Some((1, 4)), Some(false)));
    let fault = step(&mut rig, "Folder");
    assert_eq!(fault.value.as_deref(), Some("The folder is gone"));
    assert_eq!((fault.position, fault.invalid), (Some((2, 4)), true));
    assert_eq!(step(&mut rig, "Options").checked, Some(true));
    assert_eq!(step(&mut rig, "Check").value, None);
    // One that is to come does nothing.
    wait();
    click(&mut rig, Role::Step, "Check");
    click(&mut rig, Role::Step, "Options");
    assert_eq!(rig.app.sent, []);
}

#[test]
fn a_finger_leads_back_and_what_can_be_pressed_is_large_enough() {
    for density in Density::ALL {
        assert!(density.control() >= 24.0);
    }
    for at_left in [false, true] {
        let mut rig = rig(App {
            step: 2,
            left: at_left,
            ..App::default()
        });
        wait();
        for node in nodes(&mut rig) {
            if matches!(node.info.role, Role::Step | Role::Button) {
                let size = node.bounds.size();
                assert!(size.width >= 24.0 && size.height >= 24.0, "{node:?}");
            }
        }
        let mut step = nodes(&mut rig).into_iter();
        let step = step.find(|node| node.info.role == Role::Step);
        let at = step.unwrap().bounds.center();
        let id = touch::Finger(0);
        rig.send(Event::Touch(touch::Event::FingerPressed {
            id,
            position: at,
        }));
        rig.send(Event::Touch(touch::Event::FingerLifted {
            id,
            position: at,
        }));
        assert_eq!(rig.app.sent, [Message::To(0)]);
    }
}

#[test]
fn the_arrows_go_between_the_steps_that_are_done() {
    let mut rig = rig(App {
        step: 3,
        ..App::default()
    });
    tab_to(&mut rig, "Welcome");
    rig.named(Named::ArrowRight);
    assert_eq!(focused(&mut rig), "Folder");
    rig.named(Named::ArrowLeft);
    rig.named(Named::ArrowLeft);
    assert_eq!(focused(&mut rig), "Options", "round the end");
}

#[test]
fn a_narrow_window_has_words_in_place_of_the_steps() {
    let steps = |rig: &mut Rig<App, Message>| {
        let all = nodes(rig).into_iter();
        all.filter(|node| node.info.role == Role::Step).count()
    };
    for at_left in [false, true] {
        let mut rig = rig(App {
            step: 3,
            left: at_left,
            ..App::default()
        });
        let is_beside = |rig: &mut Rig<App, Message>| left(rig, "Finish") > 300.0;
        assert_eq!(steps(&mut rig), 4);
        assert!(is_beside(&mut rig));
        assert!(!super::seen(&mut rig, "Step 4 of 4"));
        tab_to(&mut rig, "Folder");
        rig.resize((340.0, 600.0));
        rig.frame();
        assert_eq!(steps(&mut rig), 0);
        assert!(super::seen(&mut rig, "Step 4 of 4"));
        assert_eq!(focused(&mut rig), "", "what is gone has no keyboard");
        rig.named(Named::Tab);
        rig.resize((800.0, 600.0));
        rig.frame();
        assert_eq!(steps(&mut rig), 4);
        assert_ne!(focused(&mut rig), "Folder");
    }
}

#[test]
fn nothing_is_cut_in_low_and_narrow_windows() {
    for at_left in [false, true] {
        for step in 0..4 {
            let mut rig = rig(App {
                step,
                left: at_left,
                ..App::default()
            });
            for size in [
                (1280.0, 800.0),
                (853.0, 533.0),
                (640.0, 400.0),
                (683.0, 384.0),
                (640.0, 260.0),
                (320.0, 480.0),
            ] {
                rig.resize(size);
                rig.frame();
                for node in nodes(&mut rig) {
                    if !matches!(node.info.role, Role::Step | Role::Steps | Role::Button) {
                        continue;
                    }
                    let end = node.bounds.position() + iced_core::Vector::from(node.bounds.size());
                    let inside = node.bounds.x >= 0.0 && node.bounds.y >= 0.0;
                    assert!(
                        inside && end.x <= size.0 && end.y <= size.1,
                        "{size:?} {node:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_buttons_stay_where_they_are() {
    let place = |step| {
        let mut rig = rig(App {
            step,
            name: "a".into(),
            ..App::default()
        });
        let all = nodes(&mut rig).into_iter();
        let mut all = all.filter(|node| node.info.label == "Next");
        all.next().unwrap().bounds
    };
    assert_eq!((place(0), place(1)), (place(1), place(2)));
    let mut rig = rig(App::default());
    let order = ["Back", "Next", "Cancel"].map(|label| left(&mut rig, label));
    assert!(order.is_sorted(), "{order:?}");
}

#[test]
fn it_rests_and_the_pointer_shows_what_leads_back() {
    let mut rig = rig(App {
        step: 3,
        ..App::default()
    });
    assert_eq!(rig.restless(), None);
    let all = nodes(&mut rig);
    let at = |name| {
        let mut all = all.iter();
        let node = all.find(|node| node.info.role == Role::Step && node.info.label == name);
        node.unwrap().bounds.center()
    };
    rig.point(at("Folder"));
    assert_eq!(rig.interaction(), mouse::Interaction::Pointer);
    rig.point(at("Check"));
    assert_ne!(rig.interaction(), mouse::Interaction::Pointer);
}

#[test]
fn steps_without_a_wizard() {
    fn view((count, upright): &(usize, bool)) -> Element<'_, ()> {
        let all = (0..*count).map(|at| Step::<()>::new(format!("{at}")));
        let all = steps("All", all, 7, "Nowhere");
        if *upright { all.upright() } else { all }.into()
    }
    for count in 0..3 {
        for upright in [false, true] {
            for width in [40.0, 400.0] {
                let shown = (count, upright);
                let mut rig = Rig::new(shown, view, |_, ()| Task::none(), (width, 60.0));
                rig.picture(&Colors::DARK.theme("dark"), 1.0);
                let all = nodes(&mut rig);
                assert_eq!(all[0].info.role, Role::Steps);
            }
        }
    }
}

/// The same task on the page and in a dialog above it. Only that of the dialog has turned.
#[test]
fn one_wizard_above_the_same_one_does_not_hold_the_keyboard() {
    fn view(app: &App) -> Element<'_, Message> {
        let first = App::default();
        let below = wizard(all(&first), "Below").next("Next", Some(Message::Next));
        crate::focus::Window::new(over(below, [shown(app).dialog("New project")])).into()
    }
    let mut rig = Rig::new(App::default(), view, update, (800.0, 600.0));
    rig.named(Named::Enter);
    assert_eq!((rig.app.step, focused(&mut rig)), (1, "Name".into()));
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Back");
    rig.frame();
    rig.frame();
    assert_eq!(focused(&mut rig), "Back");
}

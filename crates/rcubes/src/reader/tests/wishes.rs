//! What a reader wishes that could meet something else.

use std::time::{Duration, Instant};

use iced_core::keyboard::{self, Modifiers};
use iced_widget::opaque;

use super::*;
use crate::input::{radio, segments};
use crate::tree::{Level, Tree as Shape};

#[test]
fn a_secret_field_says_that_it_is_one() {
    fn page(app: &App) -> Element<'_, Message> {
        let pin = field("Pin", &app.name).secret().on_input(Message::Name);
        crate::reader::Window::new(focus::Window::new(pin), "Notes").into()
    }
    let mut rig = asked_of(page);
    rig.named(Named::Tab);
    rig.write("s3cret");
    rig.frame();
    assert_eq!(rig.app.name, "s3cret");
    assert!(!format!("{:?}", tree()).contains("s3cret"));
    let pin = tree()
        .nodes
        .into_iter()
        .find(|(_, one)| one.label() == Some("Pin"))
        .expect("it");
    assert_eq!(pin.1.role(), Is::PasswordInput);
}

#[test]
fn a_line_stays_a_line() {
    let mut rig = asked(app());
    let name = there(Is::TextInput, "Name");
    let words = ActionData::Value("a\nb\u{7}c".into());
    wish(&mut rig, name, Action::SetValue, Some(words));
    assert_eq!(rig.app.name, "abc");
}

#[test]
fn a_row_with_a_button_in_it_is_chosen() {
    fn page(app: &App) -> Element<'_, Message> {
        let rows = List::new(
            "Letters",
            Keys::from(&app.rows[..]),
            &app.chosen,
            |at| app.rows[at].clone(),
            |_| {
                container(button("Delete", Some(Message::Press("delete"))))
                    .center_x(Length::Fill)
                    .into()
            },
        )
        .on_event(Message::Row);
        crate::reader::Window::new(focus::Window::new(rows), "Notes").into()
    }
    let mut rig = asked_of(page);
    let row = there(Is::ListBoxOption, "Invoice");
    wish(&mut rig, row, Action::Click, None);
    assert_eq!(
        (rig.app.pressed.clone(), rig.app.chosen.clone()),
        (vec![], Chosen::one("Invoice".into()))
    );
}

#[test]
fn what_is_covered_gets_no_click_for_another() {
    fn page(app: &App) -> Element<'_, Message> {
        let rows = List::new(
            "Letters",
            Keys::from(&app.rows[..]),
            &app.chosen,
            |at| app.rows[at].clone(),
            |at| text(&app.rows[at]).into(),
        )
        .on_event(Message::Row);
        let over =
            container(opaque(button("Undo", Some(Message::Press("undo"))))).center_x(Length::Fill);
        crate::reader::Window::new(focus::Window::new(stack![rows, over]), "Notes").into()
    }
    let mut rig = asked_of(page);
    let row = there(Is::ListBoxOption, "Mia");
    wish(&mut rig, row, Action::Click, None);
    assert!(rig.app.pressed.is_empty(), "{:?}", rig.app.pressed);
}

#[test]
fn keys_that_a_reader_holds_do_not_add_to_the_choice() {
    let mut rig = asked(app());
    let row = there(Is::ListBoxOption, "Mia");
    wish(&mut rig, row, Action::Click, None);
    // Somebody holds the keys of the reader while it presses.
    rig.send(Event::Keyboard(keyboard::Event::ModifiersChanged(
        Modifiers::CTRL | Modifiers::ALT,
    )));
    let row = there(Is::ListBoxOption, "Holiday");
    wish(&mut rig, row, Action::Click, None);
    assert_eq!(rig.app.chosen, Chosen::one("Holiday".into()));
}

#[test]
fn a_group_of_options_has_no_click_and_each_option_has_one() {
    const SIZES: [(&str, &str); 3] = [("Small", "Small"), ("Middle", "Middle"), ("Large", "Large")];
    fn circles(app: &App) -> Element<'_, Message> {
        let all = radio("Size", SIZES, app.size).on_choose(Message::Size);
        crate::reader::Window::new(focus::Window::new(all), "Notes").into()
    }
    fn beside(app: &App) -> Element<'_, Message> {
        let all = segments("Size", SIZES, app.size).on_choose(Message::Size);
        crate::reader::Window::new(focus::Window::new(all), "Notes").into()
    }
    for page in [circles, beside] {
        let mut rig = asked_of(page);
        let group = there(Is::RadioGroup, "Size");
        assert!(!group.1.supports_action(Action::Click));
        assert!(group.1.supports_action(Action::Focus));
        assert_eq!(group.1.size_of_set(), Some(3));
        wish(&mut rig, group.clone(), Action::Click, None);
        assert_eq!(rig.app.size, None);
        for (at, (name, _)) in SIZES.into_iter().enumerate() {
            let option = there(Is::RadioButton, name);
            assert_eq!(around(option.0), group.0);
            assert_eq!(option.1.position_in_set(), Some(at));
            assert_eq!(option.1.toggled(), Some(Toggled::False));
            wish(&mut rig, option, Action::Click, None);
            assert_eq!(rig.app.size, Some(name));
            let option = there(Is::RadioButton, name).1;
            assert_eq!(option.toggled(), Some(Toggled::True));
        }
        // Whoever is no screen reader hears of the group alone, as before.
        let nodes = rig.result(access::tree()).expect("at once");
        assert_eq!(
            nodes
                .iter()
                .filter(|one| one.info.role == Role::Radio)
                .count(),
            1
        );
    }
}

/// Sets a value and shows one picture after the other, with one step in each, as a window does.
fn slowly(rig: &mut Rig<App, Message>, (id, _): (NodeId, Node), data: Option<ActionData>) {
    passes().do_action(ActionRequest {
        action: Action::SetValue,
        target_tree: TreeId::ROOT,
        target_node: id,
        data,
    });
    for _ in 0..200 {
        let now = Instant::now();
        let said = rig.ask(Event::Window(window::Event::RedrawRequested(now)));
        rig.carry_out(said);
    }
}

#[test]
fn a_slider_goes_to_a_number() {
    let mut rig = asked(app());
    let level = || there(Is::Slider, "Level");
    let (now, ends) = (level().1, [Some(0.0), Some(10.0)]);
    assert_eq!([now.min_numeric_value(), now.max_numeric_value()], ends);
    assert_eq!(now.numeric_value(), Some(0.0));
    let step = now.numeric_value_step().expect("a step");
    for to in [7.0, 2.0, 99.0, f64::NAN, -5.0] {
        let before = rig.app.level;
        let data = Some(ActionData::NumericValue(to));
        slowly(&mut rig, level(), data);
        let goal = if to.is_nan() {
            before
        } else {
            to.clamp(0.0, 10.0)
        };
        assert!(
            (rig.app.level - goal).abs() <= step / 2.0,
            "{to}: {}",
            rig.app.level
        );
        assert!((level().1.numeric_value().expect("one") - goal).abs() <= step / 2.0);
    }
}

/// It neither asks for ever nor goes the wrong way.
#[test]
fn a_slider_that_goes_the_other_way_round_or_not_at_all_comes_to_rest() {
    fn turned(app: &App) -> Element<'_, Message> {
        let level = slider("Level", app.level, 0.0..=10.0, "")
            .upright(100.0)
            .reversed();
        let level = level.on_change(Message::Level);
        crate::reader::Window::new(focus::Window::new(level), "Notes").into()
    }
    fn stuck(_: &App) -> Element<'_, Message> {
        let level = slider("Level", 3.0, 0.0..=10.0, "").on_change(Message::Level);
        crate::reader::Window::new(focus::Window::new(level), "Notes").into()
    }
    let to = |rig: &mut Rig<App, Message>, to| {
        let level = there(Is::Slider, "Level");
        let data = Some(ActionData::NumericValue(to));
        slowly(rig, level, data);
    };
    let mut rig = asked_of(turned);
    to(&mut rig, 4.0);
    assert!((rig.app.level - 4.0).abs() < 0.5, "{}", rig.app.level);
    let mut rig = asked_of(stuck);
    to(&mut rig, 9.0);
    let once = rig.app.level;
    assert!(once > 3.0 && once < 5.0, "it asked once: {once}");
    rig.app.level = 0.0;
    for _ in 0..5 {
        rig.frame();
    }
    assert!(rig.app.level.abs() < 0.01, "and no more");
}

#[test]
fn a_row_of_a_tree_opens_without_being_chosen() {
    fn page(app: &App) -> Element<'_, Message> {
        let tick = app.tick;
        let level = move |row| Level {
            depth: 0,
            open: (row == 1).then_some(tick),
        };
        let rows = Shape::new(
            "Letters",
            Keys::from(&app.rows[..]),
            &app.chosen,
            level,
            |at| app.rows[at].clone(),
            |at| text(&app.rows[at]).into(),
        );
        let rows = rows.on_event(|event| match event {
            list::Event::Turn { open, .. } => Message::Tick(open),
            other => Message::Row(other),
        });
        crate::reader::Window::new(focus::Window::new(rows), "Notes").into()
    }
    let mut rig = asked_of(page);
    let row = || there(Is::TreeItem, "Invoice");
    wish(&mut rig, row(), Action::Expand, None);
    assert!(rig.app.tick && rig.app.chosen == Chosen::default());
    wish(&mut rig, row(), Action::Collapse, None);
    assert!(!rig.app.tick);
}

#[test]
fn a_wish_that_waited_too_long_is_forgotten() {
    let _rig = asked(app());
    let wish = || ActionRequest {
        action: Action::Click,
        target_tree: TreeId::ROOT,
        target_node: there(Is::Button, "Save").0,
        data: None,
    };
    let after = |seconds| Instant::now() + Duration::from_secs(seconds);
    passes().do_action(wish());
    assert!(passes().0.wish_at(after(6)).is_none());
    passes().do_action(wish());
    assert!(passes().0.wish_at(after(4)).is_some());
}

#[test]
fn what_is_held_is_held_again_afterwards() {
    let mut rig = asked(app());
    let held = |held| Event::Keyboard(keyboard::Event::ModifiersChanged(held));
    rig.send(held(Modifiers::COMMAND));
    let row = there(Is::ListBoxOption, "Mia");
    wish(&mut rig, row, Action::Click, None);
    assert_eq!(rig.app.chosen, Chosen::one("Mia".into()));
    // With the same key still down a click adds a row.
    let place = there(Is::ListBoxOption, "Holiday")
        .1
        .bounds()
        .expect("a place");
    let at = iced_core::Point::new(place.x0 as f32 + 20.0, place.y0 as f32 + 5.0);
    rig.click(at);
    assert_eq!(rig.app.chosen.marked().len(), 2);
}

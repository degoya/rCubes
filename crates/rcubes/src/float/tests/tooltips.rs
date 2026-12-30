use iced_widget::column;

use super::*;

const LONG: &str = "The report of the third quarter lies in the folder of the department.docx";
const WORDS: &str = "Writes the file to the disk";

#[derive(Default)]
struct App {
    pressed: u32,
    words: Option<&'static str>,
}

fn view(app: &App) -> Element<'_, ()> {
    let name = container(shortened(LONG)).width(120.0);
    let page = column![
        Tooltip::new(plain("Save", ()), app.words.unwrap_or(WORDS)),
        Tooltip::whole(Stop::button(name, "File", Some(()))),
        Tooltip::whole(plain("Fits", ())),
        text("Below"),
        space().height(Length::Fill),
        Tooltip::new(plain("Low", ()), WORDS),
    ];
    Window::new(page.spacing(20)).into()
}

fn rig() -> Rig<App, ()> {
    let update = |app: &mut App, ()| {
        app.pressed += 1;
        Task::none()
    };
    Rig::new(App::default(), view, update, (400.0, 300.0))
}

fn shown(rig: &mut Rig<App, ()>) -> Option<String> {
    let mut all = of_role(rig, Role::Tooltip);
    assert!(all.len() < 2, "{all:?}");
    all.pop().map(|node| node.info.label)
}

#[test]
fn it_shows_after_a_moment_and_needs_one_timed_frame() {
    let mut rig = rig();
    let at = rig.find("Save");
    rig.point(at);
    let end = rig.now + Duration::from_millis(500);
    assert_eq!(rig.frame(), RedrawRequest::At(end));
    assert_eq!(shown(&mut rig), None);
    assert_eq!(wait(&mut rig, 499), RedrawRequest::At(end), "the same one");
    assert_eq!(shown(&mut rig), None);
    assert_eq!(wait(&mut rig, 1), RedrawRequest::Wait, "and then no more");
    assert_eq!(shown(&mut rig).as_deref(), Some(WORDS));
    assert_eq!(rig.restless(), None);
    rig.point(Point::new(390.0, 150.0));
    assert_eq!(shown(&mut rig), None);
    assert_eq!(rig.frame(), RedrawRequest::Wait);
}

#[test]
fn it_shows_for_the_keyboard_too() {
    let mut rig = rig();
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Save");
    wait(&mut rig, 500);
    assert_eq!(shown(&mut rig).as_deref(), Some(WORDS));
    rig.named(Named::Tab);
    assert_eq!(shown(&mut rig), None, "a key takes it away");
    assert_eq!(rig.restless(), None);
}

#[test]
fn the_whole_words_of_a_shortened_text_show_without_a_mouse() {
    let mut rig = rig();
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "File");
    wait(&mut rig, 500);
    assert_eq!(shown(&mut rig).as_deref(), Some(LONG));
    let place = of_role(&mut rig, Role::Tooltip)[0].bounds;
    assert!(place.width > 120.0 && place.width <= 340.0, "{place:?}");
    let theme = Theme::Light;
    assert_eq!(rig.misfits(&theme), Vec::<String>::new());
    // The next one has room for its words, so there is nothing to say and nothing to wait for.
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Fits");
    assert_eq!(rig.frame(), RedrawRequest::Wait);
    assert_eq!(shown(&mut rig), None);
}

#[test]
fn a_click_takes_it_away_until_the_pointer_comes_anew() {
    let mut rig = rig();
    let at = rig.find("Save");
    rig.point(at);
    wait(&mut rig, 500);
    rig.click(at);
    assert_eq!(rig.app.pressed, 1);
    assert_eq!(wait(&mut rig, 900), RedrawRequest::Wait);
    assert_eq!(shown(&mut rig), None);
    rig.point(Point::new(390.0, 150.0));
    rig.point(at);
    wait(&mut rig, 500);
    assert!(shown(&mut rig).is_some());
}

#[test]
fn a_finger_presses_and_shows_nothing() {
    let mut rig = rig();
    let at = rig.find("Save");
    touch(&mut rig, at);
    lift(&mut rig, at);
    assert_eq!(rig.app.pressed, 1);
    wait(&mut rig, 0);
    wait(&mut rig, 900);
    assert_eq!(shown(&mut rig), None);
    // The mouse comes back to the same place.
    rig.point(at);
    wait(&mut rig, 500);
    assert!(shown(&mut rig).is_some());
}

#[test]
fn clicks_go_through_it() {
    let mut rig = rig();
    let at = rig.find("Save");
    rig.point(at);
    wait(&mut rig, 500);
    let place = of_role(&mut rig, Role::Tooltip)[0].bounds;
    let below = node(&mut rig, "File").bounds;
    let both = place.intersection(&below).expect("it lies on the next one");
    rig.click(Point::new(both.center_x(), both.center_y()));
    assert_eq!(rig.app.pressed, 0, "the name is no button for the mouse");
    assert_eq!(shown(&mut rig), None);
}

#[test]
fn it_turns_at_the_edge_and_stays_in_the_window() {
    let mut rig = rig();
    for size in [(400.0, 300.0), (150.0, 300.0)] {
        rig.resize(size);
        for name in ["Save", "Low"] {
            let control = node(&mut rig, name).bounds;
            rig.point(Point::new(149.0, 1.0));
            rig.point(control.center());
            wait(&mut rig, 500);
            let place = of_role(&mut rig, Role::Tooltip)[0].bounds;
            let window = Rectangle::with_size(Size::from(size));
            assert!(place.is_within(&window), "{name}: {place:?}");
            assert_eq!(place.y > control.y, name == "Save");
            assert_eq!(place.intersection(&control), None);
        }
    }
}

#[test]
fn new_words_show_at_once() {
    let mut rig = rig();
    let at = rig.find("Save");
    rig.point(at);
    wait(&mut rig, 500);
    rig.app.words = Some("Saved");
    rig.frame();
    assert_eq!(shown(&mut rig).as_deref(), Some("Saved"));
    rig.app.words = Some("");
    rig.frame();
    assert_eq!(shown(&mut rig), None);
}

/// Three controls, each with words of a look: at the left edge, in a low window, and in the middle.
mod own {
    use iced_core::widget::Operation;
    use iced_widget::column;

    use super::*;
    use crate::float::{EXPLAINED, TOOLTIP};
    use crate::look;

    const LONG: &str = "Writes all that was changed since the last time to the disk, and the old \
        file stays beside it as a copy with the date of today in its name for thirty days";

    struct Own {
        look: fn() -> look::Tooltip,
        words: &'static str,
        above: bool,
        pressed: u32,
    }

    fn plain_look() -> look::Tooltip {
        look::Tooltip::new(|_| container::Style::default()).delay(Duration::ZERO)
    }

    fn view(own: &Own) -> Element<'_, ()> {
        let mut tip = Tooltip::new(plain("Save", ()), own.words).look((own.look)());
        if own.above {
            tip = tip.above();
        }
        let page = column![
            space().height(Length::Fill),
            tip,
            space().height(Length::Fill)
        ];
        Window::new(page).into()
    }

    fn rig(own: Own, size: (f32, f32)) -> Rig<Own, ()> {
        let update = |own: &mut Own, ()| {
            own.pressed += 1;
            Task::none()
        };
        let mut rig = Rig::new(own, view, update, size);
        let at = rig.find("Save");
        rig.point(at);
        rig.frame();
        rig
    }

    fn own(look: fn() -> look::Tooltip) -> Own {
        Own {
            look,
            words: "Writes the file",
            above: false,
            pressed: 0,
        }
    }

    fn place(rig: &mut Rig<Own, ()>) -> Option<Rectangle> {
        of_role(rig, Role::Tooltip).pop().map(|node| node.bounds)
    }

    /// It may say why the button is disabled.
    #[test]
    fn it_explains_a_disabled_button_to_the_pointer() {
        let view = |_: &()| -> Element<'_, ()> {
            let save = crate::input::button("Save", None);
            Window::new(Tooltip::new(save, WORDS).look(plain_look().pointer_only())).into()
        };
        let mut rig = Rig::new((), view, |(), ()| Task::none(), (400.0, 300.0));
        let at = rig.find("Save");
        rig.point(at);
        rig.frame();
        let tips = of_role(&mut rig, Role::Tooltip);
        assert_eq!(tips.len(), 1);
        assert_eq!(tips[0].info.label, WORDS);
    }

    #[test]
    fn it_can_stay_under_the_pointer() {
        for (look, stays) in [
            (plain_look as fn() -> look::Tooltip, false),
            (|| plain_look().stays(), true),
        ] {
            let mut rig = rig(own(look), (400.0, 300.0));
            assert!(place(&mut rig).is_some());
            let at = rig.find("Save");
            rig.click(at);
            rig.frame();
            assert_eq!((rig.app.pressed, place(&mut rig).is_some()), (1, stays));
            rig.named(Named::Shift);
            rig.frame();
            assert_eq!(place(&mut rig).is_some(), stays);
            // The words of a button that is another one now.
            rig.app.words = "Written";
            rig.frame();
            let words = of_role(&mut rig, Role::Tooltip).pop();
            let words = words.map(|node| node.info.label);
            assert_eq!(words.as_deref(), stays.then_some("Written"));
            rig.point(Point::new(390.0, 10.0));
            rig.frame();
            assert_eq!(place(&mut rig), None);
        }
    }

    /// The rig draws after every event, so this asks the view itself.
    #[test]
    fn a_tap_asks_for_the_frame_in_which_it_goes() {
        use iced_runtime::user_interface::{Cache, State, UserInterface};

        let control = space().width(50).height(20);
        let tip = Tooltip::new(control, "Words").look(plain_look().stays());
        let page: crate::Element<'_, (), ()> = tip.into();
        let window = Size::new(200.0, 100.0);
        let mut page = UserInterface::build(page, window, Cache::new(), &mut ());
        let position = Point::new(10.0, 10.0);
        let mut wish = |event| {
            let cursor = mouse::Cursor::Available(position);
            let mut clipboard = iced_core::clipboard::Null;
            let (state, _) = page.update(&[event], cursor, &mut (), &mut clipboard, &mut vec![]);
            match state {
                State::Updated { redraw_request, .. } => redraw_request,
                State::Outdated => panic!("nothing was sent"),
            }
        };
        let now = std::time::Instant::now();
        let frame = || Event::Window(window::Event::RedrawRequested(now));
        wish(frame());
        assert_eq!(wish(frame()), RedrawRequest::Wait);
        let id = iced_core::touch::Finger(1);
        let tap = Event::Touch(iced_core::touch::Event::FingerPressed { id, position });
        assert_eq!(wish(tap), RedrawRequest::NextFrame);
    }

    #[test]
    fn it_can_stand_at_the_edge_of_the_window() {
        for (look, edge) in [
            (plain_look as fn() -> look::Tooltip, 4.0),
            (|| plain_look().edge(0.0), 0.0),
        ] {
            let mut rig = rig(own(look), (400.0, 300.0));
            assert_eq!(place(&mut rig).expect("the words").x, edge);
            rig.app.words = LONG;
            rig.resize((200.0, 300.0));
            rig.frame();
            let place = place(&mut rig).expect("the words");
            assert!(place.x >= edge && place.x + place.width <= 200.0 - edge);
        }
    }

    #[test]
    fn with_an_edge_it_lies_over_the_control_instead_of_being_cut() {
        for above in [false, true] {
            let mut rig = rig(
                Own {
                    words: LONG,
                    above,
                    ..own(|| plain_look().edge(0.0))
                },
                (400.0, 70.0),
            );
            let words = place(&mut rig).expect("the words");
            let window = Rectangle::with_size(Size::new(400.0, 70.0));
            assert!(words.is_within(&window), "{words:?}");
            assert!(words.height > 40.0, "all of it: {words:?}");
            let wanted = if above { 0.0 } else { 70.0 - words.height };
            assert!((words.y - wanted).abs() < 0.01, "{words:?}");
        }
    }

    #[test]
    fn operations_find_the_words_and_what_they_explain() {
        #[derive(Default)]
        struct Named(Vec<(Id, Rectangle)>);
        impl Operation for Named {
            fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
                visit(self);
            }
            fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
                self.0.extend(id.map(|id| (id.clone(), bounds)));
            }
        }
        let mut rig = rig(own(plain_look), (400.0, 300.0));
        let mut found = Named::default();
        rig.operate(&mut found);
        let control = node(&mut rig, "Save").bounds;
        let words = place(&mut rig).expect("the words");
        assert_eq!(found.0, [(EXPLAINED, control), (TOOLTIP, words)]);
    }
}

/// `cargo test --release -p rcubes tooltips::measure -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn measure() {
    const ROWS: usize = 100;
    /// Buttons in each row, whether they are explained, and only for the pointer.
    fn view(&(buttons, explained, pointer): &(usize, bool, bool)) -> Element<'_, ()> {
        let look = crate::look::Tooltip::new(|_| container::Style::default());
        let look = if pointer { look.pointer_only() } else { look };
        let row = |_| {
            let button = |_| -> Element<'_, ()> {
                let button = plain("Play", ());
                if explained {
                    let words = "Plays the song from its beginning";
                    Tooltip::new(button, words).look(look.clone()).into()
                } else {
                    button.into()
                }
            };
            iced_widget::Row::with_children((0..buttons).map(button)).into()
        };
        let rows = iced_widget::Column::with_children((0..ROWS).map(row));
        Window::new(scrollable(rows)).into()
    }
    for buttons in [1, 4, 8] {
        for (explained, pointer) in [(false, false), (true, false), (true, true)] {
            let app = (buttons, explained, pointer);
            let mut rig = Rig::new(app, view, |_, ()| Task::none(), (800.0, 600.0));
            let mut least = Duration::MAX;
            for _ in 0..200 {
                let start = std::time::Instant::now();
                rig.frame();
                least = least.min(start.elapsed());
            }
            println!(
                "{buttons} in a row, explained {explained}, pointer only {pointer}: {least:?} a frame"
            );
        }
    }
}

#[test]
fn it_may_stand_beside_the_control_and_turns_at_the_edge() {
    fn view(right: &bool) -> Element<'_, ()> {
        let one = Tooltip::new(plain("Save", ()), WORDS).beside();
        let one = container(one).width(Length::Fill);
        let one = if *right {
            one.align_right(Length::Fill)
        } else {
            one
        };
        Window::new(one.padding(20)).into()
    }
    for right in [false, true] {
        let mut rig = Rig::new(right, view, |_, ()| Task::none(), (400.0, 120.0));
        let at = rig.find("Save");
        rig.point(at);
        rig.frame();
        rig.now += Duration::from_millis(500);
        rig.frame();
        let nodes = rig.result(crate::access::tree()).unwrap_or_default();
        let of = |role| nodes.iter().find(|node| node.info.role == role);
        let (face, hint) = (of(Role::Button), of(Role::Tooltip));
        let (face, hint) = (face.expect("shows").bounds, hint.expect("shows").bounds);
        assert_eq!(hint.center_y(), face.center_y());
        if right {
            assert_eq!(hint.x + hint.width + 4.0, face.x);
        } else {
            assert_eq!(hint.x, face.x + face.width + 4.0);
        }
    }
}

#[test]
fn without_a_delay_it_comes_and_goes_with_the_pointer_and_not_with_the_next_picture() {
    let view = |delay: &Duration| -> Element<'_, ()> {
        let look = crate::look::Tooltip::default().delay(*delay);
        column![Tooltip::new(plain("Save", ()), WORDS).look(look)].into()
    };
    let words = |rig: &mut Rig<Duration, ()>| of_role(rig, Role::Tooltip).len();
    for (delay, at_once) in [(Duration::ZERO, 1), (Duration::from_millis(1), 0)] {
        let mut rig = Rig::new(delay, view, |_, ()| Task::none(), (400.0, 300.0));
        let at = rig.find("Save");
        // Only moves the pointer: no picture is drawn.
        let go = |rig: &mut Rig<Duration, ()>, position| {
            let id = touch::Finger(0);
            let _ = rig.ask(Event::Touch(touch::Event::FingerMoved { id, position }));
            let _ = rig.ask(Event::Mouse(mouse::Event::CursorMoved { position }));
        };
        go(&mut rig, at);
        assert_eq!(words(&mut rig), at_once);
        if at_once == 1 {
            go(&mut rig, Point::new(390.0, 250.0));
            assert_eq!(words(&mut rig), 0);
        }
    }
}

#[test]
fn keys_in_the_words_are_drawn_and_told_without_marks() {
    fn view(drawn: &bool) -> Element<'_, ()> {
        let tip = Tooltip::new(plain("Save", ()), "Writes the file `Ctrl+S`");
        let tip = if *drawn { tip.drawn_keys() } else { tip };
        Window::new(tip).into()
    }
    let shown = |drawn: bool| {
        let mut rig = Rig::new(drawn, view, |_, ()| Task::none(), (300.0, 200.0));
        rig.named(Named::Tab);
        rig.frame();
        wait(&mut rig, 500);
        assert!(rig.misfits(&Theme::Light).is_empty());
        let tip = of_role(&mut rig, Role::Tooltip).remove(0);
        (tip.info.label, tip.bounds)
    };
    let (words, _) = shown(false);
    assert_eq!(words, "Writes the file `Ctrl+S`", "as it always was");
    let (words, place) = shown(true);
    assert_eq!(words, "Writes the file Ctrl+S");
    assert!(place.height >= 24.0);
}

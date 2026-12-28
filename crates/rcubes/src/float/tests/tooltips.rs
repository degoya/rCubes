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

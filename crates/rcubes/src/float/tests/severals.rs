use iced_widget::column;

use super::*;
use crate::float::Several;

struct App {
    options: Vec<String>,
    chosen: Vec<String>,
    words: bool,
    narrow: bool,
}

type Message = Option<(String, bool)>;

fn view(app: &App) -> Element<'_, Message> {
    let mut several = Several::new("Days", &app.options, &app.chosen, |day, on| Some((day, on)))
        .placeholder("None")
        .empty("Nothing found")
        .width(if app.narrow { 90 } else { 260 });
    if app.words {
        several = several.words(format!("{} of {}", app.chosen.len(), app.options.len()));
    }
    let page = column![plain("First", None), several, plain("Last", None)];
    Window::new(page.spacing(10).padding(10)).into()
}

fn with(chosen: &[&str]) -> Rig<App, Message> {
    load_icons();
    let days = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];
    let app = App {
        options: days.map(str::to_owned).to_vec(),
        chosen: chosen.iter().map(|day| (*day).to_owned()).collect(),
        words: false,
        narrow: false,
    };
    let update = |app: &mut App, message: Message| {
        if let Some((day, on)) = message {
            app.chosen.retain(|one| *one != day);
            if on {
                app.chosen.push(day);
            }
        }
        Task::none()
    };
    let mut rig = Rig::new(app, view, update, (400.0, 400.0));
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(keys(&mut rig), "Days");
    rig
}

fn keys(rig: &mut Rig<App, Message>) -> String {
    let mut nodes = nodes(rig);
    nodes.retain(|node| node.focused);
    assert!(nodes.len() <= 1, "at one place only: {nodes:?}");
    nodes.pop().map(|node| node.info.label).unwrap_or_default()
}

fn ticked(rig: &mut Rig<App, Message>) -> Vec<String> {
    let mut rows = of_role(rig, Role::ListItem);
    rows.retain(|row| row.info.state.checked == Some(true));
    rows.into_iter().map(|row| row.info.label).collect()
}

#[test]
fn enter_switches_one_after_the_other_and_the_list_stays() {
    let mut rig = with(&["Tuesday"]);
    rig.named(Named::ArrowDown);
    assert_eq!(
        keys(&mut rig),
        "Tuesday",
        "it begins on the first one that is on"
    );
    rig.named(Named::ArrowDown);
    rig.named(Named::Enter);
    assert_eq!(rig.app.chosen, ["Tuesday", "Wednesday"]);
    assert_eq!(keys(&mut rig), "Wednesday", "it stays there");
    rig.named(Named::ArrowUp);
    rig.named(Named::Enter);
    assert_eq!(rig.app.chosen, ["Wednesday"]);
    assert_eq!(ticked(&mut rig), ["Wednesday"]);
    let row = node(&mut rig, "Wednesday").info.state;
    assert_eq!((row.checked, row.position), (Some(true), Some((3, 5))));
    // What was typed finds others, and those that are on stay on.
    rig.write("fri");
    assert_eq!(keys(&mut rig), "Friday");
    rig.named(Named::Enter);
    assert_eq!(rig.app.chosen, ["Wednesday", "Friday"]);
    rig.named(Named::Escape);
    assert!(of_role(&mut rig, Role::ListItem).is_empty());
    let field = node(&mut rig, "Days").info;
    assert_eq!(field.role, Role::Select);
    assert_eq!(field.state.value.as_deref(), Some("Wednesday, Friday"));
    assert_eq!(field.state.expanded, Some(false));
}

#[test]
fn the_pointer_switches_as_well() {
    let mut rig = with(&[]);
    let place = node(&mut rig, "Days").bounds.center();
    rig.click(place);
    for day in ["Monday", "Friday", "Monday"] {
        let row = node(&mut rig, day).bounds;
        assert!(row.height >= 24.0);
        rig.click(row.center());
    }
    assert_eq!(rig.app.chosen, ["Friday"]);
    rig.click(Point::new(390.0, 390.0));
    assert!(of_role(&mut rig, Role::ListItem).is_empty());
}

#[test]
fn a_held_enter_switches_only_once() {
    let mut rig = with(&[]);
    rig.named(Named::ArrowDown);
    let down = |repeat| {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Enter),
            modified_key: Key::Named(Named::Enter),
            physical_key: Physical::Unidentified(NativeCode::Unidentified),
            location: Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat,
        })
    };
    rig.send(down(false));
    for _ in 0..4 {
        rig.send(down(true));
    }
    assert_eq!(rig.app.chosen, ["Monday"]);
}

#[test]
fn the_closed_field_shortens_the_names_or_says_the_programs_words() {
    let days = ["Monday", "Tuesday", "Wednesday", "Thursday"];
    let mut rig = with(&days);
    rig.app.narrow = true;
    rig.frame();
    let told = node(&mut rig, "Days").info.state.value;
    assert_eq!(told.as_deref(), Some(days.join(", ").as_str()));
    rig.app.words = true;
    rig.frame();
    let told = node(&mut rig, "Days").info.state.value;
    assert_eq!(told.as_deref(), Some("4 of 5"));
}

#[test]
#[ignore = "a measurement"]
fn a_hundred_thousand_values_are_fluent() {
    let mut rig = with(&[]);
    rig.app.options = (0..100_000)
        .map(|at| format!("Entry number {at}"))
        .collect();
    rig.app.chosen = rig.app.options[..10_000].to_vec();
    rig.app.words = true;
    rig.frame();
    for (what, letter) in [("first", "9"), ("second", "9")] {
        let time = std::time::Instant::now();
        rig.write(letter);
        println!("{what} letter, five events: {:?}", time.elapsed());
    }
    let time = std::time::Instant::now();
    rig.named(Named::Enter);
    println!("switched on: {:?}", time.elapsed());
}

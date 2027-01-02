//! Settings in one line each, cards in columns, cards that fold, and a line that waits.

use iced_widget::{column, row};

use super::*;
use crate::float::Select;
use crate::input::switch;
use crate::layout::{Entry, Group, Settings, card, columns, dialog, lines, over};

#[derive(Default)]
struct State {
    typed: String,
    sound: bool,
    look: Option<&'static str>,
    shut: bool,
    snaps: bool,
    learns: bool,
    learned: usize,
    form: Form,
    /// A dialog lies over the page, and the lines are in it or below it.
    asks: bool,
    inside: bool,
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Form {
    #[default]
    Cards,
    Lines,
    Fold,
    Learn,
}

#[derive(Debug, Clone)]
enum Change {
    Typed(String),
    Sound(bool),
    Look(&'static str),
    Shut(bool),
    Snaps(bool),
    Learns(bool),
    Key(Named),
}

const LONG: &str = "Locked while something plays, and for a short time after that.";

fn view(state: &State) -> Element<'_, Change> {
    let page: Element<'_, Change> = match state.form {
        Form::Cards | Form::Lines => {
            let sound = || {
                let on = state.sound;
                Entry::tick(switch("Sounds", on, Some(Change::Sound(!on)))).about(LONG)
            };
            let look = Select::new("Colours", ["Light", "Dark"], state.look, Change::Look);
            let own = container(space().width(Length::Fill).height(20));
            let first = [sound(), Entry::select(look)];
            let second = [
                Entry::button("All settings", button("Reset", Some(Change::Learns(true)))),
                Entry::content("", own).about("A hint"),
            ];
            let one = |name: &'static str| {
                let on = Some(Change::Learns(true));
                Group::new(name, [Entry::button(name, button(name, on))])
            };
            let page = Settings::new([
                Group::new("General", first).icon(crate::icon::Icon::Info),
                Group::new("More", second),
                one("Third"),
            ])
            .search(
                field("Search", &state.typed).on_input(Change::Typed),
                "Nothing",
            );
            if state.form == Form::Cards {
                page.cards(300.0).into()
            } else {
                page.lines().into()
            }
        }
        Form::Fold => {
            let snaps = switch("Snap", state.snaps, Some(Change::Snaps(!state.snaps)));
            let inside = button("Inside", Some(Change::Learns(true)));
            card(inside)
                .title("Grid")
                .sign(space().width(20).height(20))
                .head(snaps)
                .folds(!state.shut, Change::Shut(!state.shut))
                .look(crate::look::Card::default().edge(2.0, |_| iced_core::Color::WHITE))
                .into()
        }
        Form::Learn => {
            let entry = |name: &'static str, waits| {
                let assign = button("Assign", Some(Change::Learns(true)));
                Entry::button(name, assign).waits(
                    waits,
                    "Listening...",
                    "Cancel",
                    Change::Learns(false),
                )
            };
            lines([entry("Play", false), entry("Cue", state.learns)])
        }
    };
    let close = |words| dialog("Ask", words).close("Close", Change::Key(Named::Escape));
    if state.inside {
        let empty = space().width(Length::Fill).height(Length::Fill);
        return Window::new(over(empty, [close(page)])).into();
    }
    let asks = state.asks.then(|| close("There is one already.".into()));
    Window::new(over(column![page], asks)).into()
}

fn rig(form: Form, size: (f32, f32)) -> Rig<State, Change> {
    load_font(crate::icon::FONT);
    let state = State {
        form,
        ..State::default()
    };
    let update = |state: &mut State, change| {
        match change {
            Change::Typed(typed) => state.typed = typed,
            Change::Sound(on) => state.sound = on,
            Change::Look(look) => state.look = Some(look),
            Change::Shut(shut) => state.shut = shut,
            Change::Snaps(on) => state.snaps = on,
            Change::Learns(on) => {
                state.learned += usize::from(state.learns != on);
                state.learns = on;
            }
            Change::Key(Named::Escape) => state.learned += 100,
            Change::Key(_) => {}
        }
        Task::none()
    };
    Rig::new(state, view, update, size).unused(|event| match event {
        Event::Keyboard(iced_core::keyboard::Event::KeyPressed {
            key: Key::Named(key),
            ..
        }) => Some(Change::Key(*key)),
        _ => None,
    })
}

fn place(rig: &mut Rig<State, Change>, label: &str) -> iced_core::Rectangle {
    let all = nodes(rig);
    let node = all.iter().find(|node| node.info.label == label);
    node.unwrap_or_else(|| panic!("{label} is not there"))
        .bounds
}

fn words(rig: &mut Rig<State, Change>, words: &str) -> iced_core::Rectangle {
    let all = rig.texts();
    let found = all.iter().find(|(text, _)| text == words);
    found.unwrap_or_else(|| panic!("{words} is not there")).1
}

fn is_there(rig: &mut Rig<State, Change>, label: &str) -> bool {
    nodes(rig).iter().any(|node| node.info.label == label)
}

#[test]
fn the_name_is_at_the_left_and_the_control_at_the_right() {
    let mut rig = rig(Form::Lines, (600.0, 700.0));
    let (name, control) = (words(&mut rig, "Sounds"), place(&mut rig, "Sounds"));
    assert!(name.x.abs() < 1.0, "{name:?}");
    assert!(
        (control.x + control.width - 600.0).abs() < 1.0,
        "{control:?}"
    );
    let about = words(&mut rig, LONG);
    assert!(about.y > name.y && about.y < name.y + 2.0 * name.height);
    // A list takes no more than half.
    let select = place(&mut rig, "Colours");
    assert!((select.x - 300.0).abs() < 1.0 && (select.width - 300.0).abs() < 1.0);
    // What has no name has the whole line.
    assert!(words(&mut rig, "A hint").x.abs() < 1.0);
    rig.click(name.center());
    assert!(rig.app.sound, "a click on the name");
    for wanted in ["Search", "Sounds", "Colours", "Reset", "Third"] {
        rig.named(Named::Tab);
        assert_eq!(focused(&mut rig), wanted);
    }
}

#[test]
fn without_room_the_control_goes_below() {
    let mut rig = rig(Form::Lines, (200.0, 900.0));
    let (name, control) = (words(&mut rig, "Colours"), place(&mut rig, "Colours"));
    assert!(control.y >= name.y + name.height, "{name:?} {control:?}");
    assert!(control.x.abs() < 1.0 && (control.width - 200.0).abs() < 1.0);
    // Beside a short name it has what it needs, if that is more than half.
    rig.resize((270.0, 900.0));
    let control = place(&mut rig, "Colours");
    assert!((control.x - 110.0).abs() < 1.0 && (control.width - 160.0).abs() < 1.0);
    rig.resize((200.0, 900.0));
    // A switch needs little.
    let (name, control) = (words(&mut rig, "Sounds"), place(&mut rig, "Sounds"));
    assert!(control.x > name.x + name.width);
}

#[test]
fn cards_stand_in_two_columns_and_in_a_narrow_room_in_one() {
    let mut rig = rig(Form::Cards, (700.0, 900.0));
    let of =
        |rig: &mut Rig<State, Change>| ["General", "More", "Third"].map(|name| place(rig, name));
    let [first, second, third] = of(&mut rig);
    assert_eq!((first.y, first.x), (second.y, third.x));
    assert!(second.x > first.x + first.width && third.y > first.y + first.height);
    assert!((first.width - second.width).abs() < 0.1);
    assert!((second.x + second.width - 700.0).abs() < 0.1);
    assert!(second.height != first.height, "each as high as it is");
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert_eq!(focused(&mut rig), "Sounds");
    rig.resize((500.0, 900.0));
    let [first, second, third] = of(&mut rig);
    assert!(first.x == second.x && second.x == third.x);
    assert!(first.y < second.y && second.y < third.y);
    assert_eq!(focused(&mut rig), "Sounds", "it keeps the keyboard");
    for wanted in ["Colours", "Reset", "Third"] {
        rig.named(Named::Tab);
        assert_eq!(focused(&mut rig), wanted);
    }
}

#[test]
fn a_search_leaves_cards_with_something_in_them() {
    let mut rig = rig(Form::Cards, (700.0, 900.0));
    rig.named(Named::Tab);
    rig.write("colours");
    assert!(is_there(&mut rig, "General") && is_there(&mut rig, "Colours"));
    assert!(!is_there(&mut rig, "Sounds") && !is_there(&mut rig, "More"));
    rig.write("x");
    assert!(!is_there(&mut rig, "General"));
    assert_eq!(focused(&mut rig), "Search");
}

#[test]
fn more_columns_where_they_are_wanted() {
    let view = |_: &()| -> Element<'_, ()> {
        let part = |name: &'static str| button(name, Some(()));
        let all = columns(["A", "B", "C", "D"].map(part), 100.0)
            .most(3)
            .gap(10.0);
        Window::new(column![all]).into()
    };
    let mut rig = Rig::new((), view, |(), ()| Task::none(), (320.0, 300.0));
    let at = |rig: &mut Rig<(), ()>| ["A", "B", "C", "D"].map(|name| left(rig, name));
    assert_eq!(at(&mut rig), [0.0, 110.0, 220.0, 0.0]);
    rig.resize((319.0, 300.0));
    let places = at(&mut rig);
    assert!(places[2] == 0.0 && places[1] > 150.0, "two: {places:?}");
}

#[test]
fn a_card_folds_at_its_title_and_its_head_stays() {
    let mut rig = rig(Form::Fold, (400.0, 300.0));
    let open = |rig: &mut Rig<State, Change>| {
        let all = nodes(rig);
        let title = |node: &&Node| node.info.role == Role::Button && node.info.label == "Grid";
        all.iter().find(title).expect("a stop").info.state.expanded
    };
    assert_eq!(open(&mut rig), Some(true));
    for wanted in ["Grid", "Snap", "Inside"] {
        rig.named(Named::Tab);
        assert_eq!(focused(&mut rig), wanted);
    }
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(rig.app.shut && !is_there(&mut rig, "Inside"));
    assert_eq!(
        (open(&mut rig), focused(&mut rig)),
        (Some(false), "Grid".into())
    );
    rig.named(Named::Tab);
    rig.named(Named::Space);
    assert!(rig.app.snaps && rig.app.shut, "the switch folds nothing");
    let snap = words(&mut rig, "Snap").center();
    rig.click(snap);
    assert!(!rig.app.snaps && rig.app.shut);
    // The arrow is at the edge.
    let card = nodes(&mut rig).into_iter();
    let mut card = card.filter(|node| node.info.role == Role::Region);
    let card = card.next().expect("a card").bounds;
    rig.click(Point::new(card.x + card.width - 24.0, card.center_y()));
    assert!(!rig.app.shut);
}

#[test]
fn a_line_that_waits_says_so_and_escape_ends_it() {
    let mut rig = rig(Form::Learn, (500.0, 300.0));
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    assert!(!is_there(&mut rig, "Cancel"));
    rig.named(Named::Enter);
    assert!(rig.app.learns);
    rig.frame();
    let all = nodes(&mut rig);
    let says = all.iter().find(|node| node.info.role == Role::Status);
    assert_eq!(says.expect("a status").info.label, "Cue: Listening...");
    assert_eq!(
        focused(&mut rig),
        "Cancel",
        "the keyboard stays in the line"
    );
    rig.named(Named::Escape);
    rig.frame();
    assert_eq!((rig.app.learns, rig.app.learned), (false, 2), "only once");
    assert_eq!(focused(&mut rig), "Assign");
    // The keyboard is elsewhere.
    rig.app.learns = true;
    rig.named(Named::Tab);
    rig.named(Named::Escape);
    assert!(!rig.app.learns);
    rig.named(Named::Escape);
    assert_eq!(rig.app.learned, 103, "then Escape is for the program");
}

#[test]
fn in_a_dialog_escape_ends_the_waiting_before_it_closes_the_dialog() {
    let mut rig = rig(Form::Learn, (500.0, 300.0));
    rig.app.inside = true;
    rig.app.learns = true;
    rig.frame();
    rig.named(Named::Escape);
    assert_eq!((rig.app.learns, rig.app.learned), (false, 1));
    rig.named(Named::Escape);
    assert_eq!(rig.app.learned, 101, "now the dialog");
}

#[test]
fn the_keyboard_stays_in_a_dialog_that_opens_when_the_waiting_ends() {
    let mut rig = rig(Form::Learn, (500.0, 300.0));
    for key in [Named::Tab, Named::Tab, Named::Enter] {
        rig.named(key);
    }
    rig.frame();
    assert_eq!(focused(&mut rig), "Cancel");
    rig.app.learns = false;
    rig.app.asks = true;
    rig.frame();
    assert_eq!(focused(&mut rig), "Close", "and nothing else has it");
    rig.app.asks = false;
    rig.frame();
    assert_eq!(focused(&mut rig), "Assign", "it goes back into the line");
}

#[test]
fn a_line_is_as_high_as_what_is_in_it() {
    let view = |_: &()| -> Element<'_, ()> {
        let bar = container(space().width(1).height(Length::Fill));
        let both = row![container(space().width(20).height(30)), bar];
        let line = Entry::content("Both", both);
        Window::new(scrollable(column![line, button("Below", Some(()))])).into()
    };
    let mut rig = Rig::new((), view, |(), ()| Task::none(), (300.0, 300.0));
    let all = nodes(&mut rig);
    let below = all.iter().find(|node| node.info.label == "Below");
    assert!(below.expect("it is there").bounds.y < 60.0);
}

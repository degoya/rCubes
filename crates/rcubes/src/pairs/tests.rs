use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::mouse::Button;
use iced_runtime::Task;
use rcubes_test::{Element, Rig};

use super::*;
use crate::access::{self, Role};
use crate::focus::Window;

#[derive(Debug, Clone, PartialEq)]
struct One {
    key: u32,
    name: String,
    value: String,
    on: bool,
}

struct Heads {
    pairs: Vec<One>,
    next: u32,
    shown: bool,
    state: State<u32>,
    menus: Vec<u32>,
}

impl Heads {
    fn refuses(&self, key: u32, name: &str) -> bool {
        self.pairs
            .iter()
            .any(|one| one.name == name && one.key != key)
    }

    fn add(&mut self, new: New) {
        let New { name, value, on } = new;
        let key = self.next;
        self.next += 1;
        self.pairs.push(One {
            key,
            name,
            value,
            on,
        });
    }
}

fn words() -> Words {
    let word = str::to_owned;
    Words {
        name: word("Name"),
        value: word("Value"),
        on: word("On"),
        off: word("Off"),
        new: word("New name"),
        tools: word("Edit pairs"),
        up: word("Up"),
        down: word("Down"),
        remove: word("Remove"),
        more: word("More"),
        secret: ["Show", "hidden", "Hide"].map(word),
    }
}

fn view(heads: &Heads) -> Element<'_, Event<u32>> {
    let pairs = heads.pairs.iter().map(|one| {
        let is_twice = heads.refuses(one.key, &one.name);
        let pair = Pair::new(one.key, one.name.clone(), one.value.clone())
            .on(one.on)
            .wrong(is_twice.then_some("Twice"));
        if one.name == "Token" {
            pair.secret(heads.shown)
        } else {
            pair
        }
    });
    let pairs = Pairs::new("Heads", words(), pairs, heads.next, &heads.state, |event| {
        event
    });
    Window::new(pairs).into()
}

fn update(heads: &mut Heads, event: Event<u32>) -> Task<Event<u32>> {
    match heads.state.update(event) {
        Some(Change::Write { texts, ticks, new }) => {
            if let Some((key, Of::Name, name)) = heads.state.typed()
                && heads.refuses(*key, name)
            {
                heads.state.refuse("There is one already");
                return Task::none();
            }
            for (key, of, text) in texts {
                let one = heads.pairs.iter_mut().find(|one| one.key == key).unwrap();
                match of {
                    Of::Name => one.name = text,
                    Of::Value => one.value = text,
                }
            }
            for (key, on) in ticks {
                let one = heads.pairs.iter_mut().find(|one| one.key == key).unwrap();
                one.on = on;
            }
            new.into_iter().for_each(|new| heads.add(new));
        }
        Some(Change::Turn { keys, on }) => {
            let pairs = heads.pairs.iter_mut();
            pairs
                .filter(|one| keys.contains(&one.key))
                .for_each(|one| one.on = on);
        }
        Some(Change::Show { shown, .. }) => heads.shown = shown,
        Some(Change::Move { keys, place }) => {
            place.bring(&mut heads.pairs, &keys, |one| one.key);
        }
        Some(Change::Remove(keys)) => heads.pairs.retain(|one| !keys.contains(&one.key)),
        Some(Change::Menu { key, .. }) => heads.menus.push(key),
        None => {}
    }
    Task::none()
}

type HeadsRig = Rig<Heads, Event<u32>>;

/// Accept, Token and Agent, with the keys 0, 1 and 2.
fn rig(state: State<u32>) -> HeadsRig {
    let mut heads = Heads {
        pairs: Vec::new(),
        next: 0,
        shown: false,
        state,
        menus: Vec::new(),
    };
    for (name, value) in [
        ("Accept", "text/html"),
        ("Token", "pass-word"),
        ("Agent", "Cube"),
    ] {
        heads.add(New {
            name: name.into(),
            value: value.into(),
            on: true,
        });
    }
    let mut rig = Rig::new(heads, view, update, (400.0, 400.0));
    rig.named(Named::Tab);
    rig
}

fn names(rig: &HeadsRig) -> Vec<&str> {
    rig.app.pairs.iter().map(|one| &*one.name).collect()
}

fn nodes(rig: &mut HeadsRig) -> Vec<access::Node> {
    rig.result(access::tree()).unwrap()
}

fn has_grid(rig: &mut HeadsRig) -> bool {
    let mut nodes = nodes(rig).into_iter();
    nodes.any(|node| node.info.role == Role::GridCell && node.focused)
}

fn shows(rig: &mut HeadsRig, words: &str) -> bool {
    rig.texts().iter().any(|(text, _)| text == words)
}

fn letter(rig: &mut HeadsRig, letter: &str) {
    rig.press(Key::Character(letter.into()), Modifiers::COMMAND);
}

/// The cursor in the empty row.
fn at_end() -> HeadsRig {
    let mut rig = rig(State::at(2, Of::Name));
    rig.named(Named::ArrowDown);
    assert_eq!(rig.app.state.cursor(), None);
    rig
}

#[test]
fn what_is_typed_in_the_empty_row_becomes_a_pair() {
    let mut rig = at_end();
    rig.write("Host");
    rig.frame();
    assert!(shows(&mut rig, "New name"), "the next empty row is there");
    assert_eq!(rig.app.pairs.len(), 3);
    rig.named(Named::Tab);
    assert_eq!(names(&rig), ["Accept", "Token", "Agent", "Host"]);
    assert_eq!(rig.app.state.cursor(), Some(&3), "and its value comes next");
    assert!(has_grid(&mut rig));
    rig.write("example.org");
    rig.named(Named::Enter);
    assert_eq!(rig.app.pairs[3].value, "example.org");
    assert_eq!(rig.app.state.cursor(), None);
    // Enter leads to the next new one at once.
    rig.named(Named::ArrowLeft);
    rig.write("a");
    rig.named(Named::Enter);
    rig.write("b");
    rig.named(Named::Enter);
    assert_eq!(names(&rig)[4..], ["a", "b"]);
}

#[test]
fn nothing_typed_makes_no_pair() {
    let mut rig = at_end();
    rig.named(Named::Enter);
    rig.named(Named::Enter);
    rig.write("Host");
    rig.named(Named::Escape);
    rig.write("Host");
    for _ in 0..4 {
        rig.named(Named::Backspace);
    }
    rig.named(Named::Tab);
    assert_eq!(rig.app.pairs.len(), 3);
    assert_eq!(rig.app.state.cursor(), None);
    assert!(has_grid(&mut rig));
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.state.cursor(), Some(&2));
}

#[test]
fn a_name_that_is_refused_stays_in_its_field() {
    let mut rig = at_end();
    rig.write("Agent");
    rig.named(Named::Tab);
    rig.frame();
    assert_eq!(rig.app.pairs.len(), 3);
    assert!(shows(&mut rig, "There is one already"));
    // Neither a press elsewhere nor a key loses it.
    let elsewhere = rig.find("text/html");
    rig.click(elsewhere);
    rig.frame();
    rig.write("s");
    rig.named(Named::Enter);
    assert_eq!(names(&rig), ["Accept", "Token", "Agent", "Agents"]);
    // The same for one that is there.
    rig.app.state = State::at(0, Of::Name);
    rig.write("Token");
    rig.named(Named::Enter);
    assert_eq!(names(&rig)[0], "Accept");
    rig.named(Named::Escape);
    assert_eq!(names(&rig)[0], "Accept");
    assert!(has_grid(&mut rig));
}

#[test]
fn what_is_wrong_is_said_below_and_told() {
    let mut rig = rig(State::at(0, Of::Name));
    rig.app.pairs[0].name = "Agent".into();
    rig.frame();
    assert!(shows(&mut rig, "Twice"));
    let told = |node: access::Node| node.info.label == "Agent, Twice";
    assert!(nodes(&mut rig).into_iter().any(told));
    rig.named(Named::ArrowDown);
    assert!(!shows(&mut rig, "Twice"));
}

#[test]
fn pairs_go_on_and_off() {
    let mut rig = rig(State::at(0, Of::Name));
    rig.named(Named::ArrowLeft);
    rig.write(" ");
    assert!(!rig.app.pairs[0].on);
    let told = |node: access::Node| node.info.label == "Accept, Off";
    assert!(nodes(&mut rig).into_iter().any(told));
    rig.named(Named::Enter);
    assert!(rig.app.pairs[0].on);
}

#[test]
fn pairs_are_moved_by_keys_and_by_buttons() {
    let mut rig = rig(State::at(2, Of::Value));
    rig.press(Key::Named(Named::ArrowUp), Modifiers::ALT);
    assert_eq!(names(&rig), ["Accept", "Agent", "Token"]);
    // Both go together, and stop at the end.
    rig.press(Key::Named(Named::ArrowUp), Modifiers::SHIFT);
    for _ in 0..3 {
        rig.press(Key::Named(Named::ArrowDown), Modifiers::ALT);
    }
    assert_eq!(names(&rig), ["Token", "Accept", "Agent"]);
    assert!(has_grid(&mut rig));
    let up = nodes(&mut rig).into_iter();
    let up = up.filter(|node| node.info.role == Role::Button && node.info.label == "Up");
    let up = up.map(|node| node.bounds.center()).next().unwrap();
    rig.click(up);
    assert_eq!(names(&rig), ["Accept", "Agent", "Token"]);
}

#[test]
fn a_removed_pair_gives_the_cursor_to_the_next() {
    let mut rig = rig(State::at(1, Of::Name));
    let remove = |rig: &mut HeadsRig| {
        let all = nodes(rig).into_iter();
        let mut all = all.filter(|node| node.info.label == "Remove");
        let at = all.next().unwrap().bounds.center();
        rig.click(at);
    };
    remove(&mut rig);
    assert_eq!(names(&rig), ["Accept", "Agent"]);
    assert_eq!(rig.app.state.cursor(), Some(&2));
    remove(&mut rig);
    assert_eq!(names(&rig), ["Accept"]);
    assert_eq!(rig.app.state.cursor(), None);
    remove(&mut rig);
    assert_eq!(names(&rig), ["Accept"], "the empty row stays");
}

#[test]
fn several_lines_from_the_clipboard_are_several_pairs() {
    let mut rig = at_end();
    rig.copy("Host\texample.org\nPort\t80\n\nPath\t/\n");
    letter(&mut rig, "v");
    assert_eq!(names(&rig)[3..], ["Host", "Port", "Path"]);
    assert_eq!(rig.app.pairs[4].value, "80");
    // A whole table goes there and back.
    letter(&mut rig, "a");
    letter(&mut rig, "c");
    let copied = rig.copied().unwrap().to_owned();
    assert!(copied.starts_with("On\tAccept\ttext/html\n"), "{copied}");
}

#[test]
fn a_hidden_value_is_neither_copied_nor_told_nor_lost() {
    let mut rig = rig(State::at(1, Of::Value));
    let tells = |rig: &mut HeadsRig| {
        let mut nodes = nodes(rig).into_iter();
        let told = nodes.any(|node| format!("{:?}", node.info).contains("pass-word"));
        told || rig
            .texts()
            .iter()
            .any(|(text, _)| text.contains("pass-word"))
    };
    assert!(!tells(&mut rig));
    letter(&mut rig, "a");
    letter(&mut rig, "x");
    let copied = rig.copied().unwrap();
    assert!(copied.contains("text/html") && !copied.contains("pass-word"));
    assert_eq!(rig.app.pairs[1].value, "pass-word", "it was not cut either");
    assert_eq!(rig.app.pairs[0].value, "");
    rig.app.pairs[1].name = "Token".into();
    rig.app.state = State::at(1, Of::Value);
    rig.named(Named::F2);
    rig.frame();
    assert!(!tells(&mut rig));
    letter(&mut rig, "c");
    assert_ne!(rig.copied(), Some("pass-word"));
    rig.named(Named::Escape);
    // The tick and the button of its row are the next stops.
    rig.named(Named::Tab);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(rig.app.shown && tells(&mut rig));
}

#[test]
fn a_right_click_asks_for_a_menu() {
    let mut rig = rig(State::default());
    let at = rig.find("Agent");
    rig.point(at);
    rig.hold(at, Button::Right);
    rig.let_go(Button::Right);
    assert_eq!(rig.app.menus, [2]);
    assert_eq!(rig.app.state.cursor(), Some(&2));
}

#[test]
fn a_finger_turns_a_tick_and_types_a_new_pair() {
    use iced_core::touch::{self, Finger};
    let mut rig = rig(State::default());
    let tap = |rig: &mut HeadsRig, position| {
        let id = Finger(1);
        for event in [
            touch::Event::FingerPressed { id, position },
            touch::Event::FingerLifted { id, position },
        ] {
            rig.send(iced_core::Event::Touch(event));
        }
    };
    let name = rig.find("Accept");
    let tick = iced_core::Point::new(12.0, name.y);
    tap(&mut rig, tick);
    assert!(!rig.app.pairs[0].on);
    let empty = rig.find("New name");
    tap(&mut rig, empty);
    tap(&mut rig, empty);
    rig.write("Host");
    rig.named(Named::Enter);
    assert_eq!(names(&rig)[3], "Host");
}

use super::state::{Asks, Did};
use super::*;
use crate::list;
use crate::theme::{Missing, Rgb, Saved, Slot};

const SLOTS: &[Slot] = &[
    Slot {
        token: "window",
        missing: Missing::Fixed {
            light: Rgb([250; 3]),
            dark: Rgb([27; 3]),
        },
        on: &[],
    },
    Slot {
        token: "text",
        missing: Missing::Fixed {
            light: Rgb([20; 3]),
            dark: Rgb([235; 3]),
        },
        on: &["window"],
    },
];

fn known(key: &str, name: &str, own: bool) -> Known {
    Known {
        key: key.to_owned(),
        theme: Saved::new(name, false).unwrap(),
        own,
        used: false,
    }
}

fn all() -> Vec<Known> {
    vec![
        known("a", "Day", false),
        known("b", "Fog", true),
        known("c", "Sea", true),
    ]
}

fn does(state: &mut State, did: Did) -> Option<Outcome> {
    state.update(&all(), Event(did))
}

fn on(key: &str) -> State {
    let mut state = State::default();
    state.choose(key);
    state
}

fn saved(outcome: Option<Outcome>) -> (Option<String>, String) {
    match outcome {
        Some(Outcome::Save { key, theme }) => (key, theme.name().to_owned()),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_copy_gets_a_free_name_and_what_is_built_in_stays() {
    let mut state = on("a");
    assert_eq!(
        saved(does(&mut state, Did::Duplicate)),
        (None, "Day (2)".into())
    );
    for did in [Did::Edit, Did::Delete] {
        assert_eq!(does(&mut state, did), None);
    }
    assert!(state.preview().is_none() && state.asks.is_none());
    does(&mut state, Did::List(list::Event::Open("a".into())));
    assert!(state.preview().is_none());
    does(&mut state, Did::List(list::Event::Open("b".into())));
    assert_eq!(state.preview().unwrap().name(), "Fog");
}

#[test]
fn a_colour_shows_at_once_goes_back_and_is_saved() {
    let mut state = on("b");
    does(&mut state, Did::Edit);
    let place = super::state::Place::Token("window");
    let blue = Rgb([0, 0, 200]);
    does(&mut state, Did::Pick(place, Rgb([250; 3])));
    assert_eq!(
        state.preview().unwrap().get("window"),
        None,
        "only looked at"
    );
    does(&mut state, Did::Picked(blue.into()));
    assert_eq!(state.preview().unwrap().get("window"), Some(blue));
    does(&mut state, Did::Reset(place));
    assert_eq!(state.preview().unwrap().get("window"), None);
    does(&mut state, Did::Pick(place, Rgb([250; 3])));
    does(&mut state, Did::Picked(blue.into()));
    does(&mut state, Did::Name("  ".into()));
    assert_eq!(does(&mut state, Did::Save), None);
    assert!(state.preview().is_some(), "without a name it stays open");
    does(&mut state, Did::Name("day".into()));
    let Some(Outcome::Save { key, theme }) = does(&mut state, Did::Save) else {
        panic!("it is saved");
    };
    assert_eq!((key.as_deref(), theme.name()), (Some("b"), "day (2)"));
    assert_eq!(theme.get("window"), Some(blue));
    assert!(state.preview().is_none());
}

#[test]
fn cancel_leaves_everything_as_it_was() {
    let mut state = on("b");
    does(&mut state, Did::Edit);
    does(&mut state, Did::Accent(Some(Rgb([1, 2, 3]))));
    assert_eq!(state.preview().unwrap().accent, Some(Rgb([1, 2, 3])));
    assert_eq!(does(&mut state, Did::Cancel), None);
    assert!(state.preview().is_none());
}

#[test]
fn a_theme_is_deleted_after_a_question_and_the_next_is_chosen() {
    let mut state = on("b");
    assert_eq!(does(&mut state, Did::Delete), None);
    assert_eq!(state.asks, Some(Asks::Delete("b".into())));
    does(&mut state, Did::Stop);
    assert_eq!(does(&mut state, Did::DeleteYes), None, "the answer was no");
    does(&mut state, Did::Delete);
    let gone = does(&mut state, Did::DeleteYes);
    assert_eq!(gone, Some(Outcome::Delete("b".into())));
    assert_eq!(state.chosen(), Some("c"));
    does(&mut state, Did::Delete);
    does(&mut state, Did::DeleteYes);
    assert_eq!(state.chosen(), Some("b"), "the one before the last");

    let mut themes = all();
    themes[1].used = true;
    let mut state = on("b");
    assert_eq!(state.update(&themes, Event(Did::Delete)), None);
    assert_eq!(state.asks, None, "the program uses it");
}

#[test]
fn a_file_with_a_known_name_is_asked_about() {
    let file = |name| Saved::new(name, true).unwrap();
    let mut state = State::default();
    let new = state.import(&all(), file("New"));
    assert_eq!(saved(new), (None, "New".into()));
    assert_eq!(state.import(&all(), file("FOG")), None);
    assert_eq!(
        saved(does(&mut state, Did::Replace)),
        (Some("b".into()), "FOG".into())
    );
    assert_eq!(state.import(&all(), file("Fog")), None);
    assert_eq!(
        saved(does(&mut state, Did::KeepBoth)),
        (None, "Fog (2)".into())
    );
    assert_eq!(state.import(&all(), file("Day")), None);
    assert_eq!(
        does(&mut state, Did::Replace),
        None,
        "what is built in stays"
    );
}

#[test]
fn what_was_wrong_with_a_file_goes_with_the_next_step() {
    let mut state = on("a");
    state.refuse("no theme");
    assert!(state.wrong.is_some());
    does(
        &mut state,
        Did::List(list::Event::Click {
            key: "b".into(),
            ctrl: false,
            shift: false,
        }),
    );
    assert_eq!((state.wrong.as_deref(), state.chosen()), (None, Some("b")));
}

#[test]
fn a_long_name_has_room_for_its_number() {
    let long = "x".repeat(64);
    let mut themes = all();
    themes.push(known("d", &long, true));
    let mut state = on("d");
    let (_, name) = saved(state.update(&themes, Event(Did::Duplicate)));
    assert_eq!(name.chars().count(), 64);
    assert!(name.ends_with("x (2)"));
}

#[test]
fn a_used_theme_is_not_replaced_by_one_of_the_other_mode() {
    let mut themes = all();
    themes[1].used = true;
    let mut state = State::default();
    let file = |dark| Saved::new("Fog", dark).unwrap();
    assert_eq!(state.import(&themes, file(true)), None);
    assert_eq!(state.update(&themes, Event(Did::Replace)), None);
    assert_eq!(state.import(&themes, file(false)), None);
    let (key, _) = saved(state.update(&themes, Event(Did::Replace)));
    assert_eq!(key.as_deref(), Some("b"));
}

#[test]
fn an_answer_counts_for_what_is_there_then() {
    let mut state = on("b");
    does(&mut state, Did::Delete);
    let mut themes = all();
    themes[1].used = true;
    assert_eq!(
        state.update(&themes, Event(Did::DeleteYes)),
        None,
        "used by now"
    );

    assert_eq!(state.import(&all(), Saved::new("Fog", true).unwrap()), None);
    themes.remove(1);
    let new = state.update(&themes, Event(Did::Replace));
    assert_eq!(saved(new), (None, "Fog".into()), "it is not lost");

    does(
        &mut state,
        Did::List(list::Event::Go {
            key: "b".into(),
            ctrl: false,
            shift: false,
        }),
    );
    does(&mut state, Did::Delete);
    let go = list::Event::Go {
        key: "c".into(),
        ctrl: false,
        shift: false,
    };
    assert_eq!(state.update(&themes, Event(Did::List(go))), None);
    assert_eq!(state.asks, None, "nobody is asked about what is gone");
}

#[test]
fn a_file_that_replaces_the_edited_theme_closes_the_editor() {
    let mut state = on("b");
    does(&mut state, Did::Edit);
    assert_eq!(state.import(&all(), Saved::new("Fog", true).unwrap()), None);
    assert!(does(&mut state, Did::Replace).is_some());
    assert!(state.preview().is_none(), "else it would be written over");
}

#[test]
fn a_new_name_is_free_also_with_a_space_before_it() {
    let mut state = State::default();
    does(&mut state, Did::New(" Fog".into()));
    assert_eq!(state.preview().unwrap().name(), "Fog (2)");
}

mod shown {
    use iced_core::keyboard::key::Named;
    use iced_runtime::Task;
    use rcubes_test::{Rig, load_font};

    use super::*;
    use crate::Element;
    use crate::focus::Window;
    use crate::input::ColorWords;
    use crate::layout::over;

    struct App {
        kit: Kit,
        themes: Vec<Known>,
        state: State,
        done: Vec<Outcome>,
    }

    fn words() -> Words {
        let own = str::to_owned;
        Words {
            light: own("light"),
            dark: own("dark"),
            built_in: own("built in"),
            own: own("own"),
            new: own("New"),
            new_name: own("New theme"),
            duplicate: own("Duplicate"),
            edit: own("Edit"),
            delete: own("Delete"),
            import: own("Import"),
            export: own("Export"),
            only_duplicate: own("Only duplicate"),
            in_use: own("In use"),
            delete_title: own("Delete it?"),
            taken_title: own("The name is taken"),
            replace: own("Replace"),
            keep_both: own("Keep both"),
            cancel: own("Cancel"),
            theme: own("Theme"),
            name: own("Name"),
            name_missing: own("A name is missing"),
            system_accent: own("Accent of the system"),
            accent: own("Accent"),
            reset: own("Reset"),
            save: own("Save"),
            warning: own("Warning"),
            weak: own("Hard to read:"),
            error: own("Error"),
            color: ColorWords {
                shade: own("Shade"),
                hue: own("Hue"),
                hex: "Value".into(),
                wrong: own("No colour"),
            },
        }
    }

    fn view(app: &App) -> Element<'_, Event> {
        let block = || {
            Themes::new(
                "Themes",
                words(),
                &app.kit,
                &app.themes,
                &app.state,
                |event| event,
            )
        };
        let page = iced_widget::scrollable(Element::from(block()));
        Window::new(over(page, block().dialog())).into()
    }

    fn rig(key: &str) -> Rig<App, Event> {
        load_font(crate::icon::FONT);
        let group = |name: &str, token, words: &str| Group {
            name: name.to_owned(),
            colors: vec![(token, words.to_owned())],
        };
        let app = App {
            kit: Kit {
                slots: SLOTS,
                groups: vec![
                    group("Ground", "window", "Window"),
                    group("Words", "text", "Text"),
                ],
                tile: &["window", "text"],
                accent: Rgb([0, 80, 200]),
            },
            themes: all(),
            state: on(key),
            done: Vec::new(),
        };
        let update = |app: &mut App, event| {
            app.done.extend(app.state.update(&app.themes, event));
            Task::none()
        };
        Rig::new(app, view, update, (900.0, 700.0))
    }

    fn press(rig: &mut Rig<App, Event>, words: &str) {
        let at = rig.find(words);
        rig.click(at);
        rig.frame();
    }

    #[test]
    fn what_is_built_in_says_why_it_cannot_be_changed() {
        let mut rig = rig("a");
        press(&mut rig, "Edit");
        press(&mut rig, "Delete");
        assert!(rig.app.state.preview().is_none() && rig.app.state.asks.is_none());
        rig.find("Only duplicate");
        press(&mut rig, "Duplicate");
        assert_eq!(rig.app.done.len(), 1);
    }

    #[test]
    fn a_colour_that_is_hard_to_read_is_named_while_it_is_picked() {
        let mut rig = rig("b");
        press(&mut rig, "Edit");
        // A page that has just come takes no click, as the second one of a double click.
        crate::clock::pass(crate::focus::PAUSE);
        // The text of a light theme, which the library gives.
        press(&mut rig, "#141414");
        rig.find("Value");
        let pale = Rgb([240; 3]);
        rig.app.done.extend(
            rig.app
                .state
                .update(&all(), Event(Did::Picked(pale.into()))),
        );
        rig.frame();
        rig.find("Hard to read: Text / Window");
        rig.named(Named::Escape);
        assert!(rig.app.state.editing.as_ref().unwrap().picks.is_none());
        press(&mut rig, "Save");
        let Some(Outcome::Save { theme, .. }) = rig.app.done.last() else {
            panic!("a warning does not hinder");
        };
        assert_eq!(theme.get("text"), Some(pale));
    }

    #[test]
    fn the_question_is_answered_with_the_keyboard() {
        let mut rig = rig("b");
        press(&mut rig, "Delete");
        rig.find("Delete it?");
        rig.named(Named::Escape);
        assert!(rig.app.state.asks.is_none() && rig.app.done.is_empty());
    }

    #[test]
    fn a_name_that_is_taken_is_asked_about() {
        for (answer, key, name) in [
            ("Keep both", None, "Fog (2)"),
            ("Replace", Some("b"), "Fog"),
        ] {
            let mut rig = rig("a");
            let file = Saved::new("Fog", true).unwrap();
            assert_eq!(rig.app.state.import(&all(), file), None);
            rig.frame();
            crate::clock::pass(crate::focus::PAUSE);
            press(&mut rig, answer);
            let (new, called) = saved(rig.app.done.pop());
            assert_eq!((new.as_deref(), called.as_str()), (key, name));
        }
        let mut rig = rig("a");
        let file = Saved::new("Day", true).unwrap();
        assert_eq!(rig.app.state.import(&all(), file), None);
        rig.frame();
        assert!(
            rig.texts().iter().all(|(text, _)| text != "Replace"),
            "it is built in"
        );
    }

    fn nodes(rig: &mut Rig<App, Event>) -> Vec<crate::access::Node> {
        rig.result(crate::access::tree()).unwrap_or_default()
    }

    /// The name of what has the keyboard.
    fn focused(rig: &mut Rig<App, Event>) -> String {
        rig.frame();
        let all = nodes(rig);
        let one = all.into_iter().find(|node| node.focused);
        one.map(|node| node.info.label).unwrap_or_default()
    }

    fn lead(rig: &mut Rig<App, Event>, to: &str) {
        for _ in 0..30 {
            if focused(rig) == to {
                return;
            }
            rig.named(Named::Tab);
        }
        panic!("{to} cannot be reached");
    }

    #[test]
    fn the_keyboard_goes_into_the_editor_and_back() {
        let mut rig = rig("b");
        lead(&mut rig, "Edit");
        rig.named(Named::Enter);
        assert_eq!(focused(&mut rig), "Name");
        lead(&mut rig, "Cancel");
        rig.named(Named::Enter);
        assert_eq!(focused(&mut rig), "Themes");
        rig.named(Named::Enter);
        assert_eq!(focused(&mut rig), "Name");
    }

    #[test]
    fn the_keyboard_stays_at_a_colour_that_goes_back() {
        let mut rig = rig("b");
        does(&mut rig.app.state, Did::Edit);
        let place = super::super::state::Place::Token("text");
        does(&mut rig.app.state, Did::Pick(place, Rgb([20; 3])));
        does(&mut rig.app.state, Did::Picked(Rgb([1, 2, 3]).into()));
        does(&mut rig.app.state, Did::PickEnd);
        lead(&mut rig, "Reset: Text");
        rig.named(Named::Enter);
        assert_eq!(rig.app.state.preview().unwrap().get("text"), None);
        assert_eq!(focused(&mut rig), "Reset: Text");
    }

    #[test]
    fn after_deleting_the_keyboard_is_in_the_list() {
        let mut rig = rig("c");
        rig.app.themes.remove(1);
        lead(&mut rig, "Delete");
        rig.named(Named::Enter);
        rig.frame();
        let sure = rig
            .app
            .state
            .update(&rig.app.themes.clone(), Event(Did::DeleteYes));
        assert_eq!(sure, Some(Outcome::Delete("c".into())));
        rig.app.themes.pop();
        assert_eq!(
            focused(&mut rig),
            "Themes",
            "the built-in one cannot be deleted"
        );
    }

    #[test]
    fn a_fault_shows_in_the_editor_too() {
        let mut rig = rig("b");
        does(&mut rig.app.state, Did::Edit);
        rig.app.state.refuse("no theme");
        rig.frame();
        rig.find("no theme");
    }

    #[test]
    fn two_colours_of_one_name_say_their_group() {
        let mut rig = rig("b");
        rig.app.kit.groups[0].colors[0].1 = "Text".into();
        does(&mut rig.app.state, Did::Edit);
        let mut pale = rig.app.state.editing.clone().unwrap();
        pale.theme.set("text", Some(Rgb([240; 3])));
        rig.app.state.editing = Some(pale);
        rig.frame();
        rig.find("Hard to read: Words: Text / Ground: Text");
    }

    #[test]
    fn the_wheel_over_a_list_with_all_in_sight_moves_the_page() {
        let mut rig = rig("a");
        rig.resize((900.0, 100.0));
        let before = rig.find("Day");
        rig.wheel(before, -2.0);
        rig.frame();
        let day = |rig: &mut Rig<App, Event>| {
            let all = rig.texts();
            all.into_iter()
                .find(|(text, _)| text == "Day")
                .map(|(_, place)| place.center().y)
        };
        assert!(day(&mut rig).is_none_or(|y| y < before.y), "{before:?}");
    }
}

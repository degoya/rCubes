//! Sends every page through all tools of `rcubes_test`. A new page takes part by itself.
#![cfg(test)]

use std::path::Path;

use iced::advanced::widget::operation::focusable::focus_next;
use iced::keyboard::key::{Code, Named, NativeCode, Physical};
use iced::keyboard::{self, Key, Location, Modifiers};
use iced::widget::{container, scrollable};
use iced::{Element, Event, Theme};
use rcubes::access::{Role, tree};
use rcubes::command::{Command, Shortcuts};
use rcubes::focus::Window;
use rcubes::layout::over;
use rcubes_test::lint::{self, Rules};
use rcubes_test::pictures::{self, Picture};
use rcubes_test::{Rig, load_font};

use crate::app::{App, LANGUAGES, LOOKS, Message};
use crate::pages::Page;

/// The usual window, the smallest screen and a narrow window beside another one, in dots.
pub const WINDOWS: [(f32, f32); 3] = [(1280.0, 800.0), (1366.0, 768.0), (960.0, 1040.0)];

/// Look, language and scale of the pictures. A page of texts has about 100 kB for each and git keeps
/// every version, so only the first page, which shows all colours, has all of them, and the others
/// have one light, one dark and one of high contrast. What the pictures leave out others find: texts that do not fit are looked for
/// in all languages and scales, and contrast is calculated for every look.
const PICTURES: [(usize, usize, f32); 4] = [(0, 0, 1.0), (1, 1, 1.5), (2, 2, 2.0), (3, 3, 1.0)];

type View = fn(&App) -> Element<'_, Message>;

fn rig(page: Page, (look, language): (usize, usize), view: View) -> (Rig<App, Message>, Theme) {
    load_font(rcubes::icon::FONT);
    let app = App {
        look,
        language,
        page,
        ..App::default()
    };
    let theme = app.theme();
    (Rig::new(app, view, App::update, WINDOWS[0]), theme)
}

/// The page alone, or each new page would change the pictures of all others.
fn page_alone(app: &App) -> Element<'_, Message> {
    let page = app.page.view(app).map(Message::In);
    let page = scrollable(container(page).padding(rcubes::theme::space::HUGE));
    let open = app.page.over(app).map(|open| open.map(Message::In));
    Window::new(over(page, open)).into()
}

#[track_caller]
fn nothing(found: &[String]) {
    assert!(found.is_empty(), "\n{}\n", found.join("\n"));
}

#[test]
fn every_text_can_be_read() {
    let mut found = Vec::new();
    for page in Page::ALL {
        for (language, tongue) in LANGUAGES.iter().enumerate() {
            let (mut rig, theme) = rig(page, (0, language), App::view);
            let faults = rig.misfits_in(&theme, &WINDOWS);
            found.extend(
                faults
                    .iter()
                    .map(|fault| format!("{page:?}, {tongue}, {fault}")),
            );
        }
    }
    nothing(&found);
}

#[test]
fn a_page_at_rest_draws_nothing() {
    let mut found = Vec::new();
    for page in Page::ALL {
        let (mut rig, _) = rig(page, (0, 0), App::view);
        found.extend(rig.restless().map(|what| format!("{page:?}: {what}")));
    }
    nothing(&found);
}

/// With a command on a key that no block has a use for.
fn commanded(app: &App) -> Element<'_, Message> {
    let pause = "Pause".parse().ok();
    let command = Command::new("Pause", Some(Message::Look(PAUSED))).also(pause);
    Shortcuts::new(page_alone(app), [&command]).into()
}

/// No look has this number.
const PAUSED: usize = 1_000;

/// Whether the command answers its key now.
fn answers(rig: &mut Rig<App, Message>) -> bool {
    let key = Key::Named(Named::Pause);
    let messages = rig.ask(Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Code(Code::Pause),
        location: Location::Standard,
        modifiers: Modifiers::empty(),
        text: None,
        repeat: false,
    }));
    let is_it = |message: &Message| matches!(message, Message::Look(PAUSED));
    messages.iter().any(is_it)
}

/// What has the keyboard, and where it is.
fn focused(rig: &mut Rig<App, Message>) -> Vec<(Role, String, [i32; 2])> {
    let all = rig.result(tree()).unwrap_or_default().into_iter();
    let all = all.filter(|node| node.focused);
    all.map(|node| {
        let at = [node.bounds.x, node.bounds.y].map(|at| at.round() as i32);
        (node.info.role, node.info.label, at)
    })
    .collect()
}

/// The selects that are a field: somebody writes a part of the name.
const SEARCHED: [&str; 5] = ["Days", "Font", "Time zone", "Command", "Picture"];

/// Only where somebody can write do the shortcuts of commands without Ctrl rest. So each control that takes
/// the keyboard and no text has to say so, or it counts as a text field.
#[test]
fn only_text_fields_keep_the_keys_from_commands() {
    let (mut found, mut met) = (Vec::new(), Vec::new());
    for page in Page::ALL {
        let (mut rig, _) = rig(page, (0, 0), commanded);
        let mut seen = Vec::new();
        // In an editor Tab may write, and nothing comes round.
        for _ in 0..100 {
            rig.named(Named::Tab);
            let now = focused(&mut rig);
            if now.is_empty() || seen.contains(&now) {
                break;
            }
            let writes = now.iter().any(|(role, label, _)| match role {
                Role::Field => true,
                Role::Select => SEARCHED.contains(&label.as_str()),
                _ => false,
            });
            if answers(&mut rig) == writes {
                found.push(format!("{page:?}: {now:?}"));
            }
            met.extend(now.iter().map(|(role, ..)| *role));
            seen.push(now);
        }
    }
    nothing(&found);
    for role in [
        Role::Column,
        Role::Field,
        Role::GridCell,
        Role::Group,
        Role::List,
        Role::ListItem,
        Role::Select,
        Role::Slider,
        Role::Splitter,
        Role::Tab,
    ] {
        assert!(met.contains(&role), "no page has a {role:?}");
    }
}

/// A key of the keypad while Num Lock is on: as Linux tells it, and as Windows does.
fn keypad(key: Key, written: &str) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modified_key: Key::Character(written.into()),
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: Location::Numpad,
        modifiers: Modifiers::empty(),
        text: Some(written.into()),
        repeat: false,
    })
}

/// Goes with Tab through a page in two windows and presses the key at every stop, as Linux tells it and as
/// Windows does. Says where that is not the same, and how many stops there were.
fn two_keypads(page: Page, named: Named, written: &str) -> (Vec<String>, usize) {
    let mut found = Vec::new();
    let mut seen = Vec::new();
    let mut linux = rig(page, (0, 0), page_alone).0;
    let mut windows = rig(page, (0, 0), page_alone).0;
    let press = |rig: &mut Rig<App, Message>, key| {
        let said = rig.ask(keypad(key, written));
        let words = format!("{said:?}");
        rig.carry_out(said);
        words
    };
    for _ in 0..100 {
        linux.named(Named::Tab);
        windows.named(Named::Tab);
        let (now, other) = (focused(&mut linux), focused(&mut windows));
        if now != other {
            found.push(format!(
                "{page:?}: {named:?} led to {now:?}, not to {other:?}"
            ));
            break;
        }
        if now.is_empty() || seen.contains(&now) {
            break;
        }
        let said = press(&mut linux, Key::Named(named));
        if said != press(&mut windows, Key::Character(written.into())) {
            found.push(format!("{page:?}: {named:?} at {now:?} said {said}"));
        }
        seen.push(now);
    }
    (found, seen.len())
}

/// Linux calls a key of the keypad `Delete` or `ArrowUp` also when it writes, and no block may take it for
/// that.
#[test]
fn the_keypad_writes_and_neither_deletes_nor_leads_anywhere() {
    let keys = [
        (Named::Delete, ","),
        (Named::Home, "7"),
        (Named::ArrowUp, "8"),
        (Named::ArrowLeft, "4"),
        (Named::PageDown, "3"),
    ];
    let (mut found, mut count) = (Vec::new(), 0);
    std::thread::scope(|scope| {
        let all = keys.map(|(named, written)| {
            scope.spawn(move || Page::ALL.map(|page| two_keypads(page, named, written)))
        });
        for (bad, stops) in all
            .into_iter()
            .flat_map(|key| key.join().expect("no panic"))
        {
            found.extend(bad);
            count += stops;
        }
    });
    nothing(&found);
    assert!(count > 500, "only {count} stops");
}

#[test]
fn every_page_looks_as_before() {
    let mut all = Vec::new();
    for page in Page::ALL {
        let count = if page == Page::ALL[0] { 4 } else { 3 };
        for (look, language, scale) in PICTURES.into_iter().take(count) {
            let (mut rig, theme) = rig(page, (look, language), page_alone);
            rig.resize((640.0, 100.0));
            assert!(rig.unroll(), "{page:?} is too high for a picture");
            nothing(&rig.misfits(&theme));
            if page == Page::Calendar {
                // The check scrolls all to the top. A calendar begins where the work begins.
                rig = self::rig(page, (look, language), page_alone).0;
                rig.resize((640.0, 100.0));
                assert!(rig.unroll());
            }
            // The first control with its ring. A page without controls stays as it is.
            let _: Option<()> = rig.result(focus_next());
            if matches!(page, Page::Float | Page::Dialog) {
                // The menu or the dialog, or the picture would show nothing of what opens.
                rig.named(Named::Enter);
                nothing(&rig.misfits(&theme));
            }
            let (size, dots) = rig.picture(&theme, scale);
            let look = LOOKS[look]
                .0
                .to_lowercase()
                .replace(", ", "-")
                .replace(' ', "-");
            all.push(Picture {
                name: format!("{page:?}-{look}").to_lowercase(),
                size,
                dots,
            });
        }
    }
    // The whole window in English, for the readme.
    for (name, page, look) in [
        ("window-dark", Page::Input, 1),
        ("window-light", Page::Pick, 0),
    ] {
        let (mut rig, theme) = rig(page, (look, 0), App::view);
        rig.resize((960.0, 640.0));
        nothing(&rig.misfits(&theme));
        let (size, dots) = rig.picture(&theme, 1.5);
        all.push(Picture {
            name: name.to_owned(),
            size,
            dots,
        });
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("pictures");
    nothing(&compared(&folder, "pages", all));
}

/// A window has the buttons and the edges of the system on a Mac, so a title bar looks different
/// there, and the menu of a text field has the signs for the keys of a Mac. They have pictures of
/// their own then, in `pictures/mac`; all others are the same everywhere. The font of the pictures
/// has no sign for Cmd, so a box stands for it.
pub fn compared(folder: &Path, own: &str, all: Vec<Picture>) -> Vec<String> {
    let others = ["title-", "text-field-menu-"];
    let is_other = |name: &str| {
        cfg!(target_os = "macos") && others.iter().any(|other| name.starts_with(other))
    };
    let (mac, all): (Vec<_>, Vec<_>) = all.into_iter().partition(|one| is_other(&one.name));
    let mut wrong = pictures::compare(folder, &all);
    if !mac.is_empty() {
        // What is drawn for the Mac is not missing here.
        let elsewhere = |what: &String| {
            mac.iter().any(|one| {
                let file = folder.join(format!("{}.png", one.name));
                what.starts_with(&format!("{}: no test draws", file.display()))
            })
        };
        wrong.retain(|what| !elsewhere(what));
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("pictures/mac");
        wrong.extend(pictures::compare(&folder.join(own), &mac));
    }
    wrong
}

#[test]
fn the_code_keeps_the_rules() {
    let rules = Rules {
        // `choice` is the wrapper of the side bar in `app`.
        stops: &["Stop", "choice"],
        labels: &["Stop::field", "Label"],
        colours: &["Rgb"],
    };
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(1);
    let crates = crates.expect("the folder of all crates");
    let mut found = Vec::new();
    for folder in ["gallery/src", "rcubes/src"] {
        found.extend(lint::check(&crates.join(folder), &rules));
    }
    nothing(&found);
}

#[test]
fn the_example_in_the_readme_is_the_one_that_is_built() {
    let readme = include_str!("../../../README.md").replace("\r\n", "\n");
    let example = include_str!("../examples/smallest.rs").replace("\r\n", "\n");
    assert!(readme.contains(&format!("```rust\n{example}```")));
}

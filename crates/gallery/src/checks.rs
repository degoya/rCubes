//! Sends every page through all tools of `rcubes_test`. A new page takes part by itself.
#![cfg(test)]

use std::path::Path;

use iced::advanced::widget::operation::focusable::focus_next;
use iced::keyboard::key::Named;
use iced::widget::{container, scrollable};
use iced::{Element, Theme};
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

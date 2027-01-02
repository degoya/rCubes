//! The examples of the wiki. Each page of `docs/wiki` has its file here: the page shows pieces of that file, and
//! the pictures are drawn from it. So no example is only text, and no picture shows something else.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use iced::keyboard::Modifiers;
use iced::widget::container;
use iced::{Element, Theme};
use rcubes::focus::Window;
use rcubes_test::pictures::Picture;
use rcubes_test::{Rig, load_font};

use crate::app::LOOKS;

/// The file of each example and the page that shows it.
macro_rules! pages {
    ($($module:ident $page:literal,)+) => {
        $(mod $module;)+
        const PAGES: &[(&str, &str, fn(&mut Shoot))] = &[$((
            $page,
            include_str!(concat!("wiki/", stringify!($module), ".rs")),
            $module::pictures,
        ),)+];
    };
}

pages! {
    buttons "Buttons",
    pressed "Toggle-group-segments",
    split_button "Split-button",
    link "Link",
    choices "Checkbox-radio-switch",
    text_field "Text-field",
    text_area "Text-area",
    code "Code-editor",
    rich "Text-editor",
    find "Find-bar",
    search_field "Search-field",
    number_field "Number-field",
    date "Date",
    span "Span-of-days",
    time "Time",
    calendar "Calendar",
    slider "Slider",
    range "Range",
    stars "Stars",
    knob "Knob",
    colour_picker "Colour-picker",
    fonts "Font",
    path_field "Path-field",
    tooltip "Tooltip",
    popover "Popover",
    menu "Menu",
    menu_bar "Menu-bar",
    select "Select",
    combo "Choice-with-search",
    several "Choice-of-several",
    suggestions "Suggestions",
    mentions "Mentions",
    chips "Chips",
    moving_chips "Moving-chips",
    chips_in_a_line "Chips-in-a-line",
    filters "Filter-bar",
    palette "Command-palette",
    signs "Signs",
    branch "Choice-in-a-tree",
    list "List",
    table "Table",
    wide_table "Wide-table",
    choosing_columns "Choosing-columns",
    moving "Moving-rows",
    dragging "Dragging",
    kanban "Task-board",
    tree "Tree",
    renaming "Renaming",
    cells "Cells",
    nested "Tree-with-columns",
    data "Data-tree",
    compare "Comparison",
    properties "Properties",
    rules "Rules",
    pairs "Names-and-values",
    brief "Brief-list",
    tiles "Tiles",
    path_bar "Path-bar",
    tabs "Tabs",
    ribbon "Ribbon",
    own_ribbon "Own-ribbon",
    title "Title-bar",
    toolbar "Toolbar",
    rail "Navigation-bar",
    status "Status-bar",
    split "Split",
    sections "Sections",
    dock "Dock",
    grid "Grid",
    panels "Floating-panels",
    timeline "Timeline",
    chart "Chart",
    board "Board",
    shortcut "Shortcut",
    drawn_keys "Drawn-keys",
    chat "Chat",
    commands "Commands",
    undo "Undo",
    message_bar "Message-bar",
    toasts "Toasts",
    progress "Progress",
    meter "Meter",
    wave "Waveform",
    disc "Disc",
    pads "Pads",
    spinner "Ring-and-spinner",
    small_parts "Empty-view-count-and-fold",
    pane "Loading-empty-error",
    card "Card",
    dialog "Dialog",
    row_of_buttons "Row-of-buttons",
    form "Form",
    steps "Wizard-and-steps",
    settings_page "Settings-page",
    settings_cards "Settings-in-cards",
    themes "Theme-editor",
    picture "Picture",
    annotate "Picture-with-notes",
    print "Print-preview",
    printing "Printing",
    zoom "Zoom",
    files "Place-for-files",
    texts "Text",
    icons "Icons",
    colours "Colours-and-themes",
    designs "Designs",
    distances "Distances-and-density",
    keyboard "Keyboard-and-focus",
    reader "Screen-readers",
    system "System-settings",
    geometry "Remembering-a-window",
    testing "Testing",
    looks "Look-of-your-program",
    person "Person",
    words "Ready-words",
}

/// What is held together with the letter of a control. A test that takes Alt is red on a Mac.
pub const LETTER: Modifiers = if cfg!(target_os = "macos") {
    Modifiers::ALT.union(Modifiers::CTRL)
} else {
    Modifiers::ALT
};

/// What leads to the ends of a text and over whole words.
pub const JUMP: Modifiers = if cfg!(target_os = "macos") {
    Modifiers::ALT
} else {
    Modifiers::CTRL
};

/// Takes the pictures of all pages.
#[derive(Default)]
pub struct Shoot {
    pictures: Vec<Picture>,
    faults: Vec<String>,
}

impl Shoot {
    /// One light and one dark picture, `<name>-light` and `<name>-dark`, of the whole window that `open`
    /// opens. It may be used before, for example with a key that opens a menu. Make it just large enough.
    pub fn take<App, Message: Send + 'static>(
        &mut self,
        name: &str,
        open: impl Fn() -> Rig<App, Message>,
    ) {
        self.looks(name, 2, open);
    }

    /// The same in all four looks, also `-high-contrast` and `-high-contrast-light`.
    pub fn all_looks<App, Message: Send + 'static>(
        &mut self,
        name: &str,
        open: impl Fn() -> Rig<App, Message>,
    ) {
        self.looks(name, LOOKS.len(), open);
    }

    fn looks<App, Message: Send + 'static>(
        &mut self,
        name: &str,
        count: usize,
        open: impl Fn() -> Rig<App, Message>,
    ) {
        for (look, colors) in &LOOKS[..count] {
            let theme: Theme = colors.theme(*look);
            let look = look.to_lowercase().replace(", ", "-").replace(' ', "-");
            self.one(format!("{name}-{look}"), &theme, open());
        }
    }

    /// One picture in the colours of this theme.
    pub fn one<App, Message: Send + 'static>(
        &mut self,
        name: String,
        theme: &Theme,
        mut rig: Rig<App, Message>,
    ) {
        // Before the check, which scrolls everything back to its start.
        let (size, dots) = rig.picture(theme, 2.0);
        let faults = rig.misfits(theme);
        self.faults
            .extend(faults.iter().map(|fault| format!("{name}: {fault}")));
        self.pictures.push(Picture { name, size, dots });
    }
}

/// Whether these words are in sight.
#[cfg(test)]
pub fn shows<App, Message: Send + 'static>(rig: &mut Rig<App, Message>, words: &str) -> bool {
    rig.texts().iter().any(|(text, _)| text == words)
}

/// What every program has round its content, and some room for the edge of the picture.
pub fn framed<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    Window::new(container(content).padding(16)).into()
}

fn root() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2);
    root.expect("the folder of the repository").to_path_buf()
}

/// Every page with its name, without the side bar.
fn written() -> Vec<(String, String)> {
    let files = fs::read_dir(root().join("docs/wiki")).expect("the folder of the wiki");
    let files = files.map(|file| file.expect("a file").path());
    let files = files.filter(|file| file.extension().is_some_and(|end| end == "md"));
    let mut pages: Vec<_> = files
        .map(|file| {
            let name = file.file_stem().expect("a name").to_string_lossy();
            let text = fs::read_to_string(&file).expect("a page");
            (name.into_owned(), text.replace("\r\n", "\n"))
        })
        .filter(|(name, _)| !name.starts_with('_'))
        .collect();
    pages.sort();
    pages
}

/// The blocks of code in this language, and what stands in backticks in the rest.
fn code(page: &str, language: &str) -> (Vec<String>, Vec<String>) {
    let (mut blocks, mut spans) = (Vec::new(), Vec::new());
    let mut inside: Option<(bool, String)> = None;
    for line in page.lines() {
        match (&mut inside, line.strip_prefix("```")) {
            (None, Some(kind)) => inside = Some((kind == language, String::new())),
            (Some((wanted, block)), Some(_)) => {
                if *wanted {
                    blocks.push(std::mem::take(block));
                }
                inside = None;
            }
            (Some((_, block)), None) => {
                block.push_str(line);
                block.push('\n');
            }
            (None, None) => spans.extend(line.split('`').skip(1).step_by(2).map(str::to_owned)),
        }
    }
    (blocks, spans)
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|letter: char| !letter.is_alphanumeric() && letter != '_')
}

/// Every Rust file in the folder and below.
fn sources(folder: &Path, all: &mut String) {
    for file in fs::read_dir(folder).expect("a folder") {
        let file = file.expect("a file").path();
        if file.is_dir() {
            sources(&file, all);
        } else if file.extension().is_some_and(|end| end == "rs") {
            all.push_str(&fs::read_to_string(&file).expect("a source"));
        }
    }
}

#[test]
fn the_wiki_looks_as_before() {
    load_font(rcubes::icon::FONT);
    let mut shoot = Shoot::default();
    for (_, _, pictures) in PAGES {
        pictures(&mut shoot);
    }
    assert!(shoot.faults.is_empty(), "\n{}\n", shoot.faults.join("\n"));
    let folder = root().join("docs/wiki/pictures");
    let wrong = crate::checks::compared(&folder, "wiki", shoot.pictures);
    assert!(wrong.is_empty(), "\n{}\n", wrong.join("\n"));
}

#[test]
fn every_example_is_one_that_is_built() {
    let smallest = include_str!("../examples/smallest.rs").replace("\r\n", "\n");
    let mut wrong = Vec::new();
    for (name, text) in written() {
        let source = PAGES.iter().find(|(page, _, _)| *page == name);
        let source = source.map_or(String::new(), |(_, text, _)| text.replace("\r\n", "\n"));
        for block in code(&text, "rust").0 {
            // Whole lines, or half a line would count.
            let known = |source: &str| format!("\n{source}").contains(&format!("\n{block}"));
            if !known(&source) && !known(&smallest) {
                wrong.push(format!("{name}: not in its file under src/wiki:\n{block}"));
            }
        }
    }
    let names: BTreeSet<_> = written().into_iter().map(|(name, _)| name).collect();
    let lost = PAGES.iter().filter(|(page, _, _)| !names.contains(*page));
    wrong.extend(lost.map(|(page, _, _)| format!("{page}: there is no such page")));
    assert!(wrong.is_empty(), "\n{}\n", wrong.join("\n"));
}

/// The names that a file of a module gives to programs.
fn public(source: &str) -> Vec<String> {
    let source = source.replace("#[cfg(test)]\npub", "");
    let mut names = Vec::new();
    let mut rest = source.as_str();
    while let Some(at) = rest.find("\npub ") {
        rest = &rest[at + 5..];
        let end = rest.find([';', '(', '<', '\n']).unwrap_or(rest.len());
        if let Some(used) = rest.strip_prefix("use ") {
            let used = used.split(';').next().unwrap_or_default();
            let last = used.rsplit_once("::").map_or(used, |(_, last)| last);
            names.extend(
                words(last)
                    .filter(|word| !word.is_empty())
                    .map(str::to_owned),
            );
        } else if !rest.starts_with("mod ") {
            let name = rest[..end].split([':', '{']).next().unwrap_or_default();
            names.extend(name.split_whitespace().last().map(str::to_owned));
        }
    }
    names
}

#[test]
fn every_public_block_has_a_page() {
    let mut told = BTreeSet::new();
    for (name, text) in written() {
        if name != "Home" {
            for span in code(&text, "rust").1 {
                told.extend(words(&span).map(str::to_owned));
            }
        }
    }
    let mut missing = Vec::new();
    for module in [
        "access",
        "calendar",
        "annotate",
        "board",
        "branch",
        "chart",
        "chips",
        "command",
        "data",
        "date",
        "dock",
        "filter",
        "float",
        "focus",
        "form",
        "geometry",
        "icon",
        "input",
        "kanban",
        "layout",
        "list",
        "look",
        "menu_bar",
        "meter",
        "notice",
        "pairs",
        "panels",
        "path",
        "person",
        "pick",
        "print",
        "properties",
        "rail",
        "ribbon",
        "rules",
        "sections",
        "shortcut",
        "signs",
        "status",
        "system",
        "table",
        "text",
        "theme",
        "themes",
        "time",
        "timeline",
        "title",
        "toolbar",
        "tree",
        "undo",
        "wave",
        "words",
    ] {
        let file = root().join(format!("crates/rcubes/src/{module}.rs"));
        let source = fs::read_to_string(file).expect("a module");
        let names = public(&source.replace("\r\n", "\n"));
        assert!(!names.is_empty(), "{module} has nothing public");
        let names = names.into_iter().filter(|name| !told.contains(name));
        missing.extend(names.map(|name| format!("{module}::{name}")));
    }
    assert!(missing.is_empty(), "no page names {}", missing.join(", "));
}

#[test]
fn every_setting_exists() {
    let mut all = String::new();
    for name in ["rcubes", "rcubes-test"] {
        sources(&root().join("crates").join(name).join("src"), &mut all);
    }
    let mut wrong = Vec::new();
    for (name, text) in written() {
        for span in code(&text, "rust").1 {
            // `.icon(Icon)` in a table of settings.
            let Some((method, _)) = span.strip_prefix('.').and_then(|rest| rest.split_once('('))
            else {
                continue;
            };
            let there = ["(", "<"].map(|next| all.contains(&format!("fn {method}{next}")));
            if there == [false, false] {
                wrong.push(format!("{name}: .{method}() does not exist"));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}\n", wrong.join("\n"));
}

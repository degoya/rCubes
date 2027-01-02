use rcubes::Element;
use rcubes::theme::{Colors, Missing, Rgb, Role, Saved, Slot};
use rcubes::themes::{Event, Group, Kit, Known, Outcome, State, Themes, Words};

/// Every colour of the program, and what it is when a theme does not set it.
const SLOTS: &[Slot] = &[
    Slot {
        token: "window",
        missing: Missing::Role(Role::Background),
        on: &[],
    },
    Slot {
        token: "text",
        missing: Missing::Role(Role::Text),
        on: &["window"],
    },
    Slot {
        token: "wave.low",
        missing: Missing::Accent,
        on: &["window"],
    },
];

struct App {
    kit: Kit,
    themes: Vec<Known>,
    state: State,
    /// How many themes were made, for the next key. It never goes back, so no theme gets the key of another one.
    made: u32,
    words: Words,
}

fn kit() -> Kit {
    let group = |name: &str, colors: &[(&'static str, &str)]| Group {
        name: name.to_owned(),
        colors: colors
            .iter()
            .map(|(token, words)| (*token, (*words).to_owned()))
            .collect(),
    };
    Kit {
        slots: SLOTS,
        groups: vec![
            group("Window", &[("window", "Ground"), ("text", "Text")]),
            group("Waveform", &[("wave.low", "Low tones")]),
        ],
        tile: &["window", "text", "wave.low"],
        accent: Colors::LIGHT.get(Role::Accent),
    }
}

fn block(app: &App) -> Themes<'_, Event> {
    let words = app.words.clone();
    Themes::new("Themes", words, &app.kit, &app.themes, &app.state, |event| {
        event
    })
}

fn view(app: &App) -> Element<'_, Event> {
    let page = scrollable(container(block(app)).padding(space::MEDIUM));
    over(page, block(app).dialog())
}

fn update(app: &mut App, event: Event) {
    let mut todo = app.state.update(&app.themes, event);
    if todo == Some(Outcome::Import) {
        todo = import(app, &chosen_file());
    }
    match todo {
        Some(Outcome::Save { key, theme }) => save(app, key, theme),
        Some(Outcome::Delete(key)) => app.themes.retain(|known| known.key != key),
        Some(Outcome::Export(theme)) => match theme.write() {
            Ok(file) => write(&file),
            Err(fault) => app.state.refuse(fault.to_string()),
        },
        _ => {}
    }
}

fn import(app: &mut App, file: &[u8]) -> Option<Outcome> {
    let knows = |token: &str| SLOTS.iter().any(|slot| slot.token == token);
    match Saved::read(file, knows) {
        Ok(theme) => app.state.import(&app.themes, theme),
        Err(fault) => {
            app.state.refuse(fault.to_string());
            None
        }
    }
}

fn save(app: &mut App, key: Option<String>, theme: Saved) {
    let key = key.unwrap_or_else(|| {
        app.made += 1;
        format!("own-{}", app.made)
    });
    app.state.choose(key.clone());
    if let Some(known) = app.themes.iter_mut().find(|known| known.key == key) {
        known.theme = theme;
        return;
    }
    app.themes.push(Known {
        key,
        theme,
        own: true,
        used: false,
    });
}

/// The colour of the low tones, also while somebody tries another one.
fn low(app: &App, theme: &Saved) -> Option<Rgb> {
    let theme = app.state.preview().unwrap_or(theme);
    theme.fill(app.kit.slots, app.kit.accent).get("wave.low")
}

// Below: only for the picture and the test.

use iced::Task;
use iced::widget::{container, scrollable};
use rcubes::focus::Window;
use rcubes::input::ColorWords;
use rcubes::layout::over;
use rcubes::theme::space;
use rcubes_test::Rig;

use super::Shoot;

fn chosen_file() -> Vec<u8> {
    let mut theme = Saved::new("Evening", true).expect("a name");
    // fixed-colour: what stands in the file
    theme.set("wave.low", Some(Rgb([255, 180, 84])));
    theme.write().expect("a small file")
}

fn write(_file: &[u8]) {}

fn words() -> Words {
    let own = str::to_owned;
    Words {
        light: own("Light"),
        dark: own("Dark"),
        built_in: own("built in"),
        own: own("own"),
        new: own("New"),
        new_name: own("New theme"),
        duplicate: own("Duplicate"),
        edit: own("Edit"),
        delete: own("Delete"),
        import: own("Import"),
        export: own("Export"),
        only_duplicate: own("This theme comes with the program. Duplicate it to change it."),
        in_use: own("A theme in use cannot be deleted."),
        delete_title: own("Delete this theme?"),
        taken_title: own("There is a theme with this name"),
        replace: own("Replace"),
        keep_both: own("Keep both"),
        cancel: own("Cancel"),
        theme: own("Theme"),
        name: own("Name"),
        name_missing: own("Enter a name."),
        system_accent: own("Accent of the system"),
        accent: own("Accent"),
        reset: own("Reset"),
        save: own("Save"),
        warning: own("Warning"),
        weak: own("Hard to read:"),
        error: own("Error"),
        color: ColorWords {
            shade: own("Saturation and brightness"),
            hue: own("Hue"),
            hex: "Hex value".into(),
            wrong: own("Please a colour such as #1db954."),
        },
    }
}

fn window(app: &App) -> Element<'_, Event> {
    Window::new(view(app)).into()
}

fn open(width: f32, height: f32) -> Rig<App, Event> {
    let known = |key: &str, name: &str, dark, own| Known {
        key: key.to_owned(),
        theme: Saved::new(name, dark).expect("a name"),
        own,
        used: !own,
    };
    let mut sea = known("sea", "Sea", false, true);
    // fixed-colour: a theme that somebody made
    sea.theme.set("window", Some(Rgb([225, 240, 245])));
    // fixed-colour: the same
    sea.theme.set("text", Some(Rgb([120, 150, 160])));
    let mut state = State::default();
    state.choose("sea");
    let app = App {
        kit: kit(),
        themes: vec![
            known("day", "Day", false, false),
            known("night", "Night", true, false),
            sea,
        ],
        state,
        made: 0,
        words: words(),
    };
    let update = |app: &mut App, event| {
        update(app, event);
        Task::none()
    };
    Rig::new(app, window, update, (width, height))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("theme-list", || open(640.0, 200.0));
    shoot.take("theme-editor", || {
        let mut rig = open(760.0, 480.0);
        let at = rig.find("Edit");
        rig.click(at);
        rig.frame();
        rig
    });
    shoot.take("theme-picker", || {
        let mut rig = open(760.0, 480.0);
        let at = rig.find("Edit");
        rig.click(at);
        rig.frame();
        // A page that has just come takes no click, and it reads the real clock.
        std::thread::sleep(std::time::Duration::from_millis(450));
        let at = rig.find("#7896a0");
        rig.click(at);
        rig.frame();
        rig
    });
}

#[test]
fn a_file_becomes_a_theme_and_a_change_shows_at_once() {
    let mut rig = open(760.0, 480.0);
    let at = rig.find("Import");
    rig.click(at);
    rig.frame();
    let new = rig.app.themes.last().expect("the new one").clone();
    assert_eq!((new.theme.name(), new.own), ("Evening", true));
    let low = low(&rig.app, &new.theme).expect("a colour");
    assert_eq!(low.to_string(), "#ffb454");
    // The same file again has a name that is taken.
    let at = rig.find("Import");
    rig.click(at);
    rig.frame();
    // A dialog takes no click at once, and it reads the real clock.
    std::thread::sleep(std::time::Duration::from_millis(450));
    let at = rig.find("Keep both");
    rig.click(at);
    rig.frame();
    let last = rig.app.themes.last().expect("one more");
    assert_eq!(last.theme.name(), "Evening (2)");
}

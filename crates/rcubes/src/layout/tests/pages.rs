//! Pages of settings.

use super::*;
use crate::float::Select;
use crate::input::{Numbers, Separators, number, switch};
use crate::theme::Colors;

#[derive(Default)]
struct Kept {
    typed: String,
    look: Option<&'static str>,
    sound: bool,
    server: String,
    port: String,
    more: bool,
    reset: bool,
    letters: bool,
}

#[derive(Debug, Clone)]
enum Change {
    Typed(String),
    Look(&'static str),
    Sound(bool),
    Server(String),
    Port(String),
    Reset,
}

fn update(kept: &mut Kept, change: Change) -> Task<Change> {
    match change {
        Change::Typed(typed) => kept.typed = typed,
        Change::Look(look) => kept.look = Some(look),
        Change::Sound(on) => kept.sound = on,
        Change::Server(server) => kept.server = server,
        Change::Port(port) => kept.port = port,
        Change::Reset => kept.reset = true,
    }
    Task::none()
}

const ABOUT_SOUND: &str = "When a job is done.";

fn view(kept: &Kept) -> Element<'_, Change> {
    let look = Select::new("Colours", ["Light", "Dark"], kept.look, Change::Look);
    let sound = switch("Sounds", kept.sound, Some(Change::Sound(!kept.sound)));
    let server = field("Server", &kept.server).on_input(Change::Server);
    let numbers = Numbers::new(Separators::ENGLISH).between(1.0..=65_535.0);
    let port = number("Port", &kept.port, numbers).on_input(Change::Port);
    let more = kept
        .more
        .then(|| Entry::field(port).about("Only for this server."));
    let network = more.into_iter().chain([
        Entry::field(server).about("Its name in the network."),
        Entry::button("All settings", button("Reset", Some(Change::Reset))),
    ]);
    let page = Settings::new([
        Group::new(
            "General",
            [
                Entry::select(look).keywords("theme"),
                Entry::tick(sound).about(ABOUT_SOUND),
            ],
        ),
        Group::new("Network", network).about("What goes out."),
    ])
    .search(
        field("Search", &kept.typed).on_input(Change::Typed),
        "Nothing has these words.",
    );
    let page = if kept.letters { page.letters() } else { page };
    Window::new(scrollable(page)).into()
}

fn rig(kept: Kept) -> Rig<Kept, Change> {
    load_font(crate::icon::FONT);
    Rig::new(kept, view, update, (500.0, 700.0))
}

fn labels(rig: &mut Rig<Kept, Change>) -> Vec<String> {
    nodes(rig).into_iter().map(|node| node.info.label).collect()
}

#[test]
fn drawing_and_keys_follow_from_the_list() {
    let mut rig = rig(Kept::default());
    let all = labels(&mut rig);
    let order = [
        "Search", "General", "Colours", "Sounds", "Network", "Server", "Reset",
    ];
    assert_eq!(all, order);
    for wanted in ["Search", "Colours", "Sounds", "Server", "Reset"] {
        rig.named(Named::Tab);
        assert_eq!(focused(&mut rig), wanted);
        match wanted {
            "Colours" => rig.named(Named::ArrowDown),
            "Sounds" => rig.named(Named::Space),
            "Server" => rig.write("example.org"),
            "Reset" => rig.named(Named::Enter),
            _ => {}
        }
    }
    let kept = &rig.app;
    assert_eq!((kept.look, kept.sound), (Some("Light"), true));
    assert_eq!((&*kept.server, kept.reset), ("example.org", true));
}

#[test]
fn an_entry_says_its_role_its_name_and_its_state() {
    let mut rig = rig(Kept::default());
    let all = nodes(&mut rig);
    let of = |label: &str| {
        &all.iter()
            .find(|node| node.info.label == label)
            .unwrap()
            .info
    };
    assert_eq!(of("General").role, Role::Heading);
    assert_eq!(of("Network").description.as_deref(), Some("What goes out."));
    assert_eq!(of("Colours").role, Role::Select);
    assert_eq!(of("Sounds").role, Role::Switch);
    assert_eq!(of("Sounds").state.checked, Some(false));
    assert_eq!(of("Sounds").description.as_deref(), Some(ABOUT_SOUND));
    let server = of("Server").description.as_deref();
    assert_eq!(server, Some("Its name in the network."));
    assert_eq!(of("Reset").description.as_deref(), Some("All settings"));
}

#[test]
fn the_search_shows_what_has_every_word() {
    for (typed, found) in [
        ("sou", &["General", "Sounds"][..]),
        ("JOB done", &["General", "Sounds"]),
        ("theme", &["General", "Colours"]),
        ("dark", &["General", "Colours"]),
        ("network", &["Network", "Server", "Reset"]),
        ("reset", &["Network", "Reset"]),
        ("secret", &["Nothing has these words."]),
        ("sounds colours", &["Nothing has these words."]),
    ] {
        let mut rig = rig(Kept {
            server: "secret".into(),
            ..Kept::default()
        });
        rig.named(Named::Tab);
        rig.write(typed);
        let mut all = labels(&mut rig);
        assert_eq!(all.remove(0), "Search");
        assert_eq!(all, found, "{typed}");
        assert_eq!(focused(&mut rig), "Search", "it is still typed there");
    }
}

#[test]
fn what_was_found_is_marked() {
    let theme = Colors::LIGHT.theme("light");
    let mark = Colors::LIGHT.get(crate::theme::Role::Selection).0;
    let dots = |typed: &str| {
        let mut rig = rig(Kept {
            typed: typed.into(),
            ..Kept::default()
        });
        let (_, dots) = rig.picture(&theme, 1.0);
        dots.chunks(4).filter(|dot| dot[..3] == mark).count()
    };
    assert_eq!(dots(""), 0);
    // "theme" is found by a word that nobody sees.
    assert_eq!(dots("theme"), 0);
    let (one, more) = (dots("so"), dots("sounds"));
    assert!(one > 20 && more > one, "{one} {more}");
}

#[test]
fn an_entry_that_comes_does_not_take_the_focus() {
    let mut rig = rig(Kept::default());
    for _ in 0..4 {
        rig.named(Named::Tab);
    }
    rig.write("a");
    rig.app.more = true;
    rig.frame();
    rig.write("b");
    assert_eq!(focused(&mut rig), "Server");
    assert_eq!(rig.app.server, "ab");
}

#[test]
fn a_number_is_an_entry_like_any_other() {
    let mut rig = rig(Kept {
        port: "25".into(),
        more: true,
        ..Kept::default()
    });
    for _ in 0..4 {
        rig.named(Named::Tab);
    }
    assert_eq!(focused(&mut rig), "Port");
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.port, "26");
    let port = nodes(&mut rig)
        .into_iter()
        .find(|node| node.info.label == "Port");
    let about = port.unwrap().info.description;
    assert!(about.unwrap().contains("Only for this server."));
}

#[test]
fn every_entry_gets_its_own_letter() {
    let mut rig = rig(Kept {
        letters: true,
        ..Kept::default()
    });
    let held = if cfg!(target_os = "macos") {
        Modifiers::ALT | Modifiers::CTRL
    } else {
        Modifiers::ALT
    };
    // Search, Colours, Sounds, Server, Reset
    for (letter, label) in [
        ("s", "Search"),
        ("c", "Colours"),
        ("o", "Sounds"),
        ("e", "Server"),
        ("r", "Reset"),
    ] {
        rig.press(Key::Character(letter.into()), held);
        assert_eq!(focused(&mut rig), label);
    }
    assert!(rig.app.sound && rig.app.reset, "a letter also presses");
}

#[test]
fn a_page_of_settings_fits_and_rests() {
    let theme = Colors::DARK.theme("dark");
    let mut rig = rig(Kept::default());
    assert_eq!(
        rig.misfits_in(&theme, &[(500.0, 700.0)]),
        Vec::<String>::new()
    );
    assert_eq!(rig.restless(), None);
}

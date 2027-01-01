//! A window is read and used over the bus of the system, as Orca does it. The test runs itself once more as the
//! program, with a session bus and an accessibility bus of its own, so nothing here touches the desktop of
//! whoever runs it. Where the programs for that are missing, it says so and checks nothing.

#![cfg(all(feature = "reader", feature = "rich", target_os = "linux"))]

use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use iced_core::Event;
use iced_core::window;
use iced_runtime::Task;
use iced_widget::column;
use rcubes::focus;
use rcubes::input::{button, field};
use rcubes::reader;
use rcubes::rich::doc::html_in::from_html;
use rcubes::rich::{Rich, editor};
use rcubes_test::{Element, Rig};
use zbus::blocking::{Connection, Proxy, connection::Builder};
use zbus::zvariant::OwnedObjectPath;

const LAUNCHER: [&str; 2] = [
    "/usr/libexec/at-spi-bus-launcher",
    "/usr/lib/at-spi2-core/at-spi-bus-launcher",
];
const PATIENCE: Duration = Duration::from_secs(20);

/// Ends with the test, whatever comes of it.
struct Runs(Child);

impl Drop for Runs {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A program in a group of its own. It ends with all that it started, or those would stay behind and keep what
/// they have from the test, such as the slot of a build.
struct Family(Runs);

impl Family {
    /// Whether the signal reached anybody.
    fn signal(&self, signal: &str) -> bool {
        let mut shell = Command::new("/bin/sh");
        shell.args(["-c", "kill -s \"$0\" -- \"-$1\"", signal]);
        let told = shell.arg(self.0.0.id().to_string()).stderr(Stdio::null());
        told.status().is_ok_and(|status| status.success())
    }
}

impl Drop for Family {
    fn drop(&mut self) {
        self.signal("KILL");
    }
}

/// A program that knows only what it is given here.
fn alone(program: &Path, home: &Path, bus: Option<&str>) -> Command {
    let mut command = Command::new(program);
    command.env_clear().env("PATH", "/usr/bin:/bin");
    command.env("GSETTINGS_BACKEND", "memory");
    for name in [
        "HOME",
        "XDG_CONFIG_HOME",
        "XDG_CACHE_HOME",
        "XDG_RUNTIME_DIR",
    ] {
        command.env(name, home);
    }
    if let Some(bus) = bus {
        command.env("DBUS_SESSION_BUS_ADDRESS", bus);
    }
    command.stdin(Stdio::null());
    command
}

fn until<T>(what: &str, mut look: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + PATIENCE;
    loop {
        if let Some(found) = look() {
            return found;
        }
        assert!(Instant::now() < end, "{what} did not come");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Something on the accessibility bus.
#[derive(Clone)]
struct Part {
    bus: Connection,
    name: String,
    path: OwnedObjectPath,
}

impl Part {
    fn on(&self, interface: &'static str) -> Proxy<'static> {
        let proxy = Proxy::new(&self.bus, self.name.clone(), self.path.clone(), interface);
        proxy.expect("a proxy")
    }

    fn children(&self) -> Vec<Self> {
        let accessible = self.on("org.a11y.atspi.Accessible");
        let found: zbus::Result<Vec<(String, OwnedObjectPath)>> =
            accessible.call("GetChildren", &());
        let found = found.unwrap_or_default().into_iter();
        let bus = &self.bus;
        found
            .map(|(name, path)| Self {
                bus: bus.clone(),
                name,
                path,
            })
            .collect()
    }

    fn words(&self) -> String {
        let accessible = self.on("org.a11y.atspi.Accessible");
        accessible.get_property("Name").unwrap_or_default()
    }

    fn role(&self) -> u32 {
        let accessible = self.on("org.a11y.atspi.Accessible");
        accessible.call("GetRole", &()).expect("a role")
    }

    fn has(&self, state: u32) -> bool {
        let accessible = self.on("org.a11y.atspi.Accessible");
        let states: Vec<u32> = accessible.call("GetState", &()).unwrap_or_default();
        let all = states.first().copied().unwrap_or_default();
        all >> state & 1 == 1
    }

    fn find(&self, words: &str) -> Option<Self> {
        if self.words() == words {
            return Some(self.clone());
        }
        self.children().iter().find_map(|child| child.find(words))
    }
}

/// The numbers of three roles of AT-SPI.
const FRAME: u32 = 23;
const BUTTON: u32 = 43;
const PARAGRAPH: u32 = 73;
/// The number of "focused" among its states.
const FOCUSED: u32 = 12;

#[test]
fn a_reader_reads_and_uses_a_window() {
    let launcher = LAUNCHER.map(Path::new).into_iter().find(|one| one.exists());
    let daemon = Path::new("/usr/bin/dbus-daemon");
    let (Some(launcher), true) = (launcher, daemon.exists()) else {
        println!("not checked: dbus-daemon or at-spi2-core is missing");
        return;
    };
    let home = std::env::temp_dir().join(format!("rcubes-reader-{}", std::process::id()));
    std::fs::create_dir_all(&home).expect("a folder");
    let config = home.join("bus.conf");
    let words = include_str!("bus.conf").replace("HOME", &home.to_string_lossy());
    std::fs::write(&config, words).expect("a file");
    let mut bus = alone(daemon, &home, None);
    bus.args(["--nofork", "--print-address"]);
    bus.arg(format!("--config-file={}", config.display()));
    let mut bus = Runs(bus.stdout(Stdio::piped()).spawn().expect("a bus"));
    let mut address = String::new();
    let mut told = BufReader::new(bus.0.stdout.take().expect("its words"));
    told.read_line(&mut address).expect("an address");
    let address = address.trim();
    let mut spi = alone(launcher, &home, Some(address));
    spi.arg("--launch-immediately").process_group(0);
    let mut family = Family(Runs(spi.spawn().expect("a bus")));

    let session = Builder::address(address).and_then(Builder::build);
    let session = session.expect("the session bus");
    let door = |interface| Proxy::new(&session, "org.a11y.Bus", "/org/a11y/bus", interface);
    let own = std::env::current_exe().expect("this test");
    let start = |which| {
        let mut program = alone(&own, &home, Some(address));
        program.args(["--exact", which, "--ignored", "--nocapture"]);
        Runs(program.spawn().expect("the program"))
    };
    let _programs = [start("the_program"), start("the_program_without_listening")];

    // Nobody has said that a reader is there, so the program is not on the bus.
    let spi: String = until("the accessibility bus", || {
        door("org.a11y.Bus").ok()?.call("GetAddress", &()).ok()
    });
    let bus = Builder::address(spi.as_str()).and_then(Builder::build);
    let root = Part {
        bus: bus.expect("the accessibility bus"),
        name: "org.a11y.atspi.Registry".into(),
        path: OwnedObjectPath::try_from("/org/a11y/atspi/accessible/root").expect("a path"),
    };
    std::thread::sleep(Duration::from_secs(1));
    assert!(root.find("Notes").is_none());

    // This is how Orca begins.
    let status = door("org.a11y.Status").expect("the switch");
    status.set_property("IsEnabled", true).expect("a reader");
    let window = until("the window", || root.find("Notes"));
    let save = until("the button", || window.find("Save"));
    assert_eq!((window.role(), save.role()), (FRAME, BUTTON));
    assert!(!save.has(FOCUSED));

    let pressed: bool = save
        .on("org.a11y.atspi.Action")
        .call("DoAction", &0_i32)
        .expect("a press");
    assert!(pressed);
    until("what the press does", || window.find("Saved 1"));
    until("the focus", || save.has(FOCUSED).then_some(()));

    let name = window.find("Name").expect("the field");
    let led: bool = name
        .on("org.a11y.atspi.Component")
        .call("GrabFocus", &())
        .expect("the focus");
    assert!(led);
    until("the focus", || name.has(FOCUSED).then_some(()));
    let text = name.on("org.a11y.atspi.EditableText");
    let written: bool = text.call("SetTextContents", &"Ada").expect("a text");
    assert!(written);
    until("the words", || {
        let text = name.on("org.a11y.atspi.Text");
        let words: String = text.call("GetText", &(0_i32, -1_i32)).ok()?;
        (words == "Ada").then_some(())
    });
    until("what the program heard", || window.find("Hello Ada"));

    // The second window has a side of its own, and a press there does nothing in the first one.
    let second = until("the second window", || root.find("Second"));
    let save = second.find("Save").expect("its button");
    let pressed: bool = (save.on("org.a11y.atspi.Action"))
        .call("DoAction", &0_i32)
        .expect("a press");
    assert!(pressed);
    until("what the press does", || second.find("Saved 1"));
    assert!(window.find("Saved 1").is_some() && window.find("Saved 2").is_none());

    // The text is one with its paragraphs, and says from the third letter on that it is bold.
    let letter = window.find("Letter").expect("the text");
    let paragraph = letter.find("so bold").expect("the paragraph");
    assert_eq!(paragraph.role(), PARAGRAPH);
    let text = letter.on("org.a11y.atspi.Text");
    let words: String = text.call("GetText", &(0_i32, -1_i32)).expect("the words");
    assert_eq!(words, "so bold");
    let weight = |at: i32| -> String {
        let weight = text.call("GetAttributeValue", &(at, "weight"));
        weight.unwrap_or_default()
    };
    assert_eq!([weight(1), weight(4)], ["", "700"]);

    // The other one has the widget, but its program has not asked for any of this.
    assert_eq!(root.children().len(), 1);
    assert!(root.find("Quiet").is_none());

    // The launcher has started a bus, and that one ends, too.
    assert!(family.signal("KILL"));
    let _ = family.0.0.wait();
    until("the end of all", || (!family.signal("0")).then_some(()));
    let _ = std::fs::remove_dir_all(&home);
}

struct App {
    letter: Rich,
    title: &'static str,
    name: String,
    saved: u32,
    id: window::Id,
}

#[derive(Debug, Clone)]
enum Message {
    Listen,
    Name(String),
    Save,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Listen => return reader::listen(),
        Message::Name(name) => app.name = name,
        Message::Save => app.saved += 1,
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let page = column![
        button("Save", Some(Message::Save)),
        field("Name", &app.name).on_input(Message::Name),
        button(format!("Saved {}", app.saved), None),
        button(format!("Hello {}", app.name), None),
        editor("Letter", &app.letter).height(80),
    ];
    reader::Window::new(focus::Window::new(page), app.title)
        .id(app.id)
        .into()
}

fn window_of(title: &'static str) -> Rig<App, Message> {
    let app = App {
        letter: Rich::new(from_html("<div>so <b>bold</b></div>").0),
        title,
        name: String::new(),
        saved: 0,
        id: window::Id::unique(),
    };
    Rig::new(app, view, update, (400.0, 300.0))
}

/// It draws a picture every few moments, as if something moved in it. The first window has the keyboard.
fn run(titles: &[&'static str], listens: bool) {
    let mut windows: Vec<_> = titles.iter().map(|title| window_of(title)).collect();
    if listens {
        windows[0].carry_out(vec![Message::Listen]);
    }
    windows[0].send(Event::Window(window::Event::Focused));
    let end = Instant::now() + 3 * PATIENCE;
    while Instant::now() < end {
        for window in &mut windows {
            window.frame();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
#[ignore = "only the test above runs it, on a bus of its own"]
fn the_program() {
    run(&["Notes", "Second"], true);
}

#[test]
#[ignore = "only the test above runs it, on a bus of its own"]
fn the_program_without_listening() {
    run(&["Quiet"], false);
}

use iced::Task;
use iced::keyboard::key::Named;
use iced::widget::column;
use rcubes::access::{Role, tree};
use rcubes::focus::Window;
use rcubes::input::{self, field};
use rcubes::theme::{Colors, space};
use rcubes_test::{Element, Rig};

#[derive(Default)]
struct App {
    name: String,
    saved: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Name(String),
    Save,
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Name(name) => app.name = name,
        Message::Save => app.saved = true,
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let save = (!app.name.is_empty()).then_some(Message::Save);
    let page = column![
        field("Name", &app.name).on_input(Message::Name),
        input::button("Save", save),
    ];
    Window::new(page.spacing(space::MEDIUM)).into()
}

#[test]
fn a_name_can_be_saved_with_the_keyboard() {
    let mut rig = Rig::new(App::default(), view, update, (400.0, 300.0));
    rig.named(Named::Tab);
    rig.write("Mia Example");
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(rig.app.saved);
}

#[test]
fn the_window_can_be_read_and_rests() {
    let mut rig = Rig::new(App::default(), view, update, (400.0, 300.0));
    let theme = Colors::LIGHT.theme("Light");
    let sizes = [(1280.0, 800.0), (640.0, 480.0)];
    assert_eq!(rig.misfits_in(&theme, &sizes), Vec::<String>::new());
    assert_eq!(rig.restless(), None);
}

#[test]
fn every_control_says_what_it_is() {
    let mut rig = Rig::new(App::default(), view, update, (400.0, 300.0));
    let controls = rig.result(tree()).expect("the controls");
    assert_eq!(controls[1].info.label, "Save");
    assert_eq!(controls[1].info.role, Role::Button);
    assert!(controls[1].info.state.disabled);
}

#[test]
fn the_source_keeps_the_rules() {
    use rcubes_test::lint::{Rules, check};

    let rules = Rules {
        // `choice` is a function of this program that puts a `Stop` round a control.
        stops: &["Stop", "choice"],
        labels: &["Stop::field", "Label"],
        colours: &["Rgb"],
    };
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    assert_eq!(check(folder.as_ref(), &rules), Vec::<String>::new());
}

// Below: only for the wiki. This page has no picture.

pub fn pictures(_: &mut super::Shoot) {}

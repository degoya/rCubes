use std::path::Path;

use rcubes::Element;
use rcubes::input;
use rcubes::pick;

struct Export {
    folder: String,
    /// The window of the system is open.
    asks: bool,
    /// Whether the folder is there. The program looks once after a change, not in the view.
    exists: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Folder(String),
    Browse,
    /// The window of the system has closed.
    Chosen(Option<String>),
}

fn view(export: &Export) -> Element<'_, Message> {
    // While the window is open there is no second one.
    let browse = (!export.asks).then_some(Message::Browse);
    pick::path(
        "Folder",
        &export.folder,
        input::button("Browse …", browse),
    )
    .error((!export.exists).then_some("There is no such folder."))
    .help("The pictures go there.")
    .on_input(Message::Folder)
    .into()
}

fn update(export: &mut Export, message: Message) {
    match message {
        Message::Folder(folder) => export.folder = folder,
        // Here a program opens the window of the system, in a task that ends with `Chosen`.
        Message::Browse => export.asks = true,
        Message::Chosen(folder) => {
            export.asks = false;
            // Without a folder somebody has changed his mind, and everything stays.
            if let Some(folder) = folder {
                export.folder = folder;
            }
        }
    }
    export.exists = Path::new(&export.folder).is_dir();
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed};

fn open(folder: &str, exists: bool) -> Rig<Export, Message> {
    let export = Export {
        folder: folder.to_owned(),
        asks: false,
        exists,
    };
    let update = |export: &mut Export, message| {
        update(export, message);
        Task::none()
    };
    Rig::new(export, |export| framed(view(export)), update, (360.0, 132.0))
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.take("path-field", || {
        let mut rig = open("/media/pictures/2027", true);
        rig.named(Named::Tab);
        rig.named(Named::Tab);
        rig
    });
    shoot.take("path-field-wrong", || open("/media/pictures/2072", false));
}

#[test]
fn a_chosen_folder_is_like_a_typed_one() {
    let mut rig = open("", false);
    rig.named(Named::Tab);
    rig.write(".");
    assert!(rig.app.exists);
    rig.named(Named::Tab);
    rig.named(Named::Enter);
    assert!(rig.app.asks);
    update(&mut rig.app, Message::Chosen(None));
    assert_eq!((&*rig.app.folder, rig.app.asks), (".", false));
    update(&mut rig.app, Message::Chosen(Some("no such folder".to_owned())));
    assert!(!rig.app.exists);
}

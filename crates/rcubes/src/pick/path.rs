//! A path, typed or looked for.

use crate::focus::Marked;
use crate::input::{self, Button, Field};

/// A [text field](crate::input::field) for a path, with a button beside it, such as "Browse …".
///
/// The button only sends its message. The program opens the window of the system, and puts what was
/// chosen into the text as if it had been typed. When nothing was chosen it changes nothing. Only
/// the program can say whether there is something at the path: its words go to [`Field::error`].
///
/// Without [`Field::on_input`] nobody can type, and the button still leads to a path. Without a
/// message for the button that is disabled, too.
pub fn path<'a, Message>(
    label: impl Into<Marked>,
    text: &'a str,
    browse: Button<Message>,
) -> Field<'a, Message> {
    input::field(label, text).beside(browse)
}

#[cfg(test)]
mod tests {
    use iced_core::keyboard::{Key, Modifiers, key::Named};
    use iced_runtime::Task;
    use rcubes_test::{Element, Rig};

    use super::path;
    use crate::access::{self, Node, Role};
    use crate::focus::{HELD, Marked, Window};
    use crate::input::button;

    #[derive(Default)]
    struct App {
        text: String,
        asked: usize,
        wrong: bool,
        closed: bool,
    }

    #[derive(Debug, Clone)]
    enum Message {
        Typed(String),
        Browse,
    }

    fn view(app: &App) -> Element<'_, Message> {
        let browse = button(Marked::parse("&Browse …"), Some(Message::Browse));
        let mut folder = path(Marked::parse("&Folder"), &app.text, browse)
            .error(app.wrong.then_some("There is no such folder."));
        if !app.closed {
            folder = folder.on_input(Message::Typed);
        }
        Window::new(iced_widget::container(folder).padding(10)).into()
    }

    fn rig(app: App, width: f32) -> Rig<App, Message> {
        let update = |app: &mut App, message| {
            match message {
                Message::Typed(text) => app.text = text,
                Message::Browse => app.asked += 1,
            }
            Task::none()
        };
        Rig::new(app, view, update, (width, 160.0))
    }

    fn nodes(rig: &mut Rig<App, Message>) -> [Node; 2] {
        let nodes = rig.result(access::tree()).unwrap_or_default();
        let [field, button] = [Role::Field, Role::Button].map(|role| {
            let mut found = nodes.iter().filter(|node| node.info.role == role);
            found.next().expect("one of each").clone()
        });
        [field, button]
    }

    #[test]
    fn it_is_typed_or_looked_for() {
        let mut rig = rig(App::default(), 300.0);
        rig.press(Key::Character("f".into()), HELD);
        rig.write("/srv");
        assert_eq!(rig.app.text, "/srv");
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        rig.press(Key::Character("b".into()), HELD);
        let at = nodes(&mut rig)[1].bounds.center();
        rig.click(at);
        assert_eq!((rig.app.asked, &*rig.app.text), (3, "/srv"));
        // What the program chose stands there like a typed one.
        rig.app.text = "/home".to_owned();
        rig.frame();
        assert_eq!(
            nodes(&mut rig)[0].info.state.value.as_deref(),
            Some("/home")
        );
        rig.press(Key::Named(Named::Tab), Modifiers::SHIFT);
        rig.write("x");
        assert_eq!(rig.app.text, "/homex");
    }

    #[test]
    fn a_wrong_one_says_why() {
        let app = App {
            wrong: true,
            ..App::default()
        };
        let [field, _] = nodes(&mut rig(app, 300.0));
        assert!(field.info.state.invalid);
        let why = field.info.description.as_deref();
        assert_eq!(why, Some("There is no such folder."));
    }

    #[test]
    fn it_can_be_looked_for_where_nobody_types() {
        let app = App {
            closed: true,
            ..App::default()
        };
        let mut rig = rig(app, 300.0);
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        assert_eq!(rig.app.asked, 1);
        assert!(nodes(&mut rig)[0].info.state.disabled);
    }

    /// The button keeps its words, and the field takes what is left.
    #[test]
    fn a_narrow_one_keeps_both() {
        for width in [180.0, 300.0, 900.0] {
            let [field, button] = nodes(&mut rig(App::default(), width));
            assert!(field.bounds.width >= 48.0, "{width}: {field:?}");
            assert!(button.bounds.x >= field.bounds.x + field.bounds.width);
            let end = button.bounds.x + button.bounds.width;
            assert!((end - (width - 10.0)).abs() < 0.5);
        }
    }
}

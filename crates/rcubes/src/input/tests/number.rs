use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::{Point, Theme};
use iced_runtime::Task;
use iced_widget::column;
use rcubes_test::{Element, Rig};

use super::super::{NumberError, Numbers, Separators, field, number};
use super::nodes;
use crate::access::{Node, Role};
use crate::focus::{Marked, Window};

const LIMIT: Numbers = Numbers::new(Separators::GERMAN).units(&["GB"]);

fn limit() -> Numbers<'static> {
    LIMIT.between(1.0..=500.0).step(0.5)
}

struct App {
    text: String,
    disabled: bool,
}

fn update(app: &mut App, text: String) -> Task<String> {
    app.text = text;
    Task::none()
}

fn view(app: &App) -> Element<'_, String> {
    let error = match limit().read(&app.text) {
        Ok(_) | Err(NumberError::Unfinished) => None,
        Err(NumberError::Unreadable) => Some("No number"),
        Err(NumberError::TooSmall) => Some("Too small"),
        Err(NumberError::TooLarge) => Some("Too large"),
    };
    let mut size = number(Marked::parse("&Size"), &app.text, limit()).error(error);
    if !app.disabled {
        size = size.on_input(|text| text);
    }
    let name = field("Name", "").on_input(|_| "name".to_owned());
    Window::new(column![size.width(200), name].spacing(8).padding(8)).into()
}

fn rig(text: &str, disabled: bool) -> Rig<App, String> {
    rcubes_test::load_font(crate::icon::FONT);
    let app = App {
        text: text.to_owned(),
        disabled,
    };
    Rig::new(app, view, update, (300.0, 200.0))
}

fn size(rig: &mut Rig<App, String>) -> Node {
    nodes(rig).swap_remove(0)
}

/// The buttons for one step up and one step down.
fn buttons(rig: &mut Rig<App, String>) -> [Point; 2] {
    let place = size(rig).bounds;
    let right = place.x + place.width;
    [36.0, 12.0].map(|from_right| Point::new(right - from_right, place.center_y()))
}

#[test]
fn it_says_what_it_is() {
    let mut rig = rig("900", false);
    let all = nodes(&mut rig);
    assert_eq!(all.len(), 2, "its buttons do what the arrows do: {all:?}");
    let info = &all[0].info;
    assert_eq!((info.role, &*info.label), (Role::Field, "Size"));
    assert_eq!(info.state.value.as_deref(), Some("900"));
    assert_eq!(info.description.as_deref(), Some("GB\nToo large"));
    assert!(info.state.invalid);
    assert_eq!(rig.misfits(&Theme::Light), [""; 0]);
}

#[test]
fn the_arrows_go_one_step() {
    let mut rig = rig("2,5", false);
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.text, "2,5", "it has no focus");
    rig.press(Key::Character("s".into()), Modifiers::ALT);
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.text, "3");
    for _ in 0..9 {
        rig.named(Named::ArrowDown);
    }
    assert_eq!(rig.app.text, "1");
    assert!(size(&mut rig).focused);
    rig.named(Named::Tab);
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.text, "1", "the next field has the focus");
}

#[test]
fn the_buttons_go_one_step() {
    let mut rig = rig("499,5", false);
    let [up, down] = buttons(&mut rig);
    rig.click(up);
    assert_eq!(rig.app.text, "500");
    rig.click(up);
    assert_eq!(rig.app.text, "500", "the highest one");
    rig.click(down);
    assert_eq!(rig.app.text, "499,5");
}

#[test]
fn what_is_half_typed_stays() {
    let mut rig = rig("", false);
    rig.press(Key::Character("s".into()), Modifiers::ALT);
    let mut texts = Vec::new();
    for letter in ["1", ",", "x"] {
        rig.write(letter);
        rig.frame();
        texts.push((rig.app.text.clone(), size(&mut rig).info.state.invalid));
    }
    let wanted = [("1", false), ("1,", false), ("1,x", true)];
    assert_eq!(texts, wanted.map(|(text, wrong)| (text.to_owned(), wrong)));
    rig.named(Named::ArrowUp);
    let up = buttons(&mut rig)[0];
    rig.click(up);
    assert_eq!(rig.app.text, "1,x", "a step cannot know what was meant");
}

#[test]
fn a_disabled_one_does_nothing() {
    let mut rig = rig("5", true);
    assert!(size(&mut rig).info.state.disabled);
    for at in buttons(&mut rig) {
        rig.click(at);
    }
    rig.press(Key::Character("s".into()), Modifiers::ALT);
    rig.named(Named::ArrowUp);
    assert_eq!(rig.app.text, "5");
}

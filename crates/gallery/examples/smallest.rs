//! A button that counts, in a dark window.

use iced::widget::{center, column, text};
use iced::{Element, Theme};
use rcubes::focus::Window;
use rcubes::input::{Kind, button};
use rcubes::theme::{Colors, space};

fn main() -> iced::Result {
    iced::application(u32::default, update, view)
        .title("Counter")
        .theme(|_: &u32| -> Theme { Colors::DARK.theme("Dark") })
        .font(rcubes::icon::FONT)
        .run()
}

fn update(count: &mut u32, (): ()) {
    *count += 1;
}

fn view(count: &u32) -> Element<'_, ()> {
    let add = button("Add one", Some(())).kind(Kind::Main);
    let page = column![text(format!("Counter: {count}")), add].spacing(space::MEDIUM);
    Window::new(center(page)).into()
}

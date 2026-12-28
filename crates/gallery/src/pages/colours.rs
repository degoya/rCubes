//! Every role as a ground, with its name on it.

use iced::widget::{Column, container, text};
use iced::{Color, Element, Fill};
use rcubes::theme::{Role, space};

use super::Message;
use crate::app::{App, LOOKS};

pub fn view(app: &App) -> Element<'_, Message> {
    let colors = LOOKS[app.look].1;
    let patches = Role::ALL.map(|role| {
        let ground = colors.get(role);
        container(text(format!("{} {ground}", role.name())).color(ground.on()))
            .padding(space::MEDIUM)
            .width(Fill)
            .style(move |_| container::background(Color::from(ground)))
            .into()
    });
    Column::with_children(patches).into()
}

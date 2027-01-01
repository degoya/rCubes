//! What stands for [`live`](super) where no screen reader is reached: nothing.

use iced_core::{Clipboard, Layout, Shell, Size, widget, window};
use iced_runtime::Task;

use crate::Element;

#[derive(Default)]
pub struct State {
    pub size: Size,
    pub held: iced_core::keyboard::Modifiers,
}

pub struct Told<'a> {
    pub title: &'a str,
    pub id: Option<window::Id>,
    pub scale: f32,
}

pub struct View<'a, 'b, Message, Renderer> {
    pub content: &'a mut Element<'b, Message, Renderer>,
    pub tree: &'a mut widget::Tree,
    pub layout: Layout<'a>,
    pub size: Size,
    pub renderer: &'a Renderer,
}

impl State {
    pub fn hear<Message, Renderer>(
        &mut self,
        _: &window::Event,
        told: Told<'_>,
        view: View<'_, '_, Message, Renderer>,
        _: &mut dyn Clipboard,
        _: &mut Shell<'_, Message>,
    ) -> bool {
        let _ = (told.title, told.id, told.scale);
        let _ = (
            view.content,
            view.tree,
            view.layout,
            view.size,
            view.renderer,
        );
        false
    }
}

pub fn attach(_: window::Id, _: &dyn iced_runtime::window::Window) {}

pub fn listen<T>() -> Task<T> {
    Task::none()
}

#[derive(Clone, Copy)]
pub struct First {
    pub visible: bool,
    pub full: bool,
}

pub fn remember(first: First) {
    let _ = (first.visible, first.full);
}

pub fn first() -> Option<First> {
    None
}

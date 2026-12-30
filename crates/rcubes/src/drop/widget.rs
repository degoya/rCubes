//! Hears what the system says about files, and lays the words over the content.

use std::path::PathBuf;

use iced_core::layout::{Limits, Node};
use iced_core::renderer::Style;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Layout, Rectangle, Shell, Size, Theme, Vector, Widget, mouse, overlay, window,
};

use super::{Files, Takes};
use crate::Element;

pub(super) struct Catch<'a, Message, R> {
    pub content: Element<'a, Message, R>,
    /// It is there only while files are over the window.
    pub cover: Option<Element<'a, Message, R>>,
    pub words: String,
    pub takes: Takes<'a>,
    pub on_drop: Box<dyn Fn(Files) -> Message + 'a>,
    pub enabled: bool,
    pub draw: Box<dyn Fn(String, bool) -> Element<'a, Message, R> + 'a>,
}

#[derive(Default)]
struct State {
    /// Those over the window. The system names each of them by itself.
    over: Vec<PathBuf>,
    /// Those that were let go since the last picture.
    came: Vec<PathBuf>,
}

impl<Message, R> Catch<'_, Message, R> {
    /// What to say about those over the window, and whether one of them fits.
    fn says(&self, over: &[PathBuf]) -> (String, bool) {
        let mut reasons = over.iter().map(|file| (self.takes)(file).err());
        match reasons.next() {
            Some(Some(reason)) if reasons.all(|reason| reason.is_some()) => (reason, false),
            _ => (self.words.clone(), true),
        }
    }
}

impl<Message, R> Widget<Message, Theme, R> for Catch<'_, Message, R>
where
    R: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content), Tree::empty()]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.children[0].diff(&self.content);
    }

    fn size(&self) -> Size<iced_core::Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<iced_core::Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let content = self.content.as_widget_mut();
        let content = content.layout(&mut tree.children[0], renderer, limits);
        let size = content.size();
        let over = &tree.state.downcast_ref::<State>().over;
        self.cover = (self.enabled && !over.is_empty()).then(|| {
            let (words, fits) = self.says(over);
            (self.draw)(words, fits)
        });
        let mut nodes = vec![content];
        if let Some(cover) = &mut self.cover {
            let tree = &mut tree.children[1];
            tree.diff(&*cover);
            let limits = Limits::new(Size::ZERO, size);
            nodes.push(cover.as_widget_mut().layout(tree, renderer, &limits));
        }
        Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let parts = std::iter::once(&mut self.content).chain(&mut self.cover);
        let parts = parts.zip(&mut tree.children).zip(layout.children());
        for ((part, tree), layout) in parts {
            let part = part.as_widget_mut();
            part.operate(tree, layout, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let Some(inside) = layout.children().next() else {
            return;
        };
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            inside,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        let Event::Window(event) = event else {
            return;
        };
        let state = tree.state.downcast_mut::<State>();
        let is_free = self.enabled && !shell.is_event_captured();
        match event {
            window::Event::FileHovered(file) if is_free => {
                state.over.push(file.clone());
                shell.capture_event();
            }
            window::Event::FileDropped(file) => {
                state.over.clear();
                if is_free {
                    state.came.push(file.clone());
                    shell.capture_event();
                }
            }
            window::Event::FilesHoveredLeft if !state.over.is_empty() => state.over.clear(),
            // Each file comes by itself, and all of one drag before the next picture.
            window::Event::RedrawRequested(_) if !state.came.is_empty() => {
                let mut files = Files::default();
                for file in state.came.drain(..) {
                    match (self.takes)(&file) {
                        Ok(()) => files.taken.push(file),
                        Err(reason) => files.refused.push((file, reason)),
                    }
                }
                shell.publish((self.on_drop)(files));
                return;
            }
            _ => return,
        }
        shell.invalidate_layout();
        shell.request_redraw();
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &R,
    ) -> mouse::Interaction {
        let Some(inside) = layout.children().next() else {
            return mouse::Interaction::default();
        };
        let content = self.content.as_widget();
        content.mouse_interaction(&tree.children[0], inside, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        style: &Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let mut places = layout.children();
        if let Some(inside) = places.next() {
            let content = self.content.as_widget();
            content.draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                inside,
                cursor,
                viewport,
            );
        }
        if let (Some(cover), Some(place)) = (&self.cover, places.next()) {
            renderer.with_layer(layout.bounds(), |renderer| {
                let tree = &tree.children[1];
                let cover = cover.as_widget();
                cover.draw(tree, renderer, theme, style, place, cursor, viewport);
            });
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let inside = layout.children().next()?;
        let content = self.content.as_widget_mut();
        content.overlay(
            &mut tree.children[0],
            inside,
            renderer,
            viewport,
            translation,
        )
    }
}

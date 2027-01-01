//! What a window does for a screen reader: with each picture it does what the reader wished, and tells what has
//! changed since the last one.

use accesskit::ActionRequest;
use iced_core::keyboard::Modifiers;
use iced_core::window;
use iced_core::{Clipboard, Layout, Shell, Size, widget};
use std::sync::Arc;

use super::act::{self, Done, Way};
use super::collect::{Collect, Found};
use super::seat::{self, Seat};
pub use super::system::attach;
use super::system::{self, System};
use super::tree::Built;
use crate::Element;
use crate::focus;

/// What the widget keeps.
#[derive(Default)]
pub struct State {
    pub size: Size,
    system: Option<(Arc<Seat>, System)>,
    /// What the system got last.
    last: Built,
    /// What waits for the next picture, because it has just been scrolled into sight or goes step by step.
    later: Option<(ActionRequest, Option<Way>)>,
    /// Which of Shift, Ctrl and the like somebody holds.
    pub held: Modifiers,
    /// Whether the window has the keyboard.
    focused: bool,
}

/// What the program says of the window.
#[derive(Clone, Copy)]
pub struct Told<'a> {
    pub title: &'a str,
    pub id: Option<window::Id>,
    pub scale: f32,
}

/// What is in the window.
pub struct View<'a, 'b, Message, Renderer> {
    pub content: &'a mut Element<'b, Message, Renderer>,
    pub tree: &'a mut widget::Tree,
    pub layout: Layout<'a>,
    pub size: Size,
    pub renderer: &'a Renderer,
    /// The texts of the last picture.
    #[cfg(feature = "rich")]
    pub texts: Vec<std::sync::Arc<super::collect::Parts>>,
}

impl<Message, Renderer: iced_core::Renderer> View<'_, '_, Message, Renderer> {
    /// All that a reader may hear of now.
    pub fn found(&mut self) -> Vec<Found> {
        let mut collect = Collect::new(self.size);
        #[cfg(feature = "rich")]
        {
            collect = collect.knows(self.texts.clone());
        }
        let content = self.content.as_widget_mut();
        content.operate(self.tree, self.layout, self.renderer, &mut collect);
        focus::over(
            self.content,
            self.tree,
            (self.layout, self.size),
            self.renderer,
            |above, layout| {
                collect.above();
                above.operate(layout, self.renderer, &mut collect);
            },
        );
        collect.finish()
    }
}

impl State {
    /// Hears what happens to the window, before its content does. Says whether the content got other events
    /// instead of this one.
    pub fn hear<Message, Renderer: iced_core::text::Renderer>(
        &mut self,
        event: &window::Event,
        told: Told<'_>,
        mut view: View<'_, '_, Message, Renderer>,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        match event {
            window::Event::Focused | window::Event::Unfocused => {
                self.focused = *event == window::Event::Focused;
                if let Some((_, system)) = &mut self.system {
                    system.focus(self.focused);
                }
            }
            window::Event::Rescaled(scale) => {
                if let Some((seat, _)) = &self.system {
                    seat.set_scale(*scale);
                }
            }
            window::Event::RedrawRequested(_) if seat::is_on() => {
                if self.system.is_none() {
                    self.system = system::take(told.id);
                    if let Some((_, system)) = &mut self.system {
                        system.focus(self.focused);
                    }
                }
                return self.tell(told, &mut view, clipboard, shell);
            }
            _ => {}
        }
        false
    }

    /// Does a wish of the reader, or tells what there is.
    fn tell<Message, Renderer: iced_core::text::Renderer>(
        &mut self,
        told: Told<'_>,
        view: &mut View<'_, '_, Message, Renderer>,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let Some((seat, system)) = &mut self.system else {
            return false;
        };
        if !seat.is_asked() {
            self.last = Built::default();
            self.later = None;
            return false;
        }
        #[cfg(feature = "rich")]
        {
            view.texts = self.last.texts();
        }
        let late = self.later.take();
        // What cannot be scrolled into sight does not come up again.
        let is_first = late.is_none();
        let wish = late.or_else(|| seat.wish().map(|wish| (wish, None)));
        if let Some((wish, way)) = wish {
            // What comes of it, and the next wish, go with the next picture.
            shell.request_redraw();
            match act::carry_out(&wish, way, self.held, view, clipboard, shell) {
                Done::Sent => return true,
                Done::Goes(way) => {
                    self.later = Some((wish, Some(way)));
                    return true;
                }
                Done::Later if is_first => self.later = Some((wish, None)),
                Done::Later | Done::Quietly => {}
            }
        }
        let begins = seat.begins();
        let found = view.found();
        let caret = focus::caret_of::<Renderer::Paragraph>(view.tree);
        let scale = seat.scale() * told.scale;
        let (built, _) = Built::new(&found, told.title, scale, caret, &self.last);
        if begins || built != self.last {
            system.update(built.update());
            self.last = built;
        }
        false
    }
}

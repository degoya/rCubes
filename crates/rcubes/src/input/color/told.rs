//! What the parts of a colour picker say, as messages of the program.

use std::cell::Cell;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::widget::{Tree, tree};
use iced_core::{Clipboard, Event, Layout, Rectangle, Shell, Theme, Widget, touch};

use super::super::ends::Ends;
use super::{OnChange, PickedColor};
use crate::Element;
use crate::theme::Rgb;

/// What the field or a swatch says.
#[derive(Debug, Clone)]
pub(super) enum Said {
    /// Somebody types.
    Goes(PickedColor),
    /// That is the one.
    Is(PickedColor),
}

/// Goes round the field or a swatch. A message of these is one thing; here it becomes the change and
/// the end of all changes that belong together.
pub(super) struct Told<'a, Message, Renderer> {
    pub content: Element<'a, Said, Renderer>,
    pub now: Rgb,
    pub on_change: Option<OnChange<'a, Message>>,
    pub on_end: Option<Message>,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Told<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    pass_on!(children, size, layout, operate, mouse_interaction, draw);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Ends>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Ends::default())
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let ends = tree.state.downcast_mut::<Ends>();
        let on_end = self.on_end.as_ref();
        if let Event::Mouse(mouse::Event::ButtonPressed(Button::Left))
        | Event::Touch(touch::Event::FingerPressed { .. }) = event
        {
            // What the keys did before is a thing of its own.
            ends.end(on_end, shell);
        }
        let mut said = Vec::new();
        let mut inside = Shell::new(&mut said);
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            &mut inside,
            viewport,
        );
        let (goes, is) = (Cell::new(false), Cell::new(false));
        if let Some(on_change) = &self.on_change {
            let changed = Cell::new(false);
            shell.merge(inside, |said| {
                let picked = match said {
                    Said::Goes(picked) => {
                        goes.set(true);
                        picked
                    }
                    Said::Is(picked) => {
                        is.set(true);
                        picked
                    }
                };
                changed.set(changed.get() || picked.rgb() != self.now);
                on_change(picked)
            });
            if changed.get() {
                ends.change();
            }
        }
        match event {
            _ if is.get() => ends.end(on_end, shell),
            _ if goes.get() => ends.wait(shell),
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. })
                if *key != Key::Named(Named::Shift) =>
            {
                ends.end(on_end, shell);
            }
            Event::Window(event) => ends.rest(event, on_end, shell),
            _ => {}
        }
    }
}

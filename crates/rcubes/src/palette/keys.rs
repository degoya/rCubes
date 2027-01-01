//! What the keys, the wheel and a finger do in a palette.

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::time::Instant;
use iced_core::touch::{self, Finger};
use iced_core::widget::{Tree, tree};
use iced_core::{Clipboard, Event as Input, Layout, Rectangle, Shell, Theme, Widget, mouse};

use super::Event;
use super::block::Tell;
use crate::Element;
use crate::float::{REACH, is_press};
use crate::focus::{PAUSE, tab};
use crate::look::{self, Focus};

/// Goes round a palette. It has the keys before the field, which would give up the focus with
/// Escape.
pub(super) struct Keys<'a, Message, Renderer> {
    content: Element<'a, Message, Renderer>,
    on_event: Tell<'a, Message>,
    /// The content is as large as the window, with the card as its only part.
    whole: bool,
    takes_keys: bool,
    beside: bool,
    /// How far the wheel or a finger goes for an entry.
    entry: Option<f32>,
}

impl<'a, Message, Renderer> Keys<'a, Message, Renderer> {
    pub fn new(
        content: impl Into<Element<'a, Message, Renderer>>,
        on_event: Tell<'a, Message>,
        look: &look::Palette,
        whole: bool,
    ) -> Self {
        Self {
            content: content.into(),
            on_event,
            whole,
            takes_keys: !matches!(look.focus, Focus::Program),
            beside: look.beside,
            entry: look.turns.then_some((look.row.0 + look.gap).max(1.0)),
        }
    }
}

/// A finger that is down on the palette.
#[derive(Clone, Copy)]
struct Drag {
    finger: Finger,
    /// Where it was last.
    y: f32,
    moves: bool,
}

struct State {
    opened: Instant,
    drag: Option<Drag>,
    /// What the wheel or the finger moved and is no whole entry yet.
    rest: f32,
}

/// Whole entries of a way, and what is left of it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a cast of f32 ends at the limits"
)]
fn whole(way: f32, entry: f32) -> (isize, f32) {
    let entries = (way / entry).trunc();
    (entries as isize, way - entries * entry)
}

/// What a key does. A key that is held chooses on and on, but closes and takes only once.
fn does(key: &Key, repeat: bool) -> Option<Option<Event>> {
    let Key::Named(key) = key else {
        return None;
    };
    Some(match key {
        Named::ArrowDown => Some(Event::Step(1)),
        Named::ArrowUp => Some(Event::Step(-1)),
        Named::PageDown => Some(Event::Page(1)),
        Named::PageUp => Some(Event::Page(-1)),
        Named::Enter => (!repeat).then_some(Event::Take),
        Named::Escape => (!repeat).then_some(Event::Close),
        _ => return None,
    })
}

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Keys<'_, Message, Renderer>
{
    pass_on!(
        children,
        size,
        layout,
        operate,
        mouse_interaction,
        draw,
        overlay
    );

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            opened: crate::clock::now(),
            drag: None,
            rest: 0.0,
        })
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Input,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        let state = tree.state.downcast_mut::<State>();
        let card = if self.whole {
            layout.children().next().unwrap_or(layout)
        } else {
            layout
        };
        let over = cursor.is_over(card.bounds());
        if self.whole && is_press(event) {
            // The second click of a double click on the button that opened it, as in a dialog.
            let early = crate::clock::now() - state.opened < PAUSE;
            if !early && !over && self.beside {
                shell.publish((self.on_event)(Event::Close));
            }
            if early || !over {
                shell.capture_event();
                return;
            }
        }
        let key = match event {
            Input::Keyboard(keyboard::Event::KeyPressed {
                key,
                modifiers,
                repeat,
                ..
            }) if self.takes_keys => Some((key, modifiers.is_empty(), *repeat)),
            _ => None,
        };
        if let Some((key, true, repeat)) = key
            && let Some(event) = does(key, repeat)
        {
            if let Some(event) = event {
                shell.publish((self.on_event)(event));
            }
            shell.capture_event();
            return;
        }
        let content = self.content.as_widget_mut();
        content.update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if key.is_some() && self.whole && tab(event).is_none() {
            // Neither the page below nor the program acts on it.
            shell.capture_event();
        }
        let Some(entry) = self.entry else {
            return;
        };
        let way = match event {
            Input::Mouse(mouse::Event::WheelScrolled { delta }) if over => {
                shell.capture_event();
                match delta {
                    mouse::ScrollDelta::Lines { y, .. } => -y * 3.0 * entry,
                    mouse::ScrollDelta::Pixels { y, .. } => -y,
                }
            }
            Input::Touch(touch::Event::FingerPressed { id, position })
                if over && state.drag.is_none() =>
            {
                state.rest = 0.0;
                state.drag = Some(Drag {
                    finger: *id,
                    y: position.y,
                    moves: false,
                });
                return;
            }
            Input::Touch(touch::Event::FingerMoved { id, position }) => {
                let Some(drag) = state.drag.as_mut().filter(|drag| drag.finger == *id) else {
                    return;
                };
                if !drag.moves && (position.y - drag.y).abs() <= REACH {
                    return;
                }
                drag.moves = true;
                shell.capture_event();
                std::mem::replace(&mut drag.y, position.y) - position.y
            }
            Input::Touch(
                touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
            ) => {
                state.drag = state.drag.filter(|drag| drag.finger != *id);
                return;
            }
            _ => return,
        };
        let (entries, rest) = whole(state.rest + way, entry);
        state.rest = rest;
        if entries != 0 {
            shell.publish((self.on_event)(Event::Turn(entries)));
        }
    }
}

impl<'a, Message, Renderer> From<Keys<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(keys: Keys<'a, Message, Renderer>) -> Self {
        Self::new(keys)
    }
}

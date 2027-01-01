//! A button that says when it goes down and when it comes up.

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::mouse::{self, Button as Side};
use iced_core::text::Renderer;
use iced_core::time::{Duration, Instant};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Length, Rectangle, Shell, Size, Theme, Vector, Widget, layout,
    overlay, renderer,
    touch::{self, Finger},
    window,
};
use iced_widget::container;

use super::drag::of_finger;
use super::{Button, quietly};
use crate::Element;
use crate::clock::now;
use crate::focus::{has_focus, key};

/// A button for something that lasts as long as somebody holds it. `on_hold` gets `true` at once
/// when the button goes down, not only when it comes up again, and `false` when it does.
///
/// It also comes up when the pointer or the finger leaves it, when it is disabled and when the
/// window is no longer the active one. So each `true` has its `false`, as long as the button is in
/// the view. The message of the button itself only says that it is enabled: `Some(())`.
///
/// Space and Enter hold it while they are down. Its letter and a screen reader cannot hold: they
/// send `true` and `false` right after each other.
pub fn hold<'a, Message, R>(
    button: Button<()>,
    on_hold: impl Fn(bool) -> Message + 'a,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    let told = button.told();
    let (who, enabled) = (key(told.name), told.enabled);
    Element::new(Hold {
        content: button.into(),
        who,
        enabled,
        on_hold: Box::new(on_hold),
        on_other: None,
        long: false,
        shift: true,
        frame: None,
    })
}

/// How long a long hold is.
const LONG: Duration = Duration::from_millis(600);

/// How something held looks, and whether it is held or the pointer is over it.
pub(crate) type Frame<'a> = Box<dyn Fn(&Theme, bool, bool) -> container::Style + 'a>;

pub(crate) struct Hold<'a, Message, R> {
    pub content: Element<'a, (), R>,
    /// Which one it is, so that another one at this place is not held.
    pub who: u64,
    pub enabled: bool,
    pub on_hold: Box<dyn Fn(bool) -> Message + 'a>,
    /// What else can be done with it: with the right button, with Shift and a click, and with the
    /// keys Delete and Menu.
    pub on_other: Option<Box<dyn Fn() -> Message + 'a>>,
    /// To hold it for long does that, too.
    pub long: bool,
    /// Shift and a click do that, too.
    pub shift: bool,
    /// Behind a content that is no button and has no look of its own.
    pub frame: Option<Frame<'a>>,
}

#[derive(Debug, Clone, PartialEq)]
enum By {
    Mouse,
    /// And the way from where its events are to where that is in here, because of what is scrolled.
    Finger(Finger, Vector),
    Key(Key),
}

#[derive(Default)]
struct State {
    who: u64,
    by: Option<By>,
    /// When a long hold is one, if it still can be.
    long: Option<Instant>,
    shift: bool,
    over: bool,
}

/// What an event does to one that is held.
fn ends(by: &By, event: &Event, cursor: mouse::Cursor, bounds: Rectangle) -> bool {
    if matches!(event, Event::Window(window::Event::Unfocused)) {
        return true;
    }
    match (by, event) {
        (By::Mouse, Event::Mouse(event)) => match event {
            mouse::Event::ButtonReleased(Side::Left) | mouse::Event::CursorLeft => true,
            mouse::Event::CursorMoved { .. } => !cursor.is_over(bounds),
            _ => false,
        },
        (By::Finger(finger, moved), Event::Touch(event)) => {
            let (id, at) = of_finger(event);
            let still = matches!(event, touch::Event::FingerMoved { .. });
            id == *finger && !(still && bounds.contains(at + *moved))
        }
        (By::Key(held), Event::Keyboard(keyboard::Event::KeyReleased { key, .. })) => held == key,
        _ => false,
    }
}

impl<Message, R: iced_core::Renderer> Widget<Message, Theme, R> for Hold<'_, Message, R> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            who: self.who,
            ..State::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        if state.who != self.who {
            // Another button: what was held is gone with the one before.
            *state = State {
                who: self.who,
                ..State::default()
            };
        }
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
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
        let event = &*crate::focus::keypad::meant(event);
        let child = &mut tree.children[0];
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        let used = shell.is_event_captured();
        let was_held = state.by.is_some();
        if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            state.shift = modifiers.shift();
        }
        if self.frame.is_some()
            && std::mem::replace(&mut state.over, cursor.is_over(bounds)) != cursor.is_over(bounds)
        {
            shell.request_redraw();
        }
        if let Some(on_other) = &self.on_other
            && self.enabled
            && !used
        {
            let asks = match event {
                Event::Mouse(mouse::Event::ButtonPressed(side)) => {
                    let other =
                        *side == Side::Right || *side == Side::Left && state.shift && self.shift;
                    other && cursor.is_over(bounds)
                }
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: Key::Named(named),
                    modifiers,
                    repeat: false,
                    ..
                }) => {
                    let asks = match named {
                        Named::Delete | Named::ContextMenu => modifiers.is_empty(),
                        Named::F10 => *modifiers == keyboard::Modifiers::SHIFT,
                        _ => false,
                    };
                    asks && has_focus(&mut self.content, child, layout, renderer)
                }
                _ => false,
            };
            if asks {
                shell.publish(on_other());
                shell.capture_event();
                return;
            }
        }
        // Before the button hears of it, because that may give the focus away.
        let begins = match event {
            _ if used || was_held || !self.enabled => None,
            Event::Mouse(mouse::Event::ButtonPressed(Side::Left)) => {
                cursor.is_over(bounds).then_some(By::Mouse)
            }
            Event::Touch(event @ touch::Event::FingerPressed { .. }) => {
                let (id, at) = of_finger(event);
                cursor
                    .position_over(bounds)
                    .map(|here| By::Finger(id, here - at))
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: key @ Key::Named(Named::Space | Named::Enter),
                modifiers,
                repeat: false,
                ..
            }) if modifiers.is_empty() && has_focus(&mut self.content, child, layout, renderer) => {
                Some(By::Key(key.clone()))
            }
            _ => None,
        };
        let pressed = quietly(shell, |shell| {
            self.content.as_widget_mut().update(
                child, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        });
        if let Some(by) = begins {
            if self.long && self.on_other.is_some() {
                let at = now() + LONG;
                state.long = Some(at);
                shell.request_redraw_at(at);
            }
            state.by = Some(by);
            shell.publish((self.on_hold)(true));
            shell.request_redraw();
            shell.capture_event();
        } else if let Some(by) = &state.by {
            if !self.enabled || ends(by, event, cursor, bounds) {
                state.by = None;
                state.long = None;
                shell.publish((self.on_hold)(false));
                shell.request_redraw();
            } else if let Event::Window(window::Event::RedrawRequested(time)) = event
                && let Some(at) = state.long
            {
                if *time < at {
                    shell.request_redraw_at(at);
                } else if let Some(on_other) = &self.on_other {
                    state.long = None;
                    shell.publish(on_other());
                }
            }
        } else if pressed && !was_held {
            // iced's button also says so when it comes up after the pointer was away.
            let comes_up = matches!(
                event,
                Event::Mouse(mouse::Event::ButtonReleased(_))
                    | Event::Touch(touch::Event::FingerLifted { .. })
            );
            let repeats = matches!(
                event,
                Event::Keyboard(keyboard::Event::KeyPressed { repeat: true, .. })
            );
            if !comes_up && !repeats {
                shell.publish((self.on_hold)(true));
                shell.publish((self.on_hold)(false));
            }
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &R,
    ) -> mouse::Interaction {
        let content = self.content.as_widget();
        content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let (child, content) = (&tree.children[0], self.content.as_widget());
        let mut style = *style;
        if let Some(frame) = &self.frame {
            let state = tree.state.downcast_ref::<State>();
            let look = frame(theme, state.by.is_some(), state.over);
            container::draw_background(renderer, &look, layout.bounds());
            style.text_color = look.text_color.unwrap_or(style.text_color);
        }
        content.draw(child, renderer, theme, &style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        _: &'b mut Tree,
        _: Layout<'b>,
        _: &R,
        _: &Rectangle,
        _: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        // A button has none.
        None
    }
}

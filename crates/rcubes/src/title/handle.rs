//! What moves the window: all of the bar where nothing else takes the press.

use iced_core::layout::Layout;
use iced_core::mouse::{self, Button};
use iced_core::widget::{Tree, tree};
use iced_core::{
    Background, Clipboard, Event, Point, Rectangle, Shell, Theme, Widget, renderer, touch, window,
};
use iced_widget::container::Style;

use super::{Control, TitleEvent};
use crate::Element;
use crate::clock::Click;
use crate::look::{Paint, WindowStatus};

/// How far the pointer goes before a press moves the window, so that a click stays one.
const REACH: f32 = 4.0;

pub(super) struct Handle<'a, Message, Renderer> {
    pub content: Element<'a, Message, Renderer>,
    pub on_event: Box<dyn Fn(TitleEvent) -> Message + 'a>,
    pub paint: Paint<WindowStatus, Style>,
    pub maximized: bool,
    /// What a double click does.
    pub(super) twice: Option<Control>,
}

struct State {
    /// The window has the keyboard. Nobody says so before it changes the first time.
    active: bool,
    pressed: Option<Point>,
    click: Option<Click>,
}

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Handle<'_, Message, Renderer>
{
    pass_on!(children, size, layout, operate, overlay);

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            active: true,
            pressed: None,
            click: None,
        })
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
        let content = &mut tree.children[0];
        self.content.as_widget_mut().update(
            content, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        let state = tree.state.downcast_mut::<State>();
        if let Event::Window(event) = event {
            let active = match event {
                window::Event::Focused => true,
                window::Event::Unfocused => false,
                _ => return,
            };
            state.pressed = None;
            if std::mem::replace(&mut state.active, active) != active {
                shell.request_redraw();
            }
            return;
        }
        if shell.is_event_captured() {
            state.pressed = None;
            return;
        }
        let over = cursor.position_over(layout.bounds());
        let ask = |event, shell: &mut Shell<'_, Message>| {
            shell.publish((self.on_event)(event));
            shell.capture_event();
        };
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => {
                let Some(at) = over else { return };
                let click = Click::new(at, Button::Left, state.click);
                state.click = Some(click);
                if click.is_double {
                    // A third one is a new first one.
                    (state.click, state.pressed) = (None, None);
                    match self.twice {
                        Some(Control::Minimize) => ask(TitleEvent::Minimize, shell),
                        Some(Control::Maximize) => ask(TitleEvent::Maximize, shell),
                        Some(Control::Close) => ask(TitleEvent::Close, shell),
                        None => {}
                    }
                } else {
                    state.pressed = Some(at);
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(Button::Right)) if over.is_some() => {
                ask(TitleEvent::Menu, shell);
            }
            Event::Touch(touch::Event::FingerPressed { position, .. })
                if layout.bounds().contains(*position) =>
            {
                state.pressed = Some(*position);
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::CursorMoved { position })
            | Event::Touch(touch::Event::FingerMoved { position, .. }) => {
                let far = |from: &mut Point| from.distance(*position) > REACH;
                if state.pressed.take_if(far).is_some() {
                    // From now on the system has the pointer, and nobody says when it is let go.
                    state.click = None;
                    ask(TitleEvent::Drag, shell);
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                state.pressed = None;
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let content = self.content.as_widget();
        content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let status = WindowStatus {
            active: tree.state.downcast_ref::<State>().active,
            maximized: self.maximized,
        };
        let look = self.paint.style(theme, status);
        let ground = renderer::Quad {
            bounds: layout.bounds(),
            border: look.border,
            shadow: look.shadow,
            snap: look.snap,
        };
        let clear = Background::Color(iced_core::Color::TRANSPARENT);
        renderer.fill_quad(ground, look.background.unwrap_or(clear));
        let style = renderer::Style {
            text_color: look.text_color.unwrap_or(style.text_color),
        };
        let content = self.content.as_widget();
        content.draw(
            &tree.children[0],
            renderer,
            theme,
            &style,
            layout,
            cursor,
            viewport,
        );
    }
}

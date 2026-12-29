//! The value below a knob, to type another one.

use std::rc::Rc;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::text::{Alignment, Renderer};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Length, Rectangle, Shell, Size, Theme, Widget, layout, mouse,
    renderer,
};
use iced_widget::TextInput;
use iced_widget::text_input::State as Caret;

use super::super::dots;
use super::super::field::style;
use super::super::steps::Steps;
use super::super::{NumberError, Numbers};
use crate::theme::{Colors, RADIUS, space};

/// Above and below the text.
pub(super) const PADDING: f32 = 3.0;

/// A field that shows the value in words, and as a number while it has the focus. What is typed
/// counts with Enter and when the focus goes. Escape drops it.
pub(super) struct Entry<'a, Message, R: Renderer> {
    /// Made when it is laid out: only then it is known what was typed.
    pub input: Option<TextInput<'a, String, Theme, R>>,
    /// Which knob it belongs to, so that what was typed does not go to another one at this place.
    pub who: u64,
    pub words: String,
    pub value: f64,
    pub steps: Steps,
    pub numbers: Numbers<'a>,
    pub width: f32,
    pub on_change: Option<Rc<dyn Fn(f64) -> Message + 'a>>,
    pub on_end: Option<Message>,
}

#[derive(Default)]
struct Kept {
    who: u64,
    typed: Option<String>,
    focused: bool,
}

type Written<R> = Caret<<R as Renderer>::Paragraph>;

impl<Message: Clone, R: Renderer> Entry<'_, Message, R> {
    /// What was typed counts now. What is no number changes nothing.
    fn take(&self, kept: &mut Kept, shell: &mut Shell<'_, Message>) {
        let Some(typed) = kept.typed.take() else {
            return;
        };
        let Steps { low, high, .. } = self.steps;
        let value = match self.numbers.between(low..=high).read(&typed) {
            Ok(value) => value,
            Err(NumberError::TooSmall) => low,
            Err(NumberError::TooLarge) => high,
            Err(_) => return,
        };
        #[expect(clippy::float_cmp, reason = "any other value is a change")]
        if let Some(on_change) = &self.on_change
            && value != self.value
        {
            shell.publish(on_change(value));
            if let Some(on_end) = &self.on_end {
                shell.publish(on_end.clone());
            }
        }
    }
}

fn is_focused<R: Renderer>(tree: &Tree) -> bool {
    let caret = tree.children[0].state.downcast_ref::<Written<R>>();
    caret.is_focused()
}

impl<Message, R> Widget<Message, Theme, R> for Entry<'_, Message, R>
where
    Message: Clone,
    R: Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept {
            who: self.who,
            ..Kept::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree {
            tag: tree::Tag::of::<Written<R>>(),
            state: tree::State::new(Written::<R>::new()),
            children: Vec::new(),
        }]
    }

    fn diff(&self, tree: &mut Tree) {
        let kept = tree.state.downcast_mut::<Kept>();
        if kept.who != self.who {
            kept.who = self.who;
            kept.typed = None;
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.width), Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let text = if self.on_change.is_some() && is_focused::<R>(tree) {
            let kept = tree.state.downcast_ref::<Kept>();
            let typed = kept.typed.clone();
            typed.unwrap_or_else(|| self.numbers.write(self.value))
        } else {
            self.words.clone()
        };
        // no-label: the stop round it has the name
        let mut input = TextInput::new("", &text)
            .on_input_maybe(self.on_change.is_some().then_some(|text| text))
            .padding([PADDING, space::TINY])
            .width(self.width)
            .align_x(Alignment::Center)
            .style(|theme, status| style(&Colors::of(theme), false, status));
        let node = input.layout(&mut tree.children[0], renderer, limits, None);
        self.input = Some(input);
        node
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        if let Some(input) = &mut self.input {
            let input: &mut dyn Widget<String, Theme, R> = input;
            input.operate(&mut tree.children[0], layout, renderer, operation);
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
        let Some(input) = &mut self.input else {
            return;
        };
        if self.on_change.is_none() {
            // Nobody gets into it, also not with a click.
            let caret = tree.children[0].state.downcast_mut::<Written<R>>();
            caret.unfocus();
            *tree.state.downcast_mut::<Kept>() = Kept {
                who: self.who,
                ..Kept::default()
            };
            return;
        }
        let pressed = match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(key),
                ..
            }) if is_focused::<R>(tree) && !shell.is_event_captured() => Some(*key),
            _ => None,
        };
        let mut texts = Vec::new();
        let mut inner = Shell::new(&mut texts);
        let child = &mut tree.children[0];
        input.update(
            child, event, layout, cursor, renderer, clipboard, &mut inner, viewport,
        );
        if inner.is_event_captured() {
            shell.capture_event();
        }
        shell.request_redraw_at(inner.redraw_request());
        shell.request_input_method(inner.input_method());
        let focused = is_focused::<R>(tree);
        let kept = tree.state.downcast_mut::<Kept>();
        if let Some(typed) = texts.pop() {
            kept.typed = Some(typed);
            shell.invalidate_layout();
        }
        if pressed == Some(Named::Escape) {
            kept.typed = None;
            shell.invalidate_layout();
        }
        if pressed == Some(Named::Enter) || !focused {
            if pressed == Some(Named::Enter) {
                shell.capture_event();
            }
            self.take(kept, shell);
        }
        if std::mem::replace(&mut kept.focused, focused) != focused {
            // The number stands there in place of the words, or the other way round.
            shell.invalidate_layout();
            shell.request_redraw();
            if focused && let Some(input) = &mut self.input {
                let caret = tree.children[0].state.downcast_mut::<Written<R>>();
                caret.select_all();
                // The press goes on as a drag, and would choose less with the next small move.
                let let_go = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
                let mut nothing = Vec::new();
                input.update(
                    &mut tree.children[0],
                    &let_go,
                    layout,
                    cursor,
                    renderer,
                    clipboard,
                    &mut Shell::new(&mut nothing),
                    viewport,
                );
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
        let input = self.input.as_ref();
        input.map_or(mouse::Interaction::None, |input| {
            let input: &dyn Widget<String, Theme, R> = input;
            input.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
        })
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Some(input) = &self.input {
            let child = &tree.children[0];
            input.draw(child, renderer, theme, layout, cursor, None, viewport);
        }
        if self.on_change.is_none() {
            dots::draw(renderer, &Colors::of(theme), layout.bounds(), RADIUS);
        }
    }
}

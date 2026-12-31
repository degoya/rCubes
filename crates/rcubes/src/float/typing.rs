//! The field in which somebody types what is no state of the program yet.

use std::marker::PhantomData;

use iced_core::text::{LineHeight, Renderer, Shaping};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Length, Rectangle, Shell, Size, Theme, Vector, Widget, layout,
    mouse, overlay, renderer,
};
use iced_widget::TextInput;
use iced_widget::text_input::{State as Caret, Value};

use super::paint;
use crate::Element;
use crate::input::edits::{Around, Line, Served};
use crate::look;
use crate::text::{Cut, shorten};

pub(crate) fn text_in(tree: &mut Tree) -> &mut Text {
    tree.state.downcast_mut::<Text>()
}

/// The field. It keeps what was typed, because nobody would save that.
pub(crate) struct Typing<'a, Message, R: Renderer> {
    /// Made when it is laid out: only then it is known what was typed.
    pub input: Option<(String, TextInput<'a, String, Theme, R>)>,
    /// What it shows without the focus.
    pub value: String,
    /// What the program says that is typed. It always shows, whatever has the focus.
    pub given: Option<String>,
    pub placeholder: String,
    pub enabled: bool,
    pub width: Length,
    pub id: Option<Id>,
    pub look: look::Field,
    /// So much room is left for the arrow.
    pub arrow: f32,
    /// The value is shortened where it has too little room.
    pub short: bool,
    /// It sends nothing itself. Its menu is one for these messages.
    pub says: PhantomData<fn() -> Message>,
}

/// What stands in the field now.
#[derive(Default)]
pub(crate) struct Text {
    pub typed: String,
    /// It was typed since somebody looked.
    pub fresh: bool,
    /// Undo and the menu.
    pub served: Served,
}

pub(crate) type Written<R> = Caret<<R as Renderer>::Paragraph>;

impl<Message, R: Renderer<Font = Font>> Typing<'_, Message, R> {
    /// What shows in the place of what is typed.
    fn shows(&self, focused: bool) -> Option<Value> {
        let hides = !focused && self.given.is_none();
        hides.then(|| Value::new(&self.value))
    }

    fn shorten(&mut self, renderer: &R, width: f32) {
        let look = &self.look;
        let size = look.text.unwrap_or_else(|| renderer.default_size());
        let font = look.font.unwrap_or_else(|| renderer.default_font());
        let room = width - look.padding.left - look.padding.right - self.arrow;
        let fits =
            |words: &str| paint::width::<R>(words, (size, font, Shaping::Advanced)) <= room + 0.5;
        if let Some(short) = shorten(&self.value, Cut::End, fits) {
            self.value = short;
        }
    }

    fn make<'b>(&self, typed: &str) -> TextInput<'b, String, Theme, R> {
        let look::Field {
            paint,
            padding,
            text,
            font,
            line,
            ..
        } = &self.look;
        let mut padding = *padding;
        padding.right += self.arrow;
        let paint = paint.clone();
        // no-label: the stop around it has the label
        let mut input = TextInput::new(&self.placeholder, typed)
            .on_input_maybe(self.enabled.then_some(|text| text))
            .padding(padding)
            .width(self.width)
            .style(move |theme: &Theme, status| paint.style(theme, status));
        if let Some(size) = text {
            input = input.size(*size);
        }
        if let Some(font) = font {
            input = input.font(*font);
        }
        if let Some(line) = line {
            input = input.line_height(LineHeight::Absolute((*line).into()));
        }
        if let Some(id) = &self.id {
            input = input.id(id.clone());
        }
        input
    }
}

impl<Message, R: Renderer<Font = Font>> Widget<Message, Theme, R> for Typing<'_, Message, R> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Text>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Text {
            typed: self.given.clone().unwrap_or_default(),
            ..Text::default()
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
        let text = text_in(tree);
        text.served.settles(self.enabled);
        if let Some(given) = &self.given {
            given.clone_into(&mut text.typed);
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) -> layout::Node {
        let text = tree.state.downcast_ref::<Text>();
        let child = &mut tree.children[0];
        let focused = child.state.downcast_ref::<Written<R>>().is_focused();
        // Once it is painted it knows its status, and a new one would look disabled.
        let mut input = match self.input.take() {
            Some((typed, input)) if typed == text.typed => input,
            _ => self.make(&text.typed),
        };
        if self.short {
            self.shorten(renderer, limits.width(self.width).max().width);
        }
        let value = self.shows(focused);
        let node = input.layout(child, renderer, limits, value.as_ref());
        self.input = Some((text.typed.clone(), input));
        node
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let told = &mut text_in(tree).served.told;
        operation.custom(None, layout.bounds(), told);
        if let Some((_, input)) = &mut self.input {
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
        let text = tree.state.downcast_mut::<Text>();
        if text.served.swallows(event) {
            shell.capture_event();
            return;
        }
        if self.input.as_ref().is_some_and(|(is, _)| *is != text.typed) {
            // What lies round it took something out of it since the last event.
            self.input = Some((text.typed.clone(), self.make(&text.typed)));
        }
        let Some((shown, input)) = &mut self.input else {
            return;
        };
        let mut texts = Vec::new();
        let mut inner = Shell::new(&mut texts);
        let child = &mut tree.children[0];
        let line = Line {
            field: input,
            tree: child,
            text: shown,
            enabled: self.enabled,
            whole: false,
        };
        let around = Around {
            layout,
            cursor,
            renderer,
            viewport,
        };
        let event = (event, shell.is_event_captured());
        text.served
            .update(line, event, around, clipboard, &mut inner);
        if inner.is_layout_invalid() {
            shell.invalidate_layout();
        }
        if inner.is_event_captured() {
            shell.capture_event();
        }
        shell.request_redraw_at(inner.redraw_request());
        shell.request_input_method(inner.input_method());
        if let Some(typed) = texts.pop() {
            shown.clone_from(&typed);
            text.served.sees::<R>(&tree.children[0], &typed);
            (text.typed, text.fresh) = (typed, true);
            shell.invalidate_layout();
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
        input.map_or(mouse::Interaction::None, |(_, input)| {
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
        let child = &tree.children[0];
        let focused = child.state.downcast_ref::<Written<R>>().is_focused();
        let value = self.shows(focused);
        if let Some((_, input)) = &self.input {
            let value = value.as_ref();
            input.draw(child, renderer, theme, layout, cursor, value, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _: &R,
        _: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        text_in(tree).served.above(layout.position() + moved)
    }
}

impl<'a, Message: 'a, R> From<Typing<'a, Message, R>> for Element<'a, Message, R>
where
    R: Renderer<Font = Font> + 'a,
{
    fn from(typing: Typing<'a, Message, R>) -> Self {
        Self::new(typing)
    }
}

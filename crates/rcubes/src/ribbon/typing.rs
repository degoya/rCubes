//! A field of a ribbon that can be typed in.

use std::rc::Rc;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::text;
use iced_core::widget::operation::TextInput as Input;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Border, Clipboard, Color, Event, Font, Layout, Rectangle, Shell, Theme, Widget, mouse,
};
use iced_widget::{TextInput, text_input};

use super::command::{Command, Opens};
use super::face::{Act, Made, Maker};
use super::state::Change;
use crate::Element;
use crate::float::is_press;
use crate::focus::{Edge, has_focus};
use crate::input::edit_menu::Told;
use crate::input::edits::Edits;
use crate::look::FieldStatus;

/// What a message is made of from what is typed.
type Says<'a, Message> = Rc<dyn Fn(String) -> Message + 'a>;

/// What is typed into a [field](super::Command::field), for [`Command::typing`](super::Command::typing).
///
/// A field with a menu or a [panel](super::Command::panel) shows its value until that opens. Then it is a
/// field to type in: it gets the keyboard, everything in it is chosen, and what opened stands below it. The
/// arrows go through the menu. A field without one can always be typed in.
///
/// One with a menu needs a [`focus::Window`](crate::focus::Window) round the view: without it nothing gives
/// it the keyboard, and typing goes nowhere.
///
/// The program keeps what is typed, and gives other entries or another panel for it. Typing leads to the
/// first entry whose label begins like that, else to one with such a word, else to one that has it
/// anywhere.
///
/// Beside a panel only Escape has a meaning, and beside one that the program [leads](super::Panel::led)
/// not even that: there the program gives the field the focus as well, by the [id](super::Command::id) of
/// the command, and takes it back.
pub struct Typing<'a, Message> {
    pub(super) typed: String,
    pub(super) on_type: Says<'a, Message>,
    pub(super) on_submit: Option<Says<'a, Message>>,
}

impl<'a, Message> Typing<'a, Message> {
    /// `typed` is what stands in the field while it can be typed in. At the beginning that is the value.
    pub fn new(typed: impl Into<String>, on_type: impl Fn(String) -> Message + 'a) -> Self {
        Self {
            typed: typed.into(),
            on_type: Rc::new(on_type),
            on_submit: None,
        }
    }

    /// Enter sends what is typed, and Tab does, too. After an arrow, and before anything is typed, they
    /// take the entry of the menu instead, as they always do without this. The menu closes then, a panel
    /// only when the program [closes](super::State::close) it.
    #[must_use]
    pub fn on_submit(mut self, on_submit: impl Fn(String) -> Message + 'a) -> Self {
        self.on_submit = Some(Rc::new(on_submit));
        self
    }
}

// Without a bound on the message, which a derived one would have.
impl<Message> Clone for Typing<'_, Message> {
    fn clone(&self) -> Self {
        Self {
            typed: self.typed.clone(),
            on_type: Rc::clone(&self.on_type),
            on_submit: self.on_submit.clone(),
        }
    }
}

impl Maker<'_> {
    /// The field itself, without its frame. `frame` says how much of that stands before it, and how high it is.
    pub(super) fn input<'a, T, Message, R>(
        &self,
        command: &Command<'a, Message>,
        typing: &Typing<'a, Message>,
        id: Id,
        frame: (f32, f32),
    ) -> Made<'a, T, Message, R>
    where
        T: Clone + 'a,
        Message: Clone + 'a,
        R: text::Renderer<Font = Font> + 'a,
    {
        let on_type = Rc::clone(&typing.on_type);
        let submit = typing
            .on_submit
            .as_ref()
            .map(|says| says(typing.typed.clone()));
        let (submit, escape) = match &command.opens {
            // The menu hears both.
            Some(Opens::Menu { .. }) => (None, false),
            Some(Opens::Panel(panel)) => (submit.map(Act::Keep), !panel.led),
            None => (submit.map(Act::Run), false),
        };
        let is_held = match &command.opens {
            Some(Opens::Panel(panel)) => !panel.led,
            opens => opens.is_some(),
        };
        let look = self.look.clone();
        let plain = command.plain;
        // no-label: the stop round it has it
        let input = TextInput::new("", &typing.typed)
            .id(id)
            .on_input(move |typed| Act::Keep(on_type(typed)))
            .on_submit_maybe(submit)
            .size(self.sizes.words)
            .padding(0)
            .style(move |theme: &Theme, _| {
                let now = FieldStatus::typed(plain);
                let ink = look.field.style(theme, now).text_color;
                text_input::Style {
                    background: Color::TRANSPARENT.into(),
                    border: Border::default(),
                    icon: ink,
                    placeholder: ink,
                    value: ink,
                    selection: look.paint.style(theme, ()).selection,
                }
            });
        let input = Edits {
            field: input.into(),
            text: typing.typed.clone().into(),
            who: command.key(),
            enabled: true,
            secret: false,
            shown: Default::default(),
            frame: Some(frame),
            own: Told::default(),
            on_paste: None,
        };
        Element::new(Typed {
            content: input.into(),
            holds: is_held.then(|| command.key()),
            on_escape: escape.then_some(Act::Change(Change::Menu(None))),
        })
    }
}

/// Everything in it is chosen when it gets the keyboard.
struct Typed<'a, Message, R> {
    content: Element<'a, Message, R>,
    /// It keeps the keyboard as long as it is there, under this key.
    holds: Option<u64>,
    on_escape: Option<Message>,
}

/// Whether it had the keyboard before.
#[derive(Default)]
struct Had(bool);

/// Chooses everything in a field.
struct All;

impl Operation for All {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn text_input(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Input) {
        state.select_all();
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Typed<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    pass_on!(children, size, layout, mouse_interaction, draw, overlay);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Had>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Had::default())
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        if let Some(key) = self.holds {
            let mut begin = Edge::Begin { key, unasked: None };
            operation.custom(None, bounds, &mut begin);
        }
        let input = self.content.as_widget_mut();
        input.operate(&mut tree.children[0], layout, renderer, operation);
        if self.holds.is_some() {
            operation.custom(None, bounds, &mut Edge::End);
        }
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
        let child = &mut tree.children[0];
        let has = has_focus(&mut self.content, child, layout, renderer);
        let had = std::mem::replace(&mut tree.state.downcast_mut::<Had>().0, has);
        if has && !had && !is_press(event) {
            let input = self.content.as_widget_mut();
            input.operate(child, layout, renderer, &mut All);
            shell.request_redraw();
        }
        if let Some(message) = self.on_escape.as_ref().filter(|_| has)
            && let Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                // Held down it may have closed the menu of the field before.
                repeat: false,
                ..
            }) = event
        {
            shell.publish(message.clone());
            shell.capture_event();
            return;
        }
        self.content.as_widget_mut().update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        // A press sets the caret itself.
        tree.state.downcast_mut::<Had>().0 = has_focus(&mut self.content, child, layout, renderer);
    }
}

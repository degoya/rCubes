//! One control that the keyboard can reach.

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Border, Clipboard, Color, Event, Layout, Rectangle, Shell, Theme, Widget, mouse, renderer,
    touch,
};

use super::key;
use crate::Element;
use crate::access::{self, Info, Role};
use crate::look::{Focus, Ring};
use crate::theme::{self, Colors};

/// What a stop is, for the keys it takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Button,
    Toggle,
    Choice,
    Field,
}

/// Makes a control reachable with the keyboard and says what it is. The same keys as in Windows:
/// Enter and Space press a button, Space switches, the arrows choose. A disabled one is passed over.
///
/// The control stays as it is and keeps its own messages for the mouse. The stop goes round
/// exactly the control, because the ring lies round the stop.
pub struct Stop<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    kind: Kind,
    pub(crate) info: Info,
    key: u64,
    on_press: Option<Message>,
    on_previous: Option<Message>,
    on_next: Option<Message>,
    id: Option<Id>,
    letter: Option<char>,
    safe: bool,
    look: Focus,
}

impl<'a, Message, Renderer> Stop<'a, Message, Renderer> {
    fn new(
        content: impl Into<Element<'a, Message, Renderer>>,
        kind: Kind,
        role: Role,
        label: impl Into<String>,
    ) -> Self {
        let label = label.into();
        Self {
            content: content.into(),
            kind,
            key: key(&label),
            info: Info {
                role,
                label,
                description: None,
                state: access::State::default(),
            },
            on_press: None,
            on_previous: None,
            on_next: None,
            id: None,
            letter: None,
            safe: false,
            look: Focus::default(),
        }
    }

    /// Enter and Space send `on_press`. Without a message it is disabled.
    pub fn button(
        content: impl Into<Element<'a, Message, Renderer>>,
        label: impl Into<String>,
        on_press: Option<Message>,
    ) -> Self {
        let mut stop = Self::new(content, Kind::Button, Role::Button, label);
        stop.info.state.disabled = on_press.is_none();
        stop.on_press = on_press;
        stop
    }

    /// A checkbox, a switch or a single radio button: Space sends `on_toggle`. Without a message it
    /// is disabled.
    pub fn toggle(
        content: impl Into<Element<'a, Message, Renderer>>,
        label: impl Into<String>,
        on_toggle: Option<Message>,
    ) -> Self {
        let mut stop = Self::button(content, label, on_toggle);
        stop.kind = Kind::Toggle;
        stop.info.role = Role::Checkbox;
        stop
    }

    /// A list to choose from or a group of radio buttons, as one stop: the arrows up and
    /// left send `previous`, down and right `next`. [`neighbours`](super::neighbours) finds both.
    pub fn choice(
        content: impl Into<Element<'a, Message, Renderer>>,
        label: impl Into<String>,
        previous: Option<Message>,
        next: Option<Message>,
    ) -> Self {
        let mut stop = Self::new(content, Kind::Choice, Role::Select, label);
        stop.on_previous = previous;
        stop.on_next = next;
        stop
    }

    /// One text field of iced. It is a stop already; this gives it its label and its letter.
    pub fn field(
        content: impl Into<Element<'a, Message, Renderer>>,
        label: impl Into<String>,
    ) -> Self {
        Self::new(content, Kind::Field, Role::Field, label)
    }

    /// What the arrows up and down send in a [`field`](Self::field) that holds a number.
    #[must_use]
    pub(crate) fn steps(mut self, [up, down]: [Option<Message>; 2]) -> Self {
        (self.on_previous, self.on_next) = (up, down);
        self
    }

    /// Names the control whatever its label says, and lets an operation find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        let id = id.into();
        self.key = key(&id);
        self.id = Some(id);
        self
    }

    /// The letter that reaches it with Alt, from [`Marked`](super::Marked).
    #[must_use]
    pub fn letter(mut self, letter: Option<char>) -> Self {
        self.letter = letter;
        self
    }

    /// Whether it can be used. A button without a message stays disabled.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.info.state.disabled |= !enabled;
        self
    }

    /// The answer that loses nothing: an [`Area`](super::Area) opens with the focus on it.
    #[must_use]
    pub fn safe(mut self) -> Self {
        self.safe = true;
        self
    }

    /// Another ring than the usual one, or none, because the program has the keyboard itself.
    #[must_use]
    pub fn look(mut self, look: Focus) -> Self {
        self.look = look;
        self
    }

    /// Whether the keyboard gets there at all.
    fn is_reached(&self) -> bool {
        !matches!(self.look, Focus::Program)
    }

    /// Another role than the usual one.
    #[must_use]
    pub fn role(mut self, role: Role) -> Self {
        self.info.role = role;
        self
    }

    /// What more there is to say than the label.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.info.description = Some(description.into());
        self
    }

    /// Whether it is on or chosen.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.info.state.checked = Some(checked);
        self
    }

    /// Neither on nor off, because only a part of what it stands for is on.
    #[must_use]
    pub fn mixed(mut self) -> Self {
        self.info.state.checked = Some(false);
        self.info.state.mixed = true;
        self
    }

    /// Whether what it holds is wrong. The description says why.
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.info.state.invalid = invalid;
        self
    }

    /// Whether what belongs to it is open.
    #[must_use]
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.info.state.expanded = Some(expanded);
        self
    }

    /// What it holds, in words.
    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.info.state.value = Some(value.into());
        self
    }

    fn is_enabled(&self) -> bool {
        !self.info.state.disabled
    }
}

/// What a key does with a stop.
enum Does<'a, Message> {
    Send(&'a Message),
    /// It is the stop's key, but held for long: nobody presses a button thirty times a second.
    Nothing,
}

impl<Message, Renderer> Stop<'_, Message, Renderer> {
    fn does(&self, key: &Key, modifiers: Modifiers, repeat: bool) -> Option<Does<'_, Message>> {
        let Key::Named(key) = key else {
            return None;
        };
        if !(modifiers - Modifiers::SHIFT).is_empty() {
            return None;
        }
        let message = match (key, self.kind) {
            (Named::Enter, Kind::Button) | (Named::Space, Kind::Button | Kind::Toggle) => {
                let message = self.on_press.as_ref()?;
                return Some(if repeat {
                    Does::Nothing
                } else {
                    Does::Send(message)
                });
            }
            (Named::ArrowUp | Named::ArrowLeft, Kind::Choice) | (Named::ArrowUp, Kind::Field) => {
                &self.on_previous
            }
            // The first of a group in which nothing is chosen yet.
            (Named::Space, Kind::Choice)
                if self.info.role == Role::Radio && self.info.state.value.is_none() =>
            {
                &self.on_next
            }
            (Named::ArrowDown | Named::ArrowRight, Kind::Choice)
            | (Named::ArrowDown, Kind::Field) => &self.on_next,
            _ => return None,
        };
        message.as_ref().map(Does::Send)
    }
}

/// What a stop keeps while the view is built anew. The operations of `walk` read it.
#[derive(Debug)]
pub(super) struct State {
    focused: bool,
    pub key: u64,
    pub kind: Kind,
    pub enabled: bool,
    pub letter: Option<char>,
    pub safe: bool,
    /// Its letter was pressed: it presses itself with the next event it sees.
    pub armed: bool,
}

impl State {
    /// Whether it can be pressed, so its letter does more than to lead there.
    pub fn presses(&self) -> bool {
        matches!(self.kind, Kind::Button | Kind::Toggle)
    }
}

impl Focusable for State {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

/// Whether anything in the content has the keyboard.
pub(crate) struct Focused(pub bool);

impl Operation for Focused {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        self.0 |= state.is_focused();
    }
}

/// Whether something in this part of the view has the keyboard.
pub(crate) fn has_focus<Message, Renderer: iced_core::Renderer>(
    content: &mut Element<'_, Message, Renderer>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
) -> bool {
    let mut focused = Focused(false);
    let content = content.as_widget_mut();
    content.operate(tree, layout, renderer, &mut focused);
    focused.0
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Stop<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    pass_on!();

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            focused: false,
            key: self.key,
            kind: self.kind,
            enabled: self.is_enabled(),
            letter: self.letter,
            safe: self.safe,
            armed: false,
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        // Another control at this place must not inherit the focus.
        let same = state.key == self.key && self.is_enabled() && self.is_reached();
        *state = State {
            focused: state.focused && same,
            key: self.key,
            kind: self.kind,
            enabled: self.is_enabled(),
            letter: self.letter,
            safe: self.safe,
            armed: state.armed && same,
        };
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let is_reached = self.is_reached();
        let (state, content) = (
            tree.state.downcast_mut::<State>(),
            self.content.as_widget_mut(),
        );
        let (id, bounds) = (self.id.as_ref(), layout.bounds());
        let child = &mut tree.children[0];
        let mut focused = Focused(state.focused);
        if self.kind == Kind::Field {
            // The field comes first, so that what follows is known to be about it.
            content.operate(child, layout, renderer, operation);
            content.operate(child, layout, renderer, &mut focused);
        } else if state.enabled && is_reached {
            operation.focusable(id, bounds, state);
        }
        if is_reached {
            operation.custom(id, bounds, state);
        }
        access::report(operation, id, bounds, &self.info, focused.0);
        if self.kind != Kind::Field {
            content.operate(child, layout, renderer, operation);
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
        let state = tree.state.downcast_mut::<State>();
        if std::mem::take(&mut state.armed)
            && let Some(message) = &self.on_press
        {
            shell.publish(message.clone());
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        // The field keeps the focus itself. Only a key needs to know it.
        let is_key = self.is_reached()
            && matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
        let in_field = self.kind == Kind::Field
            && is_key
            && has_focus(&mut self.content, &mut tree.children[0], layout, renderer);
        if !(state.focused || in_field) {
            return;
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                state.focused = false;
                shell.request_redraw();
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                modifiers,
                repeat,
                ..
            }) if !shell.is_event_captured() => {
                if let Some(does) = self.does(key, *modifiers, *repeat) {
                    if let Does::Send(message) = does {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                }
            }
            _ => {}
        }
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
        let child = &tree.children[0];
        let content = self.content.as_widget();
        content.draw(child, renderer, theme, style, layout, cursor, viewport);
        if let Focus::Ring(look) = self.look
            && tree.state.downcast_ref::<State>().focused
        {
            let Ring {
                gap,
                width,
                radius,
                color,
            } = look;
            let color = color.map_or_else(
                || Colors::of(theme).get(theme::Role::Text).into(),
                |color| color(theme),
            );
            let ring = renderer::Quad {
                bounds: layout.bounds().expand(gap + width),
                border: Border {
                    color,
                    width,
                    radius: radius.into(),
                },
                ..renderer::Quad::default()
            };
            renderer.fill_quad(ring, Color::TRANSPARENT);
        }
    }
}

impl<'a, Message, Renderer> From<Stop<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(stop: Stop<'a, Message, Renderer>) -> Self {
        Self::new(stop)
    }
}

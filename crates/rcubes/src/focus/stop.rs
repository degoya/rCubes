//! One control that the keyboard can reach.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::widget::operation::{Focusable, TextInput};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Border, Clipboard, Color, Event, Layout, Rectangle, Shell, Theme, Widget, mouse, renderer,
    touch,
};

use super::key;
use crate::Element;
use crate::access::{self, Amount, Info, Role};
use crate::input::turns;
use crate::look::{Focus, Ring};
use crate::theme::{self, Colors};

/// What a stop is, for the keys it takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Button,
    Toggle,
    Choice,
    Field,
    /// Words that take the focus only where a page has nothing else for it.
    Heading,
}

/// What a field learns only from what lies round it, when somebody asks.
#[derive(Debug, Default)]
pub(crate) struct Live {
    /// Whether what belongs to it is open.
    pub open: Cell<Option<bool>>,
    /// A row of the list below it has the keys, though the letters go on into the field.
    pub below: Cell<bool>,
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
    on_open: Option<Message>,
    id: Option<Id>,
    letter: Option<char>,
    safe: bool,
    passes: bool,
    look: Focus,
    /// The program has the keyboard and says that it is here, with this ring.
    lit: Option<Ring>,
    live: Option<Rc<Live>>,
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
            info: Info::new(role, label),
            on_press: None,
            on_previous: None,
            on_next: None,
            on_open: None,
            id: None,
            letter: None,
            safe: false,
            passes: false,
            look: Focus::default(),
            lit: None,
            live: None,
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

    /// Words above a page of a wizard. Enter goes on, as the main button does.
    pub(crate) fn heading(
        content: impl Into<Element<'a, Message, Renderer>>,
        label: impl Into<String>,
        on_enter: Option<Message>,
    ) -> Self {
        let mut stop = Self::new(content, Kind::Heading, Role::Heading, label);
        stop.on_press = on_enter;
        stop
    }

    /// What the arrows up and down send in a [`field`](Self::field) that holds a number.
    #[must_use]
    pub(crate) fn steps(mut self, [up, down]: [Option<Message>; 2]) -> Self {
        (self.on_previous, self.on_next) = (up, down);
        self
    }

    /// What Alt with an arrow and F4 send, because something opens there.
    #[must_use]
    pub(crate) fn opens(mut self, on_open: Option<Message>) -> Self {
        self.on_open = on_open;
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

    /// It is a part of a group whose focus is at another part with the same label. If it has the focus
    /// still, the window gives it to that one.
    #[must_use]
    pub(crate) fn passes(mut self) -> Self {
        self.passes = true;
        self
    }

    /// Another ring than the usual one, or none, because the program has the keyboard itself.
    #[must_use]
    pub fn look(mut self, look: Focus) -> Self {
        self.look = look;
        self
    }

    /// The program has the keyboard itself, and it is here.
    #[must_use]
    pub(crate) fn lit(mut self, ring: Ring) -> Self {
        self.lit = Some(ring);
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

    /// The keys that do the same, in words.
    #[must_use]
    pub fn keys(mut self, keys: impl Into<String>) -> Self {
        self.info.state.keys = Some(keys.into());
        self
    }

    /// The keys that lead to it one after the other, in words.
    #[cfg(feature = "ribbon")]
    #[must_use]
    pub(crate) fn letters(mut self, letters: Option<String>) -> Self {
        self.info.state.letters = letters;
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

    /// The same as a number, for one that goes in steps.
    #[must_use]
    pub(crate) fn amount(mut self, amount: Option<Amount>) -> Self {
        self.info.state.amount = amount;
        self
    }

    /// What it goes round, and what it says.
    pub(crate) fn parts(&mut self) -> (&mut Element<'a, Message, Renderer>, &Info) {
        (&mut self.content, &self.info)
    }

    /// What it says of itself changes with what lies round it.
    #[must_use]
    pub(crate) fn live(mut self, live: Option<Rc<Live>>) -> Self {
        self.live = live;
        self
    }

    /// Whether a field takes several lines.
    #[must_use]
    pub(crate) fn multiline(mut self) -> Self {
        self.info.state.multiline = true;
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
            (Named::Enter, Kind::Button | Kind::Heading)
            | (Named::Space, Kind::Button | Kind::Toggle) => {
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

impl<Message, Renderer: iced_core::Renderer> Stop<'_, Message, Renderer> {
    /// Ends the marking of words in a field when its text is another one by now. iced would go on from
    /// a place that the text may no longer have, and that ends the program (iced 0.14.2).
    #[expect(clippy::too_many_arguments, reason = "as in `Widget::update`")]
    fn unmark(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let begins = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) && cursor.is_over(layout.bounds());
        let moves = matches!(
            event,
            Event::Mouse(mouse::Event::CursorMoved { .. })
                | Event::Touch(touch::Event::FingerMoved { .. })
        );
        let ends = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
        );
        if ends {
            state.marked = None;
        }
        if !begins && (!moves || state.marked.is_none()) {
            return;
        }
        let content = self.content.as_widget_mut();
        let child = &mut tree.children[0];
        let mut text = Text(String::new());
        content.operate(child, layout, renderer, &mut text);
        if begins {
            state.marked = Some(text.0);
        } else if state.marked.take_if(|marked| *marked != text.0).is_some() {
            let up = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
            let mut nothing = Vec::new();
            let shell = &mut Shell::new(&mut nothing);
            content.update(
                child, &up, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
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
    /// See [`Stop::passes`].
    pub passes: bool,
    /// Its letter was pressed: it presses itself with the next event it sees.
    pub armed: bool,
    /// The one that went down on it last. Another one that comes up says nothing about it.
    finger: Option<touch::Finger>,
    /// The text of a field when a button or a finger went down on it, until that comes up.
    marked: Option<String>,
}

impl State {
    /// Whether it can be pressed, so its letter does more than to lead there.
    pub fn presses(&self) -> bool {
        matches!(self.kind, Kind::Button | Kind::Toggle)
    }

    /// Whether another finger comes up than the one that is down on it. A button of iced takes each for
    /// its own.
    fn is_other(&mut self, event: &Event, over: bool) -> bool {
        match event {
            Event::Touch(touch::Event::FingerPressed { id, .. }) if over => {
                self.finger = Some(*id);
                false
            }
            Event::Touch(
                touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
            ) => self.finger.take_if(|own| *own == *id).is_none() && self.finger.is_some(),
            _ => false,
        }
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

/// What a stop tells an operation: whether Enter or Space press it. `None` for anything else.
#[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
pub(crate) fn presses(state: &dyn std::any::Any) -> Option<bool> {
    let state = state.downcast_ref::<State>()?;
    Some(state.enabled && state.presses())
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

/// Takes the focus from whatever has it.
pub(crate) struct Unfocus;

impl Operation for Unfocus {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            state.unfocus();
        }
    }
}

/// The text of a field of iced.
struct Text(String);

impl Operation for Text {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn text_input(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn TextInput) {
        state.text().clone_into(&mut self.0);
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

/// The same for a part whose controls are stops, where only its state is left.
pub(crate) fn holds_focus(tree: &Tree) -> bool {
    let is_stop = tree.tag == tree::Tag::of::<State>();
    is_stop && tree.state.downcast_ref::<State>().focused || tree.children.iter().any(holds_focus)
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
            passes: self.passes,
            armed: false,
            finger: None,
            marked: None,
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
            passes: self.passes,
            armed: state.armed && same,
            finger: state.finger,
            marked: state.marked.take(),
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
            if state.focused {
                // A button had the focus and became this field. Told once, so that the focus finds back.
                // The field has the id.
                operation.focusable(None, bounds, state);
            }
        } else if self.passes && !state.focused {
            // Another one speaks for it.
            content.operate(child, layout, renderer, operation);
            return;
        } else if state.enabled && is_reached {
            super::no_text(operation, id, bounds, state);
        }
        if is_reached {
            operation.custom(id, bounds, state);
        }
        if let Some(live) = &self.live {
            self.info.state.expanded = live.open.get();
            focused.0 &= !live.below.get();
        }
        let has_keys = focused.0 || self.lit.is_some();
        access::report(operation, id, bounds, &self.info, has_keys);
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
        let event = &*crate::focus::keypad::meant(event);
        let state = tree.state.downcast_mut::<State>();
        if std::mem::take(&mut state.armed)
            && let Some(message) = &self.on_press
        {
            shell.publish(message.clone());
        }
        if self.kind == Kind::Field {
            self.unmark(tree, event, layout, cursor, renderer, clipboard, viewport);
        }
        let state = tree.state.downcast_mut::<State>();
        let taps = state.presses() || self.info.role == Role::Radio;
        if !(taps && state.is_other(event, cursor.is_over(layout.bounds()))) {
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
        }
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
                if let Some(message) = self.on_open.as_ref().filter(|_| turns(event)) {
                    shell.publish(message.clone());
                    shell.capture_event();
                } else if let Some(does) = self.does(key, *modifiers, *repeat) {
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
        let own = match self.look {
            Focus::Ring(look) => Some(look),
            Focus::Program => None,
        };
        let own = own.filter(|_| tree.state.downcast_ref::<State>().focused);
        if let Some(look) = self.lit.or(own) {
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

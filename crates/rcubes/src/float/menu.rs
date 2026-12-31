//! A menu at a button or at the pointer.

use std::time::Duration;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::widget::operation::{Outcome, black_box};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Rectangle, Shell, Size, Theme, Vector, Widget, mouse, overlay,
    text, touch, window,
};

use super::item::finish;
use super::open::{Open, Pictured, Shape};
use super::over::over;
use super::seek::OnType;
use super::state::{Hold, State};
use super::{Item, REACH, Typed, is_press};
use crate::Element;
use crate::access::{self, Role};
use crate::icon::Pictures;
use crate::input::edits::menu_open;
use crate::look;
use crate::theme::Density;

/// So long a finger rests on a thing before its menu opens.
const HOLD: Duration = Duration::from_millis(500);

/// A menu above everything else, with the keys of Windows: the arrows, Home and End, Enter and
/// Space, right and left for submenus, Escape, and a letter for each entry.
///
/// The program keeps whether it is open and gives in the entries only then. `on_close` comes with
/// Escape, with a click beside it, and before the message of an entry.
pub struct Menu<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    label: String,
    items: Option<Vec<Item<Message>>>,
    on_open: Option<Message>,
    on_close: Message,
    look: look::Menu,
    page: usize,
    field: Option<Field<Message>>,
    pictures: Option<Pictures<'a, Renderer>>,
    on_type: Option<(String, OnType<'a, Message>)>,
    asks: bool,
}

/// The field that a menu stands at. It keeps the keyboard and all letters.
pub(crate) struct Field<Message> {
    typed: String,
    /// What Enter and Tab send after something was typed, in place of the entry.
    pub on_submit: Option<Message>,
}

impl<'a, Message, Renderer> Menu<'a, Message, Renderer> {
    /// Stands at a button, `content`, that opens it. The label names the menu for whoever cannot
    /// see it.
    pub fn new(
        content: impl Into<Element<'a, Message, Renderer>>,
        label: impl Into<String>,
        items: Option<Vec<Item<Message>>>,
        on_close: Message,
    ) -> Self {
        Self {
            content: content.into(),
            label: label.into(),
            items: items.map(finish),
            on_open: None,
            on_close,
            look: look::Menu::usual(Density::default()),
            page: 0,
            field: None,
            pictures: None,
            on_type: None,
            asks: false,
        }
    }

    /// Belongs to a thing, `content`, and stands at the pointer. A right click sends `on_open`,
    /// and so does a finger that rests there for half a second; letting it go then presses
    /// nothing. The menu key and Shift+F10 send it while the focus is inside, and the menu stands
    /// at the focus.
    pub fn context(
        content: impl Into<Element<'a, Message, Renderer>>,
        label: impl Into<String>,
        items: Option<Vec<Item<Message>>>,
        on_open: Message,
        on_close: Message,
    ) -> Self {
        Self {
            on_open: Some(on_open),
            ..Self::new(content, label, items, on_close)
        }
    }

    /// The content is a field where somebody types this. The arrows go through the menu.
    #[cfg(feature = "ribbon")]
    pub(crate) fn below_field(mut self, typed: String, on_submit: Option<Message>) -> Self {
        self.field = Some(Field { typed, on_submit });
        self
    }

    /// How high the entries are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.look.row = density.row();
        self
    }

    /// Draws the keys of the entries as keys.
    #[must_use]
    pub fn drawn_keys(mut self) -> Self {
        self.look = self.look.drawn_keys();
        self
    }

    /// For entries that come in turns, such as those that are there at once and those that had to be
    /// loaded. With another number the open menu begins anew without closing: scrolled to the start,
    /// for the keyboard on its first entry, and without the submenus that were open. A key that is
    /// still held from before chooses nothing in it.
    ///
    /// With the same number the menu stays where it is when its entries change.
    #[must_use]
    pub fn page(mut self, page: usize) -> Self {
        self.page = page;
        self
    }

    /// Typing searches: letters, digits and signs choose no entry but come as [`Typed`], and so does
    /// Backspace. The program keeps the text, gives it back as `typed` and leaves out the entries that do not
    /// fit. Then the keyboard is on the first one that can be chosen. While something is typed Space belongs
    /// to it, and Escape clears it; only the next Escape closes the menu.
    ///
    /// The menu shows no field. It keeps its width and its side while the entries change. The entries have no
    /// letters of their own, also not with Alt.
    #[must_use]
    pub fn on_type(
        mut self,
        typed: impl Into<String>,
        message: impl Fn(Typed) -> Message + 'a,
    ) -> Self {
        self.on_type = Some((typed.into(), Box::new(message)));
        self
    }

    /// Whether the menu asks a question, such as "Close all other tabs?". Then it takes no click and no
    /// finger for 0.4 seconds, as a dialog does: the second click of a double click would answer what nobody
    /// has read. Keys count at once. The time begins anew with another [`page`](Self::page).
    #[must_use]
    pub fn asks(mut self, asks: bool) -> Self {
        self.asks = asks;
        self
    }

    /// The entry that is [on](super::Entry::checked) has a ground of its own in place of a tick, and there is
    /// no column for ticks. The keyboard begins on it, and Enter there sends as on any other entry. A program
    /// with a look of its own has [`look::Menu::without_ticks`] for it.
    #[must_use]
    pub fn without_ticks(mut self) -> Self {
        self.look = self.look.without_ticks().at_ticked();
        self
    }

    /// Makes the [pictures](super::Entry::picture) of its entries, also of those in its submenus. They
    /// are as large as its icons, which [`look::Menu::icon`] says.
    #[must_use]
    pub fn pictures(mut self, pictures: Pictures<'a, Renderer>) -> Self {
        self.pictures = Some(pictures);
        self
    }

    pub(crate) fn maybe_pictures(mut self, pictures: Option<Pictures<'a, Renderer>>) -> Self {
        self.pictures = pictures;
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Menu) -> Self {
        self.look = look;
        self
    }
}

impl<Message, Renderer> Menu<'_, Message, Renderer> {
    fn turn(&self, state: &mut State, items: &[Item<Message>]) {
        let is_new = state.turn(self.page, items);
        match &self.field {
            Some(field) if is_new => state.below(items, &field.typed),
            Some(field) => state.types(items, &field.typed),
            None => {}
        }
        match &self.on_type {
            // Else all keys are the program's.
            Some((typed, _)) if self.look.keyboard => state.seek(items, typed),
            _ => state.seeks = false,
        }
        let since = state.asked.unwrap_or_else(crate::clock::now);
        state.asked = self.asks.then_some(since);
    }
}

fn is_menu_key(event: &Event) -> bool {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return false;
    };
    match key {
        Key::Named(Named::ContextMenu) => true,
        Key::Named(Named::F10) => modifiers.shift(),
        _ => false,
    }
}

/// Follows the finger that is down. A second one, or one that moves, does not rest.
fn hold(state: &mut State, event: &Event, cursor: mouse::Cursor, seen: Option<Rectangle>) -> bool {
    let Event::Touch(event) = event else {
        return false;
    };
    let before = state.hold;
    match event {
        touch::Event::FingerPressed { id, position } => {
            let at = seen.and_then(|seen| cursor.position_over(seen));
            state.hold = at.filter(|_| before.is_none()).map(|at| Hold {
                finger: *id,
                from: *position,
                at,
                since: None,
            });
            return state.hold.is_some();
        }
        touch::Event::FingerMoved { id, position } => {
            state.hold =
                before.filter(|hold| hold.finger != *id || hold.from.distance(*position) <= REACH);
        }
        touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. } => {
            state.hold = before.filter(|hold| hold.finger != *id);
        }
    }
    false
}

/// The control that has the focus.
fn focused(run: impl FnOnce(&mut dyn Operation)) -> Option<Rectangle> {
    let mut tree = access::tree();
    run(&mut black_box(&mut tree));
    let Outcome::Some(nodes) = tree.finish() else {
        return None;
    };
    let node = nodes.into_iter().find(|node| node.focused);
    node.map(|node| node.bounds)
}

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer> for Menu<'a, Message, Renderer>
where
    Message: Clone,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    pass_on!(children, size, layout, operate, mouse_interaction, draw);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        let mut state = State::default();
        // Without the keyboard nothing is marked for it.
        state.pointer = !self.look.keyboard;
        state.at_ticked = self.look.at_ticked;
        if let Some(items) = &self.items {
            self.turn(&mut state, items);
        }
        tree::State::new(state)
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        state.at_ticked = self.look.at_ticked;
        match &self.items {
            Some(items) => self.turn(state, items),
            None => state.close(),
        }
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
        let state = tree.state.downcast_mut::<State>();
        if state.closed.swallows(event) {
            shell.capture_event();
            return;
        }
        state.down.follow(event);
        let (child, content) = (&mut tree.children[0], self.content.as_widget_mut());
        let key = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
        let press = is_press(event);
        if key || press {
            state.pointer = press || !self.look.keyboard;
        }
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        let Some(on_open) = &self.on_open else {
            return;
        };
        let bounds = layout.bounds();
        // A button in the content takes the press for itself, and the finger rests all the same.
        if hold(state, event, cursor, bounds.intersection(viewport)) {
            shell.request_redraw();
        }
        if shell.is_event_captured() {
            if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
                // The menu of a thing inside of this one has just opened.
                state.hold = None;
            }
            return;
        }
        let right = mouse::Event::ButtonPressed(mouse::Button::Right);
        let place = if *event == Event::Mouse(right) {
            let at = cursor
                .position_over(bounds)
                .filter(|at| viewport.contains(*at));
            at.map(|at| Rectangle::new(at, Size::ZERO))
        } else if let Event::Window(window::Event::RedrawRequested(now)) = event
            && let Some(resting) = &mut state.hold
        {
            let end = *resting.since.get_or_insert(*now) + HOLD;
            if *now < end {
                shell.request_redraw_at(end);
                return;
            }
            let (id, position, at) = (resting.finger, resting.from, resting.at);
            state.hold = None;
            state.pointer = true;
            // What lies under the finger is not pressed when it goes up.
            let lost = Event::Touch(touch::Event::FingerLost { id, position });
            content.update(
                child, &lost, layout, cursor, renderer, clipboard, shell, viewport,
            );
            Some(Rectangle::new(at, Size::ZERO))
        } else if is_menu_key(event) {
            focused(|operation| content.operate(child, layout, renderer, operation))
        } else {
            None
        };
        if let Some(place) = place {
            state.anchor = Some(place - Vector::new(bounds.x, bounds.y));
            shell.publish(on_open.clone());
            shell.capture_event();
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds() + moved;
        let child = &mut tree.children[0];
        match &self.items {
            Some(items) if state.open => {
                // The menu of the field itself, for the right mouse button.
                let edit = (self.field.is_some() && menu_open(child))
                    .then(|| {
                        let content = self.content.as_widget_mut();
                        content.overlay(child, layout, renderer, viewport, moved)
                    })
                    .flatten();
                let open = Open {
                    face: match state.anchor {
                        Some(anchor) => anchor + Vector::new(bounds.x, bounds.y),
                        None => bounds,
                    },
                    items,
                    state,
                    on_close: Some(&self.on_close),
                    field: self.field.as_ref(),
                    shape: Shape {
                        stands: None,
                        in_place: false,
                        label: &self.label,
                        look: &self.look,
                        wide: false,
                        most: None,
                        typed: None,
                        again: false,
                        roles: (Role::Menu, Role::MenuItem),
                    },
                };
                let on_type = self.on_type.as_ref().map(|(_, on_type)| on_type);
                let open = match (self.pictures.as_ref(), on_type) {
                    (None, None) => overlay::Element::new(Box::new(open)),
                    (pictures, on_type) => overlay::Element::new(Box::new(Pictured {
                        open,
                        pictures,
                        on_type,
                    })),
                };
                over(Some(open), edit, bounds)
            }
            _ => {
                let content = self.content.as_widget_mut();
                content.overlay(child, layout, renderer, viewport, moved)
            }
        }
    }
}

impl<'a, Message, Renderer> From<Menu<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    fn from(menu: Menu<'a, Message, Renderer>) -> Self {
        Self::new(menu)
    }
}

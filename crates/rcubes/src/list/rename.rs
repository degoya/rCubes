//! Another name for a row, typed where the name stands.

use std::rc::Rc;
use std::time::Duration;

use iced_core::keyboard::{self, Key as Pressed, Modifiers, key::Named};
use iced_core::layout::{Limits, Node};
use iced_core::mouse::{self, Button};
use iced_core::time::Instant;
use iced_core::widget::operation::{Focusable, TextInput};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event as Input, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme, Widget,
    overlay, renderer, text, touch, window,
};

use super::hand::{Places, Slot, State};
use super::{Event, List};
use crate::Element;
use crate::focus::{Edge, Held, has_focus, key};
use crate::input;
use crate::look;

/// Two clicks that are no double click are this far apart at least, and the second one is alone for so
/// long.
const PAUSE: Duration = Duration::from_millis(500);
/// How far the pointer may go during such a click.
const FAR: f32 = 4.0;

/// What somebody does with the new name, see [`Rename`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Naming {
    /// The whole text after each change.
    Typed(String),
    /// Enter: the row is to have this name.
    Take,
    /// Escape: it keeps its name.
    Drop,
    /// Tab or a press elsewhere. The program decides whether that takes the name, as Windows does.
    Left,
    /// The row is no longer in sight or no longer there, and the field with it. The program still has
    /// what was typed, so it can take it, drop it or lead back to the row.
    Gone,
}

/// A field in place of the name of a row, for [`List::rename`]. It is there as long as the program gives
/// it to the list.
///
/// It gets the keyboard at once and has its text marked. Meanwhile the letters, the arrows, Home and End
/// are its own and not those of the list. Afterwards the keyboard is where it was, mostly in the list,
/// which has not moved.
pub struct Rename<'a, Key, Message> {
    key: Key,
    label: String,
    text: &'a str,
    say: Rc<dyn Fn(Naming) -> Message + 'a>,
    from: f32,
    width: Option<f32>,
    marks: Option<usize>,
    look: Option<look::Field>,
}

impl<Key: Clone, Message> Clone for Rename<'_, Key, Message> {
    fn clone(&self) -> Self {
        Self {
            key: self.key.clone(),
            label: self.label.clone(),
            say: Rc::clone(&self.say),
            look: self.look.clone(),
            ..*self
        }
    }
}

impl<'a, Key, Message> Rename<'a, Key, Message> {
    /// The row with this key gets another name. The label says what the field is for, to whoever cannot
    /// see it, and `text` is what stands in it now: first the name of the row, then what
    /// [`Naming::Typed`] says.
    pub fn new(
        key: Key,
        label: impl Into<String>,
        text: &'a str,
        say: impl Fn(Naming) -> Message + 'a,
    ) -> Self {
        Self {
            key,
            label: label.into(),
            text,
            say: Rc::new(say),
            from: 0.0,
            width: None,
            marks: None,
            look: None,
        }
    }

    /// So much of the row stands before the name and stays in sight, such as its icon. The arrow of a
    /// [tree](crate::tree) does so anyway.
    #[must_use]
    pub fn after(mut self, width: f32) -> Self {
        self.from = width;
        self
    }

    /// How wide the field is at most, else all the rest of the row.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Inside of a column that begins there and is so wide.
    pub(crate) fn inside(mut self, left: f32, width: f32) -> Self {
        let rest = (width - self.from).max(0.0);
        self.width = Some(self.width.map_or(rest, |width| width.min(rest)));
        self.from += left;
        self
    }

    /// Only the first letters are marked when it opens, so many. [`stem`] counts those before the ending
    /// of a file.
    #[must_use]
    pub fn marks(mut self, letters: usize) -> Self {
        self.marks = Some(letters);
        self
    }

    /// The field looks as the program says. Its label is never to be seen.
    #[must_use]
    pub fn look(mut self, look: look::Field) -> Self {
        self.look = Some(look);
        self
    }
}

/// How many letters of the name of a file stand before its ending, for [`Rename::marks`]: 4 of
/// `plan.pdf`. All of them where there is no ending, as in `.profile`.
pub fn stem(name: &str) -> usize {
    let end = name.rfind('.').filter(|at| *at > 0).unwrap_or(name.len());
    // As the field counts them, which takes signs that belong together for one.
    iced_widget::text_input::Value::new(&name[..end]).len()
}

type Wrap<'a, Message, R> =
    Rc<dyn Fn(Element<'a, Message, R>, f32) -> Element<'a, Message, R> + 'a>;

/// What a list has of it.
pub(super) struct Renamed<'a, Key, Message, R> {
    pub key: Key,
    gone: Rc<dyn Fn(Naming) -> Message + 'a>,
    /// Puts the field over a row whose content begins there.
    pub wrap: Wrap<'a, Message, R>,
}

impl<'a, Key, Message, R> Renamed<'a, Key, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn new(rename: Rename<'a, Key, Message>) -> Self {
        let Rename {
            key,
            label,
            text,
            say,
            from,
            width,
            marks,
            look,
        } = rename;
        let gone = Rc::clone(&say);
        let wrap = move |row, before| {
            let typed = Rc::clone(&say);
            let look = match look.clone() {
                Some(look) => look.place(look::Place::Hidden),
                None => look::Field::inside(None),
            };
            let field = input::field(label.clone(), text)
                .on_input(move |text| typed(Naming::Typed(text)))
                .look(look);
            Element::new(Names {
                parts: [row, field.into()],
                say: Rc::clone(&say),
                from: before + from,
                width,
                marks,
            })
        };
        Self {
            key,
            gone,
            wrap: Rc::new(wrap),
        }
    }
}

/// What a list remembers of it and of slow clicks.
pub(super) struct Remembered<Key> {
    /// The row whose name is being typed.
    pub key: Option<Key>,
    /// The program knows that it is not in sight.
    told: bool,
    /// The last press on a row.
    last: Option<(Key, Instant)>,
    /// A click that may be the second slow one: where it went down, and when nothing came after it.
    waits: Option<(Key, Point, Option<Instant>)>,
}

impl<Key> Default for Remembered<Key> {
    fn default() -> Self {
        Self {
            key: None,
            told: false,
            last: None,
            waits: None,
        }
    }
}

impl<'a, Key, Message, R> List<'a, Key, Message, R> {
    /// A field where the name of one row stands, to give it another one, as long as the program wants
    /// it. When the row is out of sight, the list goes there first.
    #[must_use]
    pub fn rename(mut self, rename: Option<Rename<'a, Key, Message>>) -> Self
    where
        Message: Clone + 'a,
        R: text::Renderer<Font = Font> + 'a,
    {
        self.renamed = rename.map(Renamed::new);
        self
    }

    /// Two slow clicks on a row send [`Event::Rename`], as in Windows: the first one chooses it, the
    /// second one comes later than a double click, and nothing follows it for half a second.
    #[must_use]
    pub fn slow_clicks(mut self) -> Self {
        self.slow_clicks = true;
        self
    }
}

impl<'a, Key, Message, R> List<'a, Key, Message, R>
where
    Key: Ord + Clone + 'static,
    R: iced_core::Renderer,
{
    /// The content of a row, with the field over it if it is that one.
    pub(super) fn with_field(
        &self,
        row: usize,
        key: &Key,
        content: Element<'a, Message, R>,
    ) -> Element<'a, Message, R> {
        let Some(renamed) = self.renamed.as_ref().filter(|one| one.key == *key) else {
            return content;
        };
        // Behind the arrow of a tree.
        let before = self
            .tree
            .as_ref()
            .map_or(0.0, |(shape, level)| shape.places(level(row).depth).1);
        (renamed.wrap)(content, before)
    }

    /// The row whose name somebody begins to type, which has to be in sight.
    pub(super) fn begun(&self, state: &mut State<Key>) -> Option<Key> {
        let now = self.renamed.as_ref().map(|one| &one.key);
        if state.renames.key.as_ref() == now {
            return None;
        }
        (state.renames.key, state.renames.told) = (now.cloned(), false);
        now.cloned()
    }

    /// Says once that the field is out of sight.
    pub(super) fn tell_gone(&self, state: &mut State<Key>, shell: &mut Shell<'_, Message>) {
        let Some(renamed) = &self.renamed else {
            return;
        };
        let is = |slot: &Slot<Key>| matches!(slot, Slot::Row(_, key) if *key == renamed.key);
        let is_gone = !state.slots.iter().any(is);
        if is_gone && !state.renames.told {
            shell.publish((renamed.gone)(Naming::Gone));
        }
        state.renames.told = is_gone;
    }

    /// Finds the second of two slow clicks, before the list does anything with an event.
    pub(super) fn click_slowly(
        &self,
        state: &mut State<Key>,
        event: &Input,
        cursor: mouse::Cursor,
        places: &Places,
        shell: &mut Shell<'_, Message>,
    ) {
        if !self.slow_clicks {
            return;
        }
        match event {
            Input::Mouse(mouse::Event::ButtonPressed(button)) => {
                state.renames.waits = None;
                let last = state.renames.last.take();
                let at = cursor.position_over(places.rows);
                let at = at.filter(|_| *button == Button::Left);
                let row = at.filter(|at| self.sign_at(places, *at).is_none());
                let row = row.and_then(|at| self.row_at(places, at));
                let Some((key, at)) = row.and_then(|row| self.keys.get(row)).zip(at) else {
                    return;
                };
                let now = crate::clock::now();
                let is_slow = last.is_none_or(|(other, then)| other != key || now - then >= PAUSE);
                let had_keys = state.focused && state.modifiers == Modifiers::empty();
                if is_slow && had_keys && self.is_alone(&key) && self.renamed.is_none() {
                    state.renames.waits = Some((key.clone(), at, None));
                }
                state.renames.last = Some((key, now));
            }
            Input::Mouse(mouse::Event::CursorMoved { position }) => {
                // Once the button is up again the pointer may go away.
                let far = |(_, at, until): &mut (_, Point, Option<_>)| {
                    until.is_some() || at.distance(*position) <= FAR
                };
                state.renames.waits = state.renames.waits.take_if(far);
            }
            Input::Mouse(mouse::Event::ButtonReleased(Button::Left)) => {
                // A control in the row that took the press has the keyboard now.
                let is_ours = state.focused;
                if let Some((_, _, until)) = state.renames.waits.as_mut().filter(|_| is_ours) {
                    *until = Some(crate::clock::now() + PAUSE);
                    shell.request_redraw();
                } else {
                    state.renames.waits = None;
                }
            }
            Input::Window(window::Event::RedrawRequested(_)) => {
                let Some((key, _, Some(until))) = &state.renames.waits else {
                    return;
                };
                if crate::clock::now() < *until {
                    shell.request_redraw_at(*until);
                    return;
                }
                let key = key.clone();
                state.renames.waits = None;
                if self.is_alone(&key) && state.focused {
                    self.tell(Event::Rename(key), shell);
                }
            }
            Input::Keyboard(keyboard::Event::KeyPressed { .. })
            | Input::Mouse(mouse::Event::WheelScrolled { .. })
            | Input::Touch(_)
            | Input::Window(window::Event::Unfocused) => state.renames.waits = None,
            _ => {}
        }
    }

    /// Whether this is the only row that is chosen, and the cursor is there.
    fn is_alone(&self, key: &Key) -> bool {
        let chosen = self.chosen;
        chosen.len() == 1 && chosen.contains(key) && chosen.cursor() == Some(key)
    }
}

/// A row with the field over a part of it.
struct Names<'a, Message, R> {
    parts: [Element<'a, Message, R>; 2],
    say: Rc<dyn Fn(Naming) -> Message + 'a>,
    from: f32,
    width: Option<f32>,
    marks: Option<usize>,
}

/// What it remembers.
struct Typing {
    /// Its text is not marked yet.
    fresh: bool,
    /// The program knows that somebody left it, and whether it has built a view since.
    left: Option<bool>,
}

/// Gives the keyboard to the field.
struct Give;

impl Operation for Give {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        state.focus();
    }
}

/// Marks the first letters in the field, or all.
struct Mark(Option<usize>);

impl Operation for Mark {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn text_input(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn TextInput) {
        match self.0 {
            Some(letters) => state.select_range(0, letters),
            None => state.select_all(),
        }
    }
}

/// Whether a key that the field of iced leaves alone still is no key for anything else.
fn is_own(key: &Pressed, modifiers: Modifiers) -> bool {
    match key {
        Pressed::Named(
            Named::ArrowUp
            | Named::ArrowDown
            | Named::ArrowLeft
            | Named::ArrowRight
            | Named::Home
            | Named::End
            | Named::PageUp
            | Named::PageDown
            | Named::Space
            | Named::Insert
            | Named::Delete
            | Named::Backspace,
        ) => true,
        Pressed::Character(_) => !modifiers.command() && !modifiers.alt(),
        _ => false,
    }
}

impl<Message, R> Widget<Message, Theme, R> for Names<'_, Message, R>
where
    R: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Typing>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Typing {
            fresh: true,
            left: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.parts);
        let typing = tree.state.downcast_mut::<Typing>();
        typing.left = typing.left.map(|_| true);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let room = limits.max();
        let rest = (room.width - self.from).max(0.0);
        let width = self.width.map_or(rest, |width| width.min(rest));
        let sizes = [(0.0, room.width), (self.from, width)];
        let parts = self.parts.iter_mut().zip(&mut tree.children).zip(sizes);
        let nodes = parts.map(|((part, tree), (x, width))| {
            let limits = Limits::new(Size::ZERO, Size::new(width, room.height));
            let node = part.as_widget_mut().layout(tree, renderer, &limits);
            let y = ((room.height - node.size().height) / 2.0).max(0.0);
            node.move_to(Point::new(x, y))
        });
        Node::with_children(room, nodes.collect())
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        let [row, field] = &mut self.parts;
        let mut children = layout.children();
        let (Some(below), Some(above)) = (children.next(), children.next()) else {
            return;
        };
        let row = row.as_widget_mut();
        row.operate(&mut tree.children[0], below, renderer, operation);
        // Like a dialog: the keyboard goes there at once, and back afterwards.
        let mut begin = Edge::Begin {
            key: key("rcubes.rename"),
            unasked: None,
        };
        operation.custom(None, bounds, &mut begin);
        let field = field.as_widget_mut();
        field.operate(&mut tree.children[1], above, renderer, operation);
        // Escape is for the field, also in a dialog.
        operation.custom(None, bounds, &mut Held);
        operation.custom(None, bounds, &mut Edge::End);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Input,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let [row, field] = &mut self.parts;
        let [below, above] = &mut tree.children[..] else {
            return;
        };
        let mut children = layout.children();
        let (Some(under), Some(over)) = (children.next(), children.next()) else {
            return;
        };
        let typing = tree.state.downcast_mut::<Typing>();
        let mut has = has_focus(field, above, over, renderer);
        if !has && typing.left == Some(true) {
            // Somebody left it, and the program keeps it: the name cannot be taken.
            let widget = field.as_widget_mut();
            widget.operate(above, over, renderer, &mut Give);
            has = true;
        }
        if has {
            typing.left = None;
        }
        if has && std::mem::take(&mut typing.fresh) {
            let widget = field.as_widget_mut();
            widget.operate(above, over, renderer, &mut Mark(self.marks));
            shell.request_redraw();
        }
        let pressed = match event {
            Input::Keyboard(keyboard::Event::KeyPressed {
                key,
                modifiers,
                repeat,
                ..
            }) if has => Some((key, *modifiers, *repeat)),
            _ => None,
        };
        let ends = pressed.and_then(|(key, _, repeat)| match key {
            Pressed::Named(Named::Enter) => Some((Naming::Take, repeat)),
            Pressed::Named(Named::Escape) => Some((Naming::Drop, repeat)),
            Pressed::Named(Named::Tab) => Some((Naming::Left, repeat)),
            _ => None,
        });
        if let Some((naming, repeat)) = ends {
            if !repeat {
                shell.publish((self.say)(naming));
            }
            shell.capture_event();
            return;
        }
        field.as_widget_mut().update(
            above, event, over, cursor, renderer, clipboard, shell, viewport,
        );
        let is_press = matches!(
            event,
            Input::Mouse(mouse::Event::ButtonPressed(_))
                | Input::Touch(touch::Event::FingerPressed { .. })
        );
        if has && is_press && !has_focus(field, above, over, renderer) {
            typing.left = Some(false);
            shell.publish((self.say)(Naming::Left));
        }
        if let Some((key, modifiers, _)) = pressed
            && is_own(key, modifiers)
        {
            shell.capture_event();
        }
        if !shell.is_event_captured() && !cursor.is_over(over.bounds()) {
            row.as_widget_mut().update(
                below, event, under, cursor, renderer, clipboard, shell, viewport,
            );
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
        let parts = self.parts.iter().zip(&tree.children).zip(layout.children());
        let on = parts
            .rev()
            .find(|(_, place)| cursor.is_over(place.bounds()));
        on.map_or_else(mouse::Interaction::default, |((part, tree), place)| {
            let part = part.as_widget();
            part.mouse_interaction(tree, place, cursor, viewport, renderer)
        })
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
        let mut parts = self.parts.iter().zip(&tree.children).zip(layout.children());
        if let Some(((part, tree), place)) = parts.next() {
            let part = part.as_widget();
            part.draw(tree, renderer, theme, style, place, cursor, viewport);
        }
        if let Some(((part, tree), place)) = parts.next()
            && let Some(seen) = place.bounds().intersection(viewport)
        {
            // Its ground has to lie above the words of the row.
            renderer.with_layer(seen, |renderer| {
                let part = part.as_widget();
                part.draw(tree, renderer, theme, style, place, cursor, viewport);
            });
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        translation: iced_core::Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let place = layout.children().next()?;
        let row = self.parts[0].as_widget_mut();
        row.overlay(
            &mut tree.children[0],
            place,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
mod tests;

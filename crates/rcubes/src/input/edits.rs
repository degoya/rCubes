//! Undo and the menu of a field for one line.
//!
//! The field of iced has neither. It has a way in for a whole text, though, the one of the keyboard for
//! Chinese and others: so what is put there goes through the field itself, which knows it at once and sends
//! it with the message of the program, as after any key.

use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;

use iced_core::text::Renderer;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Point, Rectangle, Shell, Theme, Vector, Widget, clipboard,
    input_method, keyboard, mouse, overlay,
};
use iced_widget::text_input::{Value, cursor};

use super::edit_menu::{Can, Deed, EditMenu, Opened, Told, asks, may_paste};
use super::past::{Kind, Past, turns};
use crate::Element;
use crate::float::typing::Written;
use crate::float::{Here, Wants};

/// The caret, or where somebody began to mark and where that ends, in characters as a person counts them.
pub(crate) type Caret = (usize, usize);

/// Two clicks that are so far apart are no double click.
const APART: f32 = 20.0;

/// Where the caret of a field of iced is in this text.
pub(crate) fn caret<R: Renderer>(field: &Tree, text: &str) -> Caret {
    let state = field.state.downcast_ref::<Written<R>>();
    match state.cursor().state(&Value::new(text)) {
        cursor::State::Index(at) => (at, at),
        cursor::State::Selection { start, end } => (start, end),
    }
}

/// Where a field is and what it is given with an event.
pub(crate) struct Around<'r, R> {
    pub layout: Layout<'r>,
    pub cursor: mouse::Cursor,
    pub renderer: &'r R,
    pub viewport: &'r Rectangle,
}

// Without a bound on the renderer, which a derived one would have.
impl<R> Clone for Around<'_, R> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<R> Copy for Around<'_, R> {}

/// A field of iced with its steps. The text is the one that it was made with.
pub(crate) struct Hands<'c, Message, R> {
    pub field: &'c mut dyn Widget<Message, Theme, R>,
    pub tree: &'c mut Tree,
    pub past: &'c mut Past<Caret>,
    pub text: &'c str,
    /// For a key: where the blanks of the text are shall not be told. For the menu: nothing of it gets out.
    pub secret: bool,
    /// It can take steps back.
    pub steps: bool,
    /// Another text stands there as soon as it has the keyboard, and all of it is marked then.
    pub whole: bool,
    /// What the program wants to hear instead when something is pasted, with the whole text.
    pub on_paste: Option<&'c dyn Fn(String) -> Message>,
}

impl<Message, R: Renderer> Hands<'_, Message, R> {
    fn state(&mut self) -> &mut Written<R> {
        self.tree.state.downcast_mut()
    }

    fn is_focused(&self) -> bool {
        self.tree.state.downcast_ref::<Written<R>>().is_focused()
    }

    fn caret(&self) -> Caret {
        caret::<R>(self.tree, self.text)
    }

    fn tell(
        &mut self,
        event: &Event,
        around: Around<'_, R>,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let Around {
            layout,
            cursor,
            renderer,
            viewport,
        } = around;
        self.field.update(
            self.tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }

    /// An event for the field, with the keys for undo.
    pub fn update(
        &mut self,
        event: &Event,
        around: Around<'_, R>,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        if !self.steps {
            *self.past = Past::default();
        }
        self.turn(around, clipboard, shell);
        if !self.is_focused() {
            self.tell(event, around, clipboard, shell);
            return;
        }
        if self.steps
            && !shell.is_event_captured()
            && let Some(back) = turns(event)
        {
            // Also when there is nothing to take back: else the last press of many would undo something
            // else in the program.
            shell.capture_event();
            self.past.next.push_back(back);
            self.turn(around, clipboard, shell);
            return;
        }
        match Kind::of(event, false, self.secret) {
            Some(kind) => self.write(event, kind, around, clipboard, shell),
            None => self.tell(event, around, clipboard, shell),
        }
    }

    /// Something that changes the text.
    fn write(
        &mut self,
        event: &Event,
        kind: Kind,
        around: Around<'_, R>,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let before = self.caret();
        self.write_from(event, (kind, before), around, clipboard, shell);
    }

    /// The same as a step that began with this caret.
    fn write_from(
        &mut self,
        event: &Event,
        (kind, before): (Kind, Caret),
        around: Around<'_, R>,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let mut said = Vec::new();
        let mut inner = Shell::new(&mut said);
        if shell.is_event_captured() {
            inner.capture_event();
        }
        self.tell(event, around, clipboard, &mut inner);
        if !inner.is_empty() && self.steps {
            let (text, alone) = (self.text, before.0 != before.1);
            self.past.writes(|| text.to_owned(), kind, alone, before);
        }
        shell.merge(inner, |message| message);
    }

    /// Puts a text in place of what is marked.
    fn put(
        &mut self,
        text: String,
        around: Around<'_, R>,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let kind = if text.is_empty() {
            Kind::Cut
        } else {
            Kind::Put
        };
        let event = Event::InputMethod(input_method::Event::Commit(text));
        self.write(&event, kind, around, clipboard, shell);
    }

    /// Puts `words` in the place of `typed`, when that stands right before the caret.
    fn mention(
        &mut self,
        typed: &str,
        words: String,
        around: Around<'_, R>,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let (at, to) = self.caret();
        let head = Value::new(self.text).until(at).to_string();
        let back = Value::new(typed).len();
        if at != to || back > at || !head.ends_with(typed) || !self.is_focused() {
            return;
        }
        self.state().select_range(at - back, at);
        let event = Event::InputMethod(input_method::Event::Commit(words));
        self.write_from(&event, (Kind::Put, (at, at)), around, clipboard, shell);
        shell.request_redraw();
    }

    /// Takes the next step back that somebody asked for, once the program has answered.
    fn turn(
        &mut self,
        around: Around<'_, R>,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        if self.past.waits() {
            return;
        }
        while let Some(back) = self.past.next.pop_front() {
            if !self.is_focused() {
                self.past.next.clear();
                return;
            }
            let Some((text, (from, to))) = self.past.turn(back, self.text) else {
                continue;
            };
            self.state().select_all();
            let event = Event::InputMethod(input_method::Event::Commit(text));
            self.tell(&event, around, clipboard, shell);
            self.state().select_range(from, to);
            shell.request_redraw();
            return;
        }
    }

    /// What was chosen in the menu.
    pub fn act(
        &mut self,
        deed: Deed,
        around: Around<'_, R>,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let (from, to) = self.caret();
        let marked = (from != to).then(|| {
            let (from, to) = (from.min(to), from.max(to));
            Value::new(self.text).select(from, to).to_string()
        });
        match (deed, marked) {
            (Deed::Turn(back), _) => {
                self.past.next.push_back(back);
                self.turn(around, clipboard, shell);
            }
            (Deed::Cut | Deed::Copy, Some(marked)) if !self.secret => {
                clipboard.write(clipboard::Kind::Standard, marked);
                if deed == Deed::Cut {
                    self.put(String::new(), around, clipboard, shell);
                }
            }
            (Deed::Delete, Some(_)) => self.put(String::new(), around, clipboard, shell),
            (Deed::Paste, _) => {
                let text = clipboard.read(clipboard::Kind::Standard);
                let text = text.unwrap_or_default();
                // As iced does it with the key.
                let text: String = text.chars().filter(|one| !one.is_control()).collect();
                if text.is_empty() {
                    return;
                }
                let Some(on_paste) = self.on_paste else {
                    self.put(text, around, clipboard, shell);
                    shell.request_redraw();
                    return;
                };
                let (from, to, now) = (from.min(to), from.max(to), Value::new(self.text));
                let (head, tail) = (now.until(from), now.select(to, now.len()));
                let whole = format!("{head}{text}{tail}");
                let mut said = Vec::new();
                let mut inner = Shell::new(&mut said);
                self.put(text, around, clipboard, &mut inner);
                shell.merge(inner, |_| on_paste(whole.clone()));
            }
            (Deed::All, _) => self.state().select_all(),
            _ => {}
        }
        shell.request_redraw();
    }

    /// Gives the keyboard to the field for a right click. The caret goes there, but what is marked under the
    /// pointer stays marked.
    fn take(&mut self, at: Point, around: Around<'_, R>, clipboard: &mut dyn Clipboard) {
        let before = self.is_focused().then(|| self.caret());
        let bounds = around.layout.bounds();
        let beside = if at.x + APART < bounds.x + bounds.width {
            at.x + APART
        } else {
            at.x - APART
        };
        let left = mouse::Button::Left;
        // The first one only so that the second one is never a double click with one before.
        for (x, event) in [
            (beside, mouse::Event::ButtonPressed(left)),
            (at.x, mouse::Event::ButtonPressed(left)),
            (at.x, mouse::Event::ButtonReleased(left)),
        ] {
            let around = Around {
                cursor: mouse::Cursor::Available(Point::new(x, at.y)),
                ..around
            };
            let mut nothing = Vec::new();
            let shell = &mut Shell::new(&mut nothing);
            self.tell(&Event::Mouse(event), around, clipboard, shell);
        }
        let (now, _) = self.caret();
        if let Some((from, to)) = before
            && from != to
            && (from.min(to)..=from.max(to)).contains(&now)
        {
            self.state().select_range(from, to);
        }
    }

    fn can(&self, clipboard: &dyn Clipboard) -> Can {
        let (from, to) = self.caret();
        let is_known = !self.past.waits();
        Can {
            steps: self.steps,
            undo: is_known && self.past.can(true),
            redo: is_known && self.past.can(false),
            marked: from != to,
            secret: self.secret,
            paste: may_paste(clipboard),
            all: !self.text.is_empty(),
        }
    }

    /// Whether the event opens the menu.
    fn opens(
        &mut self,
        event: &Event,
        (menu, opened): (&EditMenu, &mut Opened),
        around: Around<'_, R>,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if shell.is_event_captured() {
            return false;
        }
        let bounds = around.layout.bounds();
        let corner = Vector::new(bounds.x, bounds.y);
        let right = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
        let place = if *event == right {
            let at = around.cursor.position_over(bounds);
            let Some(at) = at.filter(|at| around.viewport.contains(*at)) else {
                return false;
            };
            if self.whole && !self.is_focused() {
                self.state().focus();
                self.state().select_all();
            } else {
                self.take(at, around, clipboard);
            }
            Rectangle::new(at, iced_core::Size::ZERO)
        } else if asks(event) && self.is_focused() {
            bounds
        } else {
            return false;
        };
        let can = self.can(clipboard);
        opened.open(menu, &can, place - corner, *event == right, shell);
        true
    }
}

/// Whether a key copies or cuts.
fn copies(event: &Event) -> bool {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        physical_key,
        modifiers,
        ..
    }) = event
    else {
        return false;
    };
    modifiers.command() && matches!(key.to_latin(*physical_key), Some('c' | 'x'))
}

/// Undo and the menu for a block that keeps the field of iced and what is typed itself. It has both from its
/// window.
#[derive(Default)]
pub(crate) struct Served {
    past: Past<Caret>,
    opened: Opened,
    pub told: Told,
    /// What was chosen in the menu, for the next event. The block hears of it as of a key then.
    pub deed: Option<Deed>,
}

/// The field of such a block.
pub(crate) struct Line<'c, Message, R> {
    pub field: &'c mut dyn Widget<Message, Theme, R>,
    pub tree: &'c mut Tree,
    /// What stands in it.
    pub text: &'c str,
    pub enabled: bool,
    /// As in [`Hands`].
    pub whole: bool,
}

impl Served {
    /// Whether it has a menu, now that the block is enabled or not.
    pub fn has_menu(&self, enabled: bool) -> bool {
        enabled && self.told.menu.is_some()
    }

    /// The view was built anew.
    pub fn settles(&mut self, enabled: bool) {
        if self.opened.list.open && !self.has_menu(enabled) {
            self.opened.list.close();
        }
    }

    /// Nothing that was written is there any more.
    #[cfg(feature = "knob")]
    pub fn forgets(&mut self) {
        self.past = Past::default();
    }

    /// Whether it is the key that closed the menu, still held.
    pub fn swallows(&mut self, event: &Event) -> bool {
        self.opened.list.closed.swallows(event)
    }

    /// What stands in the field after an event.
    pub fn sees<R: Renderer>(&mut self, field: &Tree, text: &str) {
        self.past.sees(text, caret::<R>(field, text));
    }

    /// An event for the field. With `taken` somebody had it before.
    pub fn update<Message, R: Renderer>(
        &mut self,
        line: Line<'_, Message, R>,
        (event, taken): (&Event, bool),
        around: Around<'_, R>,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        if !self.past.is_idle() {
            // The block may have put another text there.
            self.sees::<R>(line.tree, line.text);
        }
        let mut hands = Hands {
            field: line.field,
            tree: line.tree,
            past: &mut self.past,
            text: line.text,
            secret: false,
            steps: line.enabled && self.told.undo != Some(false),
            whole: line.whole,
            on_paste: None,
        };
        if let Some(deed) = self.deed.take().filter(|_| line.enabled) {
            hands.act(deed, around, clipboard, shell);
        }
        let menu = self.told.menu.as_ref().filter(|_| line.enabled && !taken);
        let opens = menu.is_some_and(|menu| {
            hands.opens(event, (menu, &mut self.opened), around, clipboard, shell)
        });
        if !opens {
            hands.update(event, around, clipboard, shell);
        }
    }

    /// The open menu above the field with this corner.
    pub fn above<'b, Message: 'b, R: Renderer<Font = Font> + 'b>(
        &'b mut self,
        corner: Point,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let Self {
            opened, told, deed, ..
        } = self;
        let run = move |chosen, _: &R, _: &mut dyn Clipboard, shell: &mut Shell<'_, Message>| {
            *deed = Some(chosen);
            shell.request_redraw();
        };
        opened.above(told.menu.as_ref(), corner, Box::new(run))
    }
}

/// Whether the menu of a field is open somewhere in here.
pub(crate) fn menu_open(tree: &Tree) -> bool {
    let is_field = tree.tag == tree::Tag::of::<State>();
    is_field && tree.state.downcast_ref::<State>().opened.list.open
        || tree.children.iter().any(menu_open)
}

/// The pointer on the frame before, above or below a field, as if it were on the field beside it.
fn into(
    cursor: mouse::Cursor,
    field: Rectangle,
    (before, height): (f32, f32),
    viewport: &Rectangle,
) -> mouse::Cursor {
    let frame = Rectangle {
        x: field.x - before,
        y: field.center_y() - height / 2.0,
        width: before + field.width,
        height,
    };
    let at = cursor.position_over(frame);
    let Some(at) = at.filter(|at| viewport.contains(*at) && !field.contains(*at)) else {
        return cursor;
    };
    mouse::Cursor::Available(Point::new(at.x.max(field.x), field.center_y()))
}

/// Goes round the field of iced.
pub(crate) struct Edits<'a, Message, R> {
    /// The field, or a [`Veil`](super::veil::Veil), which has the same state.
    pub field: Element<'a, Message, R>,
    pub text: Cow<'a, str>,
    pub who: u64,
    pub enabled: bool,
    pub secret: bool,
    /// Whether somebody lets a secret text be seen just now. Then it can be copied, too.
    pub shown: Rc<Cell<bool>>,
    /// How much of the frame that somebody else draws round it stands before it, and how high that is. The
    /// right mouse button opens the menu there, too.
    pub frame: Option<(f32, f32)>,
    /// What the program says about this field. Else the window says it.
    pub own: Told,
    /// What it sends when something is pasted, in place of what it sends else.
    pub on_paste: Option<Rc<dyn Fn(String) -> Message + 'a>>,
}

#[derive(Default)]
struct State {
    /// Which field it is: another one at this place has other steps.
    who: u64,
    past: Past<Caret>,
    opened: Opened,
    told: Told,
    /// A name that takes the place of what was typed, with the next event.
    put: Option<(String, String)>,
}

impl<Message, R> Edits<'_, Message, R> {
    fn has_steps(&self, told: &Told) -> bool {
        self.enabled && self.own.undo.or(told.undo).unwrap_or(true)
    }

    fn menu<'m>(&'m self, told: &'m Told) -> Option<&'m EditMenu> {
        let menu = self.own.menu.as_ref().or(told.menu.as_ref());
        menu.filter(|_| self.enabled)
    }
}

impl<Message, R> Widget<Message, Theme, R> for Edits<'_, Message, R>
where
    Message: Clone,
    R: Renderer<Font = Font>,
{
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
        vec![Tree::new(&self.field)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.field));
        let state = tree.state.downcast_mut::<State>();
        if state.who != self.who {
            *state = State {
                who: self.who,
                told: std::mem::take(&mut state.told),
                ..State::default()
            };
        }
        if !state.past.is_idle() {
            let caret = caret::<R>(&tree.children[0], &self.text);
            state.past.sees(&self.text, caret);
        }
        if state.opened.list.open && self.menu(&state.told).is_none() {
            state.opened.list.close();
        }
    }

    fn size(&self) -> iced_core::Size<iced_core::Length> {
        self.field.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &R,
        limits: &iced_core::layout::Limits,
    ) -> iced_core::layout::Node {
        let field = self.field.as_widget_mut();
        field.layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State>();
        operation.custom(None, layout.bounds(), &mut state.told);
        match Wants::of(operation, layout.bounds()) {
            Wants::Here(_) => {
                let field = &tree.children[0];
                let mut here = Here::default();
                let (at, to) = caret::<R>(field, &self.text);
                let focused = field.state.downcast_ref::<Written<R>>().is_focused();
                // What nobody may see is no help for names.
                if self.enabled && focused && at == to && !self.secret {
                    let before = Value::new(&self.text).until(at).to_string();
                    here.stands(0, &self.text, (0, before.len()));
                    let bounds = layout.bounds();
                    here.place = self.frame.map_or(bounds, |(before, height)| Rectangle {
                        x: bounds.x - before,
                        y: bounds.center_y() - height / 2.0,
                        width: before + bounds.width,
                        height,
                    });
                }
                operation.custom(None, layout.bounds(), &mut here);
            }
            Wants::Put { typed, words } => state.put = Some((typed, words)),
            Wants::Nothing => {}
        }
        let field = self.field.as_widget_mut();
        field.operate(&mut tree.children[0], layout, renderer, operation);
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
        let State {
            past,
            opened,
            told,
            put,
            ..
        } = tree.state.downcast_mut::<State>();
        if opened.list.closed.swallows(event) {
            shell.capture_event();
            return;
        }
        let steps = self.has_steps(told);
        let menu = self.menu(told).cloned();
        let is_hidden = self.secret && !self.shown.get();
        let right = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
        let cursor = match self.frame.filter(|_| *event == right) {
            Some(frame) => into(cursor, layout.bounds(), frame, viewport),
            None => cursor,
        };
        let mut hands = Hands {
            field: self.field.as_widget_mut(),
            tree: &mut tree.children[0],
            past,
            text: &self.text,
            secret: is_hidden,
            steps,
            whole: false,
            on_paste: self.on_paste.as_deref(),
        };
        let around = Around {
            layout,
            cursor,
            renderer,
            viewport,
        };
        if let Some((typed, words)) = put.take() {
            hands.mention(&typed, words, around, clipboard, shell);
        }
        let opens =
            menu.is_some_and(|menu| hands.opens(event, (&menu, opened), around, clipboard, shell));
        if !opens && !(is_hidden && copies(event)) {
            hands.secret = self.secret;
            hands.update(event, around, clipboard, shell);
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
        let field = self.field.as_widget();
        field.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        style: &iced_core::renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let field = self.field.as_widget();
        let child = &tree.children[0];
        field.draw(child, renderer, theme, style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _: &R,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let State {
            past, opened, told, ..
        } = tree.state.downcast_mut::<State>();
        if !opened.list.open {
            return None;
        }
        let steps = self.has_steps(told);
        let Self {
            field,
            text,
            secret,
            shown,
            own,
            on_paste,
            ..
        } = self;
        let (child, viewport) = (&mut tree.children[0], *viewport);
        let run = move |deed,
                        renderer: &R,
                        clipboard: &mut dyn Clipboard,
                        shell: &mut Shell<'_, Message>| {
            let mut hands = Hands {
                field: field.as_widget_mut(),
                tree: &mut *child,
                past: &mut *past,
                text,
                // The menu may be open for longer than the text is seen.
                secret: *secret && !shown.get(),
                steps,
                whole: false,
                on_paste: on_paste.as_deref(),
            };
            let around = Around {
                layout,
                cursor: mouse::Cursor::Unavailable,
                renderer,
                viewport: &viewport,
            };
            hands.act(deed, around, clipboard, shell);
        };
        let menu = own.menu.as_ref().or(told.menu.as_ref());
        let corner = layout.position() + moved;
        opened.above(menu, corner, Box::new(run))
    }
}

impl<'a, Message, R> From<Edits<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(edits: Edits<'a, Message, R>) -> Self {
        Self::new(edits)
    }
}

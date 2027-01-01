//! The menu of a text field for the right mouse button.

use std::any::Any;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::text::Renderer;
use iced_core::widget::{Id, Operation};
use iced_core::{
    Clipboard, Event, Font, Layout, Overlay, Point, Rectangle, Shell, Size, Theme, Vector,
    clipboard, layout, mouse, overlay, renderer,
};

use super::heard;
use crate::access::Role;
use crate::float::{Entry, Item, Listed, Open, Shape};
use crate::look;
use crate::shortcut::Chord;
use crate::theme::Density;

/// The words of an [`EditMenu`], in the language of the program. A letter may be marked, `"&Copy"`.
#[derive(Debug, Clone)]
pub struct EditWords {
    /// The name of the menu for whoever cannot see it, such as "Edit".
    pub name: String,
    /// Takes the last step back.
    pub undo: String,
    /// Does it again.
    pub redo: String,
    /// Takes out what is marked, to paste it elsewhere.
    pub cut: String,
    /// Leaves it there.
    pub copy: String,
    /// Puts there what was cut or copied last.
    pub paste: String,
    /// Takes out what is marked.
    pub delete: String,
    /// Marks everything.
    pub select_all: String,
}

type Say = Rc<dyn Fn(&Chord) -> String>;

/// The menu that a text field opens with the right mouse button, the menu key and Shift+F10: undo, redo, cut,
/// copy, paste, delete and select everything. What is not possible just now is disabled.
///
/// One value serves all fields: [`focus::Window::field_menu`](crate::focus::Window::field_menu) gives it to
/// those of a window, [`Field::menu`](super::Field::menu) and [`TextArea::menu`](super::TextArea::menu) to a
/// single one. Without it there is no menu.
#[derive(Clone)]
pub struct EditMenu {
    words: Rc<EditWords>,
    keys: Option<Say>,
    look: Rc<look::Menu>,
}

impl EditMenu {
    /// With these words.
    pub fn new(words: EditWords) -> Self {
        Self {
            words: Rc::new(words),
            keys: None,
            look: Rc::new(look::Menu::usual(Density::default())),
        }
    }

    /// Shows the keys that do the same behind the words. [`Chord::shown`] says them in the words of a
    /// language.
    #[must_use]
    pub fn keys(mut self, say: impl Fn(&Chord) -> String + 'static) -> Self {
        self.keys = Some(Rc::new(say));
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Menu) -> Self {
        self.look = Rc::new(look);
        self
    }

    fn items(&self, can: &Can) -> Vec<Item<Deed>> {
        let words = &*self.words;
        let entry = |label: &str, keys: &str, deed, can: bool| {
            let entry = Entry::new(label, can.then_some(deed));
            let chord = self.keys.as_ref().zip(keys.parse().ok());
            Item::from(match chord {
                Some((say, chord)) => entry.shortcut(say(&chord)),
                None => entry,
            })
        };
        let redo = if crate::MAC { "Ctrl+Shift+Z" } else { "Ctrl+Y" };
        let copy = can.marked && !can.secret;
        let mut items = Vec::new();
        if can.steps {
            items.push(entry(&words.undo, "Ctrl+Z", Deed::Turn(true), can.undo));
            items.push(entry(&words.redo, redo, Deed::Turn(false), can.redo));
            items.push(Item::Line);
        }
        items.extend([
            entry(&words.cut, "Ctrl+X", Deed::Cut, copy),
            entry(&words.copy, "Ctrl+C", Deed::Copy, copy),
            entry(&words.paste, "Ctrl+V", Deed::Paste, can.paste),
            entry(&words.delete, "Delete", Deed::Delete, can.marked),
            Item::Line,
            entry(&words.select_all, "Ctrl+A", Deed::All, can.all),
        ]);
        crate::float::finish(items)
    }
}

/// A key that is pressed and held a while, for the tests.
#[cfg(test)]
pub(crate) fn kept_down(key: iced_core::keyboard::key::Named) -> [iced_core::Event; 2] {
    use iced_core::keyboard::{Event, Key, Location, Modifiers, key};
    [false, true].map(|repeat| {
        iced_core::Event::Keyboard(Event::KeyPressed {
            key: Key::Named(key),
            modified_key: Key::Named(key),
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat,
        })
    })
}

/// The menu of the tests, in English.
#[cfg(test)]
pub(crate) fn english() -> EditMenu {
    EditMenu::new(EditWords {
        name: "Edit".to_owned(),
        undo: "&Undo".to_owned(),
        redo: "&Redo".to_owned(),
        cut: "Cu&t".to_owned(),
        copy: "&Copy".to_owned(),
        paste: "&Paste".to_owned(),
        delete: "&Delete".to_owned(),
        select_all: "Select &all".to_owned(),
    })
}

impl fmt::Debug for EditMenu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut shown = f.debug_struct("EditMenu");
        shown.field("words", &self.words).finish_non_exhaustive()
    }
}

/// What an entry does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Deed {
    /// Undo as `true`, redo as `false`.
    Turn(bool),
    Cut,
    Copy,
    Paste,
    Delete,
    All,
}

/// What is possible when the menu opens.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Can {
    /// The field has undo at all.
    pub steps: bool,
    pub undo: bool,
    pub redo: bool,
    pub marked: bool,
    pub secret: bool,
    pub paste: bool,
    pub all: bool,
}

/// Whether there is a text to paste. A Mac asks the person whenever a program looks without a paste.
pub(crate) fn may_paste(clipboard: &dyn Clipboard) -> bool {
    crate::MAC
        || clipboard
            .read(clipboard::Kind::Standard)
            .is_some_and(|text| !text.is_empty())
}

/// What a window says to all fields in it, with [`Tell`].
#[derive(Debug, Clone, Default)]
pub(crate) struct Told {
    pub undo: Option<bool>,
    pub menu: Option<EditMenu>,
}

thread_local! {
    /// What is just told. An operation could go to another thread, and the look of a menu cannot, so it does
    /// not carry it.
    static TOLD: RefCell<Told> = RefCell::default();
}

/// Goes through a window and tells the fields.
pub(crate) struct Tell;

impl Tell {
    pub fn all(told: &Told, run: &mut dyn FnMut(&mut dyn Operation)) {
        TOLD.set(told.clone());
        run(&mut Self);
        TOLD.take();
    }
}

impl Operation for Tell {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        if let Some(told) = state.downcast_mut::<Told>() {
            TOLD.with_borrow(|now| told.clone_from(now));
        }
    }
}

/// Whether a key opens the menu.
pub(crate) fn asks(event: &Event) -> bool {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(key),
        modifiers,
        repeat: false,
        ..
    }) = event
    else {
        return false;
    };
    match key {
        Named::ContextMenu => true,
        Named::F10 => modifiers.shift(),
        _ => false,
    }
}

/// The menu as a field keeps it. No program would save that it is open.
#[derive(Debug, Default)]
pub(crate) struct Opened {
    pub list: Listed,
    items: Vec<Item<Deed>>,
}

/// Does what was chosen.
pub(crate) type Run<'b, Message, R> =
    Box<dyn FnMut(Deed, &R, &mut dyn Clipboard, &mut Shell<'_, Message>) + 'b>;

impl Opened {
    /// Opens it at a place that is seen from the corner of the field.
    pub fn open<Message>(
        &mut self,
        menu: &EditMenu,
        can: &Can,
        at: Rectangle,
        pointer: bool,
        shell: &mut Shell<'_, Message>,
    ) {
        self.items = menu.items(can);
        (self.list.pointer, self.list.anchor) = (pointer, Some(at));
        self.list.begin(&self.items, None);
        shell.capture_event();
        shell.invalidate_layout();
        shell.request_redraw();
    }

    /// The open menu above a field with this corner.
    pub fn above<'b, Message: 'b, R: Renderer<Font = Font> + 'b>(
        &'b mut self,
        menu: Option<&'b EditMenu>,
        corner: Point,
        run: Run<'b, Message, R>,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        let menu = menu.filter(|_| self.list.open)?;
        let anchor = self.list.anchor.unwrap_or_default();
        let open = Open {
            face: anchor + Vector::new(corner.x, corner.y),
            items: &self.items,
            state: &mut self.list,
            on_close: None,
            field: None,
            shape: Shape {
                stands: None,
                in_place: false,
                label: &menu.words.name,
                look: &menu.look,
                wide: false,
                most: None,
                foot: None,
                typed: None,
                again: false,
                roles: (Role::Menu, Role::MenuItem),
            },
        };
        Some(overlay::Element::new(Box::new(Above { open, run })))
    }
}

struct Above<'b, Message, R> {
    open: Open<'b, Deed>,
    run: Run<'b, Message, R>,
}

impl<Message, R> Above<'_, Message, R> {
    fn list(&self) -> &dyn Overlay<Deed, Theme, R>
    where
        R: Renderer<Font = Font>,
    {
        &self.open
    }

    fn list_mut(&mut self) -> &mut dyn Overlay<Deed, Theme, R>
    where
        R: Renderer<Font = Font>,
    {
        &mut self.open
    }
}

impl<Message, R: Renderer<Font = Font>> Overlay<Message, Theme, R> for Above<'_, Message, R> {
    fn layout(&mut self, renderer: &R, window: Size) -> layout::Node {
        self.list_mut().layout(renderer, window)
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &R, operation: &mut dyn Operation) {
        self.list_mut().operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let chosen = heard(shell, |shell| {
            self.list_mut()
                .update(event, layout, cursor, renderer, clipboard, shell);
        });
        for deed in chosen {
            (self.run)(deed, renderer, clipboard, shell);
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
    ) -> mouse::Interaction {
        self.list().mouse_interaction(layout, cursor, renderer)
    }

    fn draw(
        &self,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.list().draw(renderer, theme, style, layout, cursor);
    }
}

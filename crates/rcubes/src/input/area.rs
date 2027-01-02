//! A text field with several lines.

mod edits;
mod lines;
mod place;

use std::cell::Cell;
use std::ops::RangeInclusive;
use std::rc::Rc;

use iced_core::keyboard::Key;
use iced_core::keyboard::key::Named;
use iced_core::text::{LineHeight, Renderer, Wrapping};
use iced_core::widget::Id;
use iced_core::{Border, Color, Font, Length, Padding};
use iced_widget::text_editor::{self, Action, Binding, Content, KeyPress, Motion, TextEditor};
use iced_widget::text_input;

use super::dots::dotted_if;
use super::edit_menu::{EditMenu, Told};
use super::field::{around, style};
use crate::Element;
use crate::focus::{Live, Marked, Stop, key};
use crate::look::{self, Paint};
use crate::theme::{Colors, RADIUS, space};
#[cfg(test)]
pub(super) use lines::Scrolled;
use lines::{Frame, Lines, OnAction};

/// So much of a text is told to `access`, in bytes. With every look at the view it is copied.
const TOLD: usize = 10_000;

/// A field for several lines of text under its label, made by [`text_area`].
pub struct TextArea<'a, Message, R: Renderer = iced_widget::Renderer> {
    pub(crate) label: Marked,
    content: &'a Content<R>,
    placeholder: &'a str,
    pub(crate) on_action: Option<OnAction<'a, Message>>,
    on_submit: Option<Message>,
    help: Option<String>,
    error: Option<String>,
    id: Option<Id>,
    lines: RangeInclusive<u16>,
    height: Option<Length>,
    width: Length,
    look: Option<look::Field>,
    edits: Told,
    /// Enter alone submits, and Shift+Enter begins a new line.
    sends: bool,
    on_escape: Option<Message>,
    /// What a list at it tells of itself.
    pub(crate) live: Option<Rc<Live>>,
}

/// A field for several lines of text, the `text_editor` of iced with a label, a scroll bar, a finger and
/// all that a [`field`](super::field) has. The program keeps the [`Content`] and lets it do each
/// [`Action`]:
///
/// ```
/// use rcubes::Element;
/// use rcubes::input::{self, text_editor::{Action, Content}};
///
/// #[derive(Default)]
/// struct Task {
///     note: Content,
/// }
///
/// fn view(task: &Task) -> Element<'_, Action> {
///     input::text_area("Note", &task.note).on_action(|action| action).into()
/// }
///
/// fn update(task: &mut Task, action: Action) {
///     task.note.perform(action);
/// }
/// ```
///
/// It grows with its text from 3 to 8 lines. It is disabled until [`TextArea::on_action`] gives it a
/// message.
pub fn text_area<'a, Message, R: Renderer>(
    label: impl Into<Marked>,
    content: &'a Content<R>,
) -> TextArea<'a, Message, R> {
    TextArea {
        label: label.into(),
        content,
        placeholder: "",
        on_action: None,
        on_submit: None,
        help: None,
        error: None,
        id: None,
        lines: 3..=8,
        height: None,
        width: Length::Fill,
        look: None,
        edits: Told::default(),
        sends: false,
        on_escape: None,
        live: None,
    }
}

impl<'a, Message, R: Renderer> TextArea<'a, Message, R> {
    /// What is sent when somebody writes, marks something or moves the caret. The program gives it to
    /// [`Content::perform`]. [`Action::is_edit`] says whether it changes the text.
    #[must_use]
    pub fn on_action(mut self, on_action: impl Fn(Action) -> Message + 'a) -> Self {
        self.on_action = Some(Rc::new(on_action));
        self
    }

    /// What Ctrl+Enter sends, on a Mac Cmd+Enter. Enter alone begins a new line.
    #[must_use]
    pub fn on_submit(mut self, on_submit: Message) -> Self {
        self.on_submit = Some(on_submit);
        self
    }

    /// Enter alone does what [`on_submit`](Self::on_submit) says, as in a chat, and Shift+Enter begins a new
    /// line. Without a message for it Enter does nothing. While an input method composes the key is its own.
    #[must_use]
    pub fn enter_submits(mut self) -> Self {
        self.sends = true;
        self
    }

    /// What Escape sends in place of giving the keyboard away.
    #[must_use]
    pub(crate) fn on_escape(mut self, on_escape: Option<Message>) -> Self {
        self.on_escape = on_escape;
        self
    }

    /// An example while the field is empty. Nothing that somebody must know, because it goes with
    /// the first letter.
    #[must_use]
    pub fn placeholder(mut self, example: &'a str) -> Self {
        self.placeholder = example;
        self
    }

    /// An explanation below the field.
    #[must_use]
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// What is wrong with the text, right below the field. It says how to put it right.
    #[must_use]
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// The name for iced's `focus`, and for operations that look for the field.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The menu for the right mouse button. All fields of a window get theirs from
    /// [`focus::Window::field_menu`](crate::focus::Window::field_menu); this one is for a single field.
    #[must_use]
    pub fn menu(mut self, menu: &EditMenu) -> Self {
        self.edits.menu = Some(menu.clone());
        self
    }

    /// Whether Ctrl+Z takes back what was written, on a Mac Cmd+Z, and Ctrl+Y or Ctrl+Shift+Z does it
    /// again. Without a call it does. The program gets actions as from any other key: a click to the place
    /// of the change and what to put there.
    ///
    /// A text that the program puts there by itself is another one, and nothing before it comes back.
    #[must_use]
    pub fn undo(mut self, undo: bool) -> Self {
        self.edits.undo = Some(undo);
        self
    }

    /// How many lines it shows at least and at most. In between it grows with its text, and what is
    /// more scrolls. The same number twice is a field that stays as it is.
    #[must_use]
    pub fn lines(mut self, lines: RangeInclusive<u16>) -> Self {
        (self.lines, self.height) = (lines, None);
        self
    }

    /// How high it is with its edge, in place of [`lines`](Self::lines). With [`Length::Fill`] it takes
    /// the room that there is.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        let height = height.into();
        self.height = (height != Length::Shrink).then_some(height);
        self
    }

    /// How wide the field is, else as wide as its room.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Draws it as the program does. [`look::Field::icon`] and [`look::Field::centred`] do nothing here.
    #[must_use]
    pub fn look(mut self, look: look::Field) -> Self {
        self.look = Some(look);
        self
    }
}

/// The status of iced's editor as that of its field: both are the same.
fn as_field(status: text_editor::Status) -> text_input::Status {
    match status {
        text_editor::Status::Active => text_input::Status::Active,
        text_editor::Status::Hovered => text_input::Status::Hovered,
        text_editor::Status::Focused { is_hovered } => text_input::Status::Focused { is_hovered },
        text_editor::Status::Disabled => text_input::Status::Disabled,
    }
}

/// The beginning of a text, as much as is told.
fn told<R: Renderer>(content: &Content<R>) -> String {
    let mut text = String::new();
    for (at, line) in content.lines().enumerate() {
        if at > 0 {
            text.push('\n');
        }
        let room = TOLD.saturating_sub(text.len());
        if line.text.len() > room {
            text.push_str(&line.text[..line.text.floor_char_boundary(room)]);
            text.push('…');
            break;
        }
        text.push_str(&line.text);
    }
    text
}

/// What a key does, where that is something else than in iced.
fn bound<Message: Clone, R: Renderer>(
    press: KeyPress,
    content: &Content<R>,
    (on_submit, on_escape): (Option<&Message>, Option<&Message>),
    sends: bool,
    page: usize,
) -> Option<Binding<Message>> {
    if !matches!(press.status, text_editor::Status::Focused { .. }) {
        return None;
    }
    let modifiers = press.modifiers;
    let many = |one: Binding<Message>| Some(Binding::Sequence(vec![one; page]));
    let go = |motion| {
        many(if modifiers.shift() {
            Binding::Select(motion)
        } else {
            Binding::Move(motion)
        })
    };
    let word = |motion, then| Some(Binding::Sequence(vec![Binding::Select(motion), then]));
    // Ctrl, on a Mac Option.
    let by_words = modifiers.jump() && content.cursor().selection.is_none();
    match &press.key {
        Key::Named(Named::Enter) if modifiers.command() => on_submit.cloned().map(Binding::Custom),
        Key::Named(Named::Enter) if sends && !modifiers.shift() && !modifiers.alt() => {
            Some(on_submit.map_or(Binding::Sequence(Vec::new()), |sent| {
                Binding::Custom(sent.clone())
            }))
        }
        Key::Named(Named::Escape) if on_escape.is_some() => on_escape.cloned().map(Binding::Custom),
        // The one of iced goes by the height of all lines, which is as good as for ever.
        Key::Named(Named::PageUp) => go(Motion::Up),
        Key::Named(Named::PageDown) => go(Motion::Down),
        Key::Named(Named::Backspace) if by_words => word(Motion::WordLeft, Binding::Backspace),
        Key::Named(Named::Delete) if by_words => word(Motion::WordRight, Binding::Delete),
        _ => Binding::from_key_press(press),
    }
}

impl<'a, Message, R> From<TextArea<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(area: TextArea<'a, Message, R>) -> Self {
        let TextArea {
            label,
            content,
            placeholder,
            on_action,
            on_submit,
            help,
            error,
            id,
            lines,
            height,
            width,
            look,
            edits,
            sends,
            on_escape,
            live,
        } = area;
        let (enabled, wrong) = (on_action.is_some(), error.is_some());
        let paint = match &look {
            Some(look) => look.paint.clone(),
            None => Paint::new(move |theme, status| style(&Colors::of(theme), wrong, status)),
        };
        let own = look.as_ref();
        let padding = own.map_or(Padding::from([5.0, space::SMALL]), |look| look.padding);
        let size = own.and_then(|look| look.text);
        let font = own.and_then(|look| look.font);
        let line = own
            .and_then(|look| look.line)
            .map_or_else(LineHeight::default, |line| {
                LineHeight::Absolute(line.into())
            });
        let page = Rc::new(Cell::new(1));

        let (seen, inner) = (Rc::clone(&page), paint.clone());
        // no-label: the stop below has it
        let mut editor = TextEditor::new(content)
            .placeholder(placeholder)
            .padding(padding)
            .line_height(line)
            // A long address without a blank would else go out of the field.
            .wrapping(Wrapping::WordOrGlyph)
            .key_binding(move |press| {
                let told = (on_submit.as_ref(), on_escape.as_ref());
                bound(press, content, told, sends, seen.get())
            })
            .style(move |theme, status| {
                // The frame does not scroll, so it is not the editor's.
                let status = if enabled {
                    as_field(status)
                } else {
                    text_input::Status::Disabled
                };
                let style = inner.style(theme, status);
                text_editor::Style {
                    background: Color::TRANSPARENT.into(),
                    border: Border::default(),
                    placeholder: style.placeholder,
                    value: style.value,
                    selection: style.selection,
                }
            });
        if let Some(on_action) = on_action.clone() {
            editor = editor.on_action(move |action| on_action(action));
        }
        if let Some(size) = size {
            editor = editor.size(size);
        }
        if let Some(font) = font {
            editor = editor.font(font);
        }
        let lines = Lines {
            content: editor.into(),
            frame: Frame {
                text: content,
                paint,
                id: id.clone(),
                who: id.as_ref().map_or_else(|| key(&label.text), key),
                padding,
                size,
                font,
                line,
                lines,
                height,
                enabled,
                sends,
                has_bar: own.is_none_or(|look| look.bar),
                page,
            },
            on_action,
            own: edits,
        };
        let whole = dotted_if(!enabled && look.is_none(), RADIUS, lines);
        let mut stop = Stop::field(whole, &label.text)
            .letter(label.letter)
            .enabled(enabled)
            .invalid(wrong)
            .look(own.map(|look| look.focus).unwrap_or_default())
            .multiline()
            .live(live)
            .value(told(content));
        if let Some(id) = id {
            stop = stop.id(id);
        }
        let more: Vec<_> = [&error, &help]
            .into_iter()
            .filter_map(|words| words.as_deref())
            .collect();
        if !more.is_empty() {
            stop = stop.description(more.join("\n"));
        }
        let top = Some(padding.top);
        around(stop.into(), Some(label), error, help, width, own, top)
    }
}

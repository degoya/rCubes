//! The editor as a program asks for it.

use std::marker::PhantomData;

use iced_core::text::highlighter::{Format, Highlighter, PlainText};
use iced_core::text::{self};
use iced_core::widget::Id;
use iced_core::{Font, Length, Theme};

use super::widget::Pane;
use super::{Action, Code};
use crate::Element;
use crate::find::Find;
use crate::focus::Stop;
use crate::input::dotted_if;
use crate::look;
use crate::theme::RADIUS;

/// So much of the text a screen reader gets.
const TOLD: usize = 1000;

/// An editor for source code, made by [`editor`].
pub struct Editor<'a, Message, H: Highlighter = PlainText> {
    pub(super) label: String,
    pub(super) code: &'a Code,
    pub(super) on_action: Option<Box<dyn Fn(Action) -> Message + 'a>>,
    pub(super) fixed: bool,
    pub(super) settings: H::Settings,
    pub(super) format: fn(&H::Highlight, &Theme) -> Format<Font>,
    pub(super) found: Option<&'a Find>,
    pub(super) blanks: bool,
    pub(super) numbers: bool,
    pub(super) id: Option<Id>,
    pub(super) size: (Length, Length),
    pub(super) look: look::Code,
    own_look: bool,
    kind: PhantomData<H>,
}

/// Source code or other plain text to write. Nobody sees the label. The program gives each [`Action`] to
/// [`Code::act`].
///
/// The lines do not break. It draws only those in sight, so a hundred thousand of them cost no more than a page.
///
/// Tab writes here. Escape and then Tab leads out of it.
pub fn editor<'a, Message>(label: impl Into<String>, code: &'a Code) -> Editor<'a, Message> {
    Editor {
        label: label.into(),
        code,
        on_action: None,
        fixed: false,
        settings: (),
        format: |(), _| Format::default(),
        found: None,
        blanks: false,
        numbers: true,
        id: None,
        size: (Length::Fill, Length::Fill),
        look: look::Code::usual(),
        own_look: false,
        kind: PhantomData,
    }
}

impl<'a, Message, H: Highlighter> Editor<'a, Message, H> {
    /// What is sent when somebody writes, selects or moves the caret. Without it, the editor is disabled.
    #[must_use]
    pub fn on_action(mut self, on_action: impl Fn(Action) -> Message + 'a) -> Self {
        self.on_action = Some(Box::new(on_action));
        self
    }

    /// Nobody writes in it, but the caret goes, and what is selected can be copied. Tab leads out of it.
    #[must_use]
    pub fn read_only(mut self, fixed: bool) -> Self {
        self.fixed = fixed;
        self
    }

    /// Colours the text. `rcubes` knows no languages: the program brings a highlighter of iced, its own one
    /// or that of the package `iced_highlighter`, and says which colour each part has.
    #[must_use]
    pub fn highlight<Own: Highlighter>(
        self,
        settings: Own::Settings,
        format: fn(&Own::Highlight, &Theme) -> Format<Font>,
    ) -> Editor<'a, Message, Own> {
        Editor {
            settings,
            format,
            kind: PhantomData,
            label: self.label,
            code: self.code,
            on_action: self.on_action,
            fixed: self.fixed,
            found: self.found,
            blanks: self.blanks,
            numbers: self.numbers,
            id: self.id,
            size: self.size,
            look: self.look,
            own_look: self.own_look,
        }
    }

    /// Marks all places where this stands.
    #[must_use]
    pub fn found(mut self, find: &'a Find) -> Self {
        self.found = Some(find);
        self
    }

    /// Shows spaces as dots and tabs as arrows.
    #[must_use]
    pub fn blanks(mut self, shown: bool) -> Self {
        self.blanks = shown;
        self
    }

    /// Whether the lines have numbers. They have without a call.
    #[must_use]
    pub fn numbers(mut self, shown: bool) -> Self {
        self.numbers = shown;
        self
    }

    /// The name for iced's `focus`.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How wide it is, else all the room.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.size.0 = width.into();
        self
    }

    /// How high it is, else all the room.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.size.1 = height.into();
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Code) -> Self {
        (self.look, self.own_look) = (look, true);
        self
    }
}

impl<'a, Message, H, R> From<Editor<'a, Message, H>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    H: Highlighter,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(editor: Editor<'a, Message, H>) -> Self {
        let (label, id) = (editor.label.clone(), editor.id.clone());
        let (enabled, focus) = (editor.on_action.is_some(), editor.look.focus);
        let dotted = !enabled && !editor.own_look;
        let mut value = String::new();
        for line in 0..editor.code.count() {
            let text = editor.code.line(line);
            if value.len() + text.len() > TOLD {
                value.push_str(&text[..text.floor_char_boundary(TOLD - value.len())]);
                value.push('…');
                break;
            }
            value.push_str(text);
            value.push('\n');
        }
        value.truncate(value.trim_end_matches('\n').len());
        let pane = Pane {
            who: id
                .as_ref()
                .map_or_else(|| crate::focus::key(&label), crate::focus::key),
            editor,
        };
        let stop = Stop::field(dotted_if(dotted, RADIUS, Element::new(pane)), label)
            .enabled(enabled)
            .look(focus)
            .multiline()
            .value(value);
        match id {
            Some(id) => stop.id(id).into(),
            None => stop.into(),
        }
    }
}

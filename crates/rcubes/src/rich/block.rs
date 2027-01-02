//! The editor as a program asks for it.

use std::ops::Range;
use std::rc::Rc;

use iced_core::image::{self, Handle};
use iced_core::widget::Id;
use iced_core::{Font, Length, Point, Rectangle, text};
use iced_widget::graphics::text::Paragraph;

use super::widget::Pane;
use super::{Action, Link, Rich, doc::Document};
use crate::Element;
use crate::focus::{Live, Stop};
use crate::input::dotted_if;
use crate::look;
use crate::theme::RADIUS;

/// So much of the text a screen reader gets.
const TOLD: usize = 1000;

/// What somebody asks for in the editor.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Event {
    /// Something to be done to the text: give it to [`Rich::act`].
    Act(Action),
    /// Ctrl+K: a link here, or the one here changed.
    Link,
    /// Ctrl+D: the font.
    Font,
    /// Ctrl+F, Ctrl+H: find and replace.
    Find,
    /// A right click there, or the menu key with the caret there, seen from the window's corner.
    Menu(Point),
    /// Ctrl with a click on a link, or Alt+Enter in one: its words and where it goes. Nothing is
    /// opened here. The words may name another address than the target, so show the target first. A
    /// `mailto:` may ask for files to be attached: hand on only what you know. The target of a mention is
    /// for [`key_of`](super::doc::mentions::key_of), which says who is meant.
    Follow(Link),
    /// What is chosen was copied or cut: it is on the clipboard as text. A program can put more there, such
    /// as HTML, or keep it. What is pasted comes as [`Act`](Self::Act) with [`Action::Paste`] or
    /// [`Action::PasteText`], and a program does something else with it when it can.
    Copied {
        /// With its formats.
        document: Box<Document>,
        /// As the clipboard has it.
        text: String,
        /// Only the text was asked for.
        plain: bool,
    },
    /// Ctrl with the wheel.
    Zoom {
        /// Larger, else smaller.
        larger: bool,
    },
}

/// Draws a picture at a place, and nothing beyond another one.
pub(super) type Painter<R> = fn(&mut R, Handle, Rectangle, Rectangle);

/// The bytes of a block that a wavy line stands under.
pub(super) type Waves<'a> = Box<dyn Fn(usize) -> Vec<Range<usize>> + 'a>;

/// The lines beside a link, each with whether it is a warning.
pub(super) type Hint<'a> = Box<dyn Fn(&Link) -> Vec<(String, bool)> + 'a>;

/// An editor for text with formats, made by [`editor`].
pub struct Editor<'a, Message, R = iced_widget::Renderer> {
    pub(crate) label: String,
    pub(super) rich: &'a Rich,
    pub(crate) on_event: Option<Rc<dyn Fn(Event) -> Message + 'a>>,
    pub(crate) fixed: bool,
    pub(super) placeholder: String,
    pub(super) zoom: f32,
    pub(super) id: Option<Id>,
    pub(super) size: (Length, Length),
    pub(super) look: look::Rich,
    pub(super) painter: Option<Painter<R>>,
    pub(super) hint: Option<Hint<'a>>,
    pub(super) waves: Option<Waves<'a>>,
    own_look: bool,
    /// It is as high as its text and never scrolls.
    pub(super) whole: bool,
    /// What a list above it tells of itself.
    pub(crate) live: Option<Rc<Live>>,
}

/// Text with formats to write. Nobody sees the label. The program gives each [`Event::Act`] to
/// [`Rich::act`].
///
/// It draws only the paragraphs in sight.
///
/// Tab writes here. Escape and then Tab leads out of it.
pub fn editor<'a, Message, R>(label: impl Into<String>, rich: &'a Rich) -> Editor<'a, Message, R> {
    Editor {
        label: label.into(),
        rich,
        on_event: None,
        fixed: false,
        placeholder: String::new(),
        zoom: 1.0,
        id: None,
        size: (Length::Fill, Length::Fill),
        look: look::Rich::usual(),
        painter: None,
        hint: None,
        waves: None,
        own_look: false,
        whole: false,
        live: None,
    }
}

impl<'a, Message, R> Editor<'a, Message, R> {
    /// What is sent when somebody writes, selects or asks for something. Without it, the editor is
    /// disabled.
    #[must_use]
    pub fn on_event(mut self, on_event: impl Fn(Event) -> Message + 'a) -> Self {
        self.on_event = Some(Rc::new(on_event));
        self
    }

    /// Nobody writes in it, but the caret goes, and what is selected can be copied. Tab leads out
    /// of it.
    #[must_use]
    pub fn read_only(mut self, fixed: bool) -> Self {
        self.fixed = fixed;
        self
    }

    /// What stands there while nothing is written.
    #[must_use]
    pub fn placeholder(mut self, words: impl Into<String>) -> Self {
        self.placeholder = words.into();
        self
    }

    /// Shows the text at so many percent of its size. The text itself stays as it is.
    #[must_use]
    pub fn zoom(mut self, percent: u16) -> Self {
        self.zoom = f32::from(percent.clamp(10, 1000)) / 100.0;
        self
    }

    /// Shows the pictures of the text. The program needs the feature `image` of iced for that, so
    /// without this call a frame stands in the place of each one.
    #[must_use]
    pub fn pictures(mut self) -> Self
    where
        R: image::Renderer<Handle = Handle>,
    {
        self.painter = Some(|renderer, handle, place, clip| {
            renderer.draw_image(image::Image::new(handle), place, clip);
        });
        self
    }

    /// Lines that stand beside a link, such as where it goes and that Ctrl and a click or Alt+Enter open it.
    /// `true` makes one a warning, as when the words name another address than the link has.
    ///
    /// They show while the pointer is on the link, and while the caret is in it and the editor has the
    /// keyboard. Whoever writes there is not covered: with a letter they go until the caret is moved again,
    /// and with Escape, too. A screen reader hears them with the link.
    #[must_use]
    pub fn hint(mut self, hint: impl Fn(&Link) -> Vec<(String, bool)> + 'a) -> Self {
        self.hint = Some(Box::new(hint));
        self
    }

    /// Draws a wavy line under words, such as misspelled ones: for the block at this place the bytes of its
    /// text. It is asked for the blocks in sight whenever the text is drawn, so look them up in what is
    /// known already; [`Rich::changed`] says what to look through again. The line is only a picture: say
    /// what is wrong in a menu or a card as well.
    #[must_use]
    pub fn waves(mut self, waves: impl Fn(usize) -> Vec<Range<usize>> + 'a) -> Self {
        self.waves = Some(Box::new(waves));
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

    /// It is as high as its text, whatever [`height`](Self::height) says, and what is around it scrolls. For
    /// short texts of which several stand below each other: all of it is laid out.
    #[must_use]
    pub fn whole(mut self) -> Self {
        self.whole = true;
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Rich) -> Self {
        (self.look, self.own_look) = (look, true);
        self
    }
}

impl<'a, Message, R> From<Editor<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font, Paragraph = Paragraph> + 'a,
{
    fn from(editor: Editor<'a, Message, R>) -> Self {
        let (label, id) = (editor.label.clone(), editor.id.clone());
        let (enabled, focus) = (editor.on_event.is_some(), editor.look.focus);
        let live = editor.live.clone();
        let dotted = !enabled && !editor.own_look;
        let mut value = String::new();
        for block in editor.rich.document().blocks() {
            let text = block.in_words(&super::doc::Picture::words);
            let text = text.text();
            if value.len() + text.len() > TOLD {
                value.push_str(&text[..text.floor_char_boundary(TOLD.saturating_sub(value.len()))]);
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
            .live(live)
            .value(value);
        match id {
            Some(id) => stop.id(id).into(),
            None => stop.into(),
        }
    }
}

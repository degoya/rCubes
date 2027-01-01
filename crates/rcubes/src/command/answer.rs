//! Answers the shortcuts of commands.

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::widget::Tree;
use iced_core::{Clipboard, Event, Layout, Rectangle, Shell, Theme, Widget, mouse};

use super::Command;
use crate::Element;
use crate::focus::Cover;
use crate::shortcut::Chord;

/// Goes round everything in a window, also round its [`focus::Window`](crate::focus::Window), and sends
/// the message of a command when its keys are pressed. A dialog may have one of its own round its content.
/// Never put it round a part of a page: it sees only the fields in there, so a letter that is written in a
/// field beside it would run a command, too.
///
/// A key that something in the window has used does nothing here:
///
/// - A text field with the focus keeps what it writes and edits with. That is every key without Ctrl and
///   Alt but F1 to F24, Ctrl+C and Ctrl+X, and with its [own undo](crate::focus::Window::field_undo)
///   Ctrl+Z and Ctrl+Y.
/// - While a dialog, a popover, a menu or a palette is open, and while a shortcut is recorded, no command
///   answers. A dialog with commands of its own gets a `Shortcuts` round its content.
///
/// - With Num Lock the keys of the keypad write digits, and no command answers them without Ctrl and Alt.
/// - With `AltGr` a key without Ctrl and Alt writes another letter, and no command answers.
///
/// Of several commands with the same keys the first one that can be used answers. A keyboard with other
/// letters than Latin ones is asked for the Latin letter at the same place, too.
pub struct Shortcuts<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    all: Vec<Keyed<Message>>,
}

/// What a command answers with.
struct Keyed<Message> {
    chords: Vec<Chord>,
    repeats: bool,
    message: Message,
}

impl<'a, Message, Renderer> Shortcuts<'a, Message, Renderer> {
    /// Leave it round the content also when there are no commands, so that the content stays what it is.
    pub fn new<'c>(
        content: impl Into<Element<'a, Message, Renderer>>,
        commands: impl IntoIterator<Item = &'c Command<Message>>,
    ) -> Self
    where
        Message: Clone + 'c,
    {
        let all = commands.into_iter().filter_map(|command| {
            Some(Keyed {
                chords: command.chords.clone(),
                repeats: command.repeats,
                message: command.on_press.clone()?,
            })
        });
        Self {
            content: content.into(),
            all: all.collect(),
        }
    }

    /// The command that these keys belong to.
    fn asked(&self, (event, _): &(keyboard::Event, bool)) -> Option<(Chord, &Keyed<Message>)> {
        if writes_another(event) {
            return None;
        }
        let chords = [Chord::of(event), latin(event)];
        chords.into_iter().flatten().find_map(|chord| {
            let command = self.all.iter().find(|one| one.chords.contains(&chord))?;
            Some((chord, command))
        })
    }
}

/// A pressed key as if it was pressed only now, and whether it is held.
fn pressed(event: &Event) -> Option<(keyboard::Event, bool)> {
    let Event::Keyboard(event) = event else {
        return None;
    };
    let mut event = event.clone();
    let keyboard::Event::KeyPressed { repeat, .. } = &mut event else {
        return None;
    };
    let is_held = std::mem::take(repeat);
    Some((event, is_held))
}

/// Whether the key writes another letter than its own, without Ctrl and Alt. It does so with `AltGr`, which
/// Linux does not tell: `N` writes "ñ" then, and nobody means the shortcut `N`.
///
/// With Shift many keys write something else, such as "!" for `1` and on a Swiss keyboard "è" for `Ü`. There
/// only the letters from A to Z are known to be their own capital.
fn writes_another(event: &keyboard::Event) -> bool {
    let keyboard::Event::KeyPressed {
        key,
        modified_key: Key::Character(written),
        modifiers,
        ..
    } = event
    else {
        return false;
    };
    let own = match key {
        Key::Character(own) => own,
        // With Num Lock the keypad writes "," or "8", and Linux still calls that `Delete` or `ArrowUp`.
        Key::Named(named) => {
            let is_asked = modifiers.control() || modifiers.alt() || modifiers.logo();
            return *named != Named::Space && !is_asked;
        }
        Key::Unidentified => return false,
    };
    let is_a_to_z = own.chars().all(|letter| letter.is_ascii_alphabetic());
    if modifiers.control() || modifiers.alt() || modifiers.logo() || modifiers.shift() && !is_a_to_z
    {
        return false;
    }
    // The capital of a Turkish i has a dot, and that of an ı has none.
    let is_turkish = matches!((own.as_str(), written.as_str()), ("i", "İ") | ("ı", "I"));
    own.to_lowercase() != written.to_lowercase() && !is_turkish
}

/// The same keys on a Latin keyboard, when this one has other letters.
fn latin(event: &keyboard::Event) -> Option<Chord> {
    let mut event = event.clone();
    let keyboard::Event::KeyPressed {
        key,
        modified_key,
        physical_key,
        ..
    } = &mut event
    else {
        return None;
    };
    let Key::Character(text) = &*key else {
        return None;
    };
    let latin = key.to_latin(*physical_key)?;
    if text.chars().eq([latin]) {
        return None;
    }
    *key = Key::Character(latin.to_string().into());
    modified_key.clone_from(key);
    Chord::of(&event)
}

/// Whether a text field needs these keys, also when it has just nothing to do with them.
fn is_for_a_field(chord: &Chord) -> bool {
    let key = chord.key();
    if chord.ctrl || chord.alt {
        // A field with a password copies nothing. Then nothing else is to be copied either.
        return chord.ctrl && !chord.alt && matches!(key, "c" | "x");
    }
    // A letter is small, so only the function keys begin with a large F.
    !["F", "Browser", "Media"]
        .iter()
        .any(|kind| key.starts_with(kind))
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Shortcuts<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    pass_on!(
        children,
        size,
        layout,
        operate,
        mouse_interaction,
        draw,
        overlay
    );

    fn diff(&self, tree: &mut Tree) {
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
        let child = &mut tree.children[0];
        let content = self.content.as_widget_mut();
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        if shell.is_event_captured() {
            return;
        }
        let Some(key) = pressed(event) else {
            return;
        };
        let Some((chord, command)) = self.asked(&key) else {
            return;
        };
        let message = (!key.1 || command.repeats).then(|| command.message.clone());
        let window = viewport.size();
        let cover = Cover::of(&mut self.content, child, (layout, window), renderer);
        if cover.area || cover.field && is_for_a_field(&chord) {
            return;
        }
        if let Some(message) = message {
            shell.publish(message);
        }
        shell.capture_event();
    }
}

impl<'a, Message, Renderer> From<Shortcuts<'a, Message, Renderer>>
    for Element<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(shortcuts: Shortcuts<'a, Message, Renderer>) -> Self {
        Self::new(shortcuts)
    }
}

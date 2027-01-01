//! What the keypad means while Num Lock is on.

use std::borrow::Cow;

use iced_core::Event;
use iced_core::keyboard::{self, Key, key::Named};

/// The same event with the key that is meant. With Num Lock the keypad writes "," or "8", and Linux
/// still calls that `Delete` or `ArrowUp`. Whoever asks for the name alone would delete something.
///
/// With Ctrl, Alt or the logo key nothing is written, and the key keeps its name.
pub(crate) fn meant(event: &Event) -> Cow<'_, Event> {
    if let Event::Keyboard(event) = event
        && let Cow::Owned(event) = pressed(event)
    {
        return Cow::Owned(Event::Keyboard(event));
    }
    Cow::Borrowed(event)
}

/// A key of the keypad goes down and comes up under Linux while Num Lock is on.
#[cfg(test)]
pub(crate) fn num_lock(named: Named, written: &str) -> [Event; 2] {
    use iced_core::keyboard::{Location, Modifiers, key};
    let (key, modified_key) = (Key::Named(named), Key::Character(written.into()));
    let physical_key = key::Physical::Unidentified(key::NativeCode::Unidentified);
    [
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: modified_key.clone(),
            physical_key,
            location: Location::Numpad,
            modifiers: Modifiers::empty(),
            text: Some(written.into()),
            repeat: false,
        }),
        Event::Keyboard(keyboard::Event::KeyReleased {
            key,
            modified_key,
            physical_key,
            location: Location::Numpad,
            modifiers: Modifiers::empty(),
        }),
    ]
}

/// The same for an event of the keyboard.
pub(crate) fn pressed(event: &keyboard::Event) -> Cow<'_, keyboard::Event> {
    let mut as_meant = Cow::Borrowed(event);
    if let keyboard::Event::KeyPressed {
        key: Key::Named(named),
        modified_key: written @ Key::Character(_),
        modifiers,
        ..
    }
    | keyboard::Event::KeyReleased {
        key: Key::Named(named),
        modified_key: written @ Key::Character(_),
        modifiers,
        ..
    } = event
        && *named != Named::Space
        && !(modifiers.control() || modifiers.alt() || modifiers.logo())
        && let keyboard::Event::KeyPressed { key, .. } | keyboard::Event::KeyReleased { key, .. } =
            as_meant.to_mut()
    {
        key.clone_from(written);
    }
    as_meant
}

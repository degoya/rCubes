//! What the keys do in an open menu.

use iced_core::Event;
use iced_core::keyboard::{self, Key, key::Named};

use super::Item;
use crate::focus::pressed;

/// What a key does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    /// The keyboard is on this row now.
    Stay(Option<usize>),
    /// This entry does what it does.
    Run(usize),
    /// Back to the menu that this one belongs to.
    Back,
    Close,
}

/// The next entry that can be used, or the one before, round the end. From nowhere the first or
/// the last.
pub(super) fn next<M>(items: &[Item<M>], from: Option<usize>, back: bool) -> Option<usize> {
    let count = items.len();
    (1..=count)
        .map(|by| match (from, back) {
            (None, false) => by - 1,
            (None, true) => count - by,
            (Some(at), false) => (at + by) % count,
            (Some(at), true) => (at + count - by % count) % count,
        })
        .find(|at| items[*at].entry().is_some())
}

/// What an event does to a menu whose keyboard is on `cursor`. `None` when it is no key.
pub(super) fn step<M>(items: &[Item<M>], cursor: Option<usize>, event: &Event) -> Option<Step> {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return None;
    };
    let entry = |at: usize| items.get(at).and_then(Item::entry);
    let to = |at: Option<usize>| Step::Stay(at.or(cursor));
    let run = |at: Option<usize>| at.map_or(Step::Stay(cursor), Step::Run);
    Some(match key {
        Key::Named(Named::Escape | Named::ContextMenu) => Step::Close,
        Key::Named(Named::F10) if modifiers.shift() => Step::Close,
        Key::Named(Named::ArrowDown) => to(next(items, cursor, false)),
        Key::Named(Named::ArrowUp) => to(next(items, cursor, true)),
        Key::Named(Named::Home | Named::PageUp) => to(next(items, None, false)),
        Key::Named(Named::End | Named::PageDown) => to(next(items, None, true)),
        Key::Named(Named::Enter | Named::Space) => run(cursor.filter(|at| entry(*at).is_some())),
        Key::Named(Named::ArrowRight) => {
            let opens = |at: &usize| entry(*at).is_some_and(|entry| entry.opens().is_some());
            run(cursor.filter(opens))
        }
        Key::Named(Named::ArrowLeft) => Step::Back,
        _ => letter(items, cursor, event),
    })
}

/// The letter of an entry chooses it. Any other leads to the next entry that begins with it.
fn letter<M>(items: &[Item<M>], cursor: Option<usize>, event: &Event) -> Step {
    let Some(pressed) = pressed(event) else {
        return Step::Stay(cursor);
    };
    for letter in [Some(pressed.letter), pressed.latin].into_iter().flatten() {
        let own = items.iter().position(|item| match item {
            Item::Entry(entry) => entry.label.letter == Some(letter),
            _ => false,
        });
        if let Some(at) = own {
            return if items[at].entry().is_some() {
                Step::Run(at)
            } else {
                Step::Stay(cursor)
            };
        }
        let begins = |at: &usize| {
            let entry = items[*at].entry();
            let first = entry.and_then(|entry| entry.label.text.chars().next());
            first.is_some_and(|first| first.to_lowercase().next() == Some(letter))
        };
        let after = cursor.map_or(0, |at| at + 1);
        let found = (after..items.len()).find(begins);
        if let Some(at) = found.or_else(|| (0..items.len()).find(begins)) {
            return Step::Stay(Some(at));
        }
    }
    Step::Stay(cursor)
}

#[cfg(test)]
mod tests {
    use iced_core::keyboard::{Location, Modifiers, key};

    use super::*;
    use crate::float::{Entry, item::finish};

    fn entry(label: &str, enabled: bool) -> Item<()> {
        Entry::new(label, enabled.then_some(())).into()
    }

    /// A heading, an entry, a disabled one, a line and three entries.
    fn menu() -> Vec<Item<()>> {
        vec![
            Item::Heading("File".into()),
            entry("Open", true),
            entry("Edit", false),
            Item::Line,
            entry("Export", true),
            Entry::submenu("Delete", vec![entry("Now", true)]).into(),
            entry("Erase", true),
        ]
    }

    fn event(key: Key, modifiers: Modifiers) -> Event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        })
    }

    fn named(cursor: Option<usize>, key: Named) -> Step {
        let event = event(Key::Named(key), Modifiers::empty());
        step(&menu(), cursor, &event).expect("a key")
    }

    fn typed(items: &[Item<()>], cursor: Option<usize>, letter: &str) -> Step {
        let event = event(Key::Character(letter.into()), Modifiers::empty());
        step(items, cursor, &event).expect("a key")
    }

    #[test]
    fn the_arrows_pass_what_cannot_be_used_and_go_round() {
        for (from, key, to) in [
            (None, Named::ArrowDown, 1),
            (None, Named::ArrowUp, 6),
            (Some(1), Named::ArrowDown, 4),
            (Some(4), Named::ArrowUp, 1),
            (Some(6), Named::ArrowDown, 1),
            (Some(1), Named::ArrowUp, 6),
            (Some(5), Named::Home, 1),
            (Some(1), Named::End, 6),
        ] {
            assert_eq!(named(from, key), Step::Stay(Some(to)), "{from:?} {key:?}");
        }
    }

    #[test]
    fn enter_and_space_choose_and_the_menu_keys_close() {
        assert_eq!(named(Some(4), Named::Enter), Step::Run(4));
        assert_eq!(named(Some(4), Named::Space), Step::Run(4));
        assert_eq!(named(None, Named::Enter), Step::Stay(None));
        assert_eq!(named(Some(2), Named::Enter), Step::Stay(Some(2)));
        assert_eq!(named(Some(4), Named::Escape), Step::Close);
        assert_eq!(named(Some(4), Named::ContextMenu), Step::Close);
        assert_eq!(named(Some(4), Named::F10), Step::Stay(Some(4)));
        let shift = event(Key::Named(Named::F10), Modifiers::SHIFT);
        assert_eq!(step(&menu(), None, &shift), Some(Step::Close));
        assert_eq!(named(Some(4), Named::Tab), Step::Stay(Some(4)));
    }

    #[test]
    fn right_goes_only_into_a_submenu() {
        assert_eq!(named(Some(5), Named::ArrowRight), Step::Run(5));
        assert_eq!(named(Some(4), Named::ArrowRight), Step::Stay(Some(4)));
        assert_eq!(named(Some(4), Named::ArrowLeft), Step::Back);
    }

    #[test]
    fn without_letters_of_their_own_a_letter_leads_to_the_next() {
        let labels = ["Open", "Export", "Erase"];
        let list: Vec<_> = labels
            .iter()
            .map(|label| Entry::value((*label).into(), false, ()).into())
            .collect();
        assert_eq!(typed(&list, None, "E"), Step::Stay(Some(1)));
        assert_eq!(typed(&list, Some(1), "e"), Step::Stay(Some(2)));
        assert_eq!(typed(&list, Some(2), "e"), Step::Stay(Some(1)), "round");
        assert_eq!(typed(&list, None, "o"), Step::Stay(Some(0)), "never chosen");
        assert_eq!(typed(&list, Some(2), "x"), Step::Stay(Some(2)));
    }

    #[test]
    fn a_letter_of_its_own_chooses_an_entry() {
        let items = finish(menu());
        // Open o, Edit e, Export x, Delete d, Erase r.
        assert_eq!(typed(&items, None, "x"), Step::Run(4));
        assert_eq!(typed(&items, None, "R"), Step::Run(6));
        assert_eq!(typed(&items, Some(1), "e"), Step::Stay(Some(1)), "disabled");
    }

    #[test]
    fn a_menu_in_which_nothing_can_be_used_stays() {
        let items = [entry("Edit", false)];
        let down = event(Key::Named(Named::ArrowDown), Modifiers::empty());
        assert_eq!(step(&items, None, &down), Some(Step::Stay(None)));
        assert_eq!(next::<()>(&[], None, false), None);
        assert_eq!(next(&[entry("One", true)], Some(0), true), Some(0));
    }
}

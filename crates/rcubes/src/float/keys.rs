//! What the keys do in an open menu.

use iced_core::Event;
use iced_core::keyboard::{self, Key, Modifiers, key::Named};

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
pub(crate) fn next<M>(items: &[Item<M>], from: Option<usize>, back: bool) -> Option<usize> {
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

/// The entry that these words lead to: one that begins with them, else one with such a word, else one
/// that has them anywhere.
pub(super) fn leads_to<M>(items: &[Item<M>], typed: &str) -> Option<usize> {
    let typed = typed.trim().to_lowercase();
    if typed.is_empty() {
        return None;
    }
    let find = |fits: &dyn Fn(&str) -> bool| {
        items.iter().position(|item| {
            let entry = item.entry();
            entry.is_some_and(|entry| fits(&entry.label.text.to_lowercase()))
        })
    };
    find(&|label| label.starts_with(&typed))
        .or_else(|| find(&|label| label.split(' ').any(|word| word.starts_with(&typed))))
        .or_else(|| find(&|label| label.contains(&typed)))
}

/// What an event does to a menu whose keyboard is on `cursor`. `None` when it is no key.
/// With `initials` the entries have no letters, only the first one of their words.
pub(super) fn step<M>(
    items: &[Item<M>],
    cursor: Option<usize>,
    event: &Event,
    initials: bool,
) -> Option<Step> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modifiers,
        repeat,
        ..
    }) = event
    else {
        return None;
    };
    let entry = |at: usize| items.get(at).and_then(Item::entry);
    let to = |at: Option<usize>| Step::Stay(at.or(cursor));
    let run = |at: Option<usize>| at.map_or(Step::Stay(cursor), Step::Run);
    let does = match key {
        Key::Named(Named::Escape | Named::ContextMenu) => Step::Close,
        Key::Named(Named::F10) if modifiers.shift() => Step::Close,
        // The keys that opened it are still down.
        Key::Named(Named::ArrowDown | Named::ArrowUp) if *repeat && modifiers.alt() => to(None),
        Key::Named(Named::ArrowDown) => to(next(items, cursor, false)),
        Key::Named(Named::ArrowUp) => to(next(items, cursor, true)),
        Key::Named(Named::Home | Named::PageUp) => to(next(items, None, false)),
        Key::Named(Named::End | Named::PageDown) => to(next(items, None, true)),
        Key::Named(Named::Enter | Named::Space) => run(cursor.filter(|at| entry(*at).is_some())),
        Key::Named(Named::ArrowRight) => {
            let opens = |at: &usize| {
                let entry = entry(*at);
                entry.is_some_and(|entry| entry.opens().is_some() || entry.fold() == Some(false))
            };
            run(cursor.filter(opens))
        }
        Key::Named(Named::ArrowLeft) => Step::Back,
        _ => letter(items, cursor, event, initials),
    };
    Some(match does {
        // The key that opened it may still be down.
        Step::Run(_) if *repeat && *key != Key::Named(Named::ArrowRight) => Step::Stay(cursor),
        does => does,
    })
}

/// What a key does to a list below a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Below {
    Step(Step),
    /// It closes, and the key goes on.
    Leave,
}

/// What an event does to a list that stands below a field, which has the letters, the space and
/// the keys that move its caret. `None` when it is not for the list.
pub(super) fn below_field<M>(
    items: &[Item<M>],
    cursor: Option<usize>,
    event: &Event,
    page: usize,
    tab: bool,
) -> Option<Below> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(key),
        modifiers,
        repeat,
        ..
    }) = event
    else {
        return None;
    };
    let entry = |at: &usize| items.get(*at).is_some_and(|item| item.entry().is_some());
    let to = |at: Option<usize>| Some(Below::Step(Step::Stay(at.or(cursor))));
    if *key == Named::Tab && (*modifiers - Modifiers::SHIFT).is_empty() {
        return if tab {
            to(next(items, cursor, modifiers.shift()))
        } else {
            Some(Below::Leave)
        };
    }
    if matches!(key, Named::ArrowUp | Named::ArrowDown) && *modifiers == Modifiers::ALT {
        return Some(Below::Step(Step::Close));
    }
    if !modifiers.is_empty() {
        return None;
    }
    let (at, last) = (cursor.unwrap_or(0), items.len().saturating_sub(1));
    // A heading and a line are passed over, on the way first and at the end of the list back.
    let land = |at: usize, back: bool| {
        if !matches!(items.get(at), Some(Item::Heading(_) | Item::Line)) {
            return Some(at).filter(entry);
        }
        let mut above = (0..at).rev();
        let mut below = at..items.len();
        if back {
            above.find(entry).or_else(|| below.find(entry))
        } else {
            below.find(entry).or_else(|| above.find(entry))
        }
    };
    match key {
        Named::Escape => Some(Below::Step(Step::Close)),
        Named::ArrowDown => to(next(items, cursor, false)),
        Named::ArrowUp => to(next(items, cursor, true)),
        Named::PageDown => to(land(at.saturating_add(page.max(1)).min(last), false)),
        Named::PageUp => to(land(at.saturating_sub(page.max(1)), true)),
        Named::Enter => {
            // The key that opened it may still be down.
            let run = cursor.filter(entry).filter(|_| !repeat);
            let run = run.map_or(Step::Stay(cursor), Step::Run);
            Some(Below::Step(run))
        }
        _ => None,
    }
}

/// Home and End in a list below a field in which they have nothing to do.
pub(super) fn ends<M>(items: &[Item<M>], event: &Event) -> Option<Step> {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return None;
    };
    let back = match key {
        Key::Named(Named::Home) => false,
        Key::Named(Named::End) => true,
        _ => return None,
    };
    let to = next(items, None, back).filter(|_| modifiers.is_empty());
    to.map(|at| Step::Stay(Some(at)))
}

/// The letter of an entry chooses it. Any other leads to the next entry that begins with it.
fn letter<M>(items: &[Item<M>], cursor: Option<usize>, event: &Event, initials: bool) -> Step {
    let Some(pressed) = pressed(event) else {
        return Step::Stay(cursor);
    };
    for letter in [Some(pressed.letter), pressed.latin].into_iter().flatten() {
        let own = items
            .iter()
            .enumerate()
            .filter_map(|(at, item)| match item {
                Item::Entry(entry) if entry.label.letter == Some(letter) => {
                    Some((at, entry.more().depth))
                }
                _ => None,
            });
        // The letters of a submenu that opened in place come before those round it.
        let own = own.min_by_key(|(_, depth)| std::cmp::Reverse(*depth));
        let own = own.map(|(at, _)| at);
        if let Some(at) = own.filter(|_| !initials) {
            return if items[at].entry().is_some() {
                Step::Run(at)
            } else {
                Step::Stay(cursor)
            };
        }
        let begins = |at: &usize| {
            let entry = items[*at].entry();
            entry.is_some_and(|entry| {
                let mut signs = entry.label.text.chars();
                let first = if initials {
                    // A sign before the words, such as the one of a locked tab, is none of them.
                    signs.find(|sign| sign.is_alphanumeric())
                } else {
                    signs.next()
                };
                let first = first.and_then(|first| first.to_lowercase().next());
                first == Some(letter) || entry.also == Some(letter)
            })
        };
        let mut all = (0..items.len()).filter(begins);
        if let (true, Some(at), None) = (initials, all.next(), all.next()) {
            return Step::Run(at);
        }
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
    use iced_core::keyboard::{Location, key};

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
        step(&menu(), cursor, &event, false).expect("a key")
    }

    fn typed(items: &[Item<()>], cursor: Option<usize>, letter: &str) -> Step {
        let event = event(Key::Character(letter.into()), Modifiers::empty());
        step(items, cursor, &event, false).expect("a key")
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
        assert_eq!(step(&menu(), None, &shift, false), Some(Step::Close));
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
        assert_eq!(step(&items, None, &down, false), Some(Step::Stay(None)));
        assert_eq!(next::<()>(&[], None, false), None);
        assert_eq!(next(&[entry("One", true)], Some(0), true), Some(0));
    }

    #[test]
    fn without_letters_the_first_one_of_the_words_counts() {
        let press = |cursor, letter: &str| {
            let event = event(Key::Character(letter.into()), Modifiers::empty());
            step(&menu(), cursor, &event, true)
        };
        assert_eq!(press(None, "o"), Some(Step::Run(1)));
        assert_eq!(press(None, "e"), Some(Step::Stay(Some(4))));
        assert_eq!(press(Some(4), "e"), Some(Step::Stay(Some(6))));
        assert_eq!(press(Some(6), "e"), Some(Step::Stay(Some(4))));
        assert_eq!(press(Some(4), "x"), Some(Step::Stay(Some(4))));
    }

    #[test]
    fn a_sign_before_the_words_is_passed_over_when_their_first_letter_counts() {
        let items = [
            entry("*docs", true),
            entry("(2) Plans", true),
            entry("Music", true),
            entry("...", true),
        ];
        let press = |letter: &str, initials| {
            let event = event(Key::Character(letter.into()), Modifiers::empty());
            step(&items, None, &event, initials)
        };
        assert_eq!(press("d", true), Some(Step::Run(0)));
        assert_eq!(press("2", true), Some(Step::Run(1)));
        assert_eq!(press("p", true), Some(Step::Stay(None)), "only the first");
        assert_eq!(press("m", true), Some(Step::Run(2)));
        assert_eq!(press("d", false), Some(Step::Stay(None)), "as before");
    }
}

//! The letters that reach a control with Alt, as Windows has them.

use std::ops::Range;

use iced_core::Event;
use iced_core::keyboard::{self, Key, Modifiers};

/// A text whose letter is read: `"&Save"` says Save and has the letter s.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marked {
    /// What is shown, without the mark.
    pub text: String,
    /// The letter, small.
    pub letter: Option<char>,
    /// The place of the letter, counted in characters.
    pub(crate) at: Option<usize>,
    /// The parts that a search found, counted in characters. [`Label`](super::Label) shows them.
    pub(crate) found: Vec<Range<usize>>,
}

/// The text as it is, without a letter. For names that a user gave: an `&` in them is no mark.
impl<T: Into<String>> From<T> for Marked {
    fn from(text: T) -> Self {
        Self {
            text: text.into(),
            letter: None,
            at: None,
            found: Vec::new(),
        }
    }
}

pub(crate) fn small(letter: char) -> Option<char> {
    letter.to_lowercase().next()
}

impl Marked {
    /// The first `&` before a letter or a digit marks it, a later one is dropped. `&&` is one `&`,
    /// and so is an `&` before anything else.
    pub fn parse(text: &str) -> Self {
        let mut marked = Self {
            text: String::with_capacity(text.len()),
            letter: None,
            at: None,
            found: Vec::new(),
        };
        let mut rest = text.chars().peekable();
        while let Some(char) = rest.next() {
            if char == '&' {
                match rest.peek() {
                    Some('&') => {
                        rest.next();
                    }
                    Some(next) if next.is_alphanumeric() => {
                        if marked.letter.is_none() {
                            marked.letter = small(*next);
                            marked.at = Some(marked.text.chars().count());
                        }
                        continue;
                    }
                    _ => {}
                }
            }
            marked.text.push(char);
        }
        marked
    }

    fn set(&mut self, at: Option<usize>) {
        self.at = at;
        self.letter = at.and_then(|at| self.text.chars().nth(at)).and_then(small);
    }

    /// The first letter of a word that is still free, else any letter.
    fn free(&self, taken: &[char]) -> Option<usize> {
        let mut inside = false;
        let mut other = None;
        for (at, char) in self.text.chars().enumerate() {
            let starts = !inside;
            inside = char.is_alphanumeric();
            if !inside || small(char).is_none_or(|char| taken.contains(&char)) {
                continue;
            }
            if starts {
                return Some(at);
            }
            other = other.or(Some(at));
        }
        other
    }
}

/// Gives each text a letter of its own, for a menu or a dialog in any language. A marked letter
/// stays, but only the first text that asks for it keeps it. Where no letter is free, an earlier
/// text gives way; where that does not help either, the text has none.
pub fn assign(texts: &[&str]) -> Vec<Marked> {
    let mut all: Vec<_> = texts.iter().map(|text| Marked::parse(text)).collect();
    complete(&mut all.iter_mut().collect::<Vec<_>>());
    all
}

/// [`assign`] for texts whose marks are read already.
pub(crate) fn complete(all: &mut [&mut Marked]) {
    let mut taken = Vec::with_capacity(all.len());
    for one in all.iter_mut() {
        match one.letter {
            Some(letter) if !taken.contains(&letter) => taken.push(letter),
            _ => one.set(None),
        }
    }
    // Those whose letter was chosen here, so that it may change.
    let mut chosen = Vec::new();
    for at in 0..all.len() {
        if all[at].letter.is_some() {
            continue;
        }
        let free = all[at].free(&taken);
        if free.is_some() {
            all[at].set(free);
            taken.extend(all[at].letter);
        } else {
            make_room(all, at, &chosen, &mut taken);
        }
        chosen.push(at);
    }
}

fn make_room(all: &mut [&mut Marked], at: usize, chosen: &[usize], taken: &mut Vec<char>) {
    let wanted: Vec<_> = all[at].text.chars().map(small).collect();
    for (place, letter) in wanted.into_iter().enumerate() {
        let holder = chosen
            .iter()
            .find(|holder| letter.is_some() && all[**holder].letter == letter);
        if let Some(holder) = holder
            && let Some(instead) = all[*holder].free(taken)
        {
            all[*holder].set(Some(instead));
            taken.extend(all[*holder].letter);
            all[at].set(Some(place));
            return;
        }
    }
}

/// Whether the keys are held that go with a letter: Alt, and on a Mac Control and Option, because
/// Option alone writes there. AltGr is Control and Alt on Windows, and it writes too.
pub(super) fn held(modifiers: Modifiers) -> bool {
    held_on(cfg!(target_os = "macos"), modifiers)
}

/// What the tests press together with a letter.
#[cfg(test)]
pub(crate) const HELD: Modifiers = if cfg!(target_os = "macos") {
    Modifiers::ALT.union(Modifiers::CTRL)
} else {
    Modifiers::ALT
};

fn held_on(mac: bool, modifiers: Modifiers) -> bool {
    modifiers.alt() && modifiers.control() == mac && !modifiers.logo()
}

/// A letter that was pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pressed {
    pub letter: char,
    /// What a Latin keyboard has at this place, for one that has other letters.
    pub latin: Option<char>,
    /// With Alt, so it is surely not meant as text.
    pub alt: bool,
}

pub(crate) fn pressed(event: &Event) -> Option<Pressed> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        physical_key,
        modifiers,
        ..
    }) = event
    else {
        return None;
    };
    let alt = held(*modifiers);
    if !alt && !(*modifiers - Modifiers::SHIFT).is_empty() {
        return None;
    }
    let Key::Character(text) = key else {
        return None;
    };
    let mut chars = text.chars();
    let letter = small(chars.next()?).filter(|letter| letter.is_alphanumeric())?;
    chars.next().is_none().then(|| Pressed {
        letter,
        latin: key.to_latin(*physical_key).and_then(small),
        alt,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> (String, Option<char>, Option<usize>) {
        let marked = Marked::parse(text);
        (marked.text, marked.letter, marked.at)
    }

    #[test]
    fn the_mark_is_read() {
        for (text, shown, letter, at) in [
            ("Save", "Save", None, None),
            ("&Save", "Save", Some('s'), Some(0)),
            ("S&kip all", "Skip all", Some('k'), Some(1)),
            ("Ü&ber &uns", "Über uns", Some('b'), Some(1)),
            ("&Über", "Über", Some('ü'), Some(0)),
            ("Copy && &paste", "Copy & paste", Some('p'), Some(7)),
            ("This & that", "This & that", None, None),
            ("End &", "End &", None, None),
            ("", "", None, None),
        ] {
            assert_eq!(read(text), (shown.to_owned(), letter, at), "{text}");
        }
    }

    fn letters(texts: &[&str]) -> Vec<Option<char>> {
        let all = assign(texts);
        for one in &all {
            let at = one.at.and_then(|at| one.text.chars().nth(at));
            assert_eq!(at.and_then(small), one.letter, "{one:?}");
        }
        all.into_iter().map(|one| one.letter).collect()
    }

    #[test]
    fn every_text_gets_a_letter_of_its_own() {
        let got = letters(&["Reply", "Reply all", "Forward", "Rest", "Rest", "Ra"]);
        // No letter of Ra is free, so Reply gives up its first.
        assert_eq!(got, ['p', 'a', 'f', 'e', 's', 'r'].map(Some));
        assert_eq!(letters(&["Ax", "B", "Ab"]), ['x', 'b', 'a'].map(Some));
        assert_eq!(letters(&["A", "B", "Ab"]), [Some('a'), Some('b'), None]);
    }

    #[test]
    fn a_marked_letter_stays_and_a_second_one_changes() {
        let got = letters(&["Search", "&Save", "&Send", ""]);
        assert_eq!(got, [Some('e'), Some('s'), Some('n'), None]);
    }

    #[test]
    fn a_plain_text_has_no_mark() {
        let marked = Marked::from("Tom &Jerry");
        assert_eq!((&*marked.text, marked.letter), ("Tom &Jerry", None));
    }

    #[test]
    fn altgr_and_option_write() {
        let both = Modifiers::ALT | Modifiers::CTRL;
        assert!(held_on(false, Modifiers::ALT) && !held_on(false, both));
        assert!(!held_on(true, Modifiers::ALT) && held_on(true, both));
        assert!(!held_on(false, Modifiers::ALT | Modifiers::LOGO));
    }
}

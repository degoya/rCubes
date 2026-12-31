//! The letters that reach a control with Alt, as Windows has them.

use std::collections::HashMap;
use std::ops::Range;

use iced_core::keyboard::key::{Code, Named, Physical};
use iced_core::keyboard::{self, Key, Modifiers};
use iced_core::{Event, input_method};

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
    fn free(&self, taken: &Taken) -> Option<usize> {
        let mut inside = false;
        let mut other = None;
        for (at, char) in self.text.chars().enumerate() {
            let starts = !inside;
            inside = char.is_alphanumeric();
            if !inside || small(char).is_none_or(|char| !taken.is_free(char)) {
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

/// What became of each small letter. None becomes free again, so a text that finds no other one now
/// never will.
struct Taken {
    /// Looked up for each letter of each text, so without a hash.
    latin: [Letter; 128],
    others: HashMap<char, Letter>,
}

#[derive(Debug, Clone, Copy, Default)]
enum Letter {
    #[default]
    Free,
    /// This text has it and may give it up for another one.
    Holds(usize),
    /// It stays where it is.
    Gone,
}

impl Taken {
    fn get(&self, letter: char) -> Letter {
        let latin = self.latin.get(letter as usize).copied();
        latin.unwrap_or_else(|| self.others.get(&letter).copied().unwrap_or_default())
    }

    fn set(&mut self, letter: char, to: Letter) {
        match self.latin.get_mut(letter as usize) {
            Some(place) => *place = to,
            None => {
                self.others.insert(letter, to);
            }
        }
    }

    fn is_free(&self, letter: char) -> bool {
        matches!(self.get(letter), Letter::Free)
    }
}

/// [`assign`] for texts whose marks are read already.
pub(crate) fn complete(all: &mut [&mut Marked]) {
    let mut taken = Taken {
        latin: [Letter::Free; 128],
        others: HashMap::new(),
    };
    for one in all.iter_mut() {
        match one.letter {
            Some(letter) if taken.is_free(letter) => taken.set(letter, Letter::Gone),
            _ => one.set(None),
        }
    }
    for at in 0..all.len() {
        if all[at].letter.is_some() {
            continue;
        }
        if let Some(free) = all[at].free(&taken) {
            all[at].set(Some(free));
            if let Some(letter) = all[at].letter {
                taken.set(letter, Letter::Holds(at));
            }
        } else {
            make_room(all, at, &mut taken);
        }
    }
}

/// An earlier text gives its letter to this one, for which none is free.
fn make_room(all: &mut [&mut Marked], at: usize, taken: &mut Taken) {
    let letters = all[at].text.chars().map(small).enumerate();
    let found = letters.into_iter().find_map(|(place, letter)| {
        let letter = letter?;
        let Letter::Holds(holder) = taken.get(letter) else {
            return None;
        };
        let instead = all[holder].free(taken);
        if instead.is_none() {
            taken.set(letter, Letter::Gone);
        }
        Some((place, letter, holder, instead?))
    });
    if let Some((place, letter, holder, instead)) = found {
        all[holder].set(Some(instead));
        if let Some(other) = all[holder].letter {
            taken.set(other, Letter::Holds(holder));
        }
        all[at].set(Some(place));
        // Nothing was free for this one, so it keeps the letter.
        taken.set(letter, Letter::Gone);
    }
}

/// Whether the keys are held that go with a letter: Alt, and on a Mac Control and Option, because
/// Option alone writes there. AltGr is Control and Alt on Windows, and it writes too.
pub(crate) fn held(modifiers: Modifiers) -> bool {
    held_on(crate::MAC, modifiers)
}

/// Whether a key with these modifiers writes something. AltGr is Ctrl with Alt in Windows.
pub(crate) fn writes(modifiers: Modifiers) -> bool {
    let rest = modifiers - Modifiers::SHIFT;
    rest.is_empty()
        || rest == Modifiers::CTRL | Modifiers::ALT
        || crate::MAC && rest == Modifiers::ALT
}

/// What the tests press together with a letter.
#[cfg(test)]
pub(crate) const HELD: Modifiers = if crate::MAC {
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

/// The digit of a key, also where the keyboard writes something else with it, as a French one does.
fn digit(place: Physical) -> Option<char> {
    let Physical::Code(code) = place else {
        return None;
    };
    Some(match code {
        Code::Digit0 | Code::Numpad0 => '0',
        Code::Digit1 | Code::Numpad1 => '1',
        Code::Digit2 | Code::Numpad2 => '2',
        Code::Digit3 | Code::Numpad3 => '3',
        Code::Digit4 | Code::Numpad4 => '4',
        Code::Digit5 | Code::Numpad5 => '5',
        Code::Digit6 | Code::Numpad6 => '6',
        Code::Digit7 | Code::Numpad7 => '7',
        Code::Digit8 | Code::Numpad8 => '8',
        Code::Digit9 | Code::Numpad9 => '9',
        _ => return None,
    })
}

/// An input method writes this. The empty one only ends what it showed before.
pub(crate) fn is_written(event: &Event) -> bool {
    match event {
        Event::InputMethod(input_method::Event::Preedit(text, _)) => !text.is_empty(),
        Event::InputMethod(input_method::Event::Commit(_)) => true,
        _ => false,
    }
}

/// What a key may mean: what it writes, what a Latin keyboard has there, and its digit.
pub(crate) fn meant(key: &Key, place: Physical) -> impl Iterator<Item = char> {
    let own = match key {
        Key::Character(text) => {
            let mut chars = text.chars();
            chars.next().filter(|_| chars.next().is_none())
        }
        _ => None,
    };
    let all = [own, key.to_latin(place), digit(place)]
        .into_iter()
        .flatten();
    all.filter(|letter| letter.is_alphanumeric())
        .filter_map(small)
}

/// Whether an event is one that letters after Alt may be waiting for: a key that goes down, Alt that comes
/// up, or what an input method writes.
pub(crate) fn is_for_letters(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(
            keyboard::Event::KeyPressed { .. }
                | keyboard::Event::KeyReleased {
                    key: Key::Named(Named::Alt),
                    ..
                }
        )
    ) || is_written(event)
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

    /// How the letters were chosen before 0.3: right, but with a look at every text before.
    mod before {
        use super::super::{Marked, small};

        /// The first letter of a word that is still free, else any letter.
        fn free(one: &Marked, taken: &[char]) -> Option<usize> {
            let mut inside = false;
            let mut other = None;
            for (at, char) in one.text.chars().enumerate() {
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

        pub fn complete(all: &mut [&mut Marked]) {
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
                let free = free(all[at], &taken);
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
                    && let Some(instead) = free(all[*holder], taken)
                {
                    all[*holder].set(Some(instead));
                    taken.extend(all[*holder].letter);
                    all[at].set(Some(place));
                    return;
                }
            }
        }
    }

    /// Numbers that only seem to be random, the same in each run.
    struct Dice(u64);

    impl Dice {
        fn below(&mut self, end: usize) -> usize {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(self.0 >> 40).unwrap() % end
        }
    }

    #[test]
    fn the_letters_are_the_same_as_before() {
        let signs: Vec<char> = "aAbBcdeEfghijklmnopqrstuvwxyz0189äÄßİıΣσς中文 -/."
            .chars()
            .collect();
        let mut dice = Dice(7);
        let mut ran_out = 0;
        for _ in 0..20_000 {
            // Of few signs the letters run out soon, and earlier texts have to give way.
            let few = 1 + dice.below(signs.len());
            let first = dice.below(signs.len());
            let texts: Vec<String> = (0..dice.below(40))
                .map(|_| {
                    let mut text = String::new();
                    for _ in 0..dice.below(9) {
                        if dice.below(12) == 0 {
                            text.push('&');
                        }
                        text.push(signs[(first + dice.below(few)) % signs.len()]);
                    }
                    text
                })
                .collect();
            let texts: Vec<_> = texts.iter().map(String::as_str).collect();
            let mut old: Vec<_> = texts.iter().map(|text| Marked::parse(text)).collect();
            before::complete(&mut old.iter_mut().collect::<Vec<_>>());
            let new = assign(&texts);
            assert_eq!(new, old, "{texts:?}");
            ran_out += usize::from(new.iter().any(|one| one.letter.is_none()));
        }
        assert!(ran_out > 1000, "only {ran_out} times too few letters");
    }

    #[test]
    fn many_names_have_the_same_letters_as_before() {
        for start in ["Font", "&Colour", "", "Straße"] {
            let texts: Vec<_> = (0..1500).map(|at| format!("{start} {at}")).collect();
            let texts: Vec<_> = texts.iter().map(String::as_str).collect();
            let mut old: Vec<_> = texts.iter().map(|text| Marked::parse(text)).collect();
            before::complete(&mut old.iter_mut().collect::<Vec<_>>());
            assert_eq!(assign(&texts), old);
        }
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

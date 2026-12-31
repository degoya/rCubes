//! What was written in a field, as steps to take back.
//!
//! The text is the program's, and a field only hears with the next view what became of a key. So a step is
//! made then, of the text before and the text after:
//!
//! - What the program makes of a key is a part of that step: capital letters, or nothing at all where it
//!   refuses one.
//! - A text that comes without a key is another text, and so is an empty one in answer to a letter: a
//!   program has taken what was written. Then there is nothing to take back. Only where the letter took the
//!   place of what was marked, that comes back: a program may just have refused the letter.

use std::collections::VecDeque;
use std::time::Duration;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::time::Instant;
use iced_core::{Event, input_method};

use crate::clock::now;

/// So many steps are kept, and so many bytes of text in them. The oldest go first.
const STEPS: usize = 1_000;
const KEPT: usize = 4 * 1024 * 1024;
/// Who writes on after so long begins a new step.
const PAUSE: Duration = Duration::from_secs(2);

/// What changes a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Word,
    Space,
    Back,
    Delete,
    /// Something is put there at once.
    Put,
    /// Something is taken out at once.
    Cut,
}

impl Kind {
    /// What a key or the keyboard of a system changes in a field that has the focus. With `alone` nothing
    /// before belongs to it.
    pub fn of(event: &Event, many_lines: bool, secret: bool) -> Option<Self> {
        Self::on(event, many_lines, secret, crate::MAC)
    }

    fn on(event: &Event, many_lines: bool, secret: bool, mac: bool) -> Option<Self> {
        let written = |text: &str| {
            let last = text.chars().next_back()?;
            // Where the steps of a password end would tell where its blanks are.
            Some(if last.is_whitespace() && !secret {
                Self::Space
            } else {
                Self::Word
            })
        };
        let (key, place, modifiers, text) = match event {
            Event::InputMethod(input_method::Event::Commit(text)) => return written(text),
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                physical_key,
                modifiers,
                text,
                ..
            }) => (key, *physical_key, *modifiers, text),
            _ => return None,
        };
        if modifiers.command() {
            match key.to_latin(place) {
                Some('x') => return Some(Self::Cut),
                Some('v') if !modifiers.alt() => return Some(Self::Put),
                _ => {}
            }
        }
        if mac && modifiers == Modifiers::CTRL {
            // iced makes Backspace and Delete of them there.
            match key.as_ref() {
                Key::Character("h") => return Some(Self::Back),
                Key::Character("d") => return Some(Self::Delete),
                _ => {}
            }
        }
        let much = modifiers.jump() || modifiers.macos_command();
        match key {
            Key::Named(Named::Backspace | Named::Delete) if much => Some(Self::Cut),
            Key::Named(Named::Backspace) => Some(Self::Back),
            Key::Named(Named::Delete) => Some(Self::Delete),
            Key::Named(Named::Enter) => (many_lines && !modifiers.command()).then_some(Self::Put),
            _ => {
                let text = text.as_ref()?;
                written(text).filter(|_| !text.chars().all(char::is_control))
            }
        }
    }

    fn writes(self) -> bool {
        matches!(self, Self::Word | Self::Space | Self::Put)
    }

    /// Whether it goes on with what was done last. A word takes the blanks behind it along.
    fn goes_on(self, last: Self) -> bool {
        match self {
            Self::Put | Self::Cut => false,
            Self::Space => matches!(last, Self::Word | Self::Space),
            _ => self == last,
        }
    }

    /// Both came before the program answered.
    fn with(self, next: Self) -> Self {
        if next.goes_on(self) {
            next
        } else if self.writes() || next.writes() {
            Self::Put
        } else {
            Self::Cut
        }
    }
}

/// Undo as `true`, redo as `false`.
pub(crate) fn turns(event: &Event) -> Option<bool> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        physical_key,
        modifiers,
        ..
    }) = event
    else {
        return None;
    };
    let shift = modifiers.shift();
    if *modifiers - Modifiers::SHIFT != Modifiers::COMMAND {
        return None;
    }
    match key.to_latin(*physical_key)?.to_ascii_lowercase() {
        'z' => Some(!shift),
        'y' if !shift => Some(false),
        _ => None,
    }
}

/// What stood at a place, and what stands there now.
#[derive(Debug)]
pub(crate) struct Change {
    pub at: usize,
    pub old: String,
    pub new: String,
}

impl Change {
    /// What is different, as little as it is.
    pub fn between(old: &str, new: &str) -> Self {
        let same = |(one, other): &(u8, u8)| one == other;
        let mut at = old.bytes().zip(new.bytes()).take_while(same).count();
        while !(old.is_char_boundary(at) && new.is_char_boundary(at)) {
            at -= 1;
        }
        let (rest, more) = (&old[at..], &new[at..]);
        let ends = rest.bytes().rev().zip(more.bytes().rev());
        let mut end = ends.take_while(same).count();
        while !(rest.is_char_boundary(rest.len() - end) && more.is_char_boundary(more.len() - end))
        {
            end -= 1;
        }
        Self {
            at,
            old: rest[..rest.len() - end].to_owned(),
            new: more[..more.len() - end].to_owned(),
        }
    }

    fn kept(&self) -> usize {
        self.old.len() + self.new.len() + size_of::<Self>()
    }
}

/// `E` is where the caret is, as the field knows it.
#[derive(Debug)]
struct Step<E> {
    changes: Vec<Change>,
    before: E,
    after: E,
    /// What was done last. Without it nothing more goes into it.
    open: Option<Kind>,
    since: Instant,
}

impl<E> Step<E> {
    fn kept(&self) -> usize {
        self.changes.iter().map(Change::kept).sum()
    }
}

/// Something was sent, and the program has not answered.
#[derive(Debug)]
enum Wait<E> {
    Written {
        first: Kind,
        last: Kind,
        /// It took away what was marked, or stands alone for another reason.
        alone: bool,
        before: E,
    },
    Turned,
}

#[derive(Debug)]
pub(crate) struct Past<E> {
    /// The text after the last step. Empty as long as nobody wrote.
    text: String,
    done: VecDeque<Step<E>>,
    undone: Vec<Step<E>>,
    kept: usize,
    waits: Option<Wait<E>>,
    /// Undo and redo that came before the program answered.
    pub next: VecDeque<bool>,
}

impl<E> Default for Past<E> {
    fn default() -> Self {
        Self {
            text: String::new(),
            done: VecDeque::new(),
            undone: Vec::new(),
            kept: 0,
            waits: None,
            next: VecDeque::new(),
        }
    }
}

impl<E: Copy + PartialEq> Past<E> {
    /// Whether nothing was written, so that nobody has to compare texts.
    pub fn is_idle(&self) -> bool {
        self.waits.is_none() && self.done.is_empty() && self.undone.is_empty()
    }

    pub fn waits(&self) -> bool {
        self.waits.is_some()
    }

    pub fn can(&self, back: bool) -> bool {
        if back {
            !self.done.is_empty()
        } else {
            !self.undone.is_empty()
        }
    }

    /// This text stands there now. When it is another one there is nothing to take back.
    pub fn stands(&mut self, text: impl FnOnce() -> String) {
        if !self.waits() && !self.is_idle() && self.text != text() {
            *self = Self::default();
        }
    }

    /// The field writes. `text` is what stood there, and `before` where the caret was.
    pub fn writes(&mut self, text: impl FnOnce() -> String, kind: Kind, alone: bool, before: E) {
        self.next.clear();
        self.waits = Some(match self.waits.take() {
            Some(Wait::Written {
                first,
                last,
                alone,
                before,
            }) => Wait::Written {
                first,
                last: last.with(kind),
                alone,
                before,
            },
            // The text is known already.
            Some(Wait::Turned) => Wait::Written {
                first: kind,
                last: kind,
                alone,
                before,
            },
            None => {
                let text = text();
                if self.text != text {
                    *self = Self::default();
                    self.text = text;
                }
                Wait::Written {
                    first: kind,
                    last: kind,
                    alone,
                    before,
                }
            }
        });
    }

    /// The view was built anew with this text.
    pub fn sees(&mut self, text: &str, after: E) {
        if self.is_idle() || self.text == text {
            self.waits = None;
            return;
        }
        let Some(Wait::Written {
            first,
            last,
            alone,
            before,
        }) = self.waits.take()
        else {
            *self = Self::default();
            return;
        };
        if text.is_empty() && last.writes() && !alone {
            *self = Self::default();
            return;
        }
        let change = Change::between(&self.text, text);
        text.clone_into(&mut self.text);
        self.undone.clear();
        self.kept += change.kept();
        let time = now();
        let open = Some(last).filter(|last| !matches!(last, Kind::Put | Kind::Cut));
        if let Some(step) = self.done.back_mut()
            && !alone
            && step.open.is_some_and(|last| first.goes_on(last))
            && step.after == before
            && time.saturating_duration_since(step.since) < PAUSE
        {
            step.changes.push(change);
            (step.after, step.open, step.since) = (after, open, time);
        } else {
            self.done.push_back(Step {
                changes: vec![change],
                before,
                after,
                open,
                since: time,
            });
        }
        while self.done.len() > STEPS || self.kept > KEPT {
            let Some(step) = self.done.pop_front() else {
                break;
            };
            self.kept -= step.kept();
        }
    }

    /// Takes a step back, or does it again. Gives the text that is to stand there, and the caret.
    pub fn turn(&mut self, back: bool, text: &str) -> Option<(String, E)> {
        if self.is_idle() {
            return None;
        }
        if self.text != text {
            *self = Self::default();
            return None;
        }
        let mut step = if back {
            self.done.pop_back()?
        } else {
            self.undone.pop()?
        };
        let mut to = std::mem::take(&mut self.text);
        let mut put = |at: usize, old: &str, new: &str| to.replace_range(at..at + old.len(), new);
        let caret = if back {
            for change in step.changes.iter().rev() {
                put(change.at, &change.new, &change.old);
            }
            step.before
        } else {
            for change in &step.changes {
                put(change.at, &change.old, &change.new);
            }
            step.after
        };
        step.open = None;
        if back {
            self.kept -= step.kept();
            self.undone.push(step);
            if let Some(last) = self.done.back_mut() {
                last.open = None;
            }
        } else {
            self.kept += step.kept();
            self.done.push_back(step);
        }
        self.text.clone_from(&to);
        self.waits = Some(Wait::Turned);
        Some((to, caret))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::pass;

    /// A field and its program in one. The caret is behind what was written.
    #[derive(Default)]
    struct Field {
        past: Past<usize>,
        text: String,
    }

    impl Field {
        fn becomes(&mut self, kind: Kind, to: &str) {
            let (before, text) = (self.text.len(), self.text.clone());
            self.past.writes(|| text, kind, false, before);
            to.clone_into(&mut self.text);
            self.past.sees(&self.text, self.text.len());
        }

        fn write(&mut self, more: &str) {
            for one in more.chars() {
                let kind = if one == ' ' { Kind::Space } else { Kind::Word };
                let to = format!("{}{one}", self.text);
                self.becomes(kind, &to);
            }
        }

        fn turn(&mut self, back: bool) -> &str {
            if let Some((text, _)) = self.past.turn(back, &self.text) {
                self.text = text;
                self.past.sees(&self.text, self.text.len());
            }
            &self.text
        }
    }

    #[test]
    fn a_word_and_its_blanks_are_one_step() {
        let mut field = Field::default();
        field.write("one two  three");
        assert_eq!(field.turn(true), "one two  ");
        assert_eq!(field.turn(true), "one ");
        assert_eq!(field.turn(true), "");
        assert_eq!(field.turn(true), "");
        assert_eq!(field.turn(false), "one ");
        assert_eq!(field.turn(false), "one two  ");
        // What is written now is another way on.
        field.write("x");
        assert!(!field.past.can(false));
        assert_eq!(field.turn(true), "one two  ");
    }

    #[test]
    fn a_pause_and_a_paste_begin_a_step() {
        let mut field = Field::default();
        field.write("ab");
        pass(PAUSE);
        field.write("cd");
        field.becomes(Kind::Put, "abcd-paste");
        field.write("e");
        field.becomes(Kind::Back, "abcd-paste");
        field.becomes(Kind::Back, "abcd-past");
        assert_eq!(field.turn(true), "abcd-pastee");
        assert_eq!(field.turn(true), "abcd-paste");
        assert_eq!(field.turn(true), "abcd");
        assert_eq!(field.turn(true), "ab");
        assert_eq!(field.turn(true), "");
    }

    #[test]
    fn what_the_program_makes_of_a_key_belongs_to_the_step() {
        let mut field = Field::default();
        field.becomes(Kind::Word, "A");
        field.becomes(Kind::Word, "AB");
        // It refuses a key.
        field.becomes(Kind::Word, "AB");
        assert_eq!(field.turn(true), "");
        field.turn(false);
        field.becomes(Kind::Word, "AB");
        assert!(!field.past.can(false));
        assert_eq!(field.turn(true), "");
        // Nothing has changed, so what was taken back is still there.
        field.becomes(Kind::Word, "");
        assert_eq!(field.turn(false), "AB");
    }

    #[test]
    fn another_text_has_no_steps() {
        let mut field = Field::default();
        field.write("ab");
        "other".clone_into(&mut field.text);
        assert_eq!(field.turn(true), "other", "before the view came");
        field.write("x");
        "again".clone_into(&mut field.text);
        field.past.sees("again", 0);
        assert!(!field.past.can(true));
        // A program that takes the text with a comma.
        field.write("bc");
        field.becomes(Kind::Word, "");
        assert!(!field.past.can(true));
        // Who empties it himself gets it back.
        field.write("bc");
        field.becomes(Kind::Cut, "");
        assert_eq!(field.turn(true), "bc");
    }

    #[test]
    fn on_a_mac_ctrl_h_and_ctrl_d_delete() {
        let press = |key: &str, modifiers| {
            let key = Key::Character(key.into());
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: keyboard::key::Physical::Unidentified(
                    keyboard::key::NativeCode::Unidentified,
                ),
                location: keyboard::Location::Standard,
                modifiers,
                text: Some("\u{8}".into()),
                repeat: false,
            })
        };
        let kind = |key, modifiers, mac| Kind::on(&press(key, modifiers), true, false, mac);
        assert_eq!(kind("h", Modifiers::CTRL, true), Some(Kind::Back));
        assert_eq!(kind("d", Modifiers::CTRL, true), Some(Kind::Delete));
        assert_eq!(kind("h", Modifiers::CTRL, false), None);
        let more = Modifiers::CTRL | Modifiers::SHIFT;
        assert_eq!(kind("h", more, true), None);
    }

    #[test]
    fn it_does_not_grow_for_ever() {
        let mut field = Field::default();
        for at in 0..STEPS + 10 {
            field.becomes(Kind::Put, &format!("{at}"));
        }
        assert_eq!(field.past.done.len(), STEPS);
        let long = "x".repeat(KEPT / 3);
        for _ in 0..5 {
            field.becomes(Kind::Put, &long);
            field.becomes(Kind::Cut, "");
        }
        assert!(field.past.kept <= KEPT);
        let sum: usize = field.past.done.iter().map(Step::kept).sum();
        assert_eq!(field.past.kept, sum);
        field.becomes(Kind::Put, &"y".repeat(KEPT + 1));
        assert!(!field.past.can(true), "more than there is room for");
        assert_eq!(field.past.kept, 0);
    }

    #[test]
    fn letters_of_several_bytes_stay_whole() {
        for (old, new) in [
            ("ä", "ö"),
            ("aä", "aäö"),
            ("xäx", "xöx"),
            ("", "€"),
            ("aa", "aaa"),
        ] {
            let change = Change::between(old, new);
            let mut text = old.to_owned();
            text.replace_range(change.at..change.at + change.old.len(), &change.new);
            assert_eq!(text, new);
        }
    }
}

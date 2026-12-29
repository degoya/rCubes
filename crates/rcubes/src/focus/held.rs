//! Keeps a key that is still held from what got the focus since it went down.

use iced_core::keyboard::{self, Key, key, key::Named};
use iced_core::{Event, window};

use super::walk::{Run, Survey, Who};

/// The key that went down last, and what had the focus then. Enter that chose something in a menu
/// would else also answer the question that opens, and a letter write into its field.
#[derive(Debug, Default)]
pub(super) struct Held {
    key: Option<(Key, key::Physical)>,
    on: Option<Spot>,
}

#[derive(Debug, PartialEq, Eq)]
struct Spot {
    area: Option<u64>,
    who: Who,
    /// Its number in the area, for fields without a name.
    at: Option<usize>,
}

impl Spot {
    fn of(run: Run<'_>) -> Option<Self> {
        let survey = Survey::of(run);
        let (zone, seen) = survey.focused()?;
        let nameless = seen.who == Who::Field(None);
        Some(Self {
            area: zone.key,
            who: seen.who.clone(),
            at: zone.focused().filter(|_| nameless),
        })
    }
}

impl Held {
    /// Notes a key that goes down. Whether it is only the repeat of one that something else had.
    pub fn is_late(&mut self, event: &Event, run: Run<'_>) -> bool {
        match event {
            // Its end does not arrive then.
            Event::Window(window::Event::Unfocused) => self.forget(),
            Event::Keyboard(keyboard::Event::KeyReleased {
                key, physical_key, ..
            }) if self.is(key, *physical_key) => self.forget(),
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                physical_key,
                repeat,
                ..
            }) if matches!(
                key,
                Key::Character(_) | Key::Named(Named::Enter | Named::Space)
            ) =>
            {
                let now = Spot::of(run);
                if *repeat {
                    return now.is_some() && !(self.is(key, *physical_key) && self.on == now);
                }
                *self = Self {
                    key: Some((key.clone(), *physical_key)),
                    on: now,
                };
            }
            _ => {}
        }
        false
    }

    /// Nothing had the key that went down.
    pub fn forget(&mut self) {
        *self = Self::default();
    }

    /// With Shift the same key gives another letter.
    fn is(&self, key: &Key, physical: key::Physical) -> bool {
        let known = matches!(physical, key::Physical::Code(_));
        let same = |(own, place): &(Key, key::Physical)| own == key || known && *place == physical;
        self.key.as_ref().is_some_and(same)
    }
}

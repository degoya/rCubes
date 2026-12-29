//! The times that a field offers.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::Font;
use iced_core::text::Renderer;

use super::{DAY, Time, Times};
use crate::Element;
use crate::float::{Entry, Item, finish};
use crate::input::{List, Opens};
use crate::look::{self, Letters};
use crate::theme::Density;

/// Where the list begins without a time in the field, as a working day does.
const MORNING: Time = Time(8 * 60);

/// Which times the list below a [`field`](super::field) has, made by [`offers`].
pub struct Offers<'a, Message> {
    step: u32,
    least: Time,
    most: Time,
    at: Option<Time>,
    on_choose: Option<Rc<dyn Fn(Time) -> Message + 'a>>,
    look: Option<look::Offers>,
}

/// Every half hour of the day. The list begins with the time in the field and goes round at
/// midnight, so what is near stands at the top. Without a time in the field it begins at 8:00.
///
/// The time in the field has a tick when it is one of those in the list.
pub fn offers<'a, Message>() -> Offers<'a, Message> {
    Offers {
        step: 30,
        least: Time::MIN,
        most: Time::MAX,
        at: None,
        on_choose: None,
        look: None,
    }
}

impl<'a, Message> Offers<'a, Message> {
    /// So many minutes from one time to the next, else 30. It is ignored when it is 0.
    #[must_use]
    pub fn step(mut self, minutes: u32) -> Self {
        if minutes > 0 {
            self.step = minutes;
        }
        self
    }

    /// The first time, from which the steps go on, such as the start for a field with the end. With
    /// a first or a last time the list stands in order and does not go round.
    #[must_use]
    pub fn least(mut self, time: Time) -> Self {
        self.least = time;
        self
    }

    /// The last time, which is in the list when a step leads to it. When it is before the
    /// [`least`](Self::least), the list goes over midnight, such as from 22:00 to 6:00.
    #[must_use]
    pub fn most(mut self, time: Time) -> Self {
        self.most = time;
        self
    }

    /// Where the list begins while the field has no time, else at 8:00. A list with a first or a
    /// last time stands in order and has the nearest one in sight, without this the first one.
    #[must_use]
    pub fn at(mut self, time: Time) -> Self {
        self.at = Some(time);
        self
    }

    /// The time that somebody took from the list. A field needs it only to tell a chosen time from a
    /// typed one: then the choice comes here and not to `on_input`, and the program writes the text.
    #[must_use]
    pub fn on_choose(mut self, on_choose: impl Fn(Time) -> Message + 'a) -> Self {
        self.on_choose = Some(Rc::new(on_choose));
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Offers) -> Self {
        self.look = Some(look);
        self
    }

    /// Whether the button lies in the field.
    pub(crate) fn is_inside(&self) -> bool {
        let look = self.look.as_ref();
        look.is_none_or(|look| look.opener.beside.is_none())
    }

    /// Whether it begins with what is near, because it has no first and no last time.
    fn goes_round(&self) -> bool {
        (self.least, self.most) == (Time::MIN, Time::MAX)
    }

    /// Which one of a list in order is to be in sight. A program with a look of its own has the
    /// first one there, unless it said where the list begins.
    fn near(&self, times: &[Time], typed: Option<Time>, usual: bool) -> Option<usize> {
        let at = match typed {
            Some(typed) => usual.then_some(typed),
            None => self.at,
        };
        let at = at.filter(|_| !self.goes_round())?;
        let far = |time: &Time| time.after(at).min(at.after(*time));
        (0..times.len()).min_by_key(|one| far(&times[*one]))
    }

    /// All times in the order of the list.
    pub(super) fn times(&self, typed: Option<Time>) -> Vec<Time> {
        let span = self.most.after(self.least);
        let steps = (0..=span).step_by(self.step as usize);
        let mut all: Vec<_> = steps.map(|by| Time((self.least.0 + by) % DAY)).collect();
        if self.goes_round() {
            let near = typed.or(self.at).unwrap_or(MORNING).0 / self.step;
            all.rotate_left(near as usize);
        }
        all
    }
}

/// The field with its button, and the times while they are open.
pub(crate) fn opens<'a, Message, R>(
    content: Element<'a, Message, R>,
    (who, label): (u64, String),
    text: &str,
    on_input: Option<Rc<dyn Fn(String) -> Message + 'a>>,
    (times, mut offers): (Times, Offers<'a, Message>),
    density: Density,
    framed: Rc<Cell<bool>>,
) -> Opens<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    let usual = offers.look.is_none();
    let look = offers.look.take();
    let look = look.unwrap_or_else(|| look::Offers::usual(density));
    let typed = times.read(text);
    let enabled = on_input.is_some();
    let letters = look.menu.letters == Letters::Always;
    let items = move || {
        let Some(on_input) = &on_input else {
            return (Vec::new(), None);
        };
        let entry = |time: Time| {
            let words = times.write(time);
            let message = match &offers.on_choose {
                Some(on_choose) => on_choose(time),
                None => on_input(words.clone()),
            };
            let chosen = typed == Some(time);
            if letters {
                Item::from(Entry::new(words, Some(message)).checked(chosen))
            } else {
                // The 9 of 09:00.
                let hour = char::from_digit(time.hour(), 10);
                Entry::value(words, chosen, message).also(hour).into()
            }
        };
        let times = offers.times(typed);
        let near = offers.near(&times, typed, usual);
        let items = times.into_iter().map(entry).collect();
        (if letters { finish(items) } else { items }, near)
    };
    let list = List::new(items, look.menu, look.most, usual);
    Opens::new(content, who, label, enabled, look.opener, framed).list(list)
}

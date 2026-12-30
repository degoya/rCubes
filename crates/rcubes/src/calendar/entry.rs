//! What stands in a calendar, and where in its days.

use crate::date::Day;
use crate::icon::Glyph;
use crate::theme::Rgb;
use crate::time::Time;

/// The minutes of a day.
pub(super) const DAY: i32 = 24 * 60;

/// A day and a time on the clock that the calendar shows. It knows no time zone: the program makes it
/// of its own type and back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[expect(missing_docs, reason = "the names say it")]
pub struct Moment {
    pub day: Day,
    pub time: Time,
}

impl Moment {
    /// The midnight with which a day begins.
    pub fn midnight(day: Day) -> Self {
        let time = Time::MIN;
        Self { day, time }
    }

    /// So many minutes later on the clock, or earlier below 0.
    #[must_use]
    pub fn plus_minutes(self, minutes: i32) -> Self {
        let all = self.minute().saturating_add(minutes);
        Self {
            day: self.day.plus_days(all.div_euclid(DAY)),
            time: self.time.plus_minutes(minutes),
        }
    }

    /// The minute of its day.
    pub(super) fn minute(self) -> i32 {
        (self.time.hour() * 60 + self.time.minute()) as i32
    }

    /// How many minutes the clock goes on from another one to this.
    pub(super) fn since(self, other: Self) -> i32 {
        between(other.day, self.day) * DAY + self.minute() - other.minute()
    }
}

/// How many days it is from one to another.
pub(super) fn between(from: Day, to: Day) -> i32 {
    to.number() - from.number()
}

/// How the time of an event counts. Its block says it with the edge and never with the colour alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Held {
    /// It takes no time: without an edge.
    Free,
    /// Perhaps: a broken edge.
    Tentative,
    /// The usual: an edge at the left.
    #[default]
    Busy,
    /// Somewhere else: an edge at both sides.
    Away,
    /// Work at another place: two thin edges.
    Elsewhere,
}

/// Something in the calendar. The program keeps it and makes it with [`Entry::new`] or
/// [`Entry::days`], and sets the rest where it differs.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[expect(clippy::struct_excessive_bools, reason = "each can be true at once")]
pub struct Entry<Key> {
    /// What the program knows it by. One of a series needs its own.
    pub key: Key,
    /// What it is, as it is read, such as with "Cancelled:" before it. Empty for one without a name.
    pub title: String,
    /// Where it is, or empty.
    pub place: String,
    /// When it begins, on the clock that shows.
    pub from: Moment,
    /// When it ends. That moment is not part of it.
    pub to: Moment,
    /// It takes whole days and no hours.
    pub whole: bool,
    /// How many minutes it really lasts. In a night in which the clocks change that is not what lies
    /// between `from` and `to`. `None` when it is.
    pub lasts: Option<u32>,
    /// Its calendar, by the number in those that were given, see
    /// [`Calendar::calendars`](super::Calendar::calendars).
    pub calendar: usize,
    /// A colour of its own, else that of its calendar.
    pub color: Option<Rgb>,
    /// How its time counts.
    pub held: Held,
    /// Nobody has answered it yet: it has a broken border.
    pub asked: bool,
    /// It was called off: only its outline stands there.
    pub cancelled: bool,
    /// It cannot be moved, renamed or deleted here.
    pub locked: bool,
    /// Icons at its right end, such as for a series. The last ones go first where there is no room.
    pub signs: Vec<Glyph>,
    /// What else there is to say to whoever does not see it, such as what the icons mean.
    pub description: Option<String>,
}

impl<Key> Entry<Key> {
    /// One from a moment to another.
    pub fn new(key: Key, title: impl Into<String>, from: Moment, to: Moment) -> Self {
        Self {
            key,
            title: title.into(),
            place: String::new(),
            from,
            to: to.max(from),
            whole: false,
            lasts: None,
            calendar: 0,
            color: None,
            held: Held::default(),
            asked: false,
            cancelled: false,
            locked: false,
            signs: Vec::new(),
            description: None,
        }
    }

    /// One that takes whole days, from the first to the last, both of them in it.
    pub fn days(key: Key, title: impl Into<String>, first: Day, last: Day) -> Self {
        let to = last.max(first).plus_days(1);
        let mut entry = Self::new(key, title, Moment::midnight(first), Moment::midnight(to));
        entry.whole = true;
        entry
    }

    /// How many minutes it lasts.
    fn length(&self) -> i32 {
        let shown = self.to.since(self.from);
        self.lasts
            .map_or(shown, |lasts| i32::try_from(lasts).unwrap_or(i32::MAX))
    }

    /// Whether it stands over the hours: whole days, or a day long and longer.
    pub fn is_bar(&self) -> bool {
        self.whole || self.length() >= DAY
    }

    /// The last day that it touches; an end at midnight is the day before's.
    pub fn last_day(&self) -> Day {
        let last = if self.to > self.from && self.to.minute() == 0 {
            self.to.day.plus_days(-1)
        } else {
            self.to.day
        };
        last.max(self.from.day)
    }

    /// Whether it touches a day.
    pub(super) fn is_on(&self, day: Day) -> bool {
        self.from.day <= day && day <= self.last_day()
    }

    /// The minutes of `day` that it takes; `None` on a day that it does not touch. An hour that comes
    /// twice or never makes the end stand before the start, or on it: it is as long as it lasts.
    pub(super) fn minutes_on(&self, day: Day) -> Option<(i32, i32)> {
        if !self.is_on(day) {
            return None;
        }
        let start = if day == self.from.day {
            self.from.minute()
        } else {
            0
        };
        let end = if day == self.to.day {
            self.to.minute()
        } else {
            DAY
        };
        let end = if self.from.day == self.to.day && end <= start {
            start.saturating_add(self.length())
        } else {
            end
        };
        Some((start, end.clamp(start, DAY)))
    }

    /// The first and the last of the columns `days` that it touches, -1 and their number for before
    /// and after them; the last before the first when it touches none.
    pub(super) fn columns(&self, days: &[Day]) -> (i32, i32) {
        let (first, last) = (self.from.day, self.last_day());
        // The days are in their order.
        let from = days.partition_point(|day| *day < first) as i32;
        let to = days.partition_point(|day| *day <= last) as i32 - 1;
        if to < from {
            return (0, -1);
        }
        let before = days.first().is_some_and(|day| first < *day);
        let after = days.last().is_some_and(|day| last > *day);
        (
            if before { -1 } else { from },
            if after { to + 1 } else { to },
        )
    }

    /// This one so many days and minutes later, and its end another `longer` minutes late.
    pub(super) fn moved(&self, days: i32, minutes: i32, longer: i32) -> Self
    where
        Key: Clone,
    {
        let minutes = days.saturating_mul(DAY).saturating_add(minutes);
        let from = self.from.plus_minutes(minutes);
        let to = self.to.plus_minutes(minutes.saturating_add(longer));
        Self {
            from,
            to: to.max(from),
            lasts: None,
            ..self.clone()
        }
    }

    /// Where it stands among those of a day: whole days first, then by time; what began before stands
    /// first.
    pub(super) fn order(&self, day: Day) -> (bool, i32) {
        let from = if self.from.day == day {
            self.from.minute()
        } else {
            0
        };
        (!self.is_bar(), from)
    }
}

/// A part of the calendar for something new: hours of a day, or whole days.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Slot {
    /// The first day.
    pub first: Day,
    /// The last one, which is in it. With hours it is the first.
    pub last: Day,
    /// The minutes of the day from which to which, up to 1440; `None` for whole days.
    pub minutes: Option<(u32, u32)>,
    /// The number of the calendar in whose column it is, where each has its own.
    pub calendar: Option<usize>,
}

impl Slot {
    /// A whole day.
    pub fn day(day: Day) -> Self {
        Self {
            first: day,
            last: day,
            minutes: None,
            calendar: None,
        }
    }

    /// Hours of a day, in minutes from midnight up to 1440.
    pub fn hours(day: Day, from: u32, to: u32) -> Self {
        Self {
            minutes: Some((from.min(1440), to.clamp(from.min(1440), 1440))),
            ..Self::day(day)
        }
    }

    /// Its begin; of whole days the midnight of the first.
    pub fn from(&self) -> Moment {
        let from = self.minutes.map_or(0, |(from, _)| from);
        Moment::midnight(self.first).plus_minutes(from as i32)
    }

    /// Its end, which is not part of it; of whole days the midnight after the last.
    pub fn to(&self) -> Moment {
        let to = self.minutes.map_or(1440, |(_, to)| to);
        Moment::midnight(self.last).plus_minutes(to as i32)
    }

    /// Whether a day is in it.
    pub(super) fn has(&self, day: Day) -> bool {
        self.first <= day && day <= self.last
    }

    pub(super) fn span(&self) -> Option<(i32, i32)> {
        let (from, to) = self.minutes?;
        Some((from as i32, to as i32))
    }

    pub(super) fn with(day: Day, (from, to): (i32, i32)) -> Self {
        Self::hours(day, from.max(0) as u32, to.max(0) as u32)
    }
}

/// What is chosen: events or a place for a new one, never both.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Chosen<Key> {
    /// Nothing.
    #[default]
    Nothing,
    /// These events. The first one leads: the keys are on it.
    Events(Vec<Key>),
    /// Hours or days.
    Slot(Slot),
}

impl<Key> Chosen<Key> {
    /// The chosen events, or none.
    pub fn events(&self) -> &[Key] {
        match self {
            Self::Events(keys) => keys,
            _ => &[],
        }
    }

    /// The chosen hours or days.
    pub fn slot(&self) -> Option<Slot> {
        match self {
            Self::Slot(slot) => Some(*slot),
            _ => None,
        }
    }
}

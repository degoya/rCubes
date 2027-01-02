//! The views, and the days that each of them shows.

use crate::date::{Day, Weekday};

/// What a calendar shows at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum View {
    /// So many days beside each other over their hours, from the day of the calendar on. One of them
    /// is a day alone.
    Days(u8),
    /// The days of a week that are worked, over their hours. A week without one shows all of them.
    WorkWeek,
    /// A week over its hours.
    #[default]
    Week,
    /// The whole weeks of a month, one below the other.
    Month,
    /// The days of a month that have events, with a row for each of them.
    List,
    /// One day from left to right, with a row for each calendar and for each of the
    /// [people](super::Calendar::people), so that free time in all of them is seen at once.
    Plan,
}

impl View {
    /// Whether the days stand over their hours.
    pub fn has_hours(self) -> bool {
        !matches!(self, Self::Month | Self::List | Self::Plan)
    }

    /// Whether a place has hours, over each other or beside each other.
    pub(super) fn has_times(self) -> bool {
        self.has_hours() || self == Self::Plan
    }

    /// The first and the last day that it shows with `day`, so that a program knows which events to
    /// read. `first` begins a week, and `works` says which days are worked.
    pub fn span(self, day: Day, first: Weekday, works: impl Fn(Day) -> bool) -> (Day, Day) {
        self.ends(day, first, &works)
    }

    fn ends(self, day: Day, first: Weekday, works: &dyn Fn(Day) -> bool) -> (Day, Day) {
        let week = |day: Day| day.plus_days(-day.days_into(first));
        match self {
            Self::Days(count) => (day, day.plus_days(i32::from(count.max(1)) - 1)),
            Self::Plan => (day, day),
            Self::WorkWeek => {
                let days = self.days(day, first, works);
                let ends = days.first().zip(days.last());
                ends.map_or((day, day), |(first, last)| (*first, *last))
            }
            Self::Week => (week(day), week(day).plus_days(6)),
            Self::Month => (
                week(day.first_of_month()),
                week(day.last_of_month()).plus_days(6),
            ),
            Self::List => (day.first_of_month(), day.last_of_month()),
        }
    }

    /// All days that it shows, in their order. Only a week of work leaves some out.
    pub fn days(self, day: Day, first: Weekday, works: impl Fn(Day) -> bool) -> Vec<Day> {
        let (from, to) = match self {
            Self::WorkWeek => Self::Week.ends(day, first, &works),
            view => view.ends(day, first, &works),
        };
        let mut days: Vec<Day> = (from.number()..=to.number())
            .filter_map(Day::of_number)
            .collect();
        if self == Self::WorkWeek && days.iter().any(|day| works(*day)) {
            days.retain(|day| works(*day));
        }
        days
    }

    /// The day after which it shows what comes next, or what was before: a day, a week or a month on.
    #[must_use]
    pub fn step(self, day: Day, forward: bool) -> Day {
        let by = if forward { 1 } else { -1 };
        match self {
            Self::Days(count) => day.plus_days(by * i32::from(count.max(1))),
            Self::Plan => day.plus_days(by),
            Self::WorkWeek | Self::Week => day.plus_days(7 * by),
            // The 31st of a month without one is its last.
            Self::Month | Self::List => day.plus_months(by),
        }
    }
}

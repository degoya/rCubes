//! Days of the calendar, as far as a month to choose from needs them.

/// A day of the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[expect(missing_docs, reason = "the names say it")]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    /// All of them, from Monday on. `weekday as usize` is the place in here.
    pub const ALL: [Self; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];
}

/// Which week of a year is its first one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WeekRule {
    /// The first with at least four days in the year, as ISO 8601 and most of Europe count.
    #[default]
    FourDays,
    /// The one with 1 January, as in the United States.
    FirstDay,
    /// The first that lies in the year as a whole.
    FullWeek,
}

/// A day from 1 January 1 to 31 December 9999, in the calendar of today also for the time before
/// 1582. It knows no hours and no time zone. A program makes one of its own date type and back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day {
    // In this order, because the order of the days is made of it.
    year: i32,
    month: u32,
    day: u32,
}

/// The days of 400 years, after which everything begins again, also the weekdays.
const ERA: i32 = 146_097;

impl Day {
    /// The first day there is.
    pub const MIN: Self = Self {
        year: 1,
        month: 1,
        day: 1,
    };
    /// The last one.
    pub const MAX: Self = Self {
        year: 9999,
        month: 12,
        day: 31,
    };

    /// `None` when there is no such day, such as 30 February.
    pub const fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        let is_month =
            Self::MIN.year <= year && year <= Self::MAX.year && 1 <= month && month <= 12;
        if is_month && 1 <= day && day <= Self::days_in(year, month) {
            Some(Self { year, month, day })
        } else {
            None
        }
    }

    /// The year, with all of its digits.
    pub fn year(self) -> i32 {
        self.year
    }

    /// The month, 1 to 12.
    pub fn month(self) -> u32 {
        self.month
    }

    /// The day of the month, from 1.
    pub fn day(self) -> u32 {
        self.day
    }

    /// How many days a month has.
    const fn days_in(year: i32, month: u32) -> u32 {
        let leaps = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        match month {
            2 if leaps => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    /// How many days it is after [`Day::MIN`].
    pub(super) fn number(self) -> i32 {
        // The year is taken from March on, so that the day of a leap year comes last. Every five
        // months from there have 153 days.
        let (month, day) = (self.month as i32, self.day as i32);
        let (year, month) = if month > 2 {
            (self.year, month - 3)
        } else {
            (self.year - 1, month + 9)
        };
        // The days from 1 March of the year 0 to `MIN`.
        const BEFORE: i32 = 306;
        365 * year + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + day - 1 - BEFORE
    }

    /// The day so many days after [`Day::MIN`].
    pub(super) fn of_number(number: i32) -> Option<Self> {
        if !(0..=Self::MAX.number()).contains(&number) {
            return None;
        }
        let days = number + 306;
        let (era, day) = (days / ERA, days % ERA);
        let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
        let day = day - (365 * year + year / 4 - year / 100);
        let month = (5 * day + 2) / 153;
        let day = day - (153 * month + 2) / 5 + 1;
        let (over, month) = if month < 10 {
            (0, month + 3)
        } else {
            (1, month - 9)
        };
        Self::new(era * 400 + year + over, month as u32, day as u32)
    }

    /// The day of the week.
    pub fn weekday(self) -> Weekday {
        // `MIN` is a Monday.
        Weekday::ALL[(self.number() % 7) as usize]
    }

    /// So many days later, or earlier below 0. It stops at [`Day::MIN`] and [`Day::MAX`].
    #[must_use]
    pub fn plus_days(self, days: i32) -> Self {
        let number = self.number().saturating_add(days);
        let end = if days < 0 { Self::MIN } else { Self::MAX };
        Self::of_number(number).unwrap_or(end)
    }

    /// The same day so many months later, or earlier below 0. In a shorter month it is the last
    /// one. It stops at [`Day::MIN`] and [`Day::MAX`].
    #[must_use]
    pub fn plus_months(self, months: i32) -> Self {
        let all = (self.year * 12 + self.month as i32 - 1).saturating_add(months);
        let (year, month) = (all.div_euclid(12), all.rem_euclid(12) as u32 + 1);
        let day = self.day.min(Self::days_in(year, month));
        let end = if months < 0 { Self::MIN } else { Self::MAX };
        Self::new(year, month, day).unwrap_or(end)
    }

    /// The first day of its month.
    #[must_use]
    pub fn first_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    /// The last day of its month.
    #[must_use]
    pub fn last_of_month(self) -> Self {
        Self {
            day: Self::days_in(self.year, self.month),
            ..self
        }
    }

    /// The number of the week it lies in, where weeks begin with `first`.
    pub fn week(self, first: Weekday, rule: WeekRule) -> u32 {
        Self::week_from(self.number() - self.days_into(first), rule)
    }

    /// How many days its week has before it.
    pub(super) fn days_into(self, first: Weekday) -> i32 {
        (self.weekday() as i32 - first as i32).rem_euclid(7)
    }

    /// The number of the week that begins on the day with this number.
    pub(super) fn week_from(start: i32, rule: WeekRule) -> u32 {
        // This day of the week says to which year it belongs.
        let by = match rule {
            WeekRule::FourDays => 3,
            WeekRule::FirstDay => 6,
            WeekRule::FullWeek => 0,
        };
        let decides = start + by;
        // The years before and after all of them have their weeks as well.
        const YEAR_BEFORE: i32 = 366;
        let new_year = match Self::of_number(decides) {
            Some(day) => Self {
                month: 1,
                day: 1,
                ..day
            }
            .number(),
            None if decides < 0 => -YEAR_BEFORE,
            None => Self::MAX.number() + 1,
        };
        (decides - new_year) as u32 / 7 + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: i32, month: u32, day: u32) -> Day {
        Day::new(year, month, day).unwrap_or_else(|| panic!("no {year}-{month}-{day}"))
    }

    #[test]
    fn only_days_that_there_are() {
        for (year, month, last) in [
            (2027, 2, 28),
            (2028, 2, 29),
            (1900, 2, 28),
            (2000, 2, 29),
            (2100, 2, 28),
            (2027, 4, 30),
            (2027, 12, 31),
        ] {
            assert_eq!(day(year, month, 1).last_of_month().day(), last);
            assert_eq!(Day::new(year, month, last + 1), None);
        }
        for (year, month, day) in [
            (0, 1, 1),
            (10_000, 1, 1),
            (2027, 0, 1),
            (2027, 13, 1),
            (2027, 1, 0),
        ] {
            assert_eq!(Day::new(year, month, day), None);
        }
    }

    #[test]
    fn every_day_follows_the_one_before() {
        let (mut now, mut weekday) = (Day::MIN, 0);
        for number in 0..=Day::MAX.number() {
            assert_eq!(now.number(), number);
            assert_eq!(Day::of_number(number), Some(now));
            assert_eq!(now.weekday() as usize, weekday);
            weekday = (weekday + 1) % 7;
            let Day { year, month, day } = now;
            now = Day::new(year, month, day + 1)
                .or(Day::new(year, month + 1, 1))
                .or(Day::new(year + 1, 1, 1))
                .unwrap_or(now);
        }
        assert_eq!(now, Day::MAX);
        assert_eq!(Day::of_number(-1), None);
        assert_eq!(Day::of_number(Day::MAX.number() + 1), None);
    }

    #[test]
    fn known_weekdays() {
        for ((year, month, of), weekday) in [
            ((1969, 7, 20), Weekday::Sunday),
            ((2000, 1, 1), Weekday::Saturday),
            ((2000, 2, 29), Weekday::Tuesday),
            ((2026, 12, 29), Weekday::Tuesday),
            ((2027, 3, 24), Weekday::Wednesday),
        ] {
            assert_eq!(day(year, month, of).weekday(), weekday);
        }
    }

    #[test]
    fn it_goes_on_over_the_ends_of_months_and_years() {
        assert_eq!(day(2027, 12, 31).plus_days(1), day(2028, 1, 1));
        assert_eq!(day(2028, 3, 1).plus_days(-1), day(2028, 2, 29));
        assert_eq!(day(2027, 1, 31).plus_months(1), day(2027, 2, 28));
        assert_eq!(day(2027, 1, 15).plus_months(-1), day(2026, 12, 15));
        assert_eq!(day(2028, 2, 29).plus_months(12), day(2029, 2, 28));
        assert_eq!(day(2028, 2, 29).plus_months(-48), day(2024, 2, 29));
        for far in [i32::MIN, i32::MAX] {
            let end = if far < 0 { Day::MIN } else { Day::MAX };
            assert_eq!(day(2027, 3, 24).plus_days(far), end);
            assert_eq!(day(2027, 3, 24).plus_months(far), end);
        }
        assert_eq!(Day::MIN.plus_months(-1), Day::MIN);
        assert_eq!(Day::MAX.plus_months(1), Day::MAX);
    }

    #[test]
    fn weeks_at_the_turn_of_the_year() {
        use WeekRule::{FirstDay, FourDays, FullWeek};
        use Weekday::{Monday, Sunday};
        for ((year, month, of), first, rule, week) in [
            // As ISO 8601 has them.
            ((2020, 12, 31), Monday, FourDays, 53),
            ((2021, 1, 3), Monday, FourDays, 53),
            ((2021, 1, 4), Monday, FourDays, 1),
            ((2024, 12, 30), Monday, FourDays, 1),
            ((2026, 12, 31), Monday, FourDays, 53),
            ((2027, 1, 3), Monday, FourDays, 53),
            ((2028, 1, 1), Monday, FourDays, 52),
            ((2027, 3, 24), Monday, FourDays, 12),
            // As in the United States.
            ((2027, 1, 1), Sunday, FirstDay, 1),
            ((2026, 12, 27), Sunday, FirstDay, 1),
            ((2027, 1, 3), Sunday, FirstDay, 2),
            ((2027, 1, 1), Monday, FullWeek, 52),
            ((2027, 1, 4), Monday, FullWeek, 1),
            ((9999, 12, 31), Monday, FourDays, 52),
            ((1, 1, 1), Sunday, FourDays, 1),
            ((1, 1, 1), Sunday, FirstDay, 1),
            // The week before the first Sunday belongs to the year before.
            ((1, 1, 6), Sunday, FullWeek, 53),
            ((1, 1, 7), Sunday, FullWeek, 1),
            ((9999, 12, 31), Monday, FirstDay, 1),
        ] {
            let day = day(year, month, of);
            assert_eq!(day.week(first, rule), week, "{day:?} {first:?} {rule:?}");
        }
    }
}

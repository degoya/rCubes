//! How numbers are written and which ones a field takes.

use std::ops::RangeInclusive;

use super::steps::Steps;

/// The signs in a number, which depend on the language: "1.234" is a thousand in German and one
/// and a bit in English.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Separators {
    /// Between the whole and its parts.
    pub point: char,
    /// Between thousands. Spaces of every kind are read there in every language, and for an apostrophe both the
    /// straight and the curly one.
    pub group: char,
}

impl Separators {
    /// 1,234.5
    pub const ENGLISH: Self = Self {
        point: '.',
        group: ',',
    };
    /// 1.234,5
    pub const GERMAN: Self = Self {
        point: ',',
        group: '.',
    };
    /// 1 234,5
    pub const FRENCH: Self = Self {
        point: ',',
        group: '\u{202f}',
    };
    /// 1.234,5
    pub const SPANISH: Self = Self::GERMAN;
    /// 1'234.5, as German is written in Switzerland.
    pub const SWISS: Self = Self {
        point: '.',
        group: '\'',
    };

    fn is_group(self, sign: char) -> bool {
        let both = ['\'', '\u{2019}'];
        sign == self.group || (both.contains(&sign) && both.contains(&self.group))
    }
}

/// What is wrong with a text that should be a number. The program has the words for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberError {
    /// Nothing yet, or only a sign or a point. While somebody types it is no mistake.
    Unfinished,
    /// It is no number in this language, or has an unknown unit.
    Unreadable,
    /// Below the lowest one.
    TooSmall,
    /// Above the highest one.
    TooLarge,
}

/// Which numbers a field takes and how they are written. Without more words that is every number,
/// in steps of 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Numbers<'a> {
    separators: Separators,
    steps: Steps,
    pub(crate) units: &'a [&'a str],
}

impl<'a> Numbers<'a> {
    /// Every number, written with these signs.
    pub const fn new(separators: Separators) -> Self {
        Self {
            separators,
            steps: Steps {
                low: f64::MIN,
                high: f64::MAX,
                step: 1.0,
            },
            units: &[],
        }
    }

    /// The lowest and the highest one.
    #[must_use]
    pub fn between(mut self, limits: RangeInclusive<f64>) -> Self {
        (self.steps.low, self.steps.high) = limits.into_inner();
        self
    }

    /// How far one step goes, else 1. It is ignored when it is not above 0.
    #[must_use]
    pub fn step(mut self, step: f64) -> Self {
        self.steps = self.steps.by(step);
        self
    }

    /// The units that somebody may write behind the number, exactly like that, because a small
    /// letter can be another unit. The first one stands behind the field.
    #[must_use]
    pub const fn units(mut self, units: &'a [&'a str]) -> Self {
        self.units = units;
        self
    }

    /// The number in a text.
    ///
    /// Only the language decides what a sign means. Where thousands are not in groups of three it
    /// is no number, so that a point of another language does not make a thousand times as much.
    ///
    /// # Errors
    /// When it is no number, or outside of the limits.
    pub fn read(&self, text: &str) -> Result<f64, NumberError> {
        let value = self.parse(text)?;
        if value < self.steps.low {
            Err(NumberError::TooSmall)
        } else if value > self.steps.high {
            Err(NumberError::TooLarge)
        } else {
            Ok(value)
        }
    }

    /// A number as somebody types it: without thousands, because they would be wrong with the
    /// next digit, and without the unit. Empty for what is not finite.
    pub fn write(&self, value: f64) -> String {
        if value.is_finite() {
            let point = self.separators.point.to_string();
            value.to_string().replace('.', &point)
        } else {
            String::new()
        }
    }

    /// The text one step further. Nothing when it cannot be read or is at the end already.
    pub(super) fn stepped(&self, text: &str, up: bool) -> Option<String> {
        let to = match self.parse(text) {
            Ok(value) => {
                // From outside it goes to the limit first.
                let limit = self.steps.within(value);
                let to = if limit == value {
                    self.steps.moved(value, if up { 1.0 } else { -1.0 })
                } else {
                    limit
                };
                let further = if up { to > value } else { to < value };
                further.then_some(to)?
            }
            Err(NumberError::Unfinished) => self.steps.within(0.0),
            Err(_) => return None,
        };
        Some(self.write(to))
    }

    fn parse(&self, text: &str) -> Result<f64, NumberError> {
        let point = self.separators.point;
        let text = text.trim();
        let ends = |sign: char| {
            !(sign.is_ascii_digit()
                || sign.is_whitespace()
                || ['+', '-', '−', point].contains(&sign)
                || self.separators.is_group(sign))
        };
        let (number, unit) = text.split_at(text.find(ends).unwrap_or(text.len()));
        if !unit.is_empty() && !self.units.contains(&unit) {
            return Err(NumberError::Unreadable);
        }
        let number = number.trim_end();
        let plain = number.strip_prefix(['-', '−']);
        let number = plain.or(number.strip_prefix('+')).unwrap_or(number);
        let (whole, parts) = number.split_once(point).unwrap_or((number, ""));
        if whole.is_empty() && parts.is_empty() {
            return Err(NumberError::Unfinished);
        }
        let whole = without_groups(whole, self.separators).ok_or(NumberError::Unreadable)?;
        let digits = |text: &str| text.bytes().all(|digit| digit.is_ascii_digit());
        if !digits(&whole) || !digits(parts) {
            return Err(NumberError::Unreadable);
        }
        let value = format!("0{whole}.{parts}0").parse();
        let value: f64 = value.map_err(|_| NumberError::Unreadable)?;
        // Nobody means -0.
        Ok(if plain.is_some() { 0.0 - value } else { value })
    }
}

/// Takes away the signs between thousands, if they are all of one kind and where they belong.
fn without_groups(whole: &str, separators: Separators) -> Option<String> {
    let spaces = whole.contains(char::is_whitespace);
    let between = |sign: char| {
        if spaces {
            sign.is_whitespace()
        } else {
            separators.is_group(sign)
        }
    };
    let mut groups = whole.split(between);
    let first = groups.next()?;
    let mut groups = groups.peekable();
    // "0.123" was meant as a part of one, whatever the language says.
    let begins = (1..=3).contains(&first.len()) && !first.starts_with('0');
    if groups.peek().is_some() && !(begins && groups.all(|group| group.len() == 3)) {
        return None;
    }
    Some(whole.chars().filter(|sign| !between(*sign)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use NumberError::{TooLarge, TooSmall, Unfinished, Unreadable};

    const ENGLISH: Numbers = Numbers::new(Separators::ENGLISH).units(&["GB"]);
    const GERMAN: Numbers = Numbers::new(Separators::GERMAN).units(&["GB"]);
    const FRENCH: Numbers = Numbers::new(Separators::FRENCH).units(&["Go", "GB"]);
    const SPANISH: Numbers = Numbers::new(Separators::SPANISH).units(&["GB"]);
    const ALL: [Numbers; 4] = [ENGLISH, GERMAN, FRENCH, SPANISH];

    #[test]
    fn swiss_numbers_have_either_apostrophe() {
        let swiss = Numbers::new(Separators::SWISS);
        for (text, wanted) in [
            ("1'500.25", Ok(1500.25)),
            ("1\u{2019}500.25", Ok(1500.25)),
            ("1'234'567", Ok(1_234_567.0)),
            ("1 500.25", Ok(1500.25)),
            ("1.500", Ok(1.5)),
            ("1,500", Err(Unreadable)),
            ("1'50", Err(Unreadable)),
        ] {
            assert_eq!(swiss.read(text), wanted, "{text}");
        }
        let curly = Separators {
            group: '\u{2019}',
            ..Separators::SWISS
        };
        assert_eq!(Numbers::new(curly).read("1'500"), Ok(1500.0));
        // Where it is no sign of the language it stays none.
        assert_eq!(ENGLISH.read("1'500"), Err(Unreadable));
        assert_eq!(FRENCH.read("1'500"), Err(Unreadable));
    }

    #[test]
    fn numbers_are_read_as_the_language_writes_them() {
        for (text, wanted) in [
            (
                "1.5",
                [Ok(1.5), Err(Unreadable), Err(Unreadable), Err(Unreadable)],
            ),
            ("1,5", [Err(Unreadable), Ok(1.5), Ok(1.5), Ok(1.5)]),
            (
                "1.234",
                [Ok(1.234), Ok(1234.0), Err(Unreadable), Ok(1234.0)],
            ),
            ("1,234", [Ok(1234.0), Ok(1.234), Ok(1.234), Ok(1.234)]),
            (
                "1,234.5",
                [
                    Ok(1234.5),
                    Err(Unreadable),
                    Err(Unreadable),
                    Err(Unreadable),
                ],
            ),
            (
                "1.234.567,5",
                [
                    Err(Unreadable),
                    Ok(1_234_567.5),
                    Err(Unreadable),
                    Ok(1_234_567.5),
                ],
            ),
            (
                "0.123",
                [Ok(0.123), Err(Unreadable), Err(Unreadable), Err(Unreadable)],
            ),
        ] {
            assert_eq!(ALL.map(|numbers| numbers.read(text)), wanted, "{text}");
        }
        for numbers in ALL {
            for (text, wanted) in [
                ("7", 7.0),
                (" 007 ", 7.0),
                ("-3", -3.0),
                ("−3", -3.0),
                ("+3", 3.0),
                ("1 234 567", 1_234_567.0),
                ("1\u{202f}234", 1234.0),
                ("−1\u{a0}234\u{a0}GB", -1234.0),
                ("250GB", 250.0),
                ("−0", 0.0),
            ] {
                assert_eq!(numbers.read(text), Ok(wanted), "{text}");
            }
            assert!(numbers.read("-0").is_ok_and(f64::is_sign_positive));
            for text in [
                "abc", "25o", "250 gb", "5 5", "1 23", "1  234", "1234 567", "--4", "4-", "- 4",
                "1e5", "inf", "NaN", "1.2.3", "1,2,3", ",,", "٣",
            ] {
                assert_eq!(numbers.read(text), Err(Unreadable), "{text}");
            }
            for text in ["", "  ", "-", "−", "+", "GB"] {
                assert_eq!(numbers.read(text), Err(Unfinished), "{text}");
            }
            for value in [0.0, -1234.5, 0.1, 1e-7, 1e21] {
                assert_eq!(numbers.read(&numbers.write(value)), Ok(value));
            }
        }
        assert_eq!(FRENCH.read("2,5 Go"), Ok(2.5));
        assert_eq!((GERMAN.read(",5"), GERMAN.read("5,")), (Ok(0.5), Ok(5.0)));
        assert_eq!(GERMAN.read(","), Err(Unfinished));
        assert_eq!(GERMAN.read("1.234 567"), Err(Unreadable));
        assert_eq!(GERMAN.write(-1234.5), "-1234,5");
        assert_eq!(GERMAN.write(f64::NAN), "");
    }

    #[test]
    fn limits_are_told_apart() {
        let numbers = GERMAN.between(-20.0..=40.0);
        assert_eq!(numbers.read("−20,1"), Err(TooSmall));
        assert_eq!(numbers.read("40,1"), Err(TooLarge));
        assert_eq!(
            (numbers.read("−20"), numbers.read("40")),
            (Ok(-20.0), Ok(40.0))
        );
        let long = "9".repeat(400);
        assert_eq!(GERMAN.read(&long), Err(TooLarge));
        assert_eq!(GERMAN.read(&format!("-{long}")), Err(TooSmall));
        let none = GERMAN.between(f64::NAN..=f64::NAN);
        assert_eq!(none.read("5"), Ok(5.0));
    }

    #[test]
    fn steps_keep_the_limits_and_what_nobody_can_read() {
        let numbers = GERMAN.between(1.0..=3.0).step(0.1);
        for (text, up, down) in [
            ("1,2", Some("1,3"), Some("1,1")),
            ("2,95", Some("3"), Some("2,85")),
            ("3", None, Some("2,9")),
            ("1", Some("1,1"), None),
            ("900", None, Some("3")),
            ("−5", Some("1"), None),
            ("", Some("1"), Some("1")),
            ("2x", None, None),
        ] {
            let steps = [true, false].map(|up| numbers.stepped(text, up));
            assert_eq!(steps.each_ref().map(Option::as_deref), [up, down], "{text}");
        }
        assert_eq!(GERMAN.stepped("1.234", true).as_deref(), Some("1235"));
        assert_eq!(GERMAN.step(0.0).stepped("1", true).as_deref(), Some("2"));
    }
}

//! Times as somebody types them, short where nothing is unclear.

use super::Time;

/// What is written when a pattern has no hour or no minute.
const PLAIN: &str = "HH:mm";

/// How a region writes a time, for a [`field`](super::field).
///
/// Everything is read that is clear, whatever the pattern: `9`, `9:30`, `09.30`, `930`, `9 pm` and
/// `9:30 PM`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Times {
    pattern: String,
    /// Before and after noon.
    words: [String; 2],
}

impl Times {
    /// The pattern is that of Windows and of many libraries, such as `HH:mm` or `h:mm tt`: `H` is an
    /// hour of 24, `h` one of 12, twice with two digits, and `tt` or `a` stands for one of the
    /// `words`, `["AM", "PM"]` in the language of the program. Seconds go, and signs that are no
    /// Latin letters are written, such as in `H時mm分`. Without an hour or a minute it is
    /// `HH:mm`, and also where a text in it could not be read back, such as `h:mm`.
    pub fn new(pattern: &str, words: [impl Into<String>; 2]) -> Self {
        let words = words.map(Into::into);
        let own = Self {
            pattern: without_seconds(pattern),
            words: words.clone(),
        };
        let samples = [(0, 5), (9, 30), (12, 0), (21, 45)];
        let mut samples = samples
            .map(|(hour, minute)| Time::new(hour, minute))
            .into_iter();
        let reads_back =
            samples.all(|time| time.and_then(|time| own.read(&own.write(time))) == time);
        if reads_back {
            own
        } else {
            Self {
                pattern: PLAIN.to_owned(),
                words,
            }
        }
    }

    /// The text for a time. [`read`](Self::read) reads it back.
    pub fn write(&self, time: Time) -> String {
        let mut out = String::new();
        let mut quoted = false;
        let mut rest = self.pattern.chars().peekable();
        while let Some(letter) = rest.next() {
            if letter == '\'' {
                quoted = !quoted;
                continue;
            }
            if quoted || !letter.is_ascii_alphabetic() {
                out.push(letter);
                continue;
            }
            let mut width = 1;
            while rest.next_if_eq(&letter).is_some() {
                width += 1;
            }
            let number = match letter {
                'H' => time.hour(),
                // Midnight and noon are 12.
                'h' => (time.hour() + 11) % 12 + 1,
                'm' => time.minute(),
                't' | 'a' => {
                    out.push_str(&self.words[usize::from(time.hour() >= 12)]);
                    continue;
                }
                _ => continue,
            };
            out.push_str(&format!("{number:0width$}"));
        }
        out.trim().to_owned()
    }

    /// The time that was typed. `None` when it is none.
    pub fn read(&self, typed: &str) -> Option<Time> {
        // The signs of the pattern itself say nothing more, such as those for hour and minute.
        let is_own = |letter: &char| !letter.is_ascii() && self.pattern.contains(*letter);
        let letters = |text| -> String { letters(text).filter(|one| !is_own(one)).collect() };
        let [before, after] = self.words.each_ref().map(|words| letters(words));
        let letters = letters(typed);
        // Nor does a word of another script, unless the words of the program are of one, too.
        let latin: String = letters.chars().filter(char::is_ascii).collect();
        let is_foreign =
            |word: &String| !word.is_empty() && !word.contains(|one: char| one.is_ascii());
        let afternoon = match latin.as_str() {
            _ if letters.is_empty() => None,
            _ if letters == before => Some(false),
            _ if letters == after => Some(true),
            "" if is_foreign(&before) || is_foreign(&after) => return None,
            "" | "uhr" | "h" => None,
            "am" | "a" => Some(false),
            "pm" | "p" => Some(true),
            _ => return None,
        };
        let parts: Vec<&str> = typed
            .split(|letter: char| !letter.is_ascii_digit())
            .filter(|part| !part.is_empty())
            .collect();
        let (hour, minute) = match parts.as_slice() {
            [hour] if hour.len() <= 2 => (*hour, "0"),
            [both] if both.len() <= 4 => both.split_at(both.len() - 2),
            [hour, minute] if minute.len() == 2 => (*hour, *minute),
            _ => return None,
        };
        let hour = hour.parse().ok()?;
        let hour = match afternoon {
            None => hour,
            Some(_) if !(1..=12).contains(&hour) => return None,
            Some(afternoon) => hour % 12 + if afternoon { 12 } else { 0 },
        };
        Time::new(hour, minute.parse().ok()?)
    }
}

/// The letters alone, all of them small.
fn letters(text: &str) -> impl Iterator<Item = char> {
    let small = text.chars().flat_map(char::to_lowercase);
    small.filter(|letter| letter.is_alphabetic())
}

/// A field has no seconds, nor the mark before them, nor their sign in another script behind them.
fn without_seconds(pattern: &str) -> String {
    let is_sign = |letter: char| letter.is_alphabetic() && !letter.is_ascii();
    let mut out = String::new();
    let mut quoted = false;
    let mut rest = pattern;
    while let Some(letter) = rest.chars().next() {
        if letter != 's' || quoted {
            quoted ^= letter == '\'';
            out.push(letter);
            rest = &rest[letter.len_utf8()..];
            continue;
        }
        let mark = |letter: char| !letter.is_alphabetic() && letter != '\'';
        out.truncate(out.trim_end_matches(mark).len());
        rest = rest.trim_start_matches('s').trim_start_matches(is_sign);
        let quote = rest
            .strip_prefix('\'')
            .and_then(|rest| rest.split_once('\''));
        if let Some((_, after)) = quote.filter(|(sign, _)| sign.chars().all(is_sign)) {
            rest = after;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time(hour: u32, minute: u32) -> Time {
        Time::new(hour, minute).expect("a time")
    }

    fn english() -> Times {
        Times::new("h:mm tt", ["AM", "PM"])
    }

    #[test]
    fn it_reads_short_ones_and_those_with_am_and_pm() {
        for times in [english(), Times::new("HH:mm", ["AM", "PM"])] {
            for (typed, hour, minute) in [
                ("9", 9, 0),
                ("09:30", 9, 30),
                ("9.30 Uhr", 9, 30),
                ("930", 9, 30),
                ("1415", 14, 15),
                ("9 pm", 21, 0),
                ("12:05 AM", 0, 5),
                ("12 pm", 12, 0),
                ("9:30 \u{447}.", 9, 30),
                (" 9:30 p. m. ", 21, 30),
                ("0", 0, 0),
                ("0000", 0, 0),
                ("23h59", 23, 59),
            ] {
                assert_eq!(times.read(typed), Some(time(hour, minute)), "{typed}");
            }
            for typed in [
                "",
                "25",
                "24:00",
                "9:60",
                "9:7",
                "13 pm",
                "0 am",
                "noon",
                "9:30:00",
                "12345",
                "9 am pm",
                "99999999999:30",
            ] {
                assert_eq!(times.read(typed), None, "{typed}");
            }
        }
    }

    #[test]
    fn what_it_writes_it_reads_back() {
        for (pattern, words, morning, evening) in [
            ("HH:mm", ["AM", "PM"], "00:05", "21:30"),
            ("H.mm", ["AM", "PM"], "0.05", "21.30"),
            ("h:mm tt", ["AM", "PM"], "12:05 AM", "9:30 PM"),
            ("hh:mm:ss tt", ["am", "pm"], "12:05 am", "09:30 pm"),
            ("HH:mm:ss", ["AM", "PM"], "00:05", "21:30"),
            ("HH 'h' mm", ["AM", "PM"], "00 h 05", "21 h 30"),
            ("H:mm 'Uhr'", ["AM", "PM"], "0:05 Uhr", "21:30 Uhr"),
            ("h:mm tt", ["vorm.", "nachm."], "12:05 vorm.", "9:30 nachm."),
            // Also where the half of the day has no Latin letter.
            (
                "tth:mm",
                ["\u{5348}\u{524d}", "\u{5348}\u{5f8c}"],
                "\u{5348}\u{524d}12:05",
                "\u{5348}\u{5f8c}9:30",
            ),
            // Only Latin letters stand for something, all others are written.
            (
                "H\u{6642}mm\u{5206}",
                ["AM", "PM"],
                "0\u{6642}05\u{5206}",
                "21\u{6642}30\u{5206}",
            ),
            (
                "H\u{6642}mm\u{5206}ss\u{79d2}",
                ["AM", "PM"],
                "0\u{6642}05\u{5206}",
                "21\u{6642}30\u{5206}",
            ),
            // As Windows has it, with the signs in quotes.
            (
                "HH'\u{65f6}'mm'\u{5206}'ss'\u{79d2}'",
                ["AM", "PM"],
                "00\u{65f6}05\u{5206}",
                "21\u{65f6}30\u{5206}",
            ),
            (
                "tth\u{6642}mm\u{5206}",
                ["\u{5348}\u{524d}", "\u{5348}\u{5f8c}"],
                "\u{5348}\u{524d}12\u{6642}05\u{5206}",
                "\u{5348}\u{5f8c}9\u{6642}30\u{5206}",
            ),
            // Other libraries have another letter for the half of the day.
            ("h:mm a", ["AM", "PM"], "12:05 AM", "9:30 PM"),
            ("h:mm aa", ["AM", "PM"], "12:05 AM", "9:30 PM"),
            // What could not be read back is written plainly.
            ("h:mm", ["AM", "PM"], "00:05", "21:30"),
            ("h:mm tt", ["", ""], "00:05", "21:30"),
            ("h:mm tt", ["x", "x"], "00:05", "21:30"),
            ("H:m", ["AM", "PM"], "00:05", "21:30"),
            ("HH 'and' mm", ["AM", "PM"], "00:05", "21:30"),
            ("HH", ["AM", "PM"], "00:05", "21:30"),
            ("", ["AM", "PM"], "00:05", "21:30"),
        ] {
            let times = Times::new(pattern, words);
            assert_eq!(times.write(time(0, 5)), morning, "{pattern}");
            assert_eq!(times.write(time(21, 30)), evening, "{pattern}");
            let mut at = Time::MIN;
            loop {
                assert_eq!(times.read(&times.write(at)), Some(at), "{pattern}");
                at = at.plus_minutes(1);
                if at == Time::MIN {
                    break;
                }
            }
        }
    }

    /// Such as the Chinese word for the afternoon in a program that has the Japanese one.
    #[test]
    fn a_foreign_word_for_the_half_of_the_day_is_no_time() {
        let words = ["\u{5348}\u{524d}", "\u{5348}\u{5f8c}"];
        for pattern in ["tth:mm", "HH:mm"] {
            let times = Times::new(pattern, words);
            for (typed, wanted) in [
                ("9", Some(time(9, 0))),
                ("\u{5348}\u{5f8c}9", Some(time(21, 0))),
                ("\u{5348}\u{524d}9", Some(time(9, 0))),
                ("9 pm", Some(time(21, 0))),
                ("9 Uhr", Some(time(9, 0))),
                ("\u{4e0b}\u{5348}9", None),
            ] {
                assert_eq!(times.read(typed), wanted, "{typed} {pattern}");
            }
        }
        assert_eq!(english().read("9:30 \u{447}."), Some(time(9, 30)));
    }

    #[test]
    fn noon_and_midnight_are_twelve() {
        let written = [(0, 0), (11, 59), (12, 0), (23, 59)];
        let written = written.map(|(hour, minute)| english().write(time(hour, minute)));
        assert_eq!(written, ["12:00 AM", "11:59 AM", "12:00 PM", "11:59 PM"]);
    }
}

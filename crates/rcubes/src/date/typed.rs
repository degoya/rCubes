//! Days as somebody types them: in the order of the region, short where nothing is unclear.

use super::Day;

/// What is written when a pattern has no day, no month or no year.
const ISO: &str = "yyyy-MM-dd";

/// How a region writes a day, for a [`field`](super::field).
///
/// Everything is read that is clear: `17.12.2026`, `17.12.26`, `2026-12-17` and `12/17/2026`, also
/// `17.12.` in the year and `17` in the month of a given day. The pattern decides about the order
/// where its own mark was typed, else the mark does: a dash stands for year, month, day, a slash
/// for month, day, year, and everything else for day, month, year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dates {
    /// Numbers alone, the year whole.
    pattern: String,
}

impl Dates {
    /// The pattern is that of Windows and of many libraries, such as `dd.MM.yyyy`, `d/M/yy` or
    /// `yyyy-MM-dd`. A field takes only its order, its marks and whether a day and a month have two
    /// digits: names go, and the year has all four. Without a day, a month or a year it is
    /// `yyyy-MM-dd`, and also where a text in it could not be read back, such as `yyyyMMdd`.
    pub fn new(pattern: &str) -> Self {
        let own = in_numbers(pattern).map(|pattern| Self { pattern });
        // Without marks, or in an order that means something else, it would not read what it writes.
        let samples = [(2003, 4, 5), (2031, 12, 30)];
        let samples = samples.map(|(year, month, day)| Day::new(year, month, day));
        let own = own.filter(|dates| {
            let back = |day| dates.read(&dates.write(day), Day::MIN);
            samples
                .into_iter()
                .flatten()
                .all(|day| back(day) == Some(day))
        });
        own.unwrap_or_else(|| Self {
            pattern: ISO.to_owned(),
        })
    }

    /// The text for a day. [`read`](Self::read) reads it back.
    pub fn write(&self, day: Day) -> String {
        let mut out = String::new();
        let mut rest = self.pattern.chars().peekable();
        while let Some(letter) = rest.next() {
            let mut width = 1;
            while letter.is_alphabetic() && rest.next_if_eq(&letter).is_some() {
                width += 1;
            }
            let number = match letter {
                'd' => day.day(),
                'M' => day.month(),
                'y' => day.year().unsigned_abs(),
                mark => {
                    out.push(mark);
                    continue;
                }
            };
            out.push_str(&format!("{number:0width$}"));
        }
        out
    }

    /// The day that was typed. What is left out is that of `near`, such as today. `None` when it is
    /// no day.
    pub fn read(&self, typed: &str, near: Day) -> Option<Day> {
        let typed = typed.trim();
        if typed.chars().any(char::is_alphabetic) {
            return None;
        }
        let parts: Vec<&str> = typed
            .split(|letter: char| !letter.is_ascii_digit())
            .filter(|part| !part.is_empty())
            .collect();
        let small = |part: &str| part.parse::<u32>().ok();
        let year = |part: &str| part.parse::<i32>().ok();
        let order = self.order(typed);
        let place = |letter| order.iter().position(|one| *one == letter);
        match parts.as_slice() {
            [day] if day.len() <= 2 => Day::new(near.year(), near.month(), small(day)?),
            [one, two] => {
                let (day, month) = if place('d') < place('M') {
                    (one, two)
                } else {
                    (two, one)
                };
                Day::new(near.year(), small(month)?, small(day)?)
            }
            // The year first is never anything else.
            [first, month, day] if first.len() == 4 => {
                Day::new(year(first)?, small(month)?, small(day)?)
            }
            parts @ [_, _, _] => {
                let of = |letter| place(letter).map(|at| parts[at]);
                let written = of('y')?;
                let year = match written.len() {
                    4 => year(written)?,
                    2 => 2000 + year(written)?,
                    _ => return None,
                };
                Day::new(year, small(of('M')?)?, small(of('d')?)?)
            }
            _ => None,
        }
    }

    /// The order of day, month and year in what was typed.
    fn order(&self, typed: &str) -> [char; 3] {
        let mark = typed.chars().find(|letter| !letter.is_ascii_digit());
        let is_ours = mark.is_some_and(|mark| self.pattern.contains(mark));
        let mut order = Vec::new();
        for letter in self.pattern.chars().filter(|_| is_ours) {
            if matches!(letter, 'd' | 'M' | 'y') && !order.contains(&letter) {
                order.push(letter);
            }
        }
        match (order.as_slice(), mark) {
            ([one, two, three], _) => [*one, *two, *three],
            (_, Some('/')) => ['M', 'd', 'y'],
            (_, Some('-')) => ['y', 'M', 'd'],
            _ => ['d', 'M', 'y'],
        }
    }
}

/// The order and the marks of a pattern in numbers alone, the year whole: `dd-MM-yyyy` of
/// `dd-MMM-yy`, `M/d/yyyy` of `ddd M/d/yy`. `None` for one without a day, a month or a year.
fn in_numbers(pattern: &str) -> Option<String> {
    let (mut out, mut marks, mut parts) = (String::new(), String::new(), 0);
    let mut quoted = false;
    let mut rest = pattern.chars().peekable();
    while let Some(letter) = rest.next() {
        if letter == '\'' {
            quoted = !quoted;
            continue;
        }
        if quoted {
            continue;
        }
        if !letter.is_alphabetic() {
            // What a name or a word left out stood between is one mark.
            if !(letter == ' ' && marks.ends_with(' ')) {
                marks.push(letter);
            }
            continue;
        }
        let mut run = 1;
        while rest.next_if_eq(&letter).is_some() {
            run += 1;
        }
        let part = match (letter, run) {
            ('d', 1) => "d",
            ('d', 2) => "dd",
            ('M', 1) => "M",
            ('M', _) => "MM",
            ('y', _) => "yyyy",
            _ => continue,
        };
        // Nothing stands before the first number.
        if parts > 0 {
            out.push_str(&marks);
        }
        marks.clear();
        out.push_str(part);
        parts += 1;
    }
    // A dot belongs to the number before it.
    if marks.starts_with('.') {
        out.push('.');
    }
    let whole = parts == 3 && ['d', 'M', 'y'].iter().all(|part| out.contains(*part));
    whole.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: i32, month: u32, day: u32) -> Day {
        Day::new(year, month, day).expect("a day")
    }

    #[test]
    fn it_reads_the_order_of_the_region() {
        let near = day(2026, 12, 1);
        for (typed, pattern) in [
            ("09.03.2027", "dd.MM.yyyy"),
            ("9.3.27", "dd.MM.yyyy"),
            (" 9. 3. 2027 ", "dd.MM.yyyy"),
            ("2027-03-09", "dd.MM.yyyy"),
            ("2027/3/9", "dd.MM.yyyy"),
            ("2027-03-09", ISO),
            ("9.3.2027", ISO),
            ("03/09/2027", "MM/dd/yyyy"),
            ("09/03/2027", "dd/MM/yyyy"),
            ("3/9/2027", ISO),
            ("2027.03.09.", "yyyy.MM.dd."),
            // Windows has regions with the name of the month or of the weekday.
            ("09-03-2027", "dd-MMM-yy"),
            ("3/9/2027", "ddd M/d/yyyy"),
            ("9 3 2027", "d 'de' MMMM 'de' yyyy"),
        ] {
            let read = Dates::new(pattern).read(typed, near);
            assert_eq!(read, Some(day(2027, 3, 9)), "{typed} {pattern}");
        }
        let german = Dates::new("dd.MM.yyyy");
        let american = Dates::new("M/d/yyyy");
        assert_eq!(german.read("24.12.", near), Some(day(2026, 12, 24)));
        assert_eq!(american.read("12/24", near), Some(day(2026, 12, 24)));
        assert_eq!(german.read("5", near), Some(day(2026, 12, 5)));
        for typed in [
            "",
            "31.2.2027",
            "soon",
            "1.2.3.4",
            "9.3.202",
            "99",
            "99999999999.1.2027",
        ] {
            assert_eq!(german.read(typed, near), None, "{typed}");
        }
    }

    #[test]
    fn what_it_writes_it_reads_back() {
        for (pattern, wanted) in [
            ("dd.MM.yyyy", "09.03.2027"),
            ("d.M.yy", "9.3.2027"),
            ("yyyy. MM. dd.", "2027. 03. 09."),
            ("ddd M/d/yy", "3/9/2027"),
            ("dd-MMM-yy", "09-03-2027"),
            ("d 'de' MMMM 'de' yyyy", "9 03 2027"),
            ("MMMM yyyy", "2027-03-09"),
            ("", "2027-03-09"),
        ] {
            let dates = Dates::new(pattern);
            let day = day(2027, 3, 9);
            assert_eq!(dates.write(day), wanted, "{pattern}");
            assert_eq!(dates.read(wanted, Day::MIN), Some(day), "{pattern}");
        }
        // What it could not read back itself is not written.
        for pattern in [
            "yyyy'\u{5e74}'M'\u{6708}'d'\u{65e5}'",
            "yyyy\u{5e74}M\u{6708}d\u{65e5}",
            "yyyyMMdd",
            "ddMMyyyy",
            "yyyy.d.M",
        ] {
            let dates = Dates::new(pattern);
            for (year, month, of) in [(2027, 3, 9), (2027, 12, 31), (2028, 2, 29)] {
                let day = day(year, month, of);
                assert_eq!(
                    dates.read(&dates.write(day), Day::MIN),
                    Some(day),
                    "{pattern}"
                );
            }
            assert_eq!(dates.write(day(2027, 3, 9)), "2027-03-09", "{pattern}");
        }
        assert_eq!(Dates::new("d.M.yyyy").write(Day::MIN), "1.1.0001");
    }
}

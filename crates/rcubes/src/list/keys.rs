//! Where the keys lead in a list.

use std::time::{Duration, Instant};

use iced_core::keyboard::{Key, key::Named};

use super::lines::Lines;
use super::plan::Plan;

/// After this long without a letter the next one begins another word.
const PAUSE: Duration = Duration::from_secs(1);

/// The row that a key leads to, of `len` rows in this plan of which so much is in sight. Without a
/// cursor the arrows lead to the first row, or to the last.
pub(super) fn leads(
    key: &Key,
    from: Option<usize>,
    len: usize,
    plan: &Plan<'_>,
    page: f64,
) -> Option<usize> {
    let last = len.checked_sub(1)?;
    let Key::Named(key) = key else {
        return None;
    };
    let to = match (key, from) {
        (Named::Home, _) => 0,
        (Named::End, _) | (Named::ArrowUp, None) => last,
        (Named::ArrowDown | Named::PageDown | Named::PageUp, None) => 0,
        (Named::ArrowDown, Some(at)) => at + 1,
        (Named::ArrowUp, Some(at)) => at.saturating_sub(1),
        (Named::PageDown, Some(at)) => plan.page_on(at, page),
        (Named::PageUp, Some(at)) => plan.page_back(at, page),
        _ => return None,
    };
    Some(to.min(last))
}

/// The same for `len` tiles in these lines. The last line of a group may be shorter.
pub(super) fn leads_over(
    key: &Key,
    from: Option<usize>,
    len: usize,
    lines: Lines<'_>,
    plan: &Plan<'_>,
    page: f64,
) -> Option<usize> {
    let last = len.checked_sub(1)?;
    let Key::Named(key) = key else {
        return None;
    };
    let is_side = matches!(key, Named::ArrowLeft | Named::ArrowRight);
    if is_side && lines.columns == 1 {
        return None;
    }
    let Some(at) = from else {
        return match key {
            Named::Home | Named::ArrowDown | Named::PageDown | Named::PageUp => Some(0),
            Named::End | Named::ArrowUp => Some(last),
            _ => is_side.then_some(0),
        };
    };
    let (line, column) = lines.place(at);
    let end = lines.count().saturating_sub(1);
    let to = match key {
        Named::Home => 0,
        Named::End => last,
        Named::ArrowUp if line > 0 => lines.beside(line - 1, column),
        Named::ArrowDown if line < end => lines.beside(line + 1, column),
        Named::ArrowUp | Named::ArrowDown => at,
        Named::ArrowLeft => at.saturating_sub(1),
        Named::ArrowRight => at + 1,
        Named::PageDown if line < end => lines.beside(plan.page_on(line, page), column),
        Named::PageUp if line > 0 => lines.beside(plan.page_back(line, page), column),
        Named::PageDown | Named::PageUp => at,
        _ => return None,
    };
    Some(to.min(last))
}

/// The same for `len` rows that go down and on in the next column, `rows` in each.
pub(super) fn leads_across(
    key: &Key,
    from: Option<usize>,
    len: usize,
    rows: usize,
) -> Option<usize> {
    let last = len.checked_sub(1)?;
    let Key::Named(key) = key else {
        return None;
    };
    let page = rows.saturating_sub(1).max(1);
    let to = match (key, from) {
        (Named::Home, _) => 0,
        (Named::End, _) | (Named::ArrowUp, None) => last,
        (
            Named::ArrowDown
            | Named::ArrowLeft
            | Named::ArrowRight
            | Named::PageDown
            | Named::PageUp,
            None,
        ) => 0,
        (Named::ArrowDown, Some(at)) => at + 1,
        (Named::ArrowUp, Some(at)) => at.saturating_sub(1),
        (Named::ArrowLeft, Some(at)) => at.checked_sub(rows).unwrap_or(at),
        (Named::ArrowRight, Some(at)) if at / rows < last / rows => at + rows,
        (Named::ArrowRight, Some(at)) => at,
        (Named::PageDown, Some(at)) => at + page,
        (Named::PageUp, Some(at)) => at.saturating_sub(page),
        _ => return None,
    };
    Some(to.min(last))
}

/// The letters written one after the other to get to a row.
#[derive(Debug, Default)]
pub(super) struct Written {
    text: String,
    last: Option<Instant>,
}

impl Written {
    /// Whether a word is under way, so that Space belongs to it.
    pub fn goes_on(&self, now: Instant) -> bool {
        self.last
            .is_some_and(|last| now.duration_since(last) < PAUSE)
    }

    /// The row that the letters lead to, from the cursor on and round the end. The same letter again
    /// goes on to the next row that begins with it.
    pub fn write(
        &mut self,
        text: &str,
        now: Instant,
        from: Option<usize>,
        len: usize,
        name: impl Fn(usize) -> String,
    ) -> Option<usize> {
        if !self.goes_on(now) {
            self.text.clear();
        }
        self.last = Some(now);
        self.text.push_str(&text.to_lowercase());
        let mut letters = self.text.chars();
        let first = letters.next()?;
        let same = letters.all(|letter| letter == first);
        let begins = |row: usize, with: &str| name(row).to_lowercase().starts_with(with);
        let start = from.map_or(0, |at| at + usize::from(same));
        let mut round = (0..len).map(|step| (start + step) % len);
        // Two equal letters may also begin a word: "aa" is looked for before the next "a".
        let whole = from.filter(|_| same && self.text.chars().nth(1).is_some());
        if let Some(at) = whole
            && let Some(row) = (0..len)
                .map(|step| (at + step) % len)
                .find(|row| begins(*row, &self.text))
        {
            return Some(row);
        }
        let first = first.to_string();
        let wanted = if same { &first } else { &self.text };
        round.find(|row| begins(*row, wanted))
    }
}

#[cfg(test)]
mod tests {
    use super::super::plan::{Group, Heights};
    use super::*;

    /// Ten rows of 20 are in sight.
    fn leads_of(key: Named, from: Option<usize>, len: usize) -> Option<usize> {
        let plan = Plan {
            groups: &[Group { start: 0, len }],
            heading: 0.0,
            rows: Heights::from(20.0),
            around: (0.0, 0.0),
            foot: 0.0,
        };
        leads(&Key::Named(key), from, len, &plan, 200.0)
    }

    fn to(key: Named, from: Option<usize>) -> Option<usize> {
        leads_of(key, from, 100)
    }

    #[test]
    fn keys_lead_through_the_list_and_stop_at_its_ends() {
        assert_eq!(to(Named::ArrowDown, Some(3)), Some(4));
        assert_eq!(to(Named::ArrowDown, Some(99)), Some(99));
        assert_eq!(to(Named::ArrowUp, Some(0)), Some(0));
        assert_eq!(to(Named::PageDown, Some(3)), Some(12));
        assert_eq!(to(Named::PageUp, Some(3)), Some(0));
        assert_eq!(to(Named::Home, Some(50)), Some(0));
        assert_eq!(to(Named::End, None), Some(99));
        assert_eq!(to(Named::ArrowDown, None), Some(0));
        assert_eq!(to(Named::Tab, Some(3)), None);
        assert_eq!(leads_of(Named::End, None, 0), None);
    }

    #[test]
    fn letters_lead_to_the_next_row_that_begins_so() {
        let names = ["Apple", "Banana", "Berry", "Blackberry", "Aardvark"];
        let name = |row: usize| names[row].to_owned();
        let start = Instant::now();
        let mut written = Written::default();
        let mut write = |text, after, from| {
            written.write(text, start + Duration::from_millis(after), from, 5, name)
        };
        assert_eq!(write("b", 0, Some(0)), Some(1));
        assert_eq!(write("e", 300, Some(1)), Some(2), "several are one word");
        assert_eq!(write("b", 3_000, Some(2)), Some(3), "after a pause anew");
        assert_eq!(write("b", 3_300, Some(3)), Some(1), "again: round the end");
        assert_eq!(write("A", 6_000, Some(1)), Some(4), "large or small");
        assert_eq!(write("a", 6_300, Some(4)), Some(4), "a word with two");
        assert_eq!(write("x", 9_000, Some(4)), None);
    }
}

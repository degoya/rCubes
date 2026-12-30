//! Where events stand beside each other, worked out on numbers alone: those that overlap in one
//! day's hours share its width ([`columns`]), those that last for days stand in lanes over them
//! ([`lanes`]).

/// Where one event of a day stands: the `at`-th of `of` columns, `wide` of them wide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Column {
    pub at: usize,
    pub wide: usize,
    pub of: usize,
}

/// The columns of the events that take these minutes, in the order given. Every event stands in
/// the first column that is free when it starts, the longer of two that start together first;
/// those that overlap, directly or through others, share the same number of columns, and one
/// with nothing at its right takes that room too. An event shorter than `least` minutes takes
/// that much: it is drawn so high.
pub fn columns(events: &[(i32, i32)], least: i32) -> Vec<Column> {
    let end = |at: usize| events[at].1.max(events[at].0 + least);
    let mut order: Vec<usize> = (0..events.len()).collect();
    order.sort_by_key(|at| (events[*at].0, std::cmp::Reverse(end(*at)), *at));
    let alone = Column {
        at: 0,
        wide: 1,
        of: 1,
    };
    let mut out = vec![alone; events.len()];
    let mut rest = order.as_slice();
    while let Some(first) = rest.first() {
        // The events that hang together, up to a minute none of them takes.
        let mut until = end(*first);
        let mut count = 1;
        while let Some(next) = rest.get(count).filter(|next| events[**next].0 < until) {
            until = until.max(end(*next));
            count += 1;
        }
        let (group, after) = rest.split_at(count);
        place(events, &end, group, &mut out);
        rest = after;
    }
    out
}

fn place(events: &[(i32, i32)], end: &impl Fn(usize) -> i32, group: &[usize], out: &mut [Column]) {
    // The events of each column, in order.
    let mut columns: Vec<Vec<usize>> = Vec::new();
    for at in group {
        let free = columns
            .iter()
            .position(|column| column.last().is_none_or(|last| end(*last) <= events[*at].0));
        let column = free.unwrap_or_else(|| {
            columns.push(Vec::new());
            columns.len() - 1
        });
        columns[column].push(*at);
        out[*at].at = column;
    }
    for at in group {
        let own = out[*at].at;
        let overlaps = |other: &usize| events[*other].0 < end(*at) && events[*at].0 < end(*other);
        let right = &columns[own + 1..];
        let free = right
            .iter()
            .take_while(|column| !column.iter().any(overlaps));
        out[*at].wide = 1 + free.count();
        out[*at].of = columns.len();
    }
}

/// Where an event of one or more days stands in a row of days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bar {
    /// Which of the events given.
    pub event: usize,
    /// The first and the last day of the row it takes.
    pub from: usize,
    pub to: usize,
    pub lane: usize,
    /// It began before the row, goes on after it.
    pub before: bool,
    pub after: bool,
}

/// The bars of the events with these first and last days in a row of `days` days (0 is its
/// first; they may begin before it and end after it), in the order given: each in the first
/// lane that is free on all its days. An event outside the row has none.
pub fn lanes(events: &[(i32, i32)], days: usize) -> Vec<Bar> {
    let last_day = i32::try_from(days).unwrap_or(i32::MAX) - 1;
    let mut taken: Vec<Vec<bool>> = Vec::new();
    let mut out = Vec::new();
    for (event, (first, last)) in events.iter().enumerate() {
        if *last < 0 || *first > last_day || last < first {
            continue;
        }
        let place = |day: i32| usize::try_from(day.clamp(0, last_day)).unwrap_or(0);
        let (from, to) = (place(*first), place(*last));
        let free = taken
            .iter()
            .position(|lane| !lane[from..=to].iter().any(|taken| *taken));
        let lane = free.unwrap_or_else(|| {
            taken.push(vec![false; days]);
            taken.len() - 1
        });
        taken[lane][from..=to].fill(true);
        out.push(Bar {
            event,
            from,
            to,
            lane,
            before: *first < 0,
            after: *last > last_day,
        });
    }
    out
}

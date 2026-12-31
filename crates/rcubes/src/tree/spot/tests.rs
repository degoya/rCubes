use super::super::open_rows;
use super::*;

/// A row and in how many others it is.
type Row = (u32, usize);

/// Five of them have something in them: 1, 3 in it, 6, 7 in that, and 9, which is closed.
const ALL: [Row; 11] = [
    (1, 0),
    (2, 1),
    (3, 1),
    (4, 2),
    (5, 0),
    (6, 0),
    (7, 1),
    (8, 2),
    (9, 0),
    (10, 1),
    (11, 0),
];

/// All rows, which of them are open, and which can hold others.
struct World {
    all: Vec<Row>,
    open: BTreeSet<u32>,
}

impl World {
    fn new() -> Self {
        Self {
            all: ALL.to_vec(),
            open: [1, 3, 6, 7].into(),
        }
    }

    fn shown(&self) -> Vec<usize> {
        open_rows(
            self.all.len(),
            |row| self.all[row].1,
            |row| self.open.contains(&self.all[row].0),
        )
    }

    fn level(&self, row: usize) -> Level {
        let (key, depth) = self.all[row];
        let next = self.all.get(row + 1);
        Level {
            depth,
            open: next
                .is_some_and(|next| next.1 > depth)
                .then(|| self.open.contains(&key)),
        }
    }

    /// Looks at the rows that are shown while these are moved. Gives what `look` finds, as keys, and what
    /// is really moved.
    fn with(
        &self,
        moved: &[u32],
        look: impl FnOnce(&Stand<'_>) -> Option<Aim>,
    ) -> Option<(Spot<u32>, Mark, Vec<u32>, bool)> {
        let shown = self.shown();
        let level = |row: usize| self.level(shown[row]);
        let mut until = 0;
        let mut roots = Vec::new();
        for (row, at) in shown.iter().enumerate() {
            if row >= until && moved.contains(&self.all[*at].0) {
                roots.push(row);
                until = end_of(row, shown.len(), &level);
            }
        }
        let stand = Stand {
            edge: 0.25,
            len: shown.len(),
            level: &level,
            roots: &roots,
            away: roots
                .iter()
                .map(|row| *row..end_of(*row, shown.len(), &level))
                .collect(),
        };
        let aim = look(&stand)?;
        let key = |row: Option<usize>| row.map(|row| self.all[shown[row]].0);
        let spot = Spot {
            parent: key(aim.parent),
            before: key(aim.before),
        };
        let keys = roots.iter().map(|row| self.all[shown[*row]].0).collect();
        Some((spot, aim.mark, keys, stand.rests(&aim)))
    }

    /// Where these rows go from so far down in the row with this key.
    fn aim(&self, moved: &[u32], over: u32, part: f32, level: usize) -> Option<(Spot<u32>, Mark)> {
        let shown = self.shown();
        let row = shown.iter().position(|row| self.all[*row].0 == over);
        let at = Some((row.expect("in sight"), part));
        let (spot, mark, ..) = self.with(moved, |stand| stand.aim(at, level, &|_| true))?;
        Some((spot, mark))
    }

    fn step(&self, moved: &[u32], step: Step) -> Option<Spot<u32>> {
        let (spot, ..) = self.with(moved, |stand| stand.step(step, &|_| true))?;
        Some(spot)
    }
}

fn spot(parent: u32, before: u32) -> Spot<u32> {
    let some = |key| Some(key).filter(|key| *key > 0);
    Spot {
        parent: some(parent),
        before: some(before),
    }
}

fn brought(parent: u32, before: u32, moved: &[u32]) -> Vec<Row> {
    let mut rows = ALL.to_vec();
    spot(parent, before).bring(&mut rows, moved, |row| row.0, |row| &mut row.1);
    rows
}

#[test]
fn rows_go_into_another_one_with_all_that_is_in_them() {
    let rows = brought(5, 0, &[3]);
    assert_eq!(rows[..6], [(1, 0), (2, 1), (5, 0), (3, 1), (4, 2), (6, 0)]);
    let rows = brought(0, 1, &[7]);
    assert_eq!(rows[..4], [(7, 0), (8, 1), (1, 0), (2, 1)]);
    assert_eq!(rows.len(), ALL.len());
    // One in another one goes along with it, and they keep their order.
    let rows = brought(6, 7, &[11, 4, 1]);
    let six = [
        (5, 0),
        (6, 0),
        (1, 1),
        (2, 2),
        (3, 2),
        (4, 3),
        (11, 1),
        (7, 1),
        (8, 2),
    ];
    assert_eq!(rows[..9], six);
    let rows = brought(9, 0, &[2]);
    assert_eq!(
        rows[8..],
        [(10, 1), (2, 1), (11, 0)],
        "behind what is hidden"
    );
}

#[test]
fn what_cannot_be_moves_nothing() {
    assert_eq!(brought(1, 0, &[1]), ALL, "into itself");
    assert_eq!(brought(3, 4, &[1]), ALL, "into what is in it");
    assert_eq!(brought(99, 0, &[1]), ALL, "into one that is gone");
    assert_eq!(brought(5, 0, &[99]), ALL, "one that is gone");
    // The other one is gone: they go to the end.
    assert_eq!(brought(6, 99, &[5]), brought(6, 0, &[5]));
}

#[test]
fn a_row_has_three_parts_when_something_goes_into_it() {
    let world = World::new();
    let line = |gap, depth| Mark::Line { gap, depth };
    assert_eq!(world.aim(&[11], 5, 0.1, 9), Some((spot(0, 5), line(4, 0))));
    assert_eq!(
        world.aim(&[11], 5, 0.5, 9),
        Some((spot(5, 0), Mark::Row(4)))
    );
    assert_eq!(world.aim(&[11], 5, 0.9, 9), Some((spot(0, 6), line(5, 0))));
    // Behind an open one is before the first in it.
    assert_eq!(world.aim(&[11], 1, 0.9, 0), Some((spot(1, 2), line(1, 1))));
    // Behind a closed one is behind all that is in it.
    assert_eq!(world.aim(&[5], 9, 0.9, 9), Some((spot(0, 11), line(9, 0))));
}

#[test]
fn behind_the_last_one_the_pointer_says_how_deep() {
    let world = World::new();
    let below = |level| world.aim(&[11], 4, 0.9, level).map(|(spot, _)| spot);
    assert_eq!(below(9), Some(spot(3, 0)));
    assert_eq!(below(2), Some(spot(3, 0)));
    assert_eq!(below(1), Some(spot(1, 0)));
    assert_eq!(below(0), Some(spot(0, 5)));
    // Before the next one there is no question.
    let before = world.aim(&[11], 5, 0.1, 2).map(|(spot, _)| spot);
    assert_eq!(before, Some(spot(0, 5)));
}

#[test]
fn a_moved_row_goes_out_of_its_own_place_and_never_deeper() {
    let world = World::new();
    let own = |key, level| {
        let at = world
            .shown()
            .iter()
            .position(|row| world.all[*row].0 == key);
        let at = Some((at.expect("in sight"), 0.5));
        let found = world.with(&[key], |stand| stand.aim(at, level, &|_| true));
        found.map(|(spot, _, _, rests)| (spot, rests))
    };
    assert_eq!(own(8, 9), Some((spot(7, 0), true)));
    assert_eq!(own(8, 1), Some((spot(6, 0), false)), "out of it");
    assert_eq!(own(8, 0), Some((spot(0, 9), false)));
    assert_eq!(
        own(5, 9),
        Some((spot(0, 6), true)),
        "not into the one above"
    );
    // Over what is in it is still over itself.
    let over = world.aim(&[6], 8, 0.5, 9).map(|(spot, _)| spot);
    assert_eq!(over, Some(spot(0, 9)));
}

#[test]
fn what_may_not_be_is_no_goal() {
    let world = World::new();
    let shown = world.shown();
    let key = |row: usize| world.all[shown[row]].0;
    // Only 1 and 6 take something, and nobody but them stands at the top.
    let may = |aim: &Aim| aim.parent.is_some_and(|row| [1, 6].contains(&key(row)));
    let aim = |row: usize, part| {
        let found = world.with(&[11], |stand| stand.aim(Some((row, part)), 9, &may));
        found.map(|(spot, mark, ..)| (spot, mark))
    };
    assert_eq!(aim(4, 0.1), None);
    assert_eq!(aim(4, 0.5), None);
    assert_eq!(aim(5, 0.1), Some((spot(6, 0), Mark::Row(5))), "all of it");
    // A row that takes nothing has two halves.
    let line = |gap, depth| Mark::Line { gap, depth };
    assert_eq!(aim(1, 0.4), Some((spot(1, 2), line(1, 1))));
    assert_eq!(aim(1, 0.6), Some((spot(1, 3), line(2, 1))));
    // The nearest level that may be.
    assert_eq!(aim(3, 0.9), Some((spot(1, 0), line(4, 1))));
    let below = world.with(&[11], |stand| stand.aim(None, 0, &|_| false));
    let rests = below.map(|(spot, _, _, rests)| (spot, rests));
    assert_eq!(rests, Some((spot(0, 0), true)), "it is the last one");
    assert!(
        world
            .with(&[5], |stand| stand.aim(None, 0, &|_| false))
            .is_none()
    );
}

#[test]
fn keys_lead_among_the_same_and_in_and_out() {
    let world = World::new();
    assert_eq!(world.step(&[5], Step::Up), Some(spot(0, 1)));
    assert_eq!(world.step(&[5], Step::Down), Some(spot(0, 9)));
    assert_eq!(world.step(&[2], Step::Up), None);
    assert_eq!(world.step(&[2], Step::Down), Some(spot(1, 0)));
    assert_eq!(world.step(&[9], Step::First), Some(spot(0, 1)));
    assert_eq!(world.step(&[1], Step::First), None);
    assert_eq!(world.step(&[1], Step::Last), Some(spot(0, 0)));
    assert_eq!(world.step(&[8], Step::Out), Some(spot(6, 0)));
    assert_eq!(world.step(&[4], Step::Out), Some(spot(1, 0)));
    assert_eq!(world.step(&[3], Step::Out), Some(spot(0, 5)));
    assert_eq!(world.step(&[3], Step::In), Some(spot(2, 0)));
    assert_eq!(world.step(&[5], Step::Out), None);
    assert_eq!(world.step(&[1], Step::In), Some(spot(5, 0)), "none above");
    // Several from different levels come together.
    assert_eq!(world.step(&[5, 8], Step::Up), Some(spot(0, 1)));
    assert_eq!(world.step(&[5, 9], Step::Up), Some(spot(0, 1)));
    assert_eq!(world.step(&[5, 9], Step::Down), Some(spot(0, 0)));
}

/// Every place of the pointer over any tree: nothing goes into itself, nothing is lost, what is told is
/// where it lands, and what is said to change nothing changes nothing.
#[test]
fn no_way_leads_into_itself_or_loses_a_row() {
    let mut seed = 7_u32;
    let mut random = |below: usize| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) as usize % below
    };
    let mut told = 0;
    for _ in 0..4_000 {
        let mut all: Vec<Row> = Vec::new();
        for key in 1..=2 + random(12) as u32 {
            let most = all.last().map_or(0, |last| last.1 + 1);
            all.push((key, random(most + 1)));
        }
        let mut keys: Vec<u32> = all.iter().map(|row| row.0).collect();
        let open = keys.iter().copied().filter(|_| random(4) > 0).collect();
        let world = World { all, open };
        let moved: Vec<u32> = (0..=random(3)).map(|_| keys[random(keys.len())]).collect();
        let shown = world.shown();
        let at = (random(8) > 0).then(|| (random(shown.len()), random(100) as f32 / 100.0));
        let (level, no) = (random(5), random(5));
        // Some rows take nothing.
        let may = |aim: &Aim| aim.parent.is_none_or(|row| no == 0 || row % 5 != no);
        let steps = [
            Step::Up,
            Step::Down,
            Step::First,
            Step::Last,
            Step::Out,
            Step::In,
        ];
        let step = steps[random(steps.len())];
        let by_key = random(3) == 0;
        let found = world.with(&moved, |stand| {
            if by_key {
                stand.step(step, &may)
            } else {
                stand.aim(at, level, &may)
            }
        });
        let Some((spot, _, roots, rests)) = found else {
            continue;
        };
        let mut rows = world.all.clone();
        spot.bring(&mut rows, &roots, |row| row.0, |row| &mut row.1);
        let story = || {
            format!(
                "{:?} open {:?}: {roots:?} to {spot:?}",
                world.all, world.open
            )
        };
        assert_eq!(rests, rows == world.all, "{}", story());
        assert!(!(by_key && rests), "{}", story());
        told += usize::from(!rests);
        let mut after: Vec<u32> = rows.iter().map(|row| row.0).collect();
        after.sort_unstable();
        keys.sort_unstable();
        assert_eq!(after, keys, "{}", story());
        // No level is left out.
        let ends = rows.iter().scan(0, |most, row| {
            let is_fine = row.1 <= *most;
            *most = row.1 + 1;
            Some(is_fine)
        });
        assert!(ends.into_iter().all(|is_fine| is_fine), "{}", story());
        // They stand together in the parent and before the other one.
        let of = |key: u32| {
            let at = rows
                .iter()
                .position(|row| row.0 == key)
                .expect("still there");
            let depth = rows[at].1;
            let parent = rows[..at].iter().rev().find(|row| row.1 < depth);
            let next = rows[at + 1..].iter().take_while(|row| row.1 >= depth);
            let next = next.filter(|row| row.1 == depth).map(|row| row.0).next();
            (parent.map(|row| row.0), next)
        };
        for (at, key) in roots.iter().enumerate() {
            let next = roots.get(at + 1).copied().or(spot.before);
            assert_eq!(of(*key), (spot.parent, next), "{}", story());
        }
    }
    assert!(told > 1_500, "only {told} were moved");
}

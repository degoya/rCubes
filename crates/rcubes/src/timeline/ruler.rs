//! The marks above the tracks.

/// The distances between two marks with a name, in milliseconds, and into how many parts each is
/// divided, for [`Timeline::steps`](super::Timeline::steps).
pub const TIMES: [(f64, u32); 15] = [
    (100.0, 2),
    (200.0, 2),
    (500.0, 5),
    (1000.0, 5),
    (2000.0, 4),
    (5000.0, 5),
    (10_000.0, 5),
    (15_000.0, 3),
    (30_000.0, 3),
    (60_000.0, 4),
    (120_000.0, 4),
    (300_000.0, 5),
    (600_000.0, 5),
    (1_800_000.0, 3),
    (3_600_000.0, 4),
];

/// A moment in milliseconds as people write it, such as `1:05` or `1:02:03`, with so many digits of
/// a second.
pub fn clock(at: f64, digits: usize) -> String {
    let digits = digits.min(9);
    let unit = 10_u64.pow(digits as u32);
    let parts = (at.max(0.0) * unit as f64 / 1000.0).round() as u64;
    let (seconds, rest) = (parts / unit, parts % unit);
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    let mut time = match hours {
        0 => format!("{minutes}:{seconds:02}"),
        _ => format!("{hours}:{minutes:02}:{seconds:02}"),
    };
    if digits > 0 {
        time += &format!(".{rest:0digits$}");
    }
    time
}

/// The least distance of two marks with a name, in points.
pub(super) const APART: f32 = 76.0;

/// The distance of two marks with a name that is at least `least`, and its parts. `usual` are those
/// of the program, from small to large; without them it is 1, 2 or 5 with zeros. No part is smaller
/// than a `step` of the axis.
pub(super) fn steps(usual: &[(f64, u32)], least: f64, step: f64) -> (f64, u32) {
    let fits = usual.iter().find(|(far, _)| *far >= least);
    let (far, parts) = fits.or(usual.last()).copied().unwrap_or_else(|| {
        let least = least.max(step).max(f64::MIN_POSITIVE);
        let ten = 10_f64.powf(least.log10().floor());
        let all = [(1.0, 5), (2.0, 4), (5.0, 5), (10.0, 5)];
        // A hair of rounding is no reason for the next one.
        let fits = all.iter().find(|(far, _)| far * ten >= least * 0.999_999);
        fits.map_or((10.0 * ten, 5), |(far, parts)| (far * ten, *parts))
    });
    let parts = parts.max(1);
    let whole = far / f64::from(parts) >= step * 0.999_999;
    (far, if whole { parts } else { 1 })
}

/// A line of the ruler.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Mark {
    pub at: f64,
    /// Only the longer ones have one.
    pub name: Option<String>,
}

/// All marks from one place to another. `name` gets the place and the distance to the next name.
pub(super) fn marks(
    (from, to): (f64, f64),
    (far, parts): (f64, u32),
    name: &dyn Fn(f64, f64) -> String,
) -> Vec<Mark> {
    let small = far / f64::from(parts);
    let first = (from / small).ceil().max(0.0) as u64;
    let mut marks = Vec::new();
    // Nobody sees that many. It only keeps a wrong table from never coming to an end.
    for i in first..first.saturating_add(10_000) {
        let at = i as f64 * small;
        if at > to {
            break;
        }
        let name = i.is_multiple_of(parts.into()).then(|| name(at, far));
        marks.push(Mark { at, name });
    }
    marks
}

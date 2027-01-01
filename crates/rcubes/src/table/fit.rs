//! How wide the columns are.

/// The width of a column.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Width {
    /// As wide as somebody set it, narrower only where the room is short.
    Fixed {
        /// Now.
        now: f32,
        /// It gives way and can be dragged down to this.
        least: f32,
        /// It can be dragged up to this.
        most: f32,
    },
    /// What the others leave. Several share it by their numbers.
    Rest {
        /// Its part.
        share: f32,
        /// The others give way before it gets narrower than this.
        least: f32,
    },
}

impl Width {
    /// As wide as this, to be dragged between a third of it, at least 24, and 640.
    pub fn fixed(now: f32) -> Self {
        Self::Fixed {
            now,
            least: (now / 3.0).max(24.0).min(now),
            most: now.max(640.0),
        }
    }

    /// What the others leave.
    pub const REST: Self = Self::Rest {
        share: 1.0,
        least: 80.0,
    };

    fn least(self) -> f32 {
        match self {
            Self::Fixed { least, .. } | Self::Rest { least, .. } => least,
        }
    }

    /// What the program holds for it, which may be more than there is room for.
    pub(super) fn now(self) -> Option<f32> {
        match self {
            Self::Fixed { now, .. } => Some(now),
            Self::Rest { .. } => None,
        }
    }

    /// A width that somebody wants, within its bounds. `None` for a rest, and for what is no number.
    pub(super) fn held(self, wanted: f32) -> Option<f32> {
        match self {
            Self::Fixed { least, most, .. } if wanted.is_finite() => {
                Some(wanted.round().max(least).min(most))
            }
            _ => None,
        }
    }
}

/// What the widths are worked out from, one for each column.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Wish {
    pub width: Width,
    /// Where it is too narrow for all, the lowest goes first, of equal ones the last. `None` stays.
    pub leaves: Option<i32>,
}

/// The columns that have room, by their numbers, with their widths. First the fixed ones give way,
/// each by its part of what it has above its least width, then columns are left out.
pub(super) fn fit(wishes: &[Wish], room: f32, gap: f32) -> Vec<(usize, f32)> {
    let mut shown: Vec<usize> = (0..wishes.len()).collect();
    loop {
        let gaps = gap * shown.len().saturating_sub(1) as f32;
        let free = (room - gaps).max(0.0);
        let least: f32 = shown.iter().map(|at| wishes[*at].width.least()).sum();
        let goes = shown.iter().enumerate().rev();
        let goes = goes.filter_map(|(place, at)| Some((wishes[*at].leaves?, place)));
        // The first of the lowest, from the end on.
        let goes = goes.reduce(|one, other| if other.0 < one.0 { other } else { one });
        if let Some((_, place)) = goes.filter(|_| least > free && shown.len() > 1) {
            shown.remove(place);
            continue;
        }
        return widths(wishes, &shown, free);
    }
}

/// The room in which no column has to give way.
pub(super) fn needed(wishes: &[Wish], gap: f32) -> f32 {
    let widths = wishes.iter().map(|wish| match wish.width {
        Width::Fixed { now, .. } => now,
        Width::Rest { least, .. } => least,
    });
    widths.sum::<f32>() + gap * wishes.len().saturating_sub(1) as f32
}

fn widths(wishes: &[Wish], shown: &[usize], free: f32) -> Vec<(usize, f32)> {
    let (mut fixed, mut slack, mut shares, mut rest) = (0.0, 0.0, 0.0, 0.0);
    for at in shown {
        match wishes[*at].width {
            Width::Fixed { now, least, .. } => {
                fixed += now;
                slack += (now - least).max(0.0);
            }
            Width::Rest { share, least } => {
                shares += share;
                rest += least;
            }
        }
    }
    let short = (fixed + rest - free).clamp(0.0, slack);
    let part = if slack > 0.0 { short / slack } else { 0.0 };
    let left = (free - fixed + short).max(0.0);
    let width = |at: &usize| match wishes[*at].width {
        Width::Fixed { now, least, .. } => now - (now - least).max(0.0) * part,
        // Each has its least first, as far as there is room, and a share of what is left.
        Width::Rest { share, least } => {
            let sure = if rest > 0.0 {
                least * (left / rest).min(1.0)
            } else {
                0.0
            };
            sure + (left - rest).max(0.0) * share / shares.max(f32::EPSILON)
        }
    };
    shown.iter().map(|at| (*at, width(at))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// rCommander's file list: name, extension, size and date.
    fn files() -> Vec<Wish> {
        let fixed = |now, least| Width::Fixed {
            now,
            least,
            most: 640.0,
        };
        let widths = [
            Width::REST,
            fixed(56.0, 24.0),
            fixed(96.0, 40.0),
            fixed(128.0, 48.0),
        ];
        let wish = |width| Wish {
            width,
            leaves: None,
        };
        widths.map(wish).to_vec()
    }

    fn just_widths(wishes: &[Wish], room: f32) -> Vec<f32> {
        let shown = fit(wishes, room, 8.0);
        shown.into_iter().map(|(_, width)| width).collect()
    }

    #[test]
    fn the_rest_takes_what_the_fixed_ones_leave() {
        let wide = just_widths(&files(), 739.0);
        assert_eq!(wide, [435.0, 56.0, 96.0, 128.0]);
        let narrow = just_widths(&files(), 439.0);
        assert_eq!(wide[0] - narrow[0], 300.0, "only the rest grows");
    }

    #[test]
    fn where_it_is_narrow_the_fixed_ones_give_way_in_proportion() {
        // 21 short of the 80 of the name, 168 to give.
        assert_eq!(just_widths(&files(), 363.0), [80.0, 52.0, 89.0, 118.0]);
        assert_eq!(just_widths(&files(), 384.0), [80.0, 56.0, 96.0, 128.0]);
    }

    #[test]
    fn too_narrow_for_all_the_last_goes_first_and_what_stays_stays() {
        let mut files = files();
        for wish in &mut files[1..] {
            wish.leaves = Some(0);
        }
        // Sorted by it.
        files[3].leaves = Some(i32::MAX);
        let shown = |room| -> Vec<usize> {
            let shown = fit(&files, room, 8.0);
            shown.into_iter().map(|(at, _)| at).collect()
        };
        assert_eq!(shown(216.0), [0, 1, 2, 3]);
        assert_eq!(shown(215.0), [0, 1, 3]);
        assert_eq!(shown(150.0), [0, 3]);
        assert_eq!(shown(100.0), [0]);
        assert_eq!(shown(10.0), [0], "never none");
    }

    #[test]
    fn nothing_is_wider_than_the_room_when_columns_may_go() {
        let mut files = files();
        for (at, wish) in files.iter_mut().enumerate().skip(1) {
            wish.leaves = Some(-i32::try_from(at).expect("few"));
        }
        for room in 0..900_u16 {
            let shown = fit(&files, f32::from(room), 8.0);
            let gaps = 8.0 * (shown.len() - 1) as f32;
            let all: f32 = shown.iter().map(|(_, width)| width).sum::<f32>() + gaps;
            assert!(all <= f32::from(room) + 0.01, "{all} in {room}");
        }
    }

    #[test]
    fn several_rests_share() {
        let rest = |share| Wish {
            width: Width::Rest { share, least: 20.0 },
            leaves: None,
        };
        assert_eq!(just_widths(&[rest(3.0), rest(1.0)], 88.0), [50.0, 30.0]);
        assert_eq!(just_widths(&[rest(3.0), rest(1.0)], 28.0), [10.0, 10.0]);
    }

    #[test]
    fn a_dragged_width_holds_its_bounds() {
        let width = files()[1].width;
        assert_eq!(width.held(1.0), Some(24.0));
        assert_eq!(width.held(10_000.0), Some(640.0));
        assert_eq!(width.held(99.6), Some(100.0));
        assert_eq!(width.held(f32::NAN), None);
        assert_eq!(Width::REST.held(300.0), None);
    }
}

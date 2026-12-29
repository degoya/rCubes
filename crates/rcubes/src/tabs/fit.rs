//! Which tabs have room, and where a dragged one goes.

use std::ops::Range;

/// Which of the tabs with these widths show in `room`, with `spacing` between them: all of them when
/// they fit. Else as many as leave room for the button of the list behind them, which is `more` wide:
/// from the first on while the chosen tab is among those, else those that end with the chosen one and
/// reach as far back, then forward, as there is room. The chosen tab always shows.
pub(super) fn visible(
    widths: &[f32],
    chosen: usize,
    room: f32,
    more: f32,
    spacing: f32,
) -> Range<usize> {
    let row = |range: Range<usize>| {
        widths[range.clone()].iter().sum::<f32>() + spacing * range.len().saturating_sub(1) as f32
    };
    // Half a dot, so that rounding does not send away a tab that just fits.
    if widths.is_empty() || row(0..widths.len()) <= room + 0.5 {
        return 0..widths.len();
    }
    let chosen = chosen.min(widths.len().saturating_sub(1));
    let room = room - more - spacing + 0.5;
    let first = (0..widths.len())
        .take_while(|&end| row(0..end + 1) <= room)
        .count();
    if chosen < first {
        return 0..first;
    }
    let mut start = chosen;
    while start > 0 && row(start - 1..chosen + 1) <= room {
        start -= 1;
    }
    let mut end = chosen + 1;
    while end < widths.len() && row(start..end + 1) <= room {
        end += 1;
    }
    start..end
}

/// The number that the tab `from` gets in the gap before the tab `gap`, which is counted with the
/// tab still in its place. `None` when it stays where it is.
pub(super) fn target(from: usize, gap: usize) -> Option<usize> {
    let to = if gap > from { gap - 1 } else { gap };
    (to != from).then_some(to)
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use super::target;

    const SPACING: f32 = 2.0;
    /// Five tabs 40 wide; the button behind them 20 wide.
    const WIDTHS: [f32; 5] = [40.0; 5];
    const MORE: f32 = 20.0;
    /// Room for two tabs and the button: 40 + 2 + 40, then 2 and 20.
    const TWO: f32 = 104.0;

    fn visible(widths: &[f32], chosen: usize, room: f32) -> Range<usize> {
        super::visible(widths, chosen, room, MORE, SPACING)
    }

    #[test]
    fn tabs_that_fit_all_show() {
        let all = 5.0 * 40.0 + 4.0 * SPACING;
        assert_eq!(visible(&WIDTHS, 4, all), 0..5);
        assert_eq!(visible(&WIDTHS, 0, 1000.0), 0..5);
        assert_eq!(visible(&[], 0, 0.0), 0..0);
        assert_eq!(visible(&[], 0, -5.0), 0..0);
    }

    #[test]
    fn a_chosen_tab_among_the_first_keeps_them_from_the_start() {
        assert_eq!(visible(&WIDTHS, 0, TWO), 0..2);
        assert_eq!(visible(&WIDTHS, 1, TWO), 0..2);
        assert_eq!(visible(&WIDTHS, 1, TWO - 1.0), 1..2);
    }

    #[test]
    fn a_chosen_tab_further_on_shows_with_those_before_it() {
        assert_eq!(visible(&WIDTHS, 2, TWO), 1..3);
        assert_eq!(visible(&WIDTHS, 4, TWO), 3..5);
        // Three fit: they end with the chosen one.
        assert_eq!(visible(&WIDTHS, 3, TWO + 42.0), 1..4);
    }

    #[test]
    fn room_left_before_the_chosen_tab_goes_to_those_after_it() {
        // A wide first tab leaves no room before the second; the third still fits after it.
        let widths = [90.0, 40.0, 40.0, 40.0];
        assert_eq!(visible(&widths, 1, TWO), 1..3);
    }

    #[test]
    fn the_chosen_tab_stays_even_when_it_alone_is_too_wide() {
        let widths = [40.0, 300.0, 40.0];
        assert_eq!(visible(&widths, 1, TWO), 1..2);
        assert_eq!(visible(&WIDTHS, 3, 10.0), 3..4);
        // A number past the end is the last tab.
        assert_eq!(visible(&WIDTHS, 9, TWO), 3..5);
    }

    #[test]
    fn a_drop_beside_the_tab_itself_moves_nothing() {
        // A before C of [A, B, C] gets number 1, A after C number 2; B before or after itself stays.
        assert_eq!(target(0, 2), Some(1));
        assert_eq!(target(0, 3), Some(2));
        assert_eq!(target(2, 0), Some(0));
        assert_eq!(target(1, 1), None);
        assert_eq!(target(1, 2), None);
        assert_eq!(target(0, 0), None);
    }
}

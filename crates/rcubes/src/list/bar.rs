//! Where the thumb of a scroll bar is, and where the hand wants it.

/// Where a list stands: what the bar shows, and what a drag or a click on it asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Extent {
    /// How far it is scrolled.
    pub offset: f64,
    /// How much is in sight.
    pub page: f64,
    /// How high all of it is.
    pub total: f64,
    /// It stands still only at multiples of this, 0 for everywhere.
    pub step: f64,
    /// The shortest the thumb gets, so there is always something to take hold of.
    pub least: f32,
}

/// Where a press on the bar landed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Hit {
    /// Above the thumb: a page back.
    Above,
    /// On the thumb, so far below its upper edge. A drag keeps it there under the pointer.
    Thumb(f32),
    /// Below the thumb: a page on.
    Below,
}

impl Extent {
    /// Where all of it fits, but for what is lost when its height becomes a shorter number for the layout, all
    /// of it is in sight. That is more the higher it is, and always less than half a dot of up to two million.
    pub fn settled(mut self) -> Self {
        let lost = (self.total * 2.0 * f64::from(f32::EPSILON)).max(0.001);
        if self.total > self.page && self.total - self.page <= lost {
            self.page = self.total;
        }
        self
    }

    /// How far it can be scrolled.
    pub fn farthest(&self) -> f64 {
        (self.total - self.page).max(0.0)
    }

    /// Whether there is more than fits.
    pub fn scrolls(&self) -> bool {
        self.farthest() > 0.0
    }

    /// The thumb on a track so long: where it begins and how long it is.
    pub fn thumb(&self, track: f32) -> (f32, f32) {
        let track = track.max(0.0);
        let share = (self.page / self.total.max(1.0)) as f32;
        let length = (track * share).clamp(self.least.min(track), track);
        let at = if self.scrolls() {
            (self.offset / self.farthest()).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        ((track - length) * at, length)
    }

    /// Where a press so far below the beginning of the track lands.
    pub fn hit(&self, track: f32, y: f32) -> Hit {
        let (start, length) = self.thumb(track);
        if y < start {
            Hit::Above
        } else if y >= start + length {
            Hit::Below
        } else {
            Hit::Thumb(y - start)
        }
    }

    /// Where to scroll so that the thumb begins there.
    pub fn offset_at(&self, track: f32, start: f32) -> f64 {
        let room = track - self.thumb(track).1;
        if room <= 0.0 {
            return self.offset;
        }
        let share = f64::from(start / room).clamp(0.0, 1.0);
        // Not a number comes from nowhere but a broken pointer.
        let share = if share.is_nan() { 0.0 } else { share };
        self.held(share * self.farthest())
    }

    /// The nearest place where it may stand.
    pub fn held(&self, offset: f64) -> f64 {
        // The end is no multiple where headings stand between the rows.
        if offset >= self.farthest() {
            return self.farthest();
        }
        let offset = if self.step > 0.0 {
            (offset / self.step).round() * self.step
        } else {
            offset
        };
        offset.clamp(0.0, self.farthest())
    }

    /// A page back.
    pub fn page_back(&self) -> f64 {
        self.held(self.offset - self.page)
    }

    /// A page on.
    pub fn page_on(&self) -> f64 {
        self.held(self.offset + self.page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROW: f64 = 24.0;

    /// 101 rows, ten of them in sight, from this row on.
    fn full(top: u32) -> Extent {
        Extent {
            offset: f64::from(top) * ROW,
            page: 10.0 * ROW,
            total: 101.0 * ROW,
            step: ROW,
            least: 16.0,
        }
    }

    fn huge() -> Extent {
        Extent {
            offset: 0.0,
            page: 40.0 * ROW,
            total: 100_001.0 * ROW,
            step: ROW,
            least: 16.0,
        }
    }

    fn room(extent: Extent, track: f32) -> f32 {
        track - extent.thumb(track).1
    }

    fn row_at(extent: Extent, track: f32, start: f32) -> f64 {
        extent.offset_at(track, start) / ROW
    }

    #[test]
    fn the_thumb_is_a_pages_share_of_the_track_where_the_list_stands() {
        let (start, length) = full(0).thumb(200.0);
        assert_eq!(start, 0.0);
        assert!((length - 200.0 * 10.0 / 101.0).abs() < 0.01, "{length}");
        let (start, length) = full(91).thumb(200.0);
        assert!((start + length - 200.0).abs() < 0.01, "the last page");
        assert_eq!(huge().thumb(200.0).1, 16.0);
    }

    #[test]
    fn the_pointer_leads_to_a_place_from_the_first_to_the_last() {
        let (extent, room) = (full(0), room(full(0), 200.0));
        assert_eq!(row_at(extent, 200.0, 0.0), 0.0);
        assert_eq!(row_at(extent, 200.0, room), 91.0);
        assert_eq!(row_at(extent, 200.0, room / 4.0), 23.0, "22.75 rounded");
        assert_eq!(row_at(extent, 200.0, -50.0), 0.0);
        assert_eq!(row_at(extent, 200.0, room + 500.0), 91.0);
        assert_eq!(row_at(extent, 200.0, f32::NAN), 0.0);
        assert_eq!(row_at(huge(), 200.0, 46.0), 24_990.0);
        assert_eq!(row_at(huge(), 200.0, 184.0), 99_961.0);
    }

    #[test]
    fn a_dragged_thumb_lands_on_every_row_it_is_drawn_at() {
        for top in 0..=91 {
            let (start, _) = full(top).thumb(2_000.0);
            assert_eq!(row_at(full(top), 2_000.0, start), f64::from(top));
        }
    }

    #[test]
    fn the_track_beside_the_thumb_turns_a_page() {
        assert_eq!(full(0).hit(200.0, 5.0), Hit::Thumb(5.0));
        assert_eq!(full(0).hit(200.0, 100.0), Hit::Below);
        assert_eq!(full(91).hit(200.0, 10.0), Hit::Above);
        let pages = (full(50).page_back() / ROW, full(50).page_on() / ROW);
        assert_eq!(pages, (40.0, 60.0));
        assert_eq!(full(5).page_back(), 0.0);
        assert_eq!(full(85).page_on() / ROW, 91.0);
    }

    #[test]
    fn a_list_that_fits_does_not_scroll() {
        let short = Extent {
            total: 6.0 * ROW,
            ..full(0)
        };
        assert!(!short.scrolls() && full(0).scrolls());
        assert_eq!(short.thumb(100.0), (0.0, 100.0));
        assert_eq!(short.offset_at(100.0, 50.0), 0.0);
        assert_eq!((short.page_back(), short.page_on()), (0.0, 0.0));
    }

    #[test]
    fn without_steps_it_stands_everywhere() {
        let free = Extent {
            step: 0.0,
            ..full(0)
        };
        assert_eq!(free.held(30.5), 30.5);
        assert_eq!(full(0).held(30.5), ROW);
    }

    #[test]
    fn what_a_shorter_number_loses_is_nothing_to_scroll() {
        for rows in [1, 7, 200, 9_999, 100_000] {
            let total = f64::from(rows) * f64::from(18.9_f32);
            let of = |page: f64| {
                let extent = Extent {
                    offset: 0.0,
                    page,
                    total,
                    step: 1.0,
                    least: 2.0,
                };
                extent.settled().scrolls()
            };
            assert!(!of(f64::from(total as f32)), "{rows}");
            assert!(!of(f64::from((total as f32).next_down())), "{rows}");
            assert!(of(total - 1.0), "a dot less for {rows}");
        }
    }
}

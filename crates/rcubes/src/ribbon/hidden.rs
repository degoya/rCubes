//! A ribbon that is away: the thin line that brings it back.

use iced_core::{Font, Size, text::Renderer};
use iced_widget::{Space, mouse_area};

use super::band::{Band, Kind, Parts, rectangle};
use super::face::{Act, Maker};
use super::state::Change;

/// As high as the smallest that can be hit.
const LINE: f32 = 24.0;
/// In a look of a program the button is smaller and stands at the end of the line, so far from the edge.
const SIGN: (Size, f32) = (Size::new(24.0, 16.0), 12.0);
const EDGE: f32 = 8.0;

impl<'a, T, Message, R> Band<'a, T, Message, R>
where
    T: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// The line. Gives its height. All of it brings the ribbon back.
    pub(super) fn make_away(
        &self,
        maker: &Maker<'_>,
        parts: &mut Parts<'a, T, Message, R>,
        width: f32,
    ) -> f32 {
        let words = &self.ribbon.words.show;
        if self.look.usual {
            let size = Size::new(width, LINE);
            let part = maker.away(words, size);
            parts.add(Kind::Placed, "away", part, rectangle(0.0, 0.0, size));
            return LINE;
        }
        let back = Act::Change(Change::Peek(true));
        let (size, dots) = SIGN;
        let sign = (maker.look.more, dots, words.as_str());
        let part = maker.sign(sign, size, false, back.clone(), None);
        let x = (width - EDGE - size.width).max(0.0);
        // Before the line, so that a press on it is not one on the line, too.
        parts.add(Kind::Placed, "away", part, rectangle(x, 0.0, size));
        let line = Size::new(width, size.height);
        // no-keyboard: the button on it does the same
        let part = mouse_area(Space::new().width(width).height(size.height)).on_press(back);
        parts.add(Kind::Placed, "line", part.into(), rectangle(0.0, 0.0, line));
        size.height
    }
}

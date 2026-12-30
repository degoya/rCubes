//! Back and forward.

use iced_core::text::Renderer;
use iced_core::{Alignment, Font};
use iced_widget::Row;

use super::icon_button;
use super::segments::in_row;
use crate::Element;
use crate::float::Tooltip;
use crate::icon::{Glyph, Icon};
use crate::look;
use crate::theme::{Density, space};

/// The way back and the way on, made by [`back_forward`].
pub struct BackForward<'a, Message, Renderer = iced_widget::Renderer> {
    names: [String; 2],
    ways: [Option<Message>; 2],
    signs: [Glyph; 2],
    between: Option<Element<'a, Message, Renderer>>,
    density: Density,
    look: Option<look::Button>,
    tip: look::Tooltip,
}

/// Two icons beside each other that go back and forward: through what was open, or by a month. Each
/// has its name in a hint, and without a message it is disabled. The arrows go from one to the other.
pub fn back_forward<'a, Message, Renderer>(
    names: [impl Into<String>; 2],
    ways: [Option<Message>; 2],
) -> BackForward<'a, Message, Renderer> {
    BackForward {
        names: names.map(Into::into),
        ways,
        signs: [Icon::Back, Icon::Forward].map(Into::into),
        between: None,
        density: Density::default(),
        look: None,
        tip: look::Tooltip::default(),
    }
}

impl<'a, Message, Renderer> BackForward<'a, Message, Renderer> {
    /// Stands between the two, such as the month that shows.
    #[must_use]
    pub fn between(mut self, between: impl Into<Element<'a, Message, Renderer>>) -> Self {
        self.between = Some(between.into());
        self
    }

    /// Other icons than the arrows, such as angles of the program's own font.
    #[must_use]
    pub fn signs(mut self, signs: [impl Into<Glyph>; 2]) -> Self {
        self.signs = signs.map(Into::into);
        self
    }

    /// How high the two are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Draws both and their hints as the program does, instead of their [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Button, tip: look::Tooltip) -> Self {
        (self.look, self.tip) = (Some(look), tip);
        self
    }
}

impl<'a, Message, R> From<BackForward<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(pair: BackForward<'a, Message, R>) -> Self {
        let BackForward {
            names: [back, on],
            ways: [to_back, to_on],
            signs: [left, right],
            between,
            density,
            look,
            tip,
        } = pair;
        let one = |sign, name: String, way| {
            let one = icon_button(sign, name.clone(), way).density(density);
            let one = match look.clone() {
                Some(look) => one.look(look),
                None => one,
            };
            Tooltip::new(one, name).look(tip.clone())
        };
        let all = Row::new()
            .push(one(left, back, to_back))
            .push(between)
            .push(one(right, on, to_on))
            .spacing(space::TINY)
            .align_y(Alignment::Center);
        in_row(all, None)
    }
}

//! Smaller, how large, larger, and as large as there is room for.

use iced_core::text::Renderer;
use iced_core::{Alignment, Font, Length};
use iced_widget::{Row, container};

use super::segments::in_row;
use super::{Button, icon_button};
use crate::float::Tooltip;
use crate::icon::{Glyph, Icon};
use crate::text::{Size, shortened};
use crate::theme::Density;
use crate::{Element, look};

/// Minus, how large something is shown, and plus. Made by [`zoom`].
#[derive(Debug, Clone)]
pub struct Zoom<Message> {
    words: String,
    names: [String; 2],
    ways: [Option<Message>; 2],
    fit: Option<(String, bool, Option<Message>)>,
    density: Density,
    look: Option<look::Zoom>,
}

/// How large a picture or a text is shown, between a button that makes it smaller and one that makes it
/// larger. The words are such as "125 %" in the language of the program, and the names, such as
/// "Smaller" and "Larger", stand in the hints. At its end a way has no message, and the button is
/// disabled.
///
/// The arrows go from one button to the other. It may stand in a [status bar](crate::status::status_bar).
pub fn zoom<Message>(
    words: impl Into<String>,
    names: [impl Into<String>; 2],
    ways: [Option<Message>; 2],
) -> Zoom<Message> {
    Zoom {
        words: words.into(),
        names: names.map(Into::into),
        ways,
        fit: None,
        density: Density::default(),
        look: None,
    }
}

impl<Message> Zoom<Message> {
    /// A button behind them that shows all of it. While it is on, that is so already, and it goes back
    /// to 100 percent.
    #[must_use]
    pub fn fit(mut self, name: impl Into<String>, on: bool, message: Option<Message>) -> Self {
        self.fit = Some((name.into(), on, message));
        self
    }

    /// How high the buttons are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Zoom) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<Zoom<Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(zoom: Zoom<Message>) -> Self {
        let Zoom {
            words,
            names: [less, more],
            ways: [to_less, to_more],
            fit,
            density,
            look,
        } = zoom;
        let look = look.unwrap_or_default();
        let hinted = |button: Button<Message>, name: String| {
            let button = button.density(density);
            let button = match look.button.clone() {
                Some(look) => button.look(look),
                None => button,
            };
            // It stands mostly at the bottom of a window.
            Tooltip::new(button, name).above().look(look.tip.clone())
        };
        let one =
            |sign: Glyph, name: String, way| hinted(icon_button(sign, name.clone(), way), name);
        let color = look.color.clone();
        let shown = shortened(words.clone()).style(move |theme| iced_widget::text::Style {
            color: color.as_ref().map(|color| color.style(theme, ())),
        });
        let shown = match look.text {
            Some(size) => shown.points(size),
            None => shown.size(Size::Note),
        };
        let shown = match look.font {
            Some(font) => shown.font(font),
            None => shown,
        };
        // The same room for every number, so that a button never goes away from below the pointer.
        let shown = container(shown).align_x(Alignment::Center);
        let shown = match look.width {
            Some(width) => shown.width(Length::Fixed(width)),
            None => shown,
        };
        let [minus, plus] = look.signs;
        let fit = fit.map(|(name, on, message)| {
            hinted(icon_button(Icon::Fit, name.clone(), message).on(on), name)
        });
        let all = Row::new()
            .push(one(minus, less, to_less))
            .push(shown)
            .push(one(plus, more, to_more))
            .push(fit)
            .spacing(look.gap)
            .align_y(Alignment::Center);
        in_row(all, Some(words))
    }
}

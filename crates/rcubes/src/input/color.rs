//! Any colour, with the hand, the keyboard or as text.

pub(super) mod paint;
mod picked;
mod told;

use std::rc::Rc;

use iced_core::text::{Alignment, Renderer};
use iced_core::{Color, Font, Length, Theme, border};
use iced_widget::button::{Status, Style};
use iced_widget::{Column, Row, Space, Text, container};

use super::dots::dotted_if;
use super::drag::{Drag, Face};
use super::steps::Steps;
use super::{ICON, field};
use crate::Element;
use crate::access::Role as Kind;
use crate::float::Tooltip;
use crate::focus::{Marked, Stop, key};
use crate::icon::{self, Icon};
use crate::theme::{Colors, Density, RADIUS, Rgb, Role, space};
pub use picked::PickedColor;
use told::{Said, Told};

type OnChange<'a, Message> = Rc<dyn Fn(PickedColor) -> Message + 'a>;

/// How high the area is.
const AREA: f32 = 144.0;
/// The smallest thing to hit.
const SWATCH: f32 = 24.0;
/// Eight swatches in a row.
const WIDTH: f32 = 8.0 * SWATCH + 7.0 * space::SMALL;
/// So many colours are remembered.
const REMEMBERED: usize = 8;

/// The words of a [`color_picker`], in the language of the program.
#[derive(Debug, Clone)]
pub struct ColorWords {
    /// The name of the area, such as "Saturation and brightness". Its value is told in this order.
    pub shade: String,
    /// The name of the line, such as "Hue".
    pub hue: String,
    /// The label of the field, such as "Hex value".
    pub hex: Marked,
    /// What is wrong with a text that is no colour, and how to put it right.
    pub wrong: String,
}

/// Any colour, made by [`color_picker`].
pub struct ColorPicker<'a, Message> {
    words: ColorWords,
    picked: &'a PickedColor,
    swatches: Vec<(String, Vec<(Rgb, String)>)>,
    on_change: Option<OnChange<'a, Message>>,
    on_end: Option<Message>,
    density: Density,
    width: Length,
}

/// An area for saturation and brightness, a line for the hue and a field for the value such as
/// `#1db954`, all for one colour that the program keeps. It is disabled until
/// [`ColorPicker::on_change`] gives it a message.
///
/// In the area the arrows left and right, Home and End change the saturation, up and down and the
/// page keys the brightness. With Shift, arrows and drags are finer.
///
/// It stands anywhere, also in a [`Popover`](crate::float::Popover), there best in a `scrollable`,
/// because a small window may be lower than the picker.
pub fn color_picker<Message>(words: ColorWords, picked: &PickedColor) -> ColorPicker<'_, Message> {
    ColorPicker {
        words,
        picked,
        swatches: Vec::new(),
        on_change: None,
        on_end: None,
        density: Density::default(),
        width: Length::Fixed(WIDTH),
    }
}

impl<'a, Message> ColorPicker<'a, Message> {
    /// Colours to choose from under a title, each with its name, or its value where it has none.
    /// To be called again for more groups. An empty one does not show.
    #[must_use]
    pub fn swatches(
        mut self,
        title: impl Into<String>,
        colors: impl IntoIterator<Item = (Rgb, impl Into<String>)>,
    ) -> Self {
        let colors = colors.into_iter();
        let colors = colors.map(|(color, name)| (color, name.into())).collect();
        self.swatches.push((title.into(), colors));
        self
    }

    /// What is sent with each change, also in the middle of a drag, and with each letter in the
    /// field. The program keeps what it gets and gives it in again.
    #[must_use]
    pub fn on_change(mut self, on_change: impl Fn(PickedColor) -> Message + 'a) -> Self {
        self.on_change = Some(Rc::new(on_change));
        self
    }

    /// What is sent once after the colour has changed: the hand let go, a swatch was pressed, Enter
    /// was, or the keys have come to rest. All changes before it are one thing to undo.
    ///
    /// It does not come when the picker leaves the view before. A program that closes a popover
    /// round it does the same then.
    #[must_use]
    pub fn on_end(mut self, on_end: Message) -> Self {
        self.on_end = Some(on_end);
        self
    }

    /// How high the field and the line are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// How wide it is, else as wide as eight swatches.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}

/// Puts a colour to the front of those that were used last, for
/// [`ColorPicker::swatches`]. At most eight stay. Best when the picker closes, because the swatches
/// would change their places under the hand.
pub fn remember_color(used: &mut Vec<Rgb>, color: Rgb) {
    used.retain(|known| *known != color);
    used.insert(0, color);
    used.truncate(REMEMBERED);
}

impl<'a, Message, R> From<ColorPicker<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(picker: ColorPicker<'a, Message>) -> Self {
        let ColorPicker {
            words,
            picked,
            swatches,
            on_change,
            on_end,
            density,
            width,
        } = picker;
        let (now, disabled) = (picked.rgb(), on_change.is_none());
        let [saturation, brightness] = picked.shade();
        let drag = |face, name: &str, value: String, at, steps: [Steps; 2], picks| {
            let height = match face {
                Face::Shades(_) => AREA,
                _ => density.control(),
            };
            let stop = Stop::choice(
                Space::new().width(Length::Fill).height(height),
                name,
                None,
                None,
            )
            .role(Kind::Slider)
            .value(value)
            .enabled(!disabled);
            let picks: fn(&PickedColor, [f64; 2]) -> PickedColor = picks;
            Element::new(Drag {
                content: stop.into(),
                face,
                who: key(name),
                value: at,
                steps,
                fine: steps.map(|steps| steps.by(FINE)),
                usual: None,
                upright: false,
                reversed: false,
                page: None,
                on_change: on_change.clone().map(|send| {
                    let send = move |at| {
                        let to = picks(picked, at);
                        let counts = to.rgb() != now;
                        (send(to), counts)
                    };
                    Box::new(send) as Box<dyn Fn(_) -> _ + 'a>
                }),
                on_end: on_end.clone(),
            })
        };
        let area = drag(
            Face::Shades(picked.hue()),
            &words.shade,
            format!("{saturation:.0}\u{a0}%, {brightness:.0}\u{a0}%"),
            [saturation, brightness],
            [percent(100.0); 2],
            |picked, at| picked.with_shade(at),
        );
        let line = drag(
            Face::Hues,
            &words.hue,
            format!("{:.0}°", picked.hue()),
            [picked.hue(), 0.0],
            [percent(360.0), Steps::NONE],
            |picked, [hue, _]| picked.with_hue(hue),
        );
        let told = |content| {
            Element::new(Told {
                content,
                now,
                on_change: on_change.clone(),
                on_end: on_end.clone(),
            })
        };
        let mut hex = field(words.hex, &picked.text)
            .error(picked.wrong.then_some(words.wrong))
            .density(density);
        if !disabled {
            hex = hex
                .on_input(|text| Said::Goes(picked.typed(text)))
                .on_submit(Said::Is(picked.entered()));
        }
        let shown = container(sample(now, density.control()));
        let hue = Row::new().push(shown).push(line).spacing(space::MEDIUM);
        let mut all = Column::new()
            .push(area)
            .push(hue)
            .push(told(hex.into()))
            .spacing(space::MEDIUM)
            .width(width);
        for (title, colors) in swatches {
            if colors.is_empty() {
                continue;
            }
            let colors = colors.into_iter().map(|(color, name)| {
                let press = (!disabled).then(|| Said::Is(picked.with(color)));
                let swatch = told(swatch(color, &name, color == now, press).into());
                Tooltip::new(swatch, name).into()
            });
            let colors = Row::with_children(colors).spacing(space::SMALL).wrap();
            let title = Text::new(title).width(Length::Fill);
            all = all.push(Column::new().push(title).push(colors).spacing(space::TINY));
        }
        all.into()
    }
}

/// One step with Shift, about as fine as the screen shows it.
const FINE: f64 = 0.5;

fn percent(high: f64) -> Steps {
    Steps {
        low: 0.0,
        high,
        step: 1.0,
    }
}

/// A square in a colour.
pub(super) fn sample<'a, Message, R>(color: Rgb, size: f32) -> Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    let square = container(Space::new()).width(size).height(size);
    square
        .style(move |theme| container::background(Color::from(color)).border(edge(theme, false)))
        .into()
}

fn edge(theme: &Theme, strong: bool) -> iced_core::Border {
    let colors = Colors::of(theme);
    let (color, width) = if strong {
        (colors.get(Role::Text), 2)
    } else {
        (colors.field_border(), 1)
    };
    border::rounded(RADIUS)
        .color(Color::from(color))
        .width(width)
}

/// A colour to press. The chosen one has a tick.
fn swatch<'a, R>(color: Rgb, name: &str, chosen: bool, on_press: Option<Said>) -> Stop<'a, Said, R>
where
    R: Renderer<Font = Font> + 'a,
{
    let disabled = on_press.is_none();
    let tick = chosen.then(|| icon::icon(Icon::Confirm, ICON).align_x(Alignment::Center));
    // no-keyboard: the stop below goes round it
    let face = iced_widget::button(container(tick).center(SWATCH))
        .padding(0)
        .style(move |theme, status| Style {
            background: Some(Color::from(color).into()),
            text_color: color.on().into(),
            border: if disabled {
                border::rounded(RADIUS)
            } else {
                edge(theme, matches!(status, Status::Hovered | Status::Pressed))
            },
            ..Style::default()
        })
        .on_press_maybe(on_press.clone());
    let face = dotted_if(disabled, RADIUS, face);
    Stop::button(face, name, on_press).checked(chosen)
}

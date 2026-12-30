//! Small ones: a count, a pane with nothing in it, and a part that folds.

use iced_core::text::{self, Wrapping};
use iced_core::{Alignment, Color, Font, Length, Padding, Theme};
use iced_widget::button::{Status, Style};
use iced_widget::{Column, button, container, scrollable, space as gap};

use super::ICON;
use super::said::said;
use crate::focus::{Marked, Stop};
use crate::icon::{Icon, labelled};
use crate::input;
use crate::text::{Size, muted, shortened};
use crate::theme::{Colors, Density, RADIUS, Role, space};
use crate::{Element, access};

/// How wide the words of an empty pane get.
const WIDEST: f32 = 360.0;

/// A number on the accent colour, for example of unread messages. Above `limit` it shows the limit
/// and a plus, `99+`; 0 shows nothing. The label says what is counted, and with it goes the exact
/// number.
pub fn badge<'a, Message, R>(
    count: usize,
    limit: usize,
    label: impl Into<String>,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    if count == 0 {
        return gap().into();
    }
    let shown = if count > limit {
        format!("{limit}+")
    } else {
        count.to_string()
    };
    let shown = container(shortened(shown).size(Size::Note))
        .padding([1.0, space::SMALL])
        .style(|theme: &Theme| {
            let ground = Colors::of(theme).get(Role::Accent);
            container::background(Color::from(ground))
                .color(ground.on())
                .border(iced_core::border::rounded(space::LARGE))
        });
    let count = Some(count.to_string());
    said(shown, access::Role::Status, label, None, count)
}

/// For a pane with nothing in it: one sentence in its middle, and where something can be done about
/// it the one button that does. In a pane too low for both the button is scrolled to, not cut.
pub fn empty<'a, Message, R>(
    words: impl Into<String>,
    button: Option<(Marked, Message)>,
    density: Density,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let words = words.into();
    let sentence = iced_widget::text(words.clone())
        .style(muted)
        .align_x(text::Alignment::Center)
        .wrapping(Wrapping::WordOrGlyph);
    let button = button.map(|(words, message)| {
        input::button(words, Some(message))
            .kind(input::Kind::Main)
            .density(density)
    });
    let inside = Column::new()
        .push(said::<Message, R>(
            sentence,
            access::Role::Status,
            words,
            None,
            None,
        ))
        .push(button)
        .spacing(space::MEDIUM)
        .align_x(Alignment::Center)
        .max_width(WIDEST);
    let inside = container(inside)
        .padding(space::LARGE)
        .center_x(Length::Fill);
    container(scrollable(inside).width(Length::Fill))
        .center_y(Length::Fill)
        .width(Length::Fill)
        .into()
}

/// A header that opens and closes what belongs to it. The program keeps whether it is open and
/// gives the `content` only then. The header is one stop and says whether it is open.
pub fn collapsible<'a, Message, R>(
    words: impl Into<String>,
    content: Option<Element<'a, Message, R>>,
    density: Density,
    on_toggle: Message,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let head = folding(words.into(), content.is_some(), density, Some(on_toggle));
    // Below the words of the header.
    let room = Padding::ZERO.left(space::SMALL + ICON + space::TINY);
    Column::new()
        .push(head)
        .push(content.map(|content| container(content).padding(room)))
        .spacing(space::SMALL)
        .into()
}

/// The header of something that folds, without what belongs to it.
pub(crate) fn folding<'a, Message, R>(
    words: String,
    open: bool,
    density: Density,
    on_toggle: Option<Message>,
) -> Stop<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let sign = if open { Icon::Collapse } else { Icon::Expand };
    let head = shortened(words.clone()).width(Length::Fill);
    let head = labelled(sign, ICON, head).width(Length::Fill);
    // Not one of `input`: it is as wide as its content below, and its words begin at the left.
    // no-keyboard: the stop below goes round it
    let head = button(container(head).center_y(Length::Fill))
        .padding([0.0, space::SMALL])
        .height(density.control())
        .style(header)
        .on_press_maybe(on_toggle.clone());
    Stop::button(head, words, on_toggle).expanded(open)
}

fn header(theme: &Theme, status: Status) -> Style {
    let colors = Colors::of(theme);
    let seen = matches!(status, Status::Hovered | Status::Pressed);
    Style {
        background: seen.then(|| Color::from(colors.get(Role::Selection)).into()),
        text_color: colors.get(Role::Text).into(),
        border: iced_core::border::rounded(RADIUS),
        ..Style::default()
    }
}

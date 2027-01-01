//! The look of a chat.

use iced_core::{Border, Color, Padding, Pixels, Theme};
use iced_widget::container::Style;

use super::{List, Paint, list};
use crate::theme::{Colors, RADIUS_LARGE, Role, space};

/// How a program draws its chats, for [`Chat::look`](crate::chat::Chat::look).
#[derive(Debug, Clone)]
pub struct Chat {
    pub(crate) paint: Paint<bool, Style>,
    pub(crate) bars: List,
    pub(crate) padding: Padding,
    pub(crate) gap: f32,
    pub(crate) most: f32,
    pub(crate) inset: f32,
    pub(crate) small: Pixels,
}

impl Default for Chat {
    /// That of `rcubes`: what somebody wrote here stands on the colour of a choice, the rest on a surface with
    /// an edge.
    fn default() -> Self {
        Self::new(|theme, own| {
            let colors = Colors::of(theme);
            let color = |role| Color::from(colors.get(role));
            let (ground, edge) = if own {
                (Role::Selection, Role::Selection)
            } else {
                (Role::Surface, Role::Border)
            };
            let border = Border::default().rounded(RADIUS_LARGE).width(1);
            Style::default()
                .background(color(ground))
                .color(color(Role::Text))
                .border(border.color(color(edge)))
        })
    }
}

impl Chat {
    /// Messages painted like this. The `bool` says that somebody wrote it here, and it stands at the right.
    pub fn new(style: impl Fn(&Theme, bool) -> Style + 'static) -> Self {
        Self {
            paint: Paint::new(move |theme, own| style(theme, own)),
            bars: List::new(list::usual_row),
            padding: Padding::from([space::SMALL, space::MEDIUM]),
            gap: space::MEDIUM,
            most: 640.0,
            inset: 48.0,
            small: Pixels(14.0),
        }
    }

    /// Between the edge of a message and what is inside.
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Between two messages, and round all of them.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// How wide a message gets at most, 640 without a call.
    #[must_use]
    pub fn most(mut self, width: f32) -> Self {
        self.most = width.max(0.0);
        self
    }

    /// How much room a message leaves free at the side of the other one, 48 without a call. In a narrow window
    /// it is less.
    #[must_use]
    pub fn inset(mut self, room: f32) -> Self {
        self.inset = room.max(0.0);
        self
    }

    /// The size of names and times, 14 without a call.
    #[must_use]
    pub fn small(mut self, size: impl Into<Pixels>) -> Self {
        self.small = size.into();
        self
    }

    /// The look of your lists, whose scroll bar it takes.
    #[must_use]
    pub fn bars(mut self, list: List) -> Self {
        self.bars = list;
        self
    }
}

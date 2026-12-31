//! A button of two parts.

use iced_core::layout::Limits;
use iced_core::text::Renderer;
use iced_core::{Color, Font, Length, Point, Size, Theme};
use iced_widget::{Space, container};

use super::button::Part;
use super::{Button, Kind, button};
use crate::Element;
use crate::float::Tooltip;
use crate::icon::{Icon, Pictures};
use crate::layout::Placed;
use crate::look;
use crate::theme::{Colors, Role, space};

/// A button with an arrow of its own for what else there is, made by [`split_button`].
#[derive(Debug, Clone)]
pub struct SplitButton<Message> {
    button: Button<Message>,
    more: String,
    on_open: Option<Message>,
    open: bool,
    look: Option<look::SplitButton>,
}

/// `button` does the usual thing at once, and the arrow behind it opens the others. `more` names the
/// arrow in its hint and for whoever cannot see it. Icon, kind, height, width and whether it is on are
/// those of the button; the width counts for both parts.
///
/// It goes into a [`Menu`](crate::float::Menu) or a [`Popover`](crate::float::Popover), which opens
/// below both parts. Alt with an arrow and F4 open it from each part.
///
/// ```
/// # use rcubes::{Element, float::{Entry, Menu}, input};
/// # #[derive(Clone)] enum Message { Send, Later, Open, Close }
/// # fn view<'a>(is_open: bool) -> Element<'a, Message> {
/// let send = input::button("Send", Some(Message::Send));
/// let send = input::split_button(send, "Other ways to send", Some(Message::Open)).open(is_open);
/// let ways = || vec![Entry::new("Send later", Some(Message::Later)).into()];
/// Menu::new(send, "Other ways to send", is_open.then(ways), Message::Close).into()
/// # }
/// ```
pub fn split_button<Message>(
    button: Button<Message>,
    more: impl Into<String>,
    on_open: Option<Message>,
) -> SplitButton<Message> {
    SplitButton {
        button,
        more: more.into(),
        on_open,
        open: false,
        look: None,
    }
}

impl<Message> SplitButton<Message> {
    /// Whether what belongs to the arrow is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Draws both parts as the program does, instead of the kind, the height and the look of the button.
    #[must_use]
    pub fn look(mut self, look: look::SplitButton) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<SplitButton<Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(split: SplitButton<Message>) -> Self {
        split.shown(None)
    }
}

impl<Message> SplitButton<Message> {
    pub(crate) fn shown<'a, R>(self, pictures: Option<&Pictures<'a, R>>) -> Element<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let SplitButton {
            button: mut acts,
            more,
            on_open,
            open,
            look,
        } = self;
        let (kind, width) = (acts.kind, acts.width);
        let (on, both) = (
            acts.on == Some(true),
            acts.on_press.is_some() && on_open.is_some(),
        );
        let name = acts.alone.then(|| acts.label.text.clone());
        let name = acts.bar.hint.take().or(name);
        acts.part = Part::Acts;
        if width != Length::Shrink {
            acts.width = Length::Fill;
        }
        // no-keyboard: it becomes a stop below
        let mut opens = button(more.clone(), on_open.clone())
            .icon(Icon::Expand)
            .density(acts.density)
            .kind(kind);
        (opens.alone, opens.part) = (true, Part::Opens);
        opens.bar.is = acts.bar.is;
        let mut room = acts.density.control();
        // Both edges are one line, and a filled one has none.
        let framed = kind == Kind::Secondary && !on;
        let (mut thick, mut inset) = (f32::from(u8::from(both && !framed && !on)), 0.0);
        let overlap = f32::from(u8::from(framed && look.is_none()));
        if kind == Kind::Quiet {
            inset = space::TINY;
        }
        let mut tip = look::Tooltip::default();
        let mut paint = None;
        if let Some(look) = look {
            (room, thick, inset, tip) = (look.room, 1.0, look.inset, look.tip);
            paint = Some(look.line);
            acts = acts.look(look.acts);
            opens = opens
                .icon(look.sign)
                .look(if open { look.open } else { look.opens });
        } else if open {
            opens = opens.on(true);
        }
        let line = container(Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |theme: &Theme| container::background(color(theme, paint.as_ref(), kind)));
        opens.width = Length::Fill;
        let hint = |stop, words: String| Tooltip::new(stop, words).look(tip.clone());
        let acts = acts.stop_with(pictures).opens(on_open.clone());
        let acts = match name {
            Some(name) => hint(acts, name).into(),
            None => acts.into(),
        };
        let mut opens = opens.stop().opens(on_open).expanded(open);
        opens.info.state.checked = None;
        Element::new(Placed {
            parts: vec![acts, line.into(), hint(opens, more).into()],
            place: Box::new(move |lay, most| {
                let behind = room + thick - overlap;
                let limits = Size::new((most.width - behind).max(0.0), most.height);
                let first = lay(0, Limits::new(Size::ZERO, limits));
                let high = first.height;
                let mut fixed = |at, width: f32, height: f32| {
                    let size = Size::new(width, height.max(0.0));
                    lay(at, Limits::new(size, size));
                };
                fixed(1, thick, high - 2.0 * inset);
                fixed(2, room, high);
                let places = vec![
                    Point::ORIGIN,
                    Point::new(first.width, inset),
                    Point::new(first.width + thick - overlap, 0.0),
                ];
                (Size::new(first.width + behind, high), places)
            }),
            keys: Vec::new(),
            row: false,
            width,
        })
    }
}

/// The line between the parts.
fn color(theme: &Theme, paint: Option<&look::Paint<(), Color>>, kind: Kind) -> Color {
    if let Some(paint) = paint {
        return paint.style(theme, ());
    }
    let colors = Colors::of(theme);
    let ground = match kind {
        Kind::Main => Role::Accent,
        Kind::Danger => Role::Danger,
        Kind::Secondary | Kind::Quiet => return colors.field_border().into(),
    };
    colors.get(ground).on().into()
}

//! Several buttons in one frame, and a choice that looks like them.

use iced_core::text::Renderer;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{Color, Font, Layout, Length, Theme, Widget, border};
use iced_widget::{Row, container};

use super::button::Part;
use super::dots::dotted_if;
use super::{Button, button, option};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::focus::{Edge, Stop, neighbours};
use crate::look;
use crate::theme::{Colors, Density, RADIUS, Role as Colour};

/// Two to four options beside each other of which one holds, made by [`segments`].
pub struct Segments<'a, T, Message> {
    label: String,
    options: Vec<(T, String)>,
    names: Vec<String>,
    chosen: Option<T>,
    on_choose: Option<Box<dyn Fn(T) -> Message + 'a>>,
    id: Option<Id>,
    density: Density,
    look: Option<look::Segments>,
    equal: bool,
}

/// One of two to four options, all in one frame. It is one stop: the arrows choose, as with
/// [`radio`](super::radio). Nobody sees its label here, so words beside or above it say the same. It
/// is disabled until [`Segments::on_choose`] gives it a message.
///
/// Options without room go on in another line.
pub fn segments<'a, T, Message>(
    label: impl Into<String>,
    options: impl IntoIterator<Item = (T, impl Into<String>)>,
    chosen: Option<T>,
) -> Segments<'a, T, Message> {
    let options = options.into_iter();
    Segments {
        label: label.into(),
        options: options
            .map(|(value, words)| (value, words.into()))
            .collect(),
        names: Vec::new(),
        chosen,
        on_choose: None,
        id: None,
        density: Density::default(),
        look: None,
        equal: false,
    }
}

impl<'a, T, Message> Segments<'a, T, Message> {
    /// What is sent with the new choice.
    #[must_use]
    pub fn on_choose(mut self, on_choose: impl Fn(T) -> Message + 'a) -> Self {
        self.on_choose = Some(Box::new(on_choose));
        self
    }

    /// What a screen reader says of the options, in their order, where a sign or a short word shows,
    /// such as "None" for a dot.
    #[must_use]
    pub fn names<W: Into<String>>(mut self, names: impl IntoIterator<Item = W>) -> Self {
        self.names = names.into_iter().map(Into::into).collect();
        self
    }

    /// All options are equally wide, share the width there is and stay in one line. For a narrow
    /// place and short words.
    #[must_use]
    pub fn equal(mut self) -> Self {
        self.equal = true;
        self
    }

    /// The name for iced's `focus`.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How high it is.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Segments) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, T, Message, R> From<Segments<'a, T, Message>> for Element<'a, Message, R>
where
    T: Clone + PartialEq,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(segments: Segments<'a, T, Message>) -> Self {
        let Segments {
            label,
            options,
            names,
            chosen,
            on_choose,
            id,
            density,
            look,
            equal,
        } = segments;
        let send = |value: &T| on_choose.as_ref().map(|choose| choose(value.clone()));
        let disabled = on_choose.is_none();
        let values: Vec<T> = options.iter().map(|(value, _)| value.clone()).collect();
        let at = values
            .iter()
            .position(|value| Some(value) == chosen.as_ref());
        let (before, after) = neighbours(&values, chosen.as_ref());
        let (before, after) = (before.and_then(send), after.and_then(send));
        let words = at.map(|at| names.get(at).unwrap_or(&options[at].1).clone());
        let part = if disabled {
            Part::InDots
        } else {
            Part::InGroup
        };
        let count = values.len();
        let faces = options.into_iter().enumerate().map(|(nth, (value, name))| {
            let spoken = names.get(nth).unwrap_or(&name).clone();
            // no-keyboard: the stop below goes round all of them
            let one = button(name, send(&value))
                .density(density)
                .on(at == Some(nth));
            let mut one = if equal { one.width(Length::Fill) } else { one };
            one.bar.tight = equal;
            let is = option::Is {
                name: &spoken,
                chosen: at == Some(nth),
                at: (nth, count),
                enabled: !disabled,
            };
            option::told(stands(one, part, look.as_ref()).face(), &is)
        });
        let faces: Vec<_> = faces.collect();
        let focus = look.as_ref().map(|look| look.one.focus).unwrap_or_default();
        let faces = framed(faces, look, disabled, equal);
        let mut stop = Stop::choice(faces, label, before, after)
            .role(Role::Radio)
            .enabled(!disabled)
            .look(focus);
        stop.info.state.value = words;
        stop.info.state.position = at.map(|at| (at + 1, values.len()));
        match id {
            Some(id) => stop.id(id),
            None => stop,
        }
        .into()
    }
}

/// Buttons in one frame, made by [`button_group`].
#[derive(Debug, Clone)]
pub struct ButtonGroup<Message> {
    label: String,
    buttons: Vec<Button<Message>>,
    density: Density,
    look: Option<look::Segments>,
}

/// Buttons that belong together, in one frame. Each of them keeps its message, its icon and whether
/// it is [`on`](Button::on), so any number of them may be on. Their kind and their own height or look
/// count for nothing here. The arrows go from one to the next.
///
/// Nobody sees the label here. It names the group for whoever cannot see that they belong together.
/// Buttons without room go on in another line.
pub fn button_group<Message>(
    label: impl Into<String>,
    buttons: impl IntoIterator<Item = Button<Message>>,
) -> ButtonGroup<Message> {
    ButtonGroup {
        label: label.into(),
        buttons: buttons.into_iter().collect(),
        density: Density::default(),
        look: None,
    }
}

impl<Message> ButtonGroup<Message> {
    /// How high it is.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Segments) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<ButtonGroup<Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(group: ButtonGroup<Message>) -> Self {
        let ButtonGroup {
            label,
            buttons,
            density,
            look,
        } = group;
        let disabled = buttons.iter().all(|one| one.on_press.is_none());
        let part = if disabled {
            Part::InDots
        } else {
            Part::InGroup
        };
        let buttons = buttons.into_iter().map(|one| {
            let one = stands(one.density(density), part, look.as_ref());
            one.stop().into()
        });
        let buttons = buttons.collect::<Vec<_>>();
        let content = framed(buttons, look, disabled, false);
        in_row(content, Some(label))
    }
}

/// One of several in a frame.
fn stands<Message>(
    mut one: Button<Message>,
    part: Part,
    look: Option<&look::Segments>,
) -> Button<Message> {
    (one.part, one.kind) = (part, super::Kind::Secondary);
    one.look = look.map(|look| match one.on {
        Some(true) => look.chosen.clone(),
        _ => look.one.clone(),
    });
    one
}

fn framed<'a, Message, R>(
    parts: impl IntoIterator<Item = Element<'a, Message, R>>,
    look: Option<look::Segments>,
    disabled: bool,
    equal: bool,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    let usual = look.is_none();
    let row = Row::with_children(parts);
    let row = if equal {
        container(row)
    } else {
        container(row.wrap())
    };
    let row = row.style(move |theme: &Theme| {
        if let Some(look) = &look {
            return look.frame.style(theme, ());
        }
        let colors = Colors::of(theme);
        if disabled {
            return container::Style::default();
        }
        let edge = Color::from(colors.field_border());
        container::background(Color::from(colors.get(Colour::Surface)))
            .border(border::rounded(RADIUS).width(1).color(edge))
    });
    dotted_if(disabled && usual, RADIUS, row)
}

/// Goes round buttons beside each other: the arrows lead from one to the next, and what they are
/// together has a name.
pub(super) fn in_row<'a, Message: 'a, R: iced_core::Renderer + 'a>(
    content: impl Into<Element<'a, Message, R>>,
    label: Option<String>,
) -> Element<'a, Message, R> {
    Element::new(InRow {
        content: content.into(),
        group: label.map(|label| Info::new(Role::Group, label)),
        is_bar: false,
    })
}

/// The same for a bar, which is one stop for Tab as a whole. Home and End lead to its ends.
pub(crate) fn in_tools<'a, Message: 'a, R: iced_core::Renderer + 'a>(
    content: impl Into<Element<'a, Message, R>>,
    label: String,
) -> Element<'a, Message, R> {
    Element::new(InRow {
        content: content.into(),
        group: Some(Info::new(Role::Group, label)),
        is_bar: true,
    })
}

struct InRow<'a, Message, Renderer> {
    content: Element<'a, Message, Renderer>,
    group: Option<Info>,
    is_bar: bool,
}

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for InRow<'_, Message, Renderer>
{
    pass_on!(
        children,
        size,
        layout,
        update,
        mouse_interaction,
        draw,
        overlay
    );

    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        if let Some(group) = &self.group {
            access::report(operation, None, bounds, group, false);
        }
        let edge = if self.is_bar {
            Edge::Tools
        } else {
            Edge::Buttons
        };
        operation.custom(None, bounds, &mut edge(true));
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
        operation.custom(None, bounds, &mut edge(false));
    }
}

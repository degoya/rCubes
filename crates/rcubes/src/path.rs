//! Where somebody is: the folders from the root to the open one as buttons, and a field to type a path.
//!
//! The program keeps the [steps](Step) and whether a path is being typed. A step has a name and a
//! key, so it can be anything that lies in something else: a folder, a chapter, a group of settings.
//! [`local`], [`remote`] and [`archive`] make the steps of a path; they know nothing of windows.
//!
//! All steps together are one stop of the keyboard: Left, Right, Home and End go from one to the
//! next, Enter and Space open it. When the steps have too little room, those at the start go and `…`
//! stands for them. It leads to the last one that is hidden, so one can walk up with it.

mod below;
mod fit;
mod read;
#[cfg(test)]
mod tests;
mod trail;

pub use read::{Place, archive, local, remote};

use iced_core::widget::Id;
use iced_core::{Alignment, Color, Font, Length, Theme, text::Renderer};
use iced_widget::{Column, Row, Stack, container, space};

use crate::Element;
use crate::float::Tooltip;
use crate::input::Field;
use crate::look;
use crate::theme::Density;

/// How wide and how high the mark of the active side is.
const MARK: (f32, f32) = (3.0, 14.0);

/// One of the things that lie in each other.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Step<Key> {
    /// What it shows.
    pub name: String,
    /// Where it leads.
    pub key: Key,
}

impl<Key> Step<Key> {
    /// A step with this name. The key tells the program where it leads.
    pub fn new(name: impl Into<String>, key: Key) -> Self {
        Self {
            name: name.into(),
            key,
        }
    }
}

/// The steps from the root to what is open, in one row.
pub struct PathBar<'a, Key, Message, R = iced_widget::Renderer> {
    label: String,
    steps: Vec<Step<Key>>,
    on_go: Box<dyn Fn(Key) -> Message + 'a>,
    on_edit: Option<(String, Message)>,
    field: Option<Field<'a, Message>>,
    below: Vec<String>,
    side: Option<Element<'a, Message, R>>,
    active: Option<bool>,
    id: Option<Id>,
    density: Density,
    look: Option<look::PathBar>,
}

impl<'a, Key, Message, R> PathBar<'a, Key, Message, R> {
    /// The label says what all steps are for. The first step is the root, the last one is open.
    /// `on_go` comes with the key of the step that somebody wants to open, also of the last one.
    pub fn new(
        label: impl Into<String>,
        steps: Vec<Step<Key>>,
        on_go: impl Fn(Key) -> Message + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            steps,
            on_go: Box::new(on_go),
            on_edit: None,
            field: None,
            below: Vec::new(),
            side: None,
            active: None,
            id: None,
            density: Density::default(),
            look: None,
        }
    }

    /// Lets somebody type a path: a click behind the last step sends the message, and so does Enter
    /// there. `words` say it to a screen reader. The program then gives a [field](Self::typing) and
    /// puts the focus into it.
    #[must_use]
    pub fn on_edit(mut self, words: impl Into<String>, message: Message) -> Self {
        self.on_edit = Some((words.into(), message));
        self
    }

    /// While a path is being typed, the field for it. It stands in the place of the steps. Its label
    /// is only told unless the field has a look of its own.
    #[must_use]
    pub fn typing(mut self, field: Option<Field<'a, Message>>) -> Self {
        self.field = field;
        self
    }

    /// A line below the steps, such as how much is in the folder. The first of these texts that has
    /// room is shown, so give the longest first. When not even the last one has room, it loses its
    /// middle.
    #[must_use]
    pub fn below(mut self, texts: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.below = texts.into_iter().map(Into::into).collect();
        self
    }

    /// Something of the program at the right, such as a filter. The steps have less room then.
    #[must_use]
    pub fn side(mut self, side: impl Into<Element<'a, Message, R>>) -> Self {
        self.side = Some(side.into());
        self
    }

    /// Whether this is the side that has the keyboard, where a window has several.
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.active = Some(active);
        self
    }

    /// Lets the program put the focus here, for example when nobody types any more.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How high the steps and the field are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::PathBar) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Key, Message, R> From<PathBar<'a, Key, Message, R>> for Element<'a, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(mut bar: PathBar<'a, Key, Message, R>) -> Self {
        let density = bar.density;
        let look = bar.look.take();
        let look = look.unwrap_or_else(|| look::PathBar::usual(density));
        let (field, side, active) = (bar.field.take(), bar.side.take(), bar.active);
        let texts = std::mem::take(&mut bar.below);
        let row: Self = match field {
            Some(field) => field.usual_look(look.field()).into(),
            None => Self::new(trail::Trail::new(bar, look.clone())),
        };
        let row = Row::new()
            .push(container(row).width(Length::Fill))
            .push(side)
            .spacing(look.gap)
            .align_y(Alignment::Center);
        let below = (!texts.is_empty()).then(|| {
            let paint = look.bar.clone();
            let line = container(below::Below::new(texts, &look));
            let line = line.style(move |theme: &Theme| container::Style {
                text_color: Some(paint.style(theme, active).below),
                ..container::Style::default()
            });
            match &look.tip {
                Some(tip) => Tooltip::whole(line).look(tip.clone()).into(),
                None => Self::from(line),
            }
        });
        let paint = look.bar.clone();
        let content = Column::new().push(row).push(below).spacing(look.below.0);
        let content = container(content)
            .padding(look.padding)
            .width(Length::Fill)
            .style(move |theme: &Theme| container::Style {
                background: paint.style(theme, active).ground,
                border: paint.style(theme, active).border,
                ..container::Style::default()
            });
        let colored = |color: fn(look::PathStyle) -> Option<Color>| {
            let paint = look.bar.clone();
            move |theme: &Theme| container::Style {
                background: color(paint.style(theme, active)).map(Into::into),
                ..container::Style::default()
            }
        };
        let (width, height) = MARK;
        let mark =
            container(space().width(width).height(height)).style(colored(|style| style.mark));
        let line = container(space())
            .width(Length::Fill)
            .height(look.line)
            .style(colored(|style| Some(style.line)));
        let content = Stack::new()
            .push(content)
            .push(container(mark).center_y(Length::Fill));
        Column::new().push(content).push(line).into()
    }
}

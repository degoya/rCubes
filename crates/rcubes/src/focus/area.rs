//! A part of a window that keeps the focus inside.

use std::time::Duration;

use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{Layout, Theme, Widget};

use super::{guard::PAUSE, key};
use crate::Element;
use crate::access::{self, Info, Role};

/// Goes round a dialog or a question. While it is in the view, Tab and the letters reach only what
/// is inside; of several the last one counts. It opens with the focus on its [safe
/// answer](super::Stop::safe), else on its first stop, unless the program gave the focus to
/// something inside. When it leaves the view, the focus goes back to where it was.
///
/// Lay it over the rest with `stack!` and [`opaque`](iced_widget::opaque). What lies below has to
/// stay in the view, or the focus has nowhere to go back to.
pub struct Area<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    info: Info,
    key: u64,
    id: Option<Id>,
    pub(super) unasked: Option<Duration>,
}

impl<'a, Message, Renderer> Area<'a, Message, Renderer> {
    /// The label is the title of the dialog. An area with another label or id is another dialog.
    pub fn new(
        content: impl Into<Element<'a, Message, Renderer>>,
        label: impl Into<String>,
    ) -> Self {
        let label = label.into();
        Self {
            content: content.into(),
            key: key(&label),
            info: Info::new(Role::Dialog, label),
            id: None,
            unasked: None,
        }
    }

    /// Names the area whatever its label says.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        let id = id.into();
        self.key = key(&id);
        self.id = Some(id);
        self
    }

    /// What more there is to say than the title, such as the words of a question.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.info.description = Some(description.into());
        self
    }

    /// Nobody asked for this question, so whoever is typing does not expect it. It takes no key
    /// but Escape until the keys have rested for 0.4 seconds, or until a click.
    #[must_use]
    pub fn unasked(mut self) -> Self {
        self.unasked = Some(PAUSE);
        self
    }
}

/// Tells an operation where an area begins and ends.
pub(crate) enum Edge {
    Begin {
        key: u64,
        unasked: Option<Duration>,
    },
    End,
    /// Whether what follows stands beside the work and goes by itself, such as a toast. When it goes
    /// with the focus, the focus goes back to where it came from.
    Aside(bool),
    /// What follows is in a column beside the main part, until [`Edge::Undocked`]. It is aside, too,
    /// and Escape leads back. The id is that of the column for as long as it stands.
    Docked {
        /// Whether something that was opened from it has the focus. The window sets it.
        holds: bool,
    },
    Undocked,
    /// Whether what follows is the main part, where the focus goes when it knows no other way back.
    Main(bool),
    /// What follows is a wizard, which shows this step of it, until [`Edge::Left`]. When the step
    /// changes, the focus goes into its page.
    Wizard {
        who: u64,
        step: u64,
    },
    Left,
    /// Whether what follows is the page of the step.
    Page(bool),
    /// What follows is this part of a form, until `None`.
    Part(Option<u64>),
    /// Whether what follows are the buttons of one row, for the arrows.
    Buttons(bool),
    /// The same for a bar of many commands, which is one stop for Tab.
    #[cfg(feature = "ribbon")]
    Bar(bool),
    /// What had the keyboard here is gone, and the stop that follows takes its place. So whatever opened in the
    /// same step keeps the keyboard, and this gets it back after that.
    Heir,
    /// The same for a bar of tools, which Home and End know, too.
    Tools(bool),
}

struct State(u64);

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Area<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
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
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State(self.key))
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        if state.0 == self.key {
            tree.diff_children(std::slice::from_ref(&self.content));
        } else {
            // Another dialog at this place begins with nothing of the one before.
            state.0 = self.key;
            tree.children = vec![Tree::new(&self.content)];
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let (id, bounds) = (self.id.as_ref(), layout.bounds());
        let mut begin = Edge::Begin {
            key: self.key,
            unasked: self.unasked,
        };
        access::report(operation, id, bounds, &self.info, false);
        operation.custom(id, bounds, &mut begin);
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
        operation.custom(id, bounds, &mut Edge::End);
    }
}

impl<'a, Message, Renderer> From<Area<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(area: Area<'a, Message, Renderer>) -> Self {
        Self::new(area)
    }
}

//! Tells whoever cannot see it what a block says.

use iced_core::widget::{Operation, Tree};
use iced_core::{Layout, Theme, Widget};

use crate::Element;
use crate::access::{self, Info, Role};

struct Said<'a, Message, Renderer> {
    content: Element<'a, Message, Renderer>,
    info: Info,
}

/// Goes round a block that is no control.
pub(crate) fn said<'a, Message, Renderer>(
    content: impl Into<Element<'a, Message, Renderer>>,
    role: Role,
    label: impl Into<String>,
    description: Option<String>,
    value: Option<String>,
) -> Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let info = Info {
        role,
        label: label.into(),
        description,
        state: access::State {
            value,
            ..access::State::default()
        },
    };
    told(content, info)
}

/// The same with all there is to say.
pub(crate) fn told<'a, Message, Renderer>(
    content: impl Into<Element<'a, Message, Renderer>>,
    info: Info,
) -> Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Element::new(Said {
        content: content.into(),
        info,
    })
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Said<'_, Message, Renderer>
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
        access::report(operation, None, layout.bounds(), &self.info, false);
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
    }
}

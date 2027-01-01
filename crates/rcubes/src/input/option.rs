//! One option of a group that is one stop, which a screen reader can hear of and choose.

#[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
use iced_core::{Layout, Renderer, Theme, Widget, widget};

use crate::Element;

/// Which option it is.
#[cfg_attr(
    not(all(feature = "reader", any(windows, target_os = "linux"))),
    expect(dead_code, reason = "only `reader` asks for it")
)]
pub(super) struct Is<'n> {
    pub name: &'n str,
    pub chosen: bool,
    /// Its place among all of them, from 0, and how many there are.
    pub at: (usize, usize),
    pub enabled: bool,
}

/// Without the feature `reader` it is the content alone.
#[cfg(not(all(feature = "reader", any(windows, target_os = "linux"))))]
pub(super) fn told<'a, Message, R>(
    content: Element<'a, Message, R>,
    _: &Is<'_>,
) -> Element<'a, Message, R> {
    content
}

#[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
pub(super) fn told<'a, Message: 'a, R: Renderer + 'a>(
    content: Element<'a, Message, R>,
    is: &Is<'_>,
) -> Element<'a, Message, R> {
    let mut info = crate::access::Info::new(crate::access::Role::Radio, is.name);
    info.state.checked = Some(is.chosen);
    info.state.position = Some((is.at.0 + 1, is.at.1));
    info.state.disabled = !is.enabled;
    Element::new(Told { content, info })
}

#[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
struct Told<'a, Message, R> {
    content: Element<'a, Message, R>,
    info: crate::access::Info,
}

#[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Told<'_, Message, Renderer>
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

    fn diff(&self, tree: &mut widget::Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn operate(
        &mut self,
        tree: &mut widget::Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        crate::access::report_choice(operation, layout.bounds(), &self.info);
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
    }
}

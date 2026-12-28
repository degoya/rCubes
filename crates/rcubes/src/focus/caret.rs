//! Where somebody writes in a field of iced. A field that gets the focus puts its caret at the end,
//! so after a dialog somebody would write at another place than before.

use iced_core::text::Paragraph;
use iced_core::widget::operation::TextInput;
use iced_core::widget::{Tree, tree};
use iced_widget::text_input::{State, Value, cursor};

/// The caret, or what is selected from its beginning to its end.
pub(super) type Caret = (usize, usize);

/// The field with the focus.
fn field<P: Paragraph + 'static>(tree: &mut Tree) -> Option<&mut State<P>> {
    if tree.tag == tree::Tag::of::<State<P>>() {
        let state = tree.state.downcast_mut::<State<P>>();
        return state.is_focused().then_some(state);
    }
    tree.children.iter_mut().find_map(field)
}

pub(super) fn of<P: Paragraph + 'static>(tree: &mut Tree) -> Option<Caret> {
    let state = field::<P>(tree)?;
    let value = Value::new(state.text());
    Some(match state.cursor().state(&value) {
        cursor::State::Index(at) => (at, at),
        cursor::State::Selection { start, end } => (start, end),
    })
}

pub(super) fn set<P: Paragraph + 'static>(tree: &mut Tree, (start, end): Caret) {
    if let Some(state) = field::<P>(tree) {
        state.select_range(start, end);
    }
}

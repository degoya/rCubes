//! A field that looks for something.

use std::borrow::Cow;

use super::{Field, field};
use crate::focus::Marked;
use crate::icon::Icon;

/// A [`field`] for a search, with a lens before the text. A cross in it and Escape empty it: both send
/// the empty text with [`Field::on_input`], and the field keeps the keyboard. Once it is empty, Escape
/// does what it does elsewhere. `clear` is the name of the cross.
///
/// What is found is up to the program. A field that only shows the lens is a [`field`] with
/// [`Field::icon`].
pub fn search<'a, Message>(
    label: impl Into<Marked>,
    value: impl Into<Cow<'a, str>>,
    clear: impl Into<String>,
) -> Field<'a, Message> {
    let mut field = field(label, value).icon(Icon::Search);
    field.empties = Some(clear.into());
    field
}

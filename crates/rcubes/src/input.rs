//! Buttons, links, fields for text and numbers, sliders, colours, and what is on or off.
//!
//! Each of them is a [`Stop`](crate::focus::Stop) with its role, its label and its state, so the
//! keyboard reaches it. A label is a plain text or a [`Marked`](crate::focus::Marked) one, whose
//! letter leads there with Alt. What is given no message is disabled: it has no fill, pale words
//! and a dotted edge, which can be seen without colours, too.
//!
//! Call the functions with the name of the module, `input::button(…)`, because iced has the same
//! names.

mod area;
mod beside;
mod button;
mod color;
pub(crate) mod dots;
mod drag;
pub(crate) mod edit_menu;
pub(crate) mod edits;
mod ends;
mod field;
#[cfg(any(feature = "disc", feature = "wave"))]
mod hand;
#[cfg(any(feature = "disc", feature = "wave"))]
mod held;
mod hold;
#[cfg(feature = "knob")]
mod knob;
mod leave;
mod link;
mod numbers;
mod opens;
mod option;
mod pair;
pub(crate) mod past;
mod radio;
mod range;
mod scale;
mod search;
mod segments;
mod slider;
mod split;
mod stars;
mod steps;
#[cfg(test)]
mod tests;
mod tick;
mod veil;
mod whole;
mod zoom;

pub use area::{TextArea, text_area};
pub use button::{Button, Kind, button, color_button, icon_button};
pub(crate) use button::{in_rail, plain, ring_inside};
pub use color::{ColorPicker, ColorWords, PickedColor, color_picker, remember_color};
pub(crate) use dots::dotted_if;
pub use edit_menu::{EditMenu, EditWords};
pub(crate) use ends::Ends;
pub use field::{Field, field, number};
pub(crate) use field::{Opening, opening_field};
pub(crate) use field::{around, usual_field};
pub(crate) use field::{problem, style as field_style};
#[cfg(any(feature = "disc", feature = "wave"))]
pub use hand::{Grip, Hand};
#[cfg(any(feature = "disc", feature = "wave"))]
pub(crate) use held::{Held, Next};
pub(crate) use hold::Hold;
pub use hold::hold;
#[cfg(feature = "knob")]
pub use knob::{Knob, knob, knob_grid, knobs};
pub use link::{Link, LinkedText, Part, link, linked_text};
pub use numbers::{NumberError, Numbers, Separators};
pub(crate) use opens::{BUTTON, List, Opens, turns};
pub use pair::{BackForward, back_forward};
pub use radio::{Radio, radio};
pub use range::{Range, range};
pub(crate) use scale::{Scale, stands};
pub use search::search;
pub(crate) use segments::in_tools;
pub use segments::{ButtonGroup, Segments, button_group, segments};
pub use slider::{Slider, slider};
pub use split::{SplitButton, split_button};
pub use stars::{Stars, stars};
pub(crate) use steps::Steps;
pub(crate) use tick::MARK;
#[cfg(feature = "ribbon")]
pub(crate) use tick::tick_box;
pub use tick::{Check, Tick, checkbox, switch};
pub use zoom::{Zoom, zoom};

use iced_core::Shell;
use iced_widget::Space;
/// What the program keeps for a [`text_area`]: its `Content`, and the `Action`s for it.
pub use iced_widget::text_editor;

/// The size of an icon beside words of the body.
const ICON: f32 = 16.0;

/// Holds a row open. With it, a control is as high as every other one, and grows with its lines.
fn strut(height: f32) -> Space {
    Space::new().height(height)
}

/// Lets a part of a block have an event. Its message is only for the block and says that a button
/// was pressed, so no closure of the program has to run for it.
pub(crate) fn quietly<Message>(
    shell: &mut Shell<'_, Message>,
    update: impl FnOnce(&mut Shell<'_, ()>),
) -> bool {
    !heard(shell, update).is_empty()
}

/// The same for a part with several messages, which only the block hears.
pub(crate) fn heard<Message, Inner>(
    shell: &mut Shell<'_, Message>,
    update: impl FnOnce(&mut Shell<'_, Inner>),
) -> Vec<Inner> {
    let mut said = Vec::new();
    let mut inside = Shell::new(&mut said);
    if shell.is_event_captured() {
        inside.capture_event();
    }
    update(&mut inside);
    if inside.is_event_captured() {
        shell.capture_event();
    }
    if inside.is_layout_invalid() {
        shell.invalidate_layout();
    }
    if inside.are_widgets_invalid() {
        shell.invalidate_widgets();
    }
    shell.request_redraw_at(inside.redraw_request());
    said
}

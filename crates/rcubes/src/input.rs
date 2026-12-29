//! Buttons, fields for text and numbers, sliders, colours, and what is on or off.
//!
//! Each of them is a [`Stop`](crate::focus::Stop) with its role, its label and its state, so the
//! keyboard reaches it. A label is a plain text or a [`Marked`](crate::focus::Marked) one, whose
//! letter leads there with Alt. What is given no message is disabled: it has no fill, pale words
//! and a dotted edge, which can be seen without colours, too.
//!
//! Call the functions with the name of the module, `input::button(…)`, because iced has the same
//! names.

mod button;
mod color;
pub(crate) mod dots;
mod drag;
mod ends;
mod field;
#[cfg(feature = "knob")]
mod knob;
mod leave;
mod numbers;
mod opens;
mod radio;
mod slider;
mod steps;
#[cfg(test)]
mod tests;
mod tick;
mod whole;

pub use button::{Button, Kind, button, color_button, icon_button};
pub use color::{ColorPicker, ColorWords, PickedColor, color_picker, remember_color};
pub(crate) use dots::dotted_if;
pub(crate) use ends::Ends;
pub(crate) use field::usual_field;
pub use field::{Field, field, number};
pub(crate) use field::{Opening, opening_field};
pub(crate) use field::{problem, style as field_style};
#[cfg(feature = "knob")]
pub use knob::{Knob, knob, knob_grid, knobs};
pub use numbers::{NumberError, Numbers, Separators};
pub(crate) use opens::{BUTTON, List, Opens, turns};
pub use radio::{Radio, radio};
pub use slider::{Slider, slider};
#[cfg(feature = "ribbon")]
pub(crate) use tick::tick_box;
pub use tick::{Check, Tick, checkbox, switch};

use iced_core::Shell;
use iced_widget::Space;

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
    !inside.is_empty()
}

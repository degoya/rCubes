//! Colours by role, and the measures that the blocks share.
//!
//! A program makes its iced theme with [`Colors::theme`]. Every block asks that theme for its
//! roles with [`Colors::of`], so nothing is global and two windows can look different.

mod bridge;
mod colors;
mod design;
mod designs;
mod measures;
#[cfg(feature = "themes")]
mod saved;

pub(crate) use bridge::rgb;
pub use colors::{Colors, EDGE, Rgb, Role, TEXT, Weak};
pub use design::Design;
pub use measures::{Density, RADIUS, RADIUS_LARGE, RING_GAP, RING_WIDTH, row_height, space};
#[cfg(feature = "themes")]
pub use saved::{Faint, Fault, Filled, MOST_BYTES, MOST_NAME, Missing, Saved, Slot};

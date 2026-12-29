//! Building blocks for desktop programs with iced.
//!
//! The program keeps the state and gives in all texts, in its languages. The blocks draw and report.

#![doc(
    html_logo_url = "https://raw.githubusercontent.com/degoya/rcubes/main/crates/gallery/resources/brand/icon.png"
)]
#![doc(
    html_favicon_url = "https://raw.githubusercontent.com/degoya/rcubes/main/crates/gallery/resources/brand/icon-128.png"
)]

#[macro_use]
mod pass_on;

pub mod access;
mod clock;
pub mod date;
pub mod dock;
pub mod float;
pub mod focus;
pub mod icon;
pub mod input;
pub mod layout;
pub mod list;
pub mod look;
pub mod notice;
pub mod palette;
pub mod path;
#[cfg(feature = "ribbon")]
pub mod ribbon;
mod search;
pub mod sections;
pub mod shortcut;
pub mod split;
pub mod table;
pub mod tabs;
pub mod text;
pub mod theme;
pub mod tiles;
pub mod time;
pub mod tree;

/// Whether the keys and signs are those of a Mac. `rcubes_as_mac` is only for the tests of rCubes, which
/// see on every system what they would see there.
const MAC: bool = cfg!(any(target_os = "macos", rcubes_as_mac));

/// What a block becomes. iced's own name for it, with the theme of iced.
pub type Element<'a, Message, Renderer = iced_widget::Renderer> =
    iced_core::Element<'a, Message, iced_core::Theme, Renderer>;

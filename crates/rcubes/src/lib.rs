//! Building blocks for desktop programs with iced.
//!
//! The program keeps the state and gives in all texts, in its languages. The blocks draw and report.

#[macro_use]
mod pass_on;

pub mod access;
pub mod float;
pub mod focus;
pub mod icon;
pub mod input;
pub mod layout;
pub mod notice;
pub mod text;
pub mod theme;

/// What a block becomes. iced's own name for it, with the theme of iced.
pub type Element<'a, Message, Renderer = iced_widget::Renderer> =
    iced_core::Element<'a, Message, iced_core::Theme, Renderer>;

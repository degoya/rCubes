//! Building blocks for desktop programs with iced.
//!
//! The program keeps the state and gives in all texts, in its languages. The blocks draw and report.

#![doc(
    html_logo_url = "https://raw.githubusercontent.com/degoya/rCubes/main/crates/gallery/resources/brand/icon.png"
)]
#![doc(
    html_favicon_url = "https://raw.githubusercontent.com/degoya/rCubes/main/crates/gallery/resources/brand/icon-128.png"
)]

#[macro_use]
mod pass_on;

pub mod access;
#[cfg(feature = "annotate")]
pub mod annotate;
mod bar;
#[cfg(feature = "board")]
pub mod board;
pub mod branch;
pub mod brief;
pub mod calendar;
pub mod carry;
#[cfg(feature = "chart")]
pub mod chart;
pub mod chat;
pub mod chips;
mod clock;
#[cfg(feature = "code")]
pub mod code;
pub mod command;
#[cfg(feature = "compare")]
pub mod compare;
pub mod data;
pub mod date;
#[cfg(feature = "disc")]
pub mod disc;
pub mod dock;
pub mod drop;
pub mod filter;
#[cfg(any(feature = "code", feature = "rich"))]
pub mod find;
pub mod float;
pub mod focus;
pub mod form;
pub mod geometry;
mod guide;
pub mod icon;
#[cfg(feature = "image")]
pub mod image;
pub mod input;
pub mod kanban;
pub mod layout;
mod led;
pub mod list;
pub mod look;
pub mod menu_bar;
pub mod meter;
pub mod notice;
pub mod pads;
pub mod pairs;
pub mod palette;
pub mod panels;
pub mod path;
pub mod person;
#[cfg(feature = "print")]
pub mod print;
pub mod properties;
pub mod rail;
#[cfg(feature = "reader")]
pub mod reader;
pub mod rules;
// The ribbon has it as a part of its own.
pub mod pick;
#[allow(
    clippy::duplicate_mod,
    reason = "the bars need it also without the ribbon"
)]
#[path = "ribbon/relay.rs"]
mod relay;
#[cfg(feature = "ribbon")]
pub mod ribbon;
#[cfg(feature = "rich")]
pub mod rich;
pub mod search;
pub mod sections;
mod sheet;
pub mod shortcut;
mod side;
pub mod signs;
pub mod split;
pub mod status;
#[cfg(feature = "system")]
pub mod system;
pub mod table;
pub mod tabs;
pub mod text;
pub mod theme;
#[cfg(feature = "themes")]
pub mod themes;
pub mod tiles;
pub mod time;
#[cfg(feature = "timeline")]
pub mod timeline;
pub mod title;
pub mod toolbar;
pub mod tree;
pub mod undo;
#[cfg(feature = "wave")]
pub mod wave;
#[cfg(feature = "words")]
pub mod words;

/// Whether the keys and signs are those of a Mac.
const MAC: bool = cfg!(target_os = "macos");

/// What a block becomes. iced's own name for it, with the theme of iced.
pub type Element<'a, Message, Renderer = iced_widget::Renderer> =
    iced_core::Element<'a, Message, iced_core::Theme, Renderer>;

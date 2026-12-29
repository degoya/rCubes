//! Tools that test the windows of programs with iced, without a screen.
//!
//! - [`Rig`] is a window for tests: real events of mouse and keyboard go into the real view, and the
//!   messages and tasks that come out are carried out as in the running program.
//! - [`Rig::misfits`] and [`Rig::misfits_in`] find text that nobody can read.
//! - [`Rig::restless`] finds a window that draws although nothing happens.
//! - [`pictures::compare`] compares pictures with those of before.
//! - [`lint::check`] reads the code for what no window shows.
//!
//! Each tool returns what it found as lines of text, so a test asserts that there are none.

#![doc(
    html_logo_url = "https://raw.githubusercontent.com/degoya/rcubes/main/crates/gallery/resources/brand/icon.png"
)]
#![doc(
    html_favicon_url = "https://raw.githubusercontent.com/degoya/rcubes/main/crates/gallery/resources/brand/icon-128.png"
)]

mod fit;
mod fonts;
pub mod lint;
pub mod pictures;
mod rest;
mod rig;

pub use fit::SCALES;
pub use fonts::load_font;
pub use rig::{Element, Rig};

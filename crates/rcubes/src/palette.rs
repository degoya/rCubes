//! A field over the window that finds one of many things by typing: every command of a program, or
//! the folder that something goes to.
//!
//! The program keeps a [`Finder`] while the palette is open. It holds the entries, what was typed
//! and which one is chosen, and [`Finder::update`] says what came of an [`Event`]. [`Palette`] draws it.
//!
//! ```
//! use rcubes::Element;
//! use rcubes::palette::{Entry, Event, Finder, Outcome, Palette};
//!
//! #[derive(Clone)]
//! enum Command {
//!     Save,
//!     Print,
//! }
//!
//! #[derive(Default)]
//! struct App {
//!     palette: Option<Finder<Command>>,
//! }
//!
//! impl App {
//!     fn open(&mut self) {
//!         self.palette = Some(Finder::new(vec![
//!             Entry::new("Save", Some(Command::Save)).group("File").keys("Ctrl+S"),
//!             Entry::new("Print", Some(Command::Print)).group("File").keys("Ctrl+P"),
//!         ]));
//!     }
//!
//!     /// Goes over the page with `layout::over`.
//!     fn view(&self) -> Option<Element<'_, Event>> {
//!         let finder = self.palette.as_ref()?;
//!         let palette = Palette::new("Commands", finder, |event| event);
//!         Some(palette.placeholder("Type a command").empty("Nothing found").into())
//!     }
//!
//!     fn update(&mut self, event: Event) -> Option<Command> {
//!         match self.palette.as_mut()?.update(event) {
//!             Outcome::Stay => None,
//!             Outcome::Close => {
//!                 self.palette = None;
//!                 None
//!             }
//!             Outcome::Run(command) => {
//!                 self.palette = None;
//!                 Some(command)
//!             }
//!         }
//!     }
//! }
//! ```

mod block;
mod finder;
mod keys;
mod line;
mod page;
#[cfg(test)]
mod tests;

pub use block::Palette;
pub use finder::{Entry, Event, Finder, Outcome};

//! A field that chooses one or several of a tree: a folder, a subcategory.
//!
//! The closed field shows the way to what is chosen. It opens a tree with a search, and what is found shows
//! with all that it stands in. The program keeps the [`Branches`], and [`Branches::update`] says what came
//! of an [`Event`]. What is in a branch may come later, when somebody opens it.
//!
//! ```
//! use rcubes::Element;
//! use rcubes::branch::{Branch, BranchField, Branches, Event, Outcome};
//!
//! struct App {
//!     folder: Branches<u32>,
//! }
//!
//! impl App {
//!     fn new() -> Self {
//!         let all = [
//!             Branch::new(1, "House", 0),
//!             Branch::new(2, "Kitchen", 1),
//!             Branch::new(3, "Garden", 0),
//!         ];
//!         Self { folder: Branches::new(all).chosen([2]) }
//!     }
//!
//!     fn view(&self) -> Element<'_, Event<u32>> {
//!         BranchField::new("Folder", "Clear the search", &self.folder, |event| event).into()
//!     }
//!
//!     fn update(&mut self, event: Event<u32>) {
//!         if let Some(Outcome::Took(folder)) = self.folder.update(event) {
//!             println!("into folder {folder}");
//!         }
//!     }
//! }
//! ```

mod block;
mod branches;
#[cfg(test)]
mod tests;

pub use block::BranchField;
pub use branches::{Branch, Branches, Event, Outcome};

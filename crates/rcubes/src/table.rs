//! A list with columns and a head.
//!
//! The head and the cells take their widths from the same columns, so they cannot differ. The program
//! sorts its rows and keeps the widths, the order and which columns there are; the table tells with an
//! [`Event`] what somebody wants of them.
//!
//! With [`Table::cells`] somebody goes from cell to cell, copies several of them and edits them where they stand.
//!
//! Which columns there are, somebody chooses in a menu with [`column_items`], or in a dialog with
//! [`choose_columns`], where they also get another order.

mod block;
mod cells;
mod choose;
mod fit;
mod head;
#[cfg(test)]
mod tests;
mod wide;

pub use block::{Column, Event, Table};
pub use cells::{CellChoice, CellEvent, CellTyping, Cells, Edit};
pub use choose::{
    Choice, Chooser, ChooserEvent, ChooserView, ChooserWords, choose_columns, column_items,
};
pub use fit::Width;

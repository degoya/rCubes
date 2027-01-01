//! No system: what would go there is noted for the tests, which are the reader.

use std::cell::RefCell;
use std::sync::Arc;

use accesskit::TreeUpdate;
use iced_core::window;

use crate::reader::seat::Seat;

pub struct System;

#[derive(Default)]
pub struct Noted {
    pub seat: Option<Arc<Seat>>,
    pub trees: Vec<TreeUpdate>,
    pub focused: bool,
    /// Which windows asked for a system.
    pub windows: Vec<Option<window::Id>>,
}

thread_local! {
    pub static NOTED: RefCell<Noted> = RefCell::default();
}

pub fn take(id: Option<window::Id>) -> Option<(Arc<Seat>, System)> {
    let seat = Seat::new(id);
    NOTED.with_borrow_mut(|noted| {
        noted.seat = Some(seat.clone());
        noted.windows.push(id);
    });
    Some((seat, System))
}

pub fn attach(_: window::Id, _: &dyn iced_runtime::window::Window) {}

impl System {
    pub fn update(&mut self, tree: TreeUpdate) {
        // It panics for a node that is there twice or belongs to nothing, as it would do in a program.
        let _ = accesskit_consumer::Tree::new(tree.clone(), true);
        NOTED.with_borrow_mut(|noted| noted.trees.push(tree));
    }

    pub fn focus(&mut self, focused: bool) {
        NOTED.with_borrow_mut(|noted| noted.focused = focused);
    }
}

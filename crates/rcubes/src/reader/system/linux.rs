//! AT-SPI over D-Bus, which Orca reads. It needs nothing of the window. It has a thread of its own, which ends where
//! there is no session bus.

use std::sync::Arc;

use accesskit::TreeUpdate;
use accesskit_unix::Adapter;
use iced_core::window;

use crate::reader::seat::{Passes, Seat};

pub struct System(Adapter);

/// The system's side of a window that is there.
pub fn take(id: Option<window::Id>) -> Option<(Arc<Seat>, System)> {
    let seat = Seat::new(id);
    let [asks, does, goes] = [&seat, &seat, &seat].map(|seat| Passes(seat.clone()));
    let system = System(Adapter::new(asks, does, goes));
    Some((seat, system))
}

pub fn attach(_: window::Id, _: &dyn iced_runtime::window::Window) {}

impl System {
    pub fn update(&mut self, tree: TreeUpdate) {
        self.0.update_if_active(|| tree);
    }

    pub fn focus(&mut self, focused: bool) {
        self.0.update_window_focus_state(focused);
    }
}

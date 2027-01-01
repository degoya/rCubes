//! UI Automation, which Narrator and NVDA read. The adapter puts itself before the procedure of the window, on the
//! thread of the window, and has to do so before the window is seen. It hears of the focus there itself.

use std::cell::RefCell;
use std::ffi::c_void;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;

use accesskit::TreeUpdate;
use accesskit_windows::{HWND, SubclassingAdapter};
use iced_core::window;
use iced_runtime::window::raw_window_handle::RawWindowHandle;

use crate::reader::seat::{Passes, Seat};

pub struct System(SubclassingAdapter);

type Known = (window::Id, Arc<Seat>, System);

thread_local! {
    /// The windows that are known and have no widget yet.
    static KNOWN: RefCell<Vec<Known>> = const { RefCell::new(Vec::new()) };
}

pub fn attach(id: window::Id, window: &dyn iced_runtime::window::Window) {
    let Ok(handle) = window.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return;
    };
    let window = HWND(handle.hwnd.get() as *mut c_void);
    let seat = Seat::new(Some(id));
    let [asks, does] = [&seat, &seat].map(|seat| Passes(seat.clone()));
    // It panics, before it has changed anything, for a window that is seen already. Such a one stays without readers.
    let adapter = panic::catch_unwind(AssertUnwindSafe(|| {
        SubclassingAdapter::new(window, asks, does)
    }));
    if let Ok(adapter) = adapter {
        KNOWN.with_borrow_mut(|known| known.push((id, seat, System(adapter))));
    }
}

/// The system's side of a window that was made known.
pub fn take(id: Option<window::Id>) -> Option<(Arc<Seat>, System)> {
    KNOWN.with_borrow_mut(|known| {
        let at = known
            .iter()
            .position(|(own, ..)| id.is_none_or(|id| *own == id))?;
        let (_, seat, system) = known.swap_remove(at);
        Some((seat, system))
    })
}

impl System {
    pub fn update(&mut self, tree: TreeUpdate) {
        if let Some(events) = self.0.update_if_active(|| tree) {
            // Windows may call the window back from here.
            events.raise();
        }
    }

    pub fn focus(&mut self, _: bool) {}
}

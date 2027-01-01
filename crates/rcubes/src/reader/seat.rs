//! What the threads of the system and the window have in common.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};
use std::time::{Duration, Instant};

use accesskit::{ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, TreeUpdate};
use iced_core::window;
use iced_runtime::futures::futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use iced_runtime::futures::futures::stream::{self, StreamExt};
use iced_runtime::window::Action;
use iced_runtime::{Task, task, window as windows};

/// More than these at once no person does.
const MOST: usize = 64;
/// A wish that waited longer is forgotten: a window that is covered draws nothing, and nobody expects then that a
/// press of long ago happens when it is seen again.
const PATIENCE: Duration = Duration::from_secs(5);

/// How a program wanted its first window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct First {
    pub visible: bool,
    /// It fills the screen.
    pub full: bool,
}

/// One window, as a screen reader and the widget share it.
pub struct Seat {
    /// A reader wants to know what the window holds.
    asked: AtomicBool,
    /// It has not got anything yet.
    fresh: AtomicBool,
    /// What it wants to be done with the next picture.
    wishes: Mutex<VecDeque<(Instant, ActionRequest)>>,
    /// The scale of the system, as the bits of a number.
    scale: AtomicU32,
}

/// Since when the program listens.
static ON: AtomicBool = AtomicBool::new(false);
/// How the program wanted the window of [`settings`](super::settings), if it used them.
static FIRST: Mutex<Option<First>> = Mutex::new(None);
static SEATS: Mutex<Vec<(Option<window::Id>, Weak<Seat>)>> = Mutex::new(Vec::new());

type Bell = (UnboundedSender<()>, Mutex<Option<UnboundedReceiver<()>>>);

/// Rings when a reader wants something, so that windows at rest draw one more picture.
fn bell() -> &'static Bell {
    static BELL: OnceLock<Bell> = OnceLock::new();
    BELL.get_or_init(|| {
        let (ring, heard) = mpsc::unbounded();
        (ring, Mutex::new(Some(heard)))
    })
}

fn open<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn is_on() -> bool {
    ON.load(Ordering::Relaxed)
}

pub fn remember(first: First) {
    *open(&FIRST) = Some(first);
}

pub fn first() -> Option<First> {
    *open(&FIRST)
}

pub fn listen<T: Send + 'static>() -> Task<T> {
    let rings = stream::once(async {
        ON.store(true, Ordering::Relaxed);
        let heard = open(&bell().1).take();
        // The windows that stand already make themselves known with the next picture.
        stream::once(async {})
            .chain(heard.map_or_else(|| stream::empty().boxed(), StreamExt::boxed))
    });
    Task::run(rings.flatten(), |()| ()).then(|()| {
        let mut seats = open(&SEATS);
        seats.retain(|(_, seat)| seat.strong_count() > 0);
        let scales = seats.iter().cloned();
        let scales: Vec<_> = scales.map(|(id, seat)| scale(id, seat)).collect();
        Task::batch(scales).chain(task::effect(iced_runtime::Action::Window(
            Action::RedrawAll,
        )))
    })
}

/// Asks for the scale of a window. The window hears only when it changes.
fn scale<T: Send + 'static>(id: Option<window::Id>, seat: Weak<Seat>) -> Task<T> {
    let id = id.map_or_else(windows::oldest, |id| Task::done(Some(id)));
    let scale = id.then(|id| id.map_or_else(Task::none, windows::scale_factor));
    scale.then(move |scale| {
        if let Some(seat) = seat.upgrade() {
            seat.set_scale(scale);
        }
        Task::none()
    })
}

impl Seat {
    pub fn new(id: Option<window::Id>) -> Arc<Self> {
        let seat = Arc::new(Self {
            asked: AtomicBool::new(false),
            fresh: AtomicBool::new(false),
            wishes: Mutex::default(),
            scale: AtomicU32::new(1.0_f32.to_bits()),
        });
        open(&SEATS).push((id, Arc::downgrade(&seat)));
        seat
    }

    pub fn is_asked(&self) -> bool {
        self.asked.load(Ordering::Acquire)
    }

    /// Whether the reader has nothing yet. It gets it now.
    pub fn begins(&self) -> bool {
        self.fresh.swap(false, Ordering::AcqRel)
    }

    /// What it wants next.
    pub fn wish(&self) -> Option<ActionRequest> {
        self.wish_at(Instant::now())
    }

    pub(super) fn wish_at(&self, now: Instant) -> Option<ActionRequest> {
        let mut wishes = open(&self.wishes);
        while let Some((since, wish)) = wishes.pop_front() {
            if now.saturating_duration_since(since) <= PATIENCE {
                return Some(wish);
            }
        }
        None
    }

    pub fn scale(&self) -> f32 {
        f32::from_bits(self.scale.load(Ordering::Relaxed))
    }

    pub fn set_scale(&self, scale: f32) {
        self.scale.store(scale.to_bits(), Ordering::Relaxed);
    }
}

/// The side of the system. It only notes and rings, on whatever thread it is called.
pub struct Passes(pub Arc<Seat>);

fn ring() {
    // Nobody listens when the program ends.
    let _ = bell().0.unbounded_send(());
}

impl ActivationHandler for Passes {
    /// The tree needs the widgets, so it follows with the next picture.
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.0.fresh.store(true, Ordering::Release);
        self.0.asked.store(true, Ordering::Release);
        ring();
        None
    }
}

impl DeactivationHandler for Passes {
    fn deactivate_accessibility(&mut self) {
        self.0.asked.store(false, Ordering::Release);
        open(&self.0.wishes).clear();
    }
}

impl ActionHandler for Passes {
    fn do_action(&mut self, request: ActionRequest) {
        let mut wishes = open(&self.0.wishes);
        if wishes.len() < MOST {
            wishes.push_back((Instant::now(), request));
            ring();
        }
    }
}

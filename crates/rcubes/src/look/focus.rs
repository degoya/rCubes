//! How a control shows the focus, or that it takes none.

use iced_core::{Color, Theme};

use crate::theme::{RADIUS, RING_GAP, RING_WIDTH};

/// The ring round a control that has the keyboard.
#[derive(Debug, Clone, Copy)]
pub struct Ring {
    /// Between the control and the ring.
    pub gap: f32,
    /// How thick it is.
    pub width: f32,
    /// The corners on its outside.
    pub radius: f32,
    /// Its colour, else that of the text.
    pub color: Option<fn(&Theme) -> Color>,
}

impl Default for Ring {
    fn default() -> Self {
        Self {
            gap: RING_GAP,
            width: RING_WIDTH,
            radius: RADIUS + RING_GAP + RING_WIDTH,
            color: None,
        }
    }
}

/// What a control has to do with the keyboard.
#[derive(Debug, Clone, Copy)]
pub enum Focus {
    /// Tab reaches it, it answers its keys and shows this ring.
    Ring(Ring),
    /// It takes no focus, no key and no letter, because the program does all that itself or wants
    /// none of it there. It still says what it is.
    Program,
}

impl Default for Focus {
    fn default() -> Self {
        Self::Ring(Ring::default())
    }
}

//! What somebody has set in the system: less motion, high contrast, the accent colour. It needs the feature
//! `system`.
//!
//! Nothing follows the system by itself. The program asks for what it wants, [once](now) and with every
//! [change](changes), and hands it on: [`Settings::colors`] for the theme, [`Settings::less_motion`] for the
//! blocks that move.

use std::time::Duration;

use iced_runtime::futures::Subscription;
use iced_runtime::futures::futures::StreamExt;
use mundy::{Interest, Preferences, Srgba};

use crate::theme::{Colors, Rgb, Role};

/// So long a program on Linux may wait for its first colours. The portal answers within a few milliseconds, or
/// not at all.
const PATIENCE: Duration = Duration::from_millis(200);

/// What a program wants to know. What it does not ask for stays as if nobody had set it.
///
/// It begins with [`Asks::ALL`] or [`Asks::NONE`], and the fields change it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Asks {
    /// Whether somebody wants less motion.
    pub motion: bool,
    /// Whether somebody needs high contrast.
    pub contrast: bool,
    /// The accent colour.
    pub accent: bool,
}

impl Asks {
    /// All of it.
    pub const ALL: Self = Self {
        motion: true,
        contrast: true,
        accent: true,
    };
    /// Nothing of it.
    pub const NONE: Self = Self {
        motion: false,
        contrast: false,
        accent: false,
    };

    fn interest(self) -> Interest {
        [
            (self.motion, Interest::ReducedMotion),
            (self.contrast, Interest::Contrast),
            (self.accent, Interest::AccentColor),
        ]
        .into_iter()
        .filter(|(asked, _)| *asked)
        .fold(Interest::default(), |all, (_, one)| all | one)
    }
}

impl Default for Asks {
    fn default() -> Self {
        Self::ALL
    }
}

/// What is set. A system that does not tell gives the default: nothing is set.
///
/// A test begins with the default, too, and sets the fields.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Settings {
    /// Somebody wants as little motion as can be, for `still` of a spinner and of a progress bar.
    pub less_motion: bool,
    /// Somebody needs high contrast.
    pub high_contrast: bool,
    /// The colour that somebody has chosen for all programs. It may be one that nobody can read:
    /// [`Colors::with_accent`] looks after that.
    pub accent: Option<Rgb>,
}

impl Settings {
    /// The colours that the program has chosen, as the system asks for them.
    ///
    /// With high contrast it is that design of the library, on light or dark ground as the chosen one. It
    /// keeps its own accent, or it would lose the contrast. All others get the accent of the system.
    pub fn colors(&self, chosen: Colors) -> Colors {
        let high = [Colors::HIGH_CONTRAST, Colors::HIGH_CONTRAST_LIGHT];
        if high.contains(&chosen) {
            chosen
        } else if self.high_contrast {
            high[usize::from(!chosen.get(Role::Background).is_dark())]
        } else {
            self.accent
                .map_or(chosen, |accent| chosen.with_accent(accent))
        }
    }

    fn of(told: &Preferences) -> Self {
        Self {
            less_motion: told.reduced_motion.is_reduce(),
            high_contrast: told.contrast.is_more(),
            // The portal of Linux says with other numbers that none is set.
            accent: told.accent_color.0.filter(is_a_color).map(|color| {
                let [red, green, blue, _] = color.to_u8_array();
                // fixed-colour: the one that the system says
                Rgb([red, green, blue])
            }),
        }
    }
}

/// Whether the system can mean this colour. A little beyond the edge is only a rounding.
fn is_a_color(color: &Srgba) -> bool {
    [color.red, color.green, color.blue]
        .iter()
        .all(|part| (-0.01..=1.01).contains(part))
}

/// What is set now, for the first picture of a window. On Linux it waits up to 200 ms for the portal of the
/// desktop. Windows and a Mac are asked directly, and it waits until they have answered.
///
/// Call it in the main thread, where iced makes the state of the program. On a Mac it panics elsewhere.
pub fn now(asks: Asks) -> Settings {
    let told = Preferences::once_blocking(asks.interest(), PATIENCE);
    told.as_ref().map_or_else(Settings::default, Settings::of)
}

/// Tells what is set, once at the start and then after every change, for the `subscription` of the program.
pub fn changes(asks: Asks) -> Subscription<Settings> {
    if asks.interest().is_empty() {
        return Subscription::none();
    }
    // iced calls this in the main thread, and a Mac needs that. Only what comes out of it runs elsewhere.
    Subscription::run_with(asks, |asks| {
        Preferences::stream(asks.interest()).map(|told| Settings::of(&told))
    })
}

#[cfg(test)]
mod tests;

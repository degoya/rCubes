//! What the program puts on a timeline.

use std::borrow::Cow;

use iced_core::Color;

use crate::icon::Glyph;

/// What stands on a switch.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Sign {
    /// A picture.
    Icon(Glyph),
    /// A letter or two.
    Letters(String),
}

/// A switch beside the name of a track, such as one that hides it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Switch {
    pub(super) name: String,
    pub(super) sign: Sign,
    pub(super) on: bool,
    pub(super) warns: bool,
}

impl Switch {
    /// A switch with a picture. The name says what it does to whoever cannot see it.
    pub fn icon(name: impl Into<String>, icon: impl Into<Glyph>, on: bool) -> Self {
        Self::new(name.into(), Sign::Icon(icon.into()), on)
    }

    /// A switch with a letter.
    pub fn letters(name: impl Into<String>, letters: impl Into<String>, on: bool) -> Self {
        Self::new(name.into(), Sign::Letters(letters.into()), on)
    }

    fn new(name: String, sign: Sign, on: bool) -> Self {
        Self {
            name,
            sign,
            on,
            warns: false,
        }
    }

    /// While it is on, it has the colour of a warning, because something is missing then.
    #[must_use]
    pub fn warns(mut self) -> Self {
        self.warns = true;
        self
    }
}

/// A row of blocks.
#[derive(Debug, Clone)]
pub struct Track<T> {
    pub(super) key: T,
    pub(super) name: String,
    pub(super) icon: Option<Glyph>,
    pub(super) color: Option<Color>,
    pub(super) share: f32,
    pub(super) of: Option<T>,
    pub(super) chosen: bool,
    pub(super) quiet: bool,
    pub(super) switches: Vec<Switch>,
}

impl<T> Track<T> {
    /// A track with this name. The key is what the program knows it by.
    pub fn new(key: T, name: impl Into<String>) -> Self {
        Self {
            key,
            name: name.into(),
            icon: None,
            color: None,
            share: 1.0,
            of: None,
            chosen: false,
            quiet: false,
            switches: Vec::new(),
        }
    }

    /// A picture before its name.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Glyph>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The colour of its sign and of all its blocks that have none of their own.
    #[must_use]
    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// How high it is beside the others, else 1.
    #[must_use]
    pub fn share(mut self, share: f32) -> Self {
        self.share = share.max(0.1);
        self
    }

    /// It belongs to another track below it, and a line shows that.
    #[must_use]
    pub fn of(mut self, track: T) -> Self {
        self.of = Some(track);
        self
    }

    /// Whether the track itself is chosen.
    #[must_use]
    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
        self
    }

    /// Whether it counts for nothing at the moment. It steps back with all its blocks.
    #[must_use]
    pub fn quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    /// The switches beside its name. In a narrow window there is no room for them, so the menu of the
    /// track should have them, too.
    #[must_use]
    pub fn switches(mut self, switches: impl IntoIterator<Item = Switch>) -> Self {
        self.switches = switches.into_iter().collect();
        self
    }
}

/// A block on a track.
#[derive(Debug, Clone)]
pub struct Block<'a, T, B> {
    pub(super) key: B,
    pub(super) track: T,
    pub(super) from: f64,
    pub(super) to: f64,
    pub(super) name: Cow<'a, str>,
    pub(super) color: Option<Color>,
    pub(super) tied: bool,
    pub(super) pictured: bool,
}

impl<'a, T, B> Block<'a, T, B> {
    /// A block on this track from one place of the axis to another. The key is what the program knows
    /// it by.
    pub fn new(key: B, track: T, from: f64, to: f64, name: impl Into<Cow<'a, str>>) -> Self {
        Self {
            key,
            track,
            from,
            to,
            name: name.into(),
            color: None,
            tied: false,
            pictured: false,
        }
    }

    /// A colour of its own, else it has that of its track.
    #[must_use]
    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Whether it belongs to other blocks. A line along its lower edge shows that.
    #[must_use]
    pub fn tied(mut self, tied: bool) -> Self {
        self.tied = tied;
        self
    }

    /// Whether the program paints a picture on it. Its name stands at the lower edge then, on a ground
    /// of its own.
    #[must_use]
    pub fn pictured(mut self, pictured: bool) -> Self {
        self.pictured = pictured;
        self
    }
}

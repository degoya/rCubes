//! Tabs: titles of pages, of which one shows.
//!
//! The program keeps the tabs, their order and which one is chosen, and shows the page itself. All
//! tabs together are one stop of the keyboard: the arrows, Home and End choose, Delete closes, and
//! Ctrl with an arrow (Cmd on a Mac) moves. Ctrl+Tab belongs to the program, which can use [`turn`].
//!
//! When the tabs have too little room, they go on in a second line. With [`Tabs::more`] they stay in
//! one, and those that have no room are in a list behind them, together with all others. The chosen
//! tab always shows.

pub(crate) mod fit;
mod strip;
#[cfg(test)]
mod tests;

use iced_core::{Font, Length, Theme, text::Renderer};

pub(crate) use strip::{Dragged, dragged, gap_at, is_focused, pointer};

use crate::Element;
use crate::icon::Glyph;
use crate::list::Hand;
use crate::look::{self, TabStatus, TabStyle};
use crate::theme::Density;

/// A tab.
pub struct Tab<'a, Key, Message, R = iced_widget::Renderer> {
    key: Key,
    title: String,
    icon: Option<Glyph>,
    sign: Option<Element<'a, Message, R>>,
    hint: Option<String>,
    long: Option<String>,
    closes: bool,
    paint: Option<look::Paint<TabStatus, TabStyle>>,
    /// Exactly so wide, with this room at each side of the title.
    fixed_to: Option<(f32, f32)>,
    /// The keys that lead to it one after the other, for a screen reader.
    letters: Option<String>,
}

impl<'a, Key, Message, R> Tab<'a, Key, Message, R> {
    /// The key tells it from the others.
    pub fn new(key: Key, title: impl Into<String>) -> Self {
        Self {
            key,
            title: title.into(),
            icon: None,
            sign: None,
            hint: None,
            long: None,
            closes: true,
            paint: None,
            fixed_to: None,
            letters: None,
        }
    }

    pub(crate) fn title(&self) -> &str {
        &self.title
    }

    /// Exactly so wide, with this room at each side of its title, which is shortened to what is left.
    #[cfg(feature = "ribbon")]
    pub(crate) fn cut_to(mut self, width: f32, side: f32) -> Self {
        self.fixed_to = Some((width, side));
        self
    }

    /// The keys that lead to it one after the other, in words. Only a screen reader says them.
    #[cfg(feature = "ribbon")]
    pub(crate) fn letters(mut self, letters: Option<String>) -> Self {
        self.letters = letters;
        self
    }

    /// A picture before the title.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Glyph>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Something else before the title that only shows, such as a count or a mark. It is no place for
    /// a button: that would take the click from the tab, and no key reaches it.
    #[must_use]
    pub fn sign(mut self, sign: impl Into<Element<'a, Message, R>>) -> Self {
        self.sign = Some(sign.into());
        self
    }

    /// Explains the tab while the pointer rests on it.
    #[must_use]
    pub fn hint(mut self, words: impl Into<String>) -> Self {
        self.hint = Some(words.into());
        self
    }

    /// What the hint says when the title has too little room, such as a whole path. Without this it
    /// says the whole title.
    #[must_use]
    pub fn whole(mut self, words: impl Into<String>) -> Self {
        self.long = Some(words.into());
        self
    }

    /// It stays, where the others can be closed.
    #[must_use]
    pub fn fixed(mut self) -> Self {
        self.closes = false;
        self
    }

    /// Painted in another way than the others.
    #[must_use]
    pub fn style(mut self, style: impl Fn(&Theme, TabStatus) -> TabStyle + 'static) -> Self {
        self.paint = Some(look::Paint::new(style));
        self
    }
}

type Send<'a, Of, Message> = Box<dyn Fn(Of) -> Message + 'a>;

/// What tabs do with what is dragged out of a list.
struct Goals<'a, Key, Message> {
    hand: Option<&'a Hand>,
    takes: Box<dyn Fn(&Key) -> bool + 'a>,
    put: Send<'a, Key, Message>,
}

/// How tabs are closed.
struct Closing<'a, Key, Message> {
    send: Send<'a, Key, Message>,
    /// What the cross says, `None` without one.
    words: Option<String>,
}

/// What shows when not all tabs have room.
struct More<Message> {
    words: String,
    /// The program shows the list.
    on_press: Option<Message>,
}

/// The titles of pages, of which one shows.
pub struct Tabs<'a, Key, Message, R = iced_widget::Renderer> {
    label: String,
    /// Others stand beside them with the same label.
    several: bool,
    tabs: Vec<Tab<'a, Key, Message, R>>,
    chosen: Key,
    on_select: Send<'a, Key, Message>,
    on_close: Option<Closing<'a, Key, Message>>,
    on_move: Option<Send<'a, (Key, usize), Message>>,
    on_menu: Option<Send<'a, Key, Message>>,
    goals: Option<Goals<'a, Key, Message>>,
    more: Option<More<Message>>,
    /// All stay in one line, and those without room end at the edge.
    ends: bool,
    width: Length,
    density: Density,
    look: Option<look::Tabs>,
}

impl<'a, Key, Message, R> Tabs<'a, Key, Message, R> {
    /// The label says what all of them are for. `on_select` comes with each tab that is chosen.
    pub fn new(
        label: impl Into<String>,
        tabs: Vec<Tab<'a, Key, Message, R>>,
        chosen: Key,
        on_select: impl Fn(Key) -> Message + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            several: false,
            tabs,
            chosen,
            on_select: Box::new(on_select),
            on_close: None,
            on_move: None,
            on_menu: None,
            goals: None,
            more: None,
            ends: false,
            width: Length::Fill,
            density: Density::default(),
            look: None,
        }
    }

    /// They get a name of their own for the focus, because others have the same label.
    pub(crate) fn several(mut self) -> Self {
        self.several = true;
        self
    }

    /// Lets tabs be closed: with their cross, which `words` explain, with the middle button and with
    /// Delete.
    #[must_use]
    pub fn on_close(
        mut self,
        words: impl Into<String>,
        on_close: impl Fn(Key) -> Message + 'a,
    ) -> Self {
        self.on_close = Some(Closing {
            send: Box::new(on_close),
            words: Some(words.into()),
        });
        self
    }

    /// The same without a cross.
    #[must_use]
    pub fn on_close_without_cross(mut self, on_close: impl Fn(Key) -> Message + 'a) -> Self {
        self.on_close = Some(Closing {
            send: Box::new(on_close),
            words: None,
        });
        self
    }

    /// Lets tabs be moved: dragged, or with Ctrl and an arrow. The number is the one that the tab
    /// has then: take it out and put it back in there.
    #[must_use]
    pub fn on_move(mut self, on_move: impl Fn(Key, usize) -> Message + 'a) -> Self {
        self.on_move = Some(Box::new(move |(key, to)| on_move(key, to)));
        self
    }

    /// A right click on a tab, and the menu key for the chosen one.
    #[must_use]
    pub fn on_menu(mut self, on_menu: impl Fn(Key) -> Message + 'a) -> Self {
        self.on_menu = Some(Box::new(on_menu));
        self
    }

    /// Tabs take what is dragged out of a list that [gives](crate::list::List::gives), as a
    /// [`goal`](crate::list::goal) does. `takes` says for each tab whether it can take what is in the
    /// hand now, and `put` comes with the tab that gets it. The program empties the hand then.
    ///
    /// While it is over such a tab, that has an edge. Ctrl+V puts what was cut into the chosen tab,
    /// while the tabs have the keyboard.
    #[must_use]
    pub fn goals(
        mut self,
        hand: Option<&'a Hand>,
        takes: impl Fn(&Key) -> bool + 'a,
        put: impl Fn(Key) -> Message + 'a,
    ) -> Self {
        self.goals = Some(Goals {
            hand,
            takes: Box::new(takes),
            put: Box::new(put),
        });
        self
    }

    /// Keeps the tabs in one line. When not all have room, a button behind them, which `words`
    /// explain, shows the list of all.
    #[must_use]
    pub fn more(mut self, words: impl Into<String>) -> Self {
        self.more = Some(More {
            words: words.into(),
            on_press: None,
        });
        self
    }

    /// The same, but the program shows the list.
    #[must_use]
    pub fn on_more(mut self, words: impl Into<String>, on_press: Message) -> Self {
        self.more = Some(More {
            words: words.into(),
            on_press: Some(on_press),
        });
        self
    }

    /// Keeps the tabs in one line that ends at the edge, whatever has room, without a list.
    #[cfg(feature = "ribbon")]
    pub(crate) fn ends(mut self) -> Self {
        self.ends = true;
        self
    }

    /// The width, else as wide as there is room.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// How high they are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Draws them as the program does, instead of their [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Tabs) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Key, Message, R> From<Tabs<'a, Key, Message, R>> for Element<'a, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(tabs: Tabs<'a, Key, Message, R>) -> Self {
        Self::new(strip::Strip::new(tabs))
    }
}

/// The one after `chosen`, or before it with `back`, and round the end, for Ctrl+Tab and
/// Ctrl+Shift+Tab. The first one when `chosen` is none of them.
pub fn turn<Key: Clone + PartialEq>(keys: &[Key], chosen: &Key, back: bool) -> Key {
    let count = keys.len();
    let Some(at) = keys.iter().position(|key| key == chosen) else {
        return keys.first().unwrap_or(chosen).clone();
    };
    let next = if back {
        (at + count - 1) % count
    } else {
        (at + 1) % count
    };
    keys[next].clone()
}

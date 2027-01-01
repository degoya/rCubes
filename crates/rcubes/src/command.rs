//! Commands: what a program can do, said once for all places that offer it.
//!
//! A [`Command`] has a name, an icon, a shortcut, whether it can be used now and whether it is on. It
//! makes the button, the entry of a menu, the tool of a bar and the entry of a palette, and
//! [`Shortcuts`] answers its keys. All of them are the usual blocks, so a program can go on with what
//! it gets, and nobody has to use this.
//!
//! ```
//! use rcubes::Element;
//! use rcubes::command::{Command, Shortcuts};
//! use rcubes::focus::Window;
//! use rcubes::icon::Icon;
//! use rcubes::toolbar::toolbar;
//!
//! #[derive(Clone)]
//! enum Message {
//!     Save,
//! }
//!
//! fn view<'a>(changed: bool) -> Element<'a, Message> {
//!     let save = Command::new("&Save", changed.then_some(Message::Save))
//!         .icon(Icon::Save)
//!         .shortcut("Ctrl+S".parse().ok(), |chord| chord.shown(|_| None));
//!     let page = toolbar("Tools", "More tools", [save.tool()]);
//!     Shortcuts::new(Window::new(page), [&save]).into()
//! }
//! ```

mod answer;
#[cfg(test)]
mod tests;

pub use answer::Shortcuts;

use crate::focus::Marked;
use crate::icon::Glyph;
use crate::shortcut::Chord;
use crate::toolbar::Tool;
use crate::{float, input, palette};

/// Something that a program can do. The program makes its commands anew for each view, as it does with
/// buttons, so they always say how it is now.
#[derive(Debug, Clone)]
pub struct Command<Message> {
    label: Marked,
    says: Option<String>,
    icon: Option<Glyph>,
    /// The first one shows, if it was given with [`shortcut`](Self::shortcut).
    chords: Vec<Chord>,
    keys: String,
    repeats: bool,
    on: Option<bool>,
    reason: String,
    group: String,
    keywords: String,
    on_press: Option<Message>,
}

impl<Message> Command<Message> {
    /// Its name and what it sends. Without a message it is disabled at every place, and its keys do
    /// nothing. The letter for menus and buttons may be marked, `"&Save"`.
    pub fn new(label: impl AsRef<str>, on_press: Option<Message>) -> Self {
        Self {
            label: Marked::parse(label.as_ref()),
            says: None,
            icon: None,
            chords: Vec::new(),
            keys: String::new(),
            repeats: false,
            on: None,
            reason: String::new(),
            group: String::new(),
            keywords: String::new(),
            on_press,
        }
    }

    /// What it would do just now, such as "Undo delete" for "Undo". It stands in place of the name in
    /// menus, hints and a palette. A button keeps the name, because one with other words is another one
    /// and loses the focus.
    #[must_use]
    pub fn says(mut self, words: impl Into<String>) -> Self {
        self.says = Some(words.into());
        self
    }

    /// Its icon.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Glyph>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The keys that do the same, if there are any now, and what they are called in the language of the
    /// program, such as with [`Chord::shown`]. [`Shortcuts`] makes them work.
    #[must_use]
    pub fn shortcut(mut self, chord: Option<Chord>, shown: impl FnOnce(&Chord) -> String) -> Self {
        if let Some(chord) = chord {
            self.keys = shown(&chord);
            self.chords.insert(0, chord);
        }
        self
    }

    /// Other keys that do the same and stand nowhere, such as Ctrl+Shift+Z beside Ctrl+Y.
    #[must_use]
    pub fn also(mut self, chord: Option<Chord>) -> Self {
        self.chords.extend(chord);
        self
    }

    /// A key that is held does it again and again, such as for "Undo". Else it does it once.
    #[must_use]
    pub fn repeats(mut self) -> Self {
        self.repeats = true;
        self
    }

    /// Whether it is on, for one that is turned on and off. A palette shows nothing of it: say it there
    /// with [`Entry::note`](palette::Entry::note).
    #[must_use]
    pub fn on(mut self, on: bool) -> Self {
        self.on = Some(on);
        self
    }

    /// Why it cannot be used. Menus, hints and a palette show it while it is disabled.
    #[must_use]
    pub fn reason(mut self, words: impl Into<String>) -> Self {
        self.reason = words.into();
        self
    }

    /// Where it belongs, such as the menu that it stands in. Only a palette shows it.
    #[must_use]
    pub fn group(mut self, words: impl Into<String>) -> Self {
        self.group = words.into();
        self
    }

    /// Other words that find it in a palette and do not show.
    #[must_use]
    pub fn keywords(mut self, words: impl Into<String>) -> Self {
        self.keywords = words.into();
        self
    }

    /// Its name, without the mark of the letter.
    pub fn label(&self) -> &str {
        &self.label.text
    }

    /// What it sends, or `None` while it is disabled.
    pub fn message(&self) -> Option<&Message> {
        self.on_press.as_ref()
    }

    /// All its keys, first the one that shows. For a program that looks whether a shortcut is taken.
    pub fn chords(&self) -> &[Chord] {
        &self.chords
    }

    fn words(&self) -> &str {
        self.says.as_deref().unwrap_or(&self.label.text)
    }

    /// Why it is disabled, when it is and says so.
    fn hindrance(&self) -> Option<&str> {
        let is_said = self.on_press.is_none() && !self.reason.is_empty();
        is_said.then_some(self.reason.as_str())
    }

    /// What a [tooltip](float::Tooltip) at it says: what it does, its keys, and why it is disabled.
    pub fn hint(&self) -> String {
        let mut hint = self.words().to_owned();
        if !self.keys.is_empty() {
            hint = format!("{hint} ({})", self.keys);
        }
        match self.hindrance() {
            Some(reason) => format!("{hint}\n{reason}"),
            None => hint,
        }
    }
}

impl<Message: Clone> Command<Message> {
    fn dress(&self, mut button: input::Button<Message>) -> input::Button<Message> {
        if let Some(on) = self.on {
            button = button.on(on);
        }
        button.keys(self.keys.clone())
    }

    /// A button with its icon and its name.
    pub fn button(&self) -> input::Button<Message> {
        self.worded(self.label.clone())
    }

    fn worded(&self, label: Marked) -> input::Button<Message> {
        let button = input::button(label, self.on_press.clone());
        self.dress(match self.icon {
            Some(icon) => button.icon(icon),
            None => button,
        })
    }

    /// A button with its icon alone, for which nobody sees the name: put it into a
    /// [tooltip](float::Tooltip) with the [`hint`](Self::hint). Without an icon it shows its name.
    pub fn icon_button(&self) -> input::Button<Message> {
        match self.icon {
            Some(icon) => {
                let name = self.label.text.clone();
                self.dress(input::icon_button(icon, name, self.on_press.clone()))
            }
            None => self.button().kind(input::Kind::Quiet),
        }
    }

    /// A tool of a [toolbar](crate::toolbar) with its icon alone, or with its name if it has no icon.
    pub fn tool(&self) -> Tool<Message> {
        // The letter belongs to the menu, or Alt would lead to two places.
        match self.icon {
            Some(_) => self.hinted(self.icon_button()),
            None => self.worded_tool(),
        }
    }

    /// The same with its name beside the icon.
    pub fn worded_tool(&self) -> Tool<Message> {
        self.hinted(self.worded(self.label.text.clone().into()))
    }

    fn hinted(&self, button: input::Button<Message>) -> Tool<Message> {
        let tool = Tool::new(button).keys(self.keys.clone());
        if self.says.is_some() || self.hindrance().is_some() {
            tool.hint(self.hint())
        } else {
            tool
        }
    }

    /// An entry of a [menu](float::Menu) or a [menu bar](crate::menu_bar).
    pub fn entry(&self) -> float::Entry<Message> {
        let label = match &self.says {
            Some(words) => words.clone().into(),
            None => self.label.clone(),
        };
        let mut entry = float::Entry::marked(label, self.on_press.clone())
            .shortcut(self.keys.clone())
            .reason(self.reason.clone());
        if let Some(icon) = self.icon {
            entry = entry.icon(icon);
        }
        match self.on {
            Some(on) => entry.checked(on),
            None => entry,
        }
    }

    /// An entry of a [palette], which gives the message back when it is chosen.
    pub fn palette_entry(&self) -> palette::Entry<Message> {
        let entry = palette::Entry::new(self.words(), self.on_press.clone())
            .group(self.group.clone())
            .keys(self.keys.clone())
            .keywords(format!("{} {}", self.label.text, self.keywords));
        match self.hindrance() {
            Some(reason) => entry.note(reason),
            None => entry,
        }
    }

    /// A command of a [ribbon](crate::ribbon) with this name there. A ribbon shows an icon for each, so
    /// one without has an empty place.
    #[cfg(feature = "ribbon")]
    pub fn ribbon<'a>(
        &self,
        name: impl Into<std::borrow::Cow<'static, str>>,
    ) -> crate::ribbon::Command<'a, Message> {
        let nothing = Glyph {
            code: ' ',
            font: iced_core::Font::DEFAULT,
        };
        let (label, icon) = (self.label.text.clone(), self.icon.unwrap_or(nothing));
        let command = crate::ribbon::Command::new(name, label, icon, self.on_press.clone());
        // It adds the reason itself.
        let hint = Self {
            reason: String::new(),
            ..self.clone()
        }
        .hint();
        let command = command.hint(hint).keys(self.keys.clone());
        let command = command.reason(self.reason.clone());
        match self.on {
            Some(on) => command.on(on),
            None => command,
        }
    }
}

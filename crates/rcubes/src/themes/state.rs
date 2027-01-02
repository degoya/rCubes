//! What is open in the block, and what comes of an event.

use crate::input::PickedColor;
use crate::list::{self, Chosen};
use crate::theme::{MOST_NAME, Rgb, Saved, Slot};

/// A theme that the program has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Known {
    /// What the program knows it by. No other one has the same.
    pub key: String,
    /// Its name and its colours, for a built-in one all that it has.
    pub theme: Saved,
    /// Somebody made it, so it can be changed. One that comes with the program can only be duplicated.
    pub own: bool,
    /// The program draws itself with it in one of its modes, so it cannot be deleted.
    pub used: bool,
}

impl Known {
    /// Whether a theme from a file may take its place. One in use stays light, or dark.
    pub(super) fn gives_way(&self, new: &Saved) -> bool {
        self.own && (!self.used || self.theme.dark == new.dark)
    }
}

/// Colours that stand together in the editor, each with the name of its slot and the words for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// The title.
    pub name: String,
    /// The [`token`](Slot::token) of a slot, and what it is called.
    pub colors: Vec<(&'static str, String)>,
}

/// Which colours a program has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kit {
    /// All of them, with the rules for what a theme lacks.
    pub slots: &'static [Slot],
    /// Those that the editor shows. What is in no group stays as it is.
    pub groups: Vec<Group>,
    /// Those that the list shows of each theme.
    pub tile: &'static [&'static str],
    /// The accent for a theme without one of its own.
    pub accent: Rgb,
}

/// What somebody did, for [`State::update`].
#[derive(Debug, Clone, PartialEq)]
pub struct Event(pub(super) Did);

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Did {
    List(list::Event<String>),
    /// A theme with this name.
    New(String),
    Duplicate,
    Edit,
    Delete,
    DeleteYes,
    Import,
    Export,
    Replace,
    KeepBoth,
    /// A question is closed without an answer.
    Stop,
    Name(String),
    /// The accent of its own, or that of the system.
    Accent(Option<Rgb>),
    /// The picker of this colour opens, which looks so now.
    Pick(Place, Rgb),
    Picked(PickedColor),
    PickEnd,
    Reset(Place),
    Save,
    Cancel,
}

/// A colour in the editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    Accent,
    Token(&'static str),
}

/// What the program has to do after an event.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Outcome {
    /// Save this theme, in the place of the one with the key, or as a new one of its own. Call
    /// [`State::choose`] with the key that a new one got. The next event needs the list with it, or two themes get
    /// the same name.
    Save {
        /// Which one it replaces.
        key: Option<String>,
        /// What to save.
        theme: Saved,
    },
    /// Delete the theme with this key.
    Delete(String),
    /// Let somebody choose a file, [read](Saved::read) it and give it to [`State::import`].
    Import,
    /// Let somebody choose a place, and [write](Saved::write) this theme there.
    Export(Saved),
}

/// The theme that is being edited.
#[derive(Debug, Clone)]
pub(super) struct Editing {
    /// None is a new one.
    pub key: Option<String>,
    /// As it was when the editor opened.
    pub before: Saved,
    pub theme: Saved,
    /// As typed, so it may be empty for a while.
    pub name: String,
    /// Those that were another colour for a while. What takes them back can be reached until the editor closes, so
    /// the keyboard stays there.
    pub touched: Vec<Place>,
    /// The colour whose picker is open.
    pub picks: Option<(Place, PickedColor)>,
}

impl Editing {
    fn new(key: Option<String>, theme: Saved) -> Self {
        Self {
            key,
            before: theme.clone(),
            name: theme.name().to_owned(),
            theme,
            touched: Vec::new(),
            picks: None,
        }
    }

    /// Whether the colour can go back to what it was. An accent that was that of the system has its switch for
    /// this.
    pub fn goes_back(&self, place: Place) -> bool {
        self.touched.contains(&place) && (place != Place::Accent || self.before.accent.is_some())
    }

    fn set(&mut self, place: Place, color: Option<Rgb>) {
        if !self.touched.contains(&place) {
            self.touched.push(place);
        }
        match place {
            Place::Accent => self.theme.accent = color,
            Place::Token(token) => self.theme.set(token, color),
        }
    }
}

/// What the block asks before it goes on.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Asks {
    /// Whether to delete the theme with this key.
    Delete(String),
    /// What to do with a theme from a file whose name this one has.
    Taken { key: String, new: Saved },
}

/// What [`Themes`](super::Themes) knows beside the themes: which one is chosen, which one is edited and what is
/// asked. The program keeps it.
#[derive(Debug, Clone, Default)]
pub struct State {
    pub(super) chosen: Chosen<String>,
    pub(super) editing: Option<Editing>,
    pub(super) asks: Option<Asks>,
    /// What went wrong with a file.
    pub(super) wrong: Option<String>,
    /// Goes up with each page that takes the place of another one, and the keyboard goes along.
    pub(super) page: u64,
}

impl State {
    /// The key of the theme that is chosen in the list.
    pub fn chosen(&self) -> Option<&str> {
        self.chosen.cursor().map(String::as_str)
    }

    /// Chooses a theme in the list.
    pub fn choose(&mut self, key: impl Into<String>) {
        self.chosen = Chosen::one(key.into());
    }

    /// The theme that is being edited, with its colours as they are now and with the name from before. None while the
    /// editor is closed, and the program draws itself as before.
    pub fn preview(&self) -> Option<&Saved> {
        self.editing.as_ref().map(|editing| &editing.theme)
    }

    /// Takes a theme from a file. When another one has its name, somebody is asked first, and what to do comes
    /// from [`update`](Self::update).
    #[must_use]
    pub fn import(&mut self, themes: &[Known], theme: Saved) -> Option<Outcome> {
        self.wrong = None;
        if let Some(other) = named(themes, theme.name(), None) {
            let key = other.key.clone();
            self.asks = Some(Asks::Taken { key, new: theme });
            return None;
        }
        Some(Outcome::Save { key: None, theme })
    }

    /// Says what went wrong with a file, until somebody does something else.
    pub fn refuse(&mut self, words: impl Into<String>) {
        self.wrong = Some(words.into());
    }

    /// Takes an event and says what the program has to do.
    #[must_use]
    pub fn update(&mut self, themes: &[Known], event: Event) -> Option<Outcome> {
        self.wrong = None;
        // What is gone is not deleted any more.
        let is_there = |key: &String| themes.iter().any(|known| known.key == *key);
        self.asks
            .take_if(|asks| matches!(asks, Asks::Delete(key) if !is_there(key)));
        let chosen = themes
            .iter()
            .find(|known| Some(known.key.as_str()) == self.chosen());
        match event.0 {
            Did::List(event) => match event {
                list::Event::Click { key, .. }
                | list::Event::Go { key, .. }
                | list::Event::Menu { key, .. } => self.choose(key),
                list::Event::Open(key) => {
                    let known = themes.iter().find(|known| known.own && known.key == key);
                    self.edit(known?);
                }
                _ => {}
            },
            Did::New(name) => {
                let dark = chosen.is_some_and(|known| known.theme.dark);
                let mut theme = Saved::new(&name, dark)?;
                theme.rename(&free(themes, theme.name(), None));
                self.open(Some(Editing::new(None, theme)));
            }
            Did::Duplicate => {
                let mut theme = chosen?.theme.clone();
                theme.rename(&free(themes, theme.name(), None));
                return Some(Outcome::Save { key: None, theme });
            }
            Did::Edit => self.edit(chosen.filter(|known| known.own)?),
            Did::Delete => {
                let known = chosen.filter(|known| known.own && !known.used)?;
                self.asks = Some(Asks::Delete(known.key.clone()));
            }
            Did::DeleteYes => {
                let Some(Asks::Delete(key)) = self.asks.take() else {
                    return None;
                };
                let may = |known: &Known| known.key == key && known.own && !known.used;
                let at = themes.iter().position(may)?;
                // The keyboard goes on from the next one, or from the last.
                let next = themes
                    .get(at + 1)
                    .or(at.checked_sub(1).map(|at| &themes[at]));
                self.chosen =
                    next.map_or_else(Chosen::default, |next| Chosen::one(next.key.clone()));
                self.page += 1;
                return Some(Outcome::Delete(key));
            }
            Did::Import => return Some(Outcome::Import),
            Did::Export => return Some(Outcome::Export(chosen?.theme.clone())),
            Did::Replace => {
                let Some(Asks::Taken { key, new }) = self.asks.take() else {
                    return None;
                };
                let Some(known) = themes.iter().find(|known| known.key == key) else {
                    // It has gone meanwhile, and the new one is not to be lost.
                    let mut theme = new;
                    theme.rename(&free(themes, theme.name(), None));
                    return Some(Outcome::Save { key: None, theme });
                };
                if !known.gives_way(&new) {
                    return None;
                }
                // The editor has the old one, and would write it over the new one.
                let edits = self.editing.as_ref();
                if edits.is_some_and(|editing| editing.key.as_ref() == Some(&key)) {
                    self.open(None);
                }
                self.choose(key.clone());
                return Some(Outcome::Save {
                    key: Some(key),
                    theme: new,
                });
            }
            Did::KeepBoth => {
                let Some(Asks::Taken { new: mut theme, .. }) = self.asks.take() else {
                    return None;
                };
                theme.rename(&free(themes, theme.name(), None));
                return Some(Outcome::Save { key: None, theme });
            }
            Did::Stop => self.asks = None,
            Did::Save => {
                let editing = self.editing.as_ref()?;
                let mut theme = editing.theme.clone();
                // Without a name the editor stays open.
                if !theme.rename(&editing.name) {
                    return None;
                }
                let key = editing.key.clone();
                theme.rename(&free(themes, theme.name(), key.as_deref()));
                self.open(None);
                return Some(Outcome::Save { key, theme });
            }
            Did::Cancel => self.open(None),
            did => self.change(did)?,
        }
        None
    }

    fn edit(&mut self, known: &Known) {
        self.choose(known.key.clone());
        let editing = Editing::new(Some(known.key.clone()), known.theme.clone());
        self.open(Some(editing));
    }

    /// Opens the editor, or closes it.
    fn open(&mut self, editing: Option<Editing>) {
        self.page += 1;
        self.editing = editing;
    }

    /// What somebody did in the editor.
    fn change(&mut self, did: Did) -> Option<()> {
        let editing = self.editing.as_mut()?;
        match did {
            Did::Name(name) => editing.name = name,
            Did::Accent(accent) => {
                editing.set(Place::Accent, accent);
                editing.picks = None;
            }
            Did::Pick(place, color) => editing.picks = Some((place, color.into())),
            Did::Picked(color) => {
                let (place, picked) = editing.picks.as_mut()?;
                let place = *place;
                // Another letter in the field need not be another colour.
                let is_new = picked.rgb() != color.rgb();
                *picked = color;
                let color = picked.rgb();
                if is_new {
                    editing.set(place, Some(color));
                }
            }
            Did::PickEnd => editing.picks = None,
            Did::Reset(place) => {
                let before = match place {
                    Place::Accent => editing.before.accent,
                    Place::Token(token) => editing.before.get(token),
                };
                editing.set(place, before);
                editing.picks = None;
            }
            _ => {}
        }
        Some(())
    }
}

/// The theme that has this name. Capitals do not count, nor does the one with the key `but`.
fn named<'a>(themes: &'a [Known], name: &str, but: Option<&str>) -> Option<&'a Known> {
    let name = name.to_lowercase();
    themes
        .iter()
        .find(|known| Some(known.key.as_str()) != but && known.theme.name().to_lowercase() == name)
}

/// The name, or with a number behind it, so that no other theme has it.
fn free(themes: &[Known], name: &str, but: Option<&str>) -> String {
    let mut free = name.to_owned();
    let mut number = 2;
    while named(themes, &free, but).is_some() {
        let end = format!(" ({number})");
        let begin: String = name.chars().take(MOST_NAME - end.chars().count()).collect();
        free = format!("{}{end}", begin.trim_end());
        number += 1;
    }
    free
}

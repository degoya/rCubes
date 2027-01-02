//! A command of a ribbon, and what opens at it.

use std::borrow::Cow;
use std::rc::Rc;

use iced_core::Color;
use iced_core::widget::Id;

use super::fit::{Form, Gives};
use super::group::one_letter;
use super::state::Spot;
use super::typing::Typing;
use super::{Entries, Name};
use crate::float;
use crate::focus;
use crate::icon::Glyph;

/// The narrowest and the widest field.
const FIELD: (f32, f32) = (24.0, 1000.0);

/// A surface of the program at a command, such as colours, a month or a list with a search. What stands
/// in it comes from [`Ribbon::panel`](super::Ribbon::panel).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panel {
    pub(super) label: String,
    pub(super) led: bool,
    pub(super) wide: bool,
}

impl Panel {
    /// The label names it for whoever cannot see it.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            led: false,
            wide: false,
        }
    }

    /// At least as wide as the command, which is seen in the list of the commands without room. What stands
    /// in it is laid out with that as its least width.
    #[must_use]
    pub fn as_wide(mut self) -> Self {
        self.wide = true;
        self
    }

    /// The program leads the keyboard: the panel takes neither the focus nor a key, not even Escape.
    /// A click beside it closes it all the same.
    #[must_use]
    pub fn led(mut self) -> Self {
        self.led = true;
        self
    }
}

impl From<&str> for Panel {
    fn from(label: &str) -> Self {
        Self::new(label)
    }
}

impl From<String> for Panel {
    fn from(label: String) -> Self {
        Self::new(label)
    }
}

/// What opens at a command.
pub(super) enum Opens<'a, Message> {
    Menu {
        label: String,
        entries: Entries<'a, Message>,
    },
    Panel(Panel),
}

// Without a bound on the message, which a derived one would have.
impl<Message> Clone for Opens<'_, Message> {
    fn clone(&self) -> Self {
        match self {
            Self::Menu { label, entries } => Self::Menu {
                label: label.clone(),
                entries: Rc::clone(entries),
            },
            Self::Panel(panel) => Self::Panel(panel.clone()),
        }
    }
}

impl<Message> Opens<'_, Message> {
    pub fn label(&self) -> &str {
        match self {
            Self::Menu { label, .. } => label,
            Self::Panel(panel) => &panel.label,
        }
    }
}

type OnLit<'a, Message> = Rc<dyn Fn(&[usize]) -> Message + 'a>;

/// A command of a ribbon. How large it is says the place that a [`Group`](super::Group) gives it.
#[derive(Clone)]
pub struct Command<'a, Message> {
    pub(super) name: Name,
    pub(super) label: String,
    pub(super) icon: Glyph,
    pub(super) on_press: Option<Message>,
    pub(super) opens: Option<Opens<'a, Message>>,
    /// With another number its menu begins anew.
    pub(super) page: usize,
    /// The program has the keyboard of its menu, on this entry.
    pub(super) lit: Option<Vec<usize>>,
    pub(super) on_lit: Option<OnLit<'a, Message>>,
    /// A row of a [`Group::gallery`](super::Group::gallery).
    pub(super) in_list: bool,
    /// Its words in the list of what has no room.
    pub(super) listed: Option<String>,
    /// No arrow says that it opens something.
    pub(super) bare: bool,
    pub(super) enabled: bool,
    pub(super) on: Option<bool>,
    pub(super) form: Form,
    pub(super) value: String,
    /// The field shows nothing but the value.
    pub(super) plain: bool,
    pub(super) split: bool,
    pub(super) hint: Option<String>,
    pub(super) letters: String,
    pub(super) gives: Gives,
    /// What of a field is typed, while it can be typed in.
    pub(super) typing: Option<Typing<'a, Message>>,
    pub(super) stroke: Option<Color>,
    /// The keys that do the same.
    pub(super) keys: String,
    /// Why it is disabled.
    pub(super) reason: String,
    pub(super) id: Option<Id>,
    /// The letters send the message also where a menu could open.
    pub(super) letters_act: bool,
    /// Where it stands. The ribbon says so.
    pub(super) spot: Spot,
}

impl<'a, Message> Command<'a, Message> {
    /// The name tells it from all others of the ribbon and is never shown. Without a message it is
    /// disabled, unless it has a [menu](Self::menu).
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<String>,
        icon: impl Into<Glyph>,
        on_press: Option<Message>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            icon: icon.into(),
            on_press,
            opens: None,
            page: 0,
            lit: None,
            on_lit: None,
            in_list: false,
            listed: None,
            bare: false,
            enabled: true,
            on: None,
            form: Form::Small,
            value: String::new(),
            plain: false,
            split: false,
            hint: None,
            letters: String::new(),
            gives: Gives::default(),
            typing: None,
            stroke: None,
            keys: String::new(),
            reason: String::new(),
            id: None,
            letters_act: false,
            spot: Spot::default(),
        }
    }

    /// Opens a menu, which the label names. `entries` is only asked while it is open. A command that
    /// also has a message is split: one part sends it, the arrow opens the menu. A box, a field, a
    /// launcher and the commands beside the tabs and the groups are too small for two parts: with a menu
    /// they only open it, and their message is not sent.
    #[must_use]
    pub fn menu(
        mut self,
        label: impl Into<String>,
        entries: impl Fn() -> Vec<float::Item<Message>> + 'a,
    ) -> Self {
        self.opens = Some(Opens::Menu {
            label: label.into(),
            entries: Rc::new(entries),
        });
        self
    }

    /// For a [menu](Self::menu) whose entries come in turns, such as first those that are there and then
    /// those that had to be loaded: with another number the menu begins anew, at its first entry.
    #[must_use]
    pub fn page(mut self, number: usize) -> Self {
        self.page = number;
        self
    }

    /// The program has the keyboard of the [menu](Self::menu), too, and says which entry that is on, see
    /// [`float::Menu::lit`]. The menu uses no key then.
    #[must_use]
    pub fn menu_lit(mut self, way: impl IntoIterator<Item = usize>) -> Self {
        self.lit = Some(way.into_iter().collect());
        self
    }

    /// Says when the pointer goes to another entry than the one that is [lit](Self::menu_lit), see
    /// [`float::Menu::on_lit`].
    #[must_use]
    pub fn menu_on_lit(mut self, message: impl Fn(&[usize]) -> Message + 'a) -> Self {
        self.on_lit = Some(Rc::new(message));
        self
    }

    /// Opens a surface of the program instead of a menu. Everything said of a menu goes for it, too.
    /// Its content comes from [`Ribbon::panel`](super::Ribbon::panel) under the name of the command.
    #[must_use]
    pub fn panel(mut self, panel: impl Into<Panel>) -> Self {
        self.opens = Some(Opens::Panel(panel.into()));
        self
    }

    /// For one with a menu whose message comes and goes: it always has two parts, and the one that acts
    /// is disabled without a message. Else the band moves when it gets one.
    #[must_use]
    pub fn split(mut self) -> Self {
        self.split = true;
        self
    }

    /// Whether it can be used, for one with a menu.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Whether it is on, for one that stays pressed.
    #[must_use]
    pub fn on(mut self, on: bool) -> Self {
        self.on = Some(on);
        self
    }

    /// Shows a box that is ticked or not in place of the icon. Not for a large command.
    #[must_use]
    pub fn check(mut self, on: bool) -> Self {
        (self.on, self.form) = (Some(on), Form::Check);
        self
    }

    /// Shows only the icon. The label is in the hint then. Not for a large command.
    #[must_use]
    pub fn alone(mut self) -> Self {
        self.form = Form::Icon;
        self
    }

    /// Shows a field of this width with its value, for a command with a menu to choose from. Not for a
    /// large command.
    #[must_use]
    pub fn field(mut self, width: f32, value: impl Into<String>) -> Self {
        let width = if width.is_nan() { 0.0 } else { width };
        let width = width.clamp(FIELD.0, FIELD.1);
        (self.form, self.value) = (Form::Field(width), value.into());
        self
    }

    /// A [field](Self::field) without the icon, for a value that says itself what it is, such as the name
    /// of a font. An empty value stays empty, where the chosen words have several.
    #[must_use]
    pub fn plain_field(mut self, width: f32, value: impl Into<String>) -> Self {
        self.plain = true;
        self.field(width, value)
    }

    /// Shows no arrow for its [menu](Self::menu) or [panel](Self::panel), such as for one that asks which
    /// calendar to delete. One with two parts keeps it.
    #[must_use]
    pub fn no_arrow(mut self) -> Self {
        self.bare = true;
        self
    }

    /// Other words in the list of the commands without room, where it then has no arrow either. Such as
    /// "Run a step" there for a button "Steps". One with two parts keeps its arrow.
    #[must_use]
    pub fn listed(mut self, label: impl Into<String>) -> Self {
        self.listed = Some(label.into());
        self
    }

    /// What is typed into a [field](Self::field), see [`Typing`].
    #[must_use]
    pub fn typing(mut self, typing: Typing<'a, Message>) -> Self {
        self.typing = Some(typing);
        self
    }

    /// A stroke of this colour below the icon: the one that the command gives now.
    #[must_use]
    pub fn stroke(mut self, color: Color) -> Self {
        self.stroke = Some(color);
        self
    }

    /// Explains it while the pointer rests on it, such as what it does and with which keys.
    #[must_use]
    pub fn hint(mut self, words: impl Into<String>) -> Self {
        self.hint = Some(words.into());
        self
    }

    /// The keys that do the same, in words, for whoever cannot see the ribbon. Where they are to be seen,
    /// the [hint](Self::hint) has them.
    #[must_use]
    pub fn keys(mut self, keys: impl Into<String>) -> Self {
        self.keys = keys.into();
        self
    }

    /// Why it cannot be used now. Only a disabled one shows it, in a line of its own below the hint.
    #[must_use]
    pub fn reason(mut self, words: impl Into<String>) -> Self {
        self.reason = words.into();
        self
    }

    /// Its name for operations and tests, else `rcubes.ribbon.` with its name. The same command at two
    /// places needs two. Of one with two parts it is the part that acts; the arrow stands beside or below it.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The letters that reach it after Alt and the letter of its tab, one or two. No other one of the
    /// same tab may begin with the same ones. Outside of the groups there is no tab before it, and it has
    /// room for one letter only: with more it has none.
    #[must_use]
    pub fn letters(mut self, letters: impl Into<String>) -> Self {
        self.letters = letters.into().to_uppercase();
        self
    }

    /// The letters send its message, for one with two parts. Without this they open its menu, from which
    /// everything can be reached.
    #[must_use]
    pub fn letters_act(mut self) -> Self {
        self.letters_act = true;
        self
    }

    /// When it gives way in a ribbon that is too narrow.
    #[must_use]
    pub fn gives(mut self, gives: Gives) -> Self {
        self.gives = gives;
        self
    }

    /// What tells it from all others of the ribbon, wherever they stand.
    pub(super) fn key(&self) -> u64 {
        focus::key(("command", self.spot, &self.name))
    }

    pub(super) fn is_enabled(&self) -> bool {
        self.enabled && (self.on_press.is_some() || self.opens.is_some() || self.typing.is_some())
    }

    /// What is typed, while it can be typed in.
    pub(super) fn is_typed_in(&self, open: bool) -> Option<&Typing<'a, Message>> {
        let shows = matches!(self.form, Form::Field(_)) && self.enabled;
        self.typing
            .as_ref()
            .filter(|_| shows && (open || self.opens.is_none()))
    }

    /// Open, it is of no use without its field: the ribbon leads the keys that go in there.
    pub(super) fn needs_its_field(&self) -> bool {
        let is_led = matches!(&self.opens, Some(Opens::Panel(panel)) if panel.led);
        !is_led && self.is_typed_in(true).is_some()
    }

    /// An arrow says that it opens something.
    pub(super) fn has_arrow(&self) -> bool {
        self.opens.is_some() && (!self.bare || self.has_two_parts())
    }

    /// The same with its words for the list, if it has any of its own.
    pub(super) fn as_listed(&self) -> Option<Self>
    where
        Message: Clone,
    {
        let label = self.listed.clone()?;
        Some(Self {
            label,
            bare: true,
            ..self.clone()
        })
    }

    /// It has a part that acts and one that opens its menu.
    pub(super) fn has_two_parts(&self) -> bool {
        let both = self.opens.is_some() && (self.on_press.is_some() || self.split);
        both && !matches!(self.form, Form::Field(_) | Form::Check)
    }

    /// The same for a place that has no room for two parts.
    pub(super) fn in_one(mut self) -> Self {
        if self.opens.is_some() {
            (self.on_press, self.split) = (None, false);
        }
        self
    }

    /// The same for a place where the letters lead at once, see [`Command::letters`].
    pub(super) fn with_one_letter(mut self) -> Self {
        self.letters = one_letter(self.letters);
        self
    }

    /// What explains it.
    pub(super) fn words(&self, form: Form) -> Cow<'_, str> {
        let hint = match (&self.hint, form) {
            (Some(hint), _) => hint.as_str(),
            (None, Form::Icon | Form::Field(_)) => &self.label,
            _ => "",
        };
        if self.is_enabled() || self.reason.is_empty() {
            hint.into()
        } else if hint.is_empty() {
            self.reason.as_str().into()
        } else {
            format!("{hint}\n{}", self.reason).into()
        }
    }

    /// The same for whoever cannot see it.
    pub(super) fn description(&self) -> Option<String> {
        let hint = self.hint.as_deref().unwrap_or_default();
        if self.is_enabled() || self.reason.is_empty() {
            return self.hint.clone();
        }
        let words = [hint, &self.reason].into_iter();
        let words: Vec<_> = words.filter(|words| !words.is_empty()).collect();
        Some(words.join("\n"))
    }
}

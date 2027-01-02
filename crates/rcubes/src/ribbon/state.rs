//! What a program keeps of a ribbon, and what changes it.

use std::borrow::Cow;
use std::collections::HashMap;

use super::Name;
use super::command::Command;
use super::tips::Letters;

/// Something in the ribbon itself changed. It goes into [`State::update`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event<T>(pub(super) Change<T>);

impl<T> Event<T> {
    /// The ribbon shows like this from now on, for an entry of the program's own menu.
    pub fn display(display: Display) -> Self {
        Self(Change::Display(display))
    }

    /// The tab that somebody clicked, also when it is the chosen one already.
    pub fn tab(&self) -> Option<&T> {
        match &self.0 {
            Change::Tab(tab) => Some(tab),
            _ => None,
        }
    }

    /// The command whose menu or panel is to open, and the part of the ribbon that it stands in. Such an event
    /// opens it once it is in [`State::update`].
    pub fn opens(&self) -> Option<(&str, Bar)> {
        match &self.0 {
            Change::Menu(Some(at)) => Some((&at.name, at.bar.unwrap_or_default())),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Change<T> {
    Tab(T),
    Display(Display),
    /// A ribbon that is away shows for now, or not any more.
    Peek(bool),
    /// The menu of a command opens, or the one that is open closes.
    Menu(Option<At>),
    /// The list of what has no room.
    More(bool),
    Tips(Letters),
    /// Alt went down where the program leads the keys, or something came after it.
    Alt(bool),
    /// A command was chosen, so everything that is open closes.
    Shut,
    /// What is open cannot show any more, or never could.
    Gone(Gone),
}

/// How much of a ribbon shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Display {
    /// The tabs and the commands.
    #[default]
    All,
    /// Only the tabs. A click on one brings the commands back.
    Tabs,
    /// Nothing but a thin line that brings the ribbon back for now, for a window that fills the screen.
    /// The letters after Alt and a menu that opens bring it back, too, until they close.
    Away,
}

/// The part of a ribbon that a command stands in. The same one can stand in several.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Bar {
    /// The groups, also what is in the list of those without room, and the button at the end.
    #[default]
    Band,
    /// The row of the tabs: what stands before and behind them.
    Row,
    /// A quick access bar above or below.
    Quick,
}

/// Which command is meant, by its name. Without a bar or a number it is the first that can open something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct At {
    pub bar: Option<Bar>,
    /// Which of those with the name in that bar.
    pub twin: Option<usize>,
    pub name: Name,
}

/// Where a command stands, and how many with its name stand before it in the same bar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(super) struct Spot {
    pub bar: Bar,
    pub twin: usize,
}

/// Says each of these commands where it stands.
pub(super) fn place<'c, 'a: 'c, Message: 'c>(
    bar: Bar,
    commands: impl Iterator<Item = &'c mut Command<'a, Message>>,
) {
    let mut before: HashMap<Name, usize> = HashMap::new();
    for command in commands {
        let count = before.entry(command.name.clone()).or_default();
        command.spot = Spot { bar, twin: *count };
        *count += 1;
    }
}

/// What the program takes for open and does not show. Only this closes, and only while it is still it:
/// something else may have opened since.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Gone {
    pub menu: Option<At>,
    pub more: bool,
    pub tips: Option<Letters>,
    /// What is open is in the list, so that shows as well.
    pub listed: Option<At>,
    /// What is open is in the band of a folded ribbon, so that shows all again.
    pub unfold: Option<At>,
}

/// What the program keeps of a ribbon. `T` names its tabs.
///
/// All of it can be asked and set, so a program that keeps a part of it elsewhere, such as which menu is
/// open, makes the state from that for each view and asks it again after [`update`](Self::update).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State<T> {
    pub(super) tab: T,
    pub(super) display: Display,
    pub(super) peek: bool,
    pub(super) menu: Option<At>,
    pub(super) more: bool,
    pub(super) tips: Letters,
    pub(super) alt: bool,
}

impl<T> State<T> {
    /// With this tab chosen, and nothing open.
    pub fn new(tab: T) -> Self {
        Self {
            tab,
            display: Display::All,
            peek: false,
            menu: None,
            more: false,
            tips: Letters::Off,
            alt: false,
        }
    }

    /// The chosen tab, of which the program gives in the groups.
    pub fn tab(&self) -> &T {
        &self.tab
    }

    /// Chooses a tab, as a click on it does: a folded ribbon unfolds.
    pub fn choose(&mut self, tab: T) {
        self.update(Event(Change::Tab(tab)));
    }

    /// Another tab has to show, because the chosen one is hidden or gone. Unlike [`choose`](Self::choose)
    /// it leaves a folded ribbon folded. A menu, a panel or the list closes wherever it is open, also in a
    /// quick access bar. The same tab again changes nothing.
    pub fn replace(&mut self, tab: T)
    where
        T: PartialEq,
    {
        if self.tab != tab {
            self.tab = tab;
            (self.menu, self.more) = (None, false);
        }
    }

    /// How much of it shows. This is what a program saves.
    pub fn display(&self) -> Display {
        self.display
    }

    /// Shows this much of it from now on, and closes what is open.
    pub fn show(&mut self, display: Display) {
        self.update(Event(Change::Display(display)));
    }

    /// Whether only the tabs show.
    pub fn is_folded(&self) -> bool {
        self.display == Display::Tabs
    }

    /// Shows only the tabs, or the commands again.
    pub fn fold(&mut self, folded: bool) {
        self.show(if folded { Display::Tabs } else { Display::All });
    }

    /// Folds it or brings all of it back, for the program's own key, on Windows Ctrl+F1. One that is
    /// [away](Display::Away) comes back for good.
    pub fn turn(&mut self) {
        self.fold(self.display == Display::All);
    }

    /// Whether only the thin line shows now.
    pub fn is_away(&self) -> bool {
        self.display == Display::Away && !self.peek && !self.is_open()
    }

    /// Brings one that is [away](Display::Away) back for now, or puts it away again. For any other it does
    /// nothing.
    pub fn peek(&mut self, peek: bool) {
        self.update(Event(Change::Peek(peek)));
    }

    /// Whether it is back only for now.
    pub fn is_peeking(&self) -> bool {
        self.display == Display::Away && self.peek
    }

    /// Opens what the command with this name has, for a shortcut of the program: a menu or a panel. It
    /// stands at the command. When that has no room, it stands at the button of
    /// the list, see [`menus_in_list`](super::Ribbon::menus_in_list). Where nobody has the name, or
    /// a disabled one, nothing opens. Of several with the name it is the first in the band,
    /// else in the row of the tabs, else in the quick access bar.
    ///
    /// A folded ribbon shows all again for one in the band, and tells the state so with its next frame.
    pub fn open(&mut self, name: impl Into<Cow<'static, str>>) {
        self.open_at(None, name.into());
    }

    /// The same for the command in this part of the ribbon.
    pub fn open_in(&mut self, bar: Bar, name: impl Into<Cow<'static, str>>) {
        self.open_at(Some(bar), name.into());
    }

    fn open_at(&mut self, bar: Option<Bar>, name: Name) {
        let twin = None;
        self.update(Event(Change::Menu(Some(At { bar, twin, name }))));
    }

    /// The command whose menu or panel is open.
    pub fn opened(&self) -> Option<&str> {
        self.menu.as_ref().map(|at| &*at.name)
    }

    /// The part of the ribbon where it is open. `None` also after [`open`](Self::open), which leaves that
    /// to the ribbon.
    pub fn opened_in(&self) -> Option<Bar> {
        self.menu.as_ref().and_then(|at| at.bar)
    }

    /// Opens the list of the commands without room, or closes it with all that is open.
    pub fn open_list(&mut self, open: bool) {
        self.update(Event(Change::More(open)));
    }

    /// Whether that list is open.
    pub fn is_list_open(&self) -> bool {
        self.more
    }

    /// Which letters show after Alt.
    pub fn letters(&self) -> &Letters {
        &self.tips
    }

    /// Shows these letters, and closes what is open. Where nothing begins with those that are typed
    /// already, the ribbon shows none.
    pub fn show_letters(&mut self, letters: Letters) {
        let letters = match letters {
            Letters::Commands(typed) => Letters::Commands(typed.to_uppercase()),
            others => others,
        };
        self.update(Event(Change::Tips(letters)));
    }

    /// Whether Alt is down and nothing came after it, so that the letters show when it is let go. Only for a
    /// ribbon that the program [leads](super::Ribbon::led): one that makes the state anew for each view has
    /// to keep this, too.
    pub fn is_alt_down(&self) -> bool {
        self.alt
    }

    /// Sets that again.
    pub fn hold_alt(&mut self, down: bool) {
        self.alt = down;
    }

    /// Closes the menu, the list and the letters after Alt.
    pub fn close(&mut self) {
        self.update(Event(Change::Shut));
    }

    /// Whether a menu, a panel, the list or the letters are open.
    pub fn is_open(&self) -> bool {
        self.menu.is_some() || self.more || self.tips.on()
    }

    /// Takes what came from the ribbon.
    ///
    /// One key can bring several events, one after the other. A program that makes the state anew for each
    /// view adds them all to the same one, else a later one undoes what an earlier one did.
    pub fn update(&mut self, event: Event<T>) {
        match event.0 {
            Change::Tab(tab) => {
                self.tab = tab;
                if self.is_folded() {
                    self.display = Display::All;
                }
                (self.menu, self.more) = (None, false);
            }
            Change::Display(display) => {
                (self.display, self.peek) = (display, false);
                self.shut();
            }
            Change::Peek(peek) => {
                self.peek = peek && self.display == Display::Away;
                self.shut();
            }
            Change::Menu(menu) => {
                if menu.is_some() {
                    self.tips = Letters::Off;
                }
                self.menu = menu;
            }
            Change::More(more) => {
                self.shut();
                self.more = more;
            }
            Change::Tips(tips) => {
                if tips.on() {
                    self.shut();
                }
                self.tips = tips;
            }
            Change::Alt(alt) => self.alt = alt,
            Change::Shut => self.shut(),
            Change::Gone(gone) => {
                self.menu.take_if(|menu| gone.menu.as_ref() == Some(menu));
                if gone.unfold.is_some() && gone.unfold == self.menu && self.is_folded() {
                    self.display = Display::All;
                }
                self.more &= !gone.more;
                self.more |= gone.listed.is_some() && gone.listed == self.menu;
                if gone.tips.as_ref() == Some(&self.tips) {
                    self.tips = Letters::Off;
                }
            }
        }
    }

    fn shut(&mut self) {
        (self.menu, self.more, self.tips) = (None, false, Letters::Off);
    }
}

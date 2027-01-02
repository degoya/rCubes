//! A ribbon: tabs with groups of large and small commands.
//!
//! When the window gets narrower, the commands give way step by step: the best known lose their
//! words, large ones get small, and at last whole groups move into a list behind a button. The
//! ribbon can be folded to its tabs, and after Alt letters lead to each tab and command.
//!
//! The program makes the tabs, the groups and the commands anew with each view and keeps a [`State`]:
//! which tab is chosen, what is open, and whether the ribbon is folded. Whatever happens in the
//! ribbon itself comes as an [`Event`] for [`State::update`]; a command sends the message that the
//! program gave it.
//!
//! The tabs are one stop of the keyboard, and so are all commands together: the arrows go from one to
//! the next.

pub mod arrange;
pub mod arranger;
mod band;
mod classic;
mod command;
mod content;
mod face;
mod fit;
mod gallery;
mod group;
mod hidden;
mod letters;
mod loose;
mod measured;
mod one_row;
mod press;
mod quick;
mod relay;
mod state;
#[cfg(test)]
mod tests;
mod tips;
mod top;
mod typing;
mod words;

use std::borrow::Cow;
use std::rc::Rc;

use iced_core::{Font, text::Renderer};

use crate::Element;
use crate::float;
use crate::look;

pub use command::{Command, Panel};
pub use fit::Gives;
pub use group::{Group, Tab};
pub use loose::Loose;
pub use measured::Measured;
pub use press::Pressed;
pub use quick::Quick;
pub use state::{Bar, Display, Event, State};
pub use tips::Letters;
pub use typing::Typing;
pub use words::Words;

use command::Opens;
use state::Spot;

/// What tells a command from all others.
type Name = Cow<'static, str>;
/// Makes the entries of a menu, only while it is open.
type Entries<'a, Message> = Rc<dyn Fn() -> Vec<float::Item<Message>> + 'a>;
/// Makes what stands in a panel, only while it is open.
type Content<'a, Message, R> = Rc<dyn Fn() -> Element<'a, Message, R> + 'a>;

/// Tabs with groups of commands, see the [module](self).
///
/// It is as wide as its room and as high as it needs. It takes Alt and F10 for its letters while it is
/// in the view, so a window has only one.
pub struct Ribbon<'a, T, Message, R = iced_widget::Renderer> {
    words: Words,
    state: State<T>,
    tabs: Vec<Tab<T>>,
    groups: Vec<Group<'a, Message>>,
    first: Option<Command<'a, Message>>,
    beside: Vec<Command<'a, Message>>,
    end: Option<Command<'a, Message>>,
    quick: Vec<Quick<'a, Message>>,
    panels: Vec<(Name, Content<'a, Message, R>)>,
    one_row: bool,
    covered: bool,
    /// It may show hints.
    hints: bool,
    led_list: bool,
    /// What has no room opens in the list, not at its button.
    menus_in_list: bool,
    /// The program leads the keys of the letters.
    led: bool,
    /// Only a picture.
    still: bool,
    /// One command and nothing else.
    loose: bool,
    on_event: Box<dyn Fn(Event<T>) -> Message + 'a>,
    look: Option<look::Ribbon>,
}

impl<'a, T: Clone, Message, R> Ribbon<'a, T, Message, R> {
    /// `groups` are those of the chosen tab, [`State::tab`]. `on_event` brings what
    /// [`State::update`] wants to hear.
    ///
    /// Without a tab and anything beside them there is no row of tabs, and without a tab and a group no
    /// band. So a [`Quick`] bar can stand alone.
    pub fn new(
        words: Words,
        state: &State<T>,
        tabs: Vec<Tab<T>>,
        mut groups: Vec<Group<'a, Message>>,
        on_event: impl Fn(Event<T>) -> Message + 'a,
    ) -> Self {
        let commands = groups.iter_mut().flat_map(|group| &mut group.commands);
        state::place(Bar::Band, commands);
        Self {
            words,
            state: state.clone(),
            tabs,
            groups,
            first: None,
            beside: Vec::new(),
            end: None,
            quick: Vec::new(),
            panels: Vec::new(),
            one_row: false,
            covered: false,
            hints: true,
            led_list: false,
            menus_in_list: false,
            led: false,
            still: false,
            loose: false,
            on_event: Box::new(on_event),
            look: None,
        }
    }

    /// A command before the tabs that looks like one of them, such as "File" with its menu. After Alt it
    /// has one letter, as a tab.
    #[must_use]
    pub fn first(mut self, command: Command<'a, Message>) -> Self {
        self.first = Some(command.in_one().with_one_letter());
        self.place();
        self
    }

    /// Commands at the end of the row of the tabs, such as "Open in a window" and "Close". Where the row
    /// has too little room they lose their words. They show their icon alone at once with
    /// [`Command::alone`]. Their letters show with those of the tabs, so each has only one.
    #[must_use]
    pub fn beside(mut self, commands: impl IntoIterator<Item = Command<'a, Message>>) -> Self {
        let commands = commands.into_iter().map(Command::in_one);
        self.beside = commands.map(Command::with_one_letter).collect();
        self.place();
        self
    }

    /// The button at the end of the band, in place of the one that folds the ribbon. It shows only
    /// the icon. No letters lead to it.
    #[must_use]
    pub fn end(mut self, command: Command<'a, Message>) -> Self {
        self.end = Some(command.in_one().letters(""));
        self.place();
        self
    }

    /// Adds a bar with commands that are always in sight. A command can stand in it and in the band, each
    /// with a menu of its own.
    #[must_use]
    pub fn quick(mut self, quick: Quick<'a, Message>) -> Self {
        self.quick.push(quick);
        self.place();
        self
    }

    /// What stands in the [panel](Command::panel) of the commands with this name, wherever they stand.
    /// `content` is asked only while it is open, and its messages close nothing: the program does that with
    /// [`State::close`].
    #[must_use]
    pub fn panel(
        mut self,
        name: impl Into<Cow<'static, str>>,
        content: impl Fn() -> Element<'a, Message, R> + 'a,
    ) -> Self {
        self.panels.push((name.into(), Rc::new(content)));
        self
    }

    /// Shows the commands of the tab in one row of small ones, without the names of the groups. When it
    /// changes, the program [closes](State::close) what is open.
    #[must_use]
    pub fn one_row(mut self, one_row: bool) -> Self {
        self.one_row = one_row;
        self
    }

    /// Whether something of the program lies above it, such as a dialog. Then Alt and F10 show no letters,
    /// those that show go, and no hint shows. What `rcubes` opens itself the ribbon knows, but only within
    /// a [`focus::Window`](crate::focus::Window).
    #[must_use]
    pub fn covered(mut self, covered: bool) -> Self {
        self.covered = covered;
        self
    }

    /// Where the menu or the panel of a command without room opens when the program or its letters ask for
    /// it: at the button of the list, or at its place in the list, which opens with it. A field to type in
    /// is always in the list, unless the program leads the keys of its [panel](Panel::led).
    #[must_use]
    pub fn menus_in_list(mut self, in_list: bool) -> Self {
        self.menus_in_list = in_list;
        self
    }

    /// Whether hints show. Without them nothing else changes, such as while a menu of the program is open
    /// somewhere else and Alt still leads to the ribbon.
    #[must_use]
    pub fn hints(mut self, hints: bool) -> Self {
        self.hints = hints;
        self
    }

    /// The program leads the keys of the letters: the ribbon hears neither Alt nor F10 nor a letter, and
    /// the program gives each key to [`press`](Self::press) when it is the turn of the ribbon.
    ///
    /// What ends the letters without a key the ribbon still says itself: a press of the pointer hides
    /// them, and that, the wheel or another window forgets an Alt that is
    /// [down](State::is_alt_down).
    #[must_use]
    pub fn led(mut self) -> Self {
        self.led = true;
        self
    }

    /// The program leads the keyboard also while the list of the commands without room is open: the focus stays
    /// where it is, and the list uses no key, not even Escape, which [`press`](Self::press) hears. Pointer and
    /// finger work as ever, and a click beside the list closes it.
    #[must_use]
    pub fn led_list(mut self) -> Self {
        self.led_list = true;
        self
    }

    /// Only a picture of it: it takes neither the pointer nor a key, and whoever cannot see it does not
    /// hear of it. So it can stand beside the real one, such as in the settings.
    #[must_use]
    pub fn still(mut self) -> Self {
        self.still = true;
        self
    }

    /// Draws it as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Ribbon) -> Self {
        self.look = Some(look);
        self
    }

    /// Counts the commands again that stand outside of the groups.
    fn place(&mut self) {
        let row = self.quick.iter_mut().filter(|quick| quick.at.is_none());
        let row = row.flat_map(|quick| &mut quick.commands);
        state::place(
            Bar::Row,
            self.first.iter_mut().chain(&mut self.beside).chain(row),
        );
        let quick = self.quick.iter_mut().filter(|quick| quick.at.is_some());
        state::place(Bar::Quick, quick.flat_map(|quick| &mut quick.commands));
        if let Some(end) = &mut self.end {
            let groups = self.groups.iter().flat_map(|group| &group.commands);
            let twin = groups.filter(|one| one.name == end.name).count();
            end.spot = Spot {
                bar: Bar::Band,
                twin,
            };
        }
    }

    /// The command whose menu or panel is open, if it is there and has one.
    fn opened(&self) -> Option<&Command<'a, Message>> {
        let at = self.state.menu.as_ref()?;
        self.commands().find(|command| {
            let spot = command.spot;
            let is_meant = at.name == command.name
                && at.bar.is_none_or(|bar| bar == spot.bar)
                && at.twin.is_none_or(|twin| twin == spot.twin);
            let opens = match &command.opens {
                Some(Opens::Menu { .. }) => true,
                Some(Opens::Panel(_)) => content::find(&self.panels, command).is_some(),
                None => false,
            };
            is_meant && opens && command.is_enabled()
        })
    }

    /// All commands, first those of the band.
    fn commands(&self) -> impl Iterator<Item = &Command<'a, Message>> {
        let groups = self.groups.iter().flat_map(|group| &group.commands);
        let row = self.first.iter().chain(&self.end).chain(&self.beside);
        let quick = self.quick.iter().flat_map(|quick| &quick.commands);
        groups.chain(row).chain(quick)
    }
}

impl<'a, T, Message, R> From<Ribbon<'a, T, Message, R>> for Element<'a, Message, R>
where
    T: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(ribbon: Ribbon<'a, T, Message, R>) -> Self {
        Self::new(band::Band::new(ribbon))
    }
}

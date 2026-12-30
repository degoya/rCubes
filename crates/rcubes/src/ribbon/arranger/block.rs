//! The page as a program puts it together.

use std::borrow::Cow;
use std::rc::Rc;

use iced_core::layout::Limits;
use iced_core::text::{Alignment, Renderer, Shaping};
use iced_core::widget::Id;
use iced_core::{Color, Font, Length, Padding, Pixels, Point, Size, Theme, border};
use iced_widget::{Column, Container, Row as Line, Scrollable, Space, container};

use super::act::{Act, Usable, Which};
use super::keeps::Keeps;
use super::state::{
    COMMANDS, KEEP, NAME, Naming, Open, PLACE, QUICK, RESET, ROWS, Row, about, beside, can,
    commands, mover, pick, rows,
};
use super::{Event, Offer, State, Words};
use crate::Element;
use crate::access::Role;
use crate::float::Combo;
use crate::focus::{Label, key};
use crate::input::{self, Kind, field};
use crate::layout::{Lay, Placed};
use crate::list::{Keys, List};
use crate::look;
use crate::notice::said;
use crate::ribbon::arrange::{Arrangement, Part};
use crate::text::{self, muted, shortened};
use crate::theme::{Colors, Density, RADIUS, space};

/// How wide a field gets, as on a page of settings.
const CONTROL: f32 = 360.0;
/// The groups stand so far behind their tabs.
const INNER: f32 = space::HUGE;
/// So many rows of a list are in sight. The half one shows that there are more.
const ROWS_IN_SIGHT: f32 = 10.5;
/// The picture goes when less than this is left below it.
const LEAST: f32 = 200.0;
/// The room of the ring round what stands at the edge.
const RING: f32 = space::TINY;
/// Words of more letters at the edge of a row share the row with its name.
const BESIDE: usize = 24;

type OnEvent<'a, Message> = Rc<dyn Fn(Event) -> Message + 'a>;

/// The tabs and the groups of a ribbon and its quick access bar, to show and hide, move, name, make, fill and
/// remove. See the [module](super).
///
/// It is as high as its parts, so the program puts it into a `scrollable`, as a page of
/// [`Settings`](crate::layout::Settings); the content of a [`dialog`](crate::layout::dialog) scrolls by
/// itself. On a page of its own it better [`fills`](Self::fills) that and scrolls itself.
///
/// The rows of its lists can also be dragged, and moved with Alt and the arrows. A group stays in its tab.
pub struct Arranger<'a, Message, R = iced_widget::Renderer> {
    words: Words,
    state: &'a State,
    arrangement: &'a Arrangement,
    name: Box<dyn Fn(Part<'_>) -> String + 'a>,
    offers: Cow<'a, [Offer]>,
    usable: Usable,
    on_event: OnEvent<'a, Message>,
    twice: Vec<(String, String)>,
    picture: Option<Element<'a, Message, R>>,
    quick: bool,
    renames: bool,
    fills: bool,
    density: Density,
    look: look::Arranger,
}

impl<'a, Message, R> Arranger<'a, Message, R> {
    /// `name` gives the names that the program has for its own tabs and groups. `offers` are its commands
    /// in the order of the list that people choose from. Only those are offered that the arrangement knows,
    /// see [`Arrangement::offering`].
    pub fn new(
        words: Words,
        state: &'a State,
        arrangement: &'a Arrangement,
        name: impl Fn(Part<'_>) -> String + 'a,
        offers: impl Into<Cow<'a, [Offer]>>,
        on_event: impl Fn(Event) -> Message + 'a,
    ) -> Self {
        let offers = offers.into();
        let usable = offers.iter().filter(|offer| offer.reason.is_none());
        let usable = usable.map(|offer| offer.name.clone()).collect();
        Self {
            words,
            state,
            arrangement,
            name: Box::new(name),
            offers,
            usable,
            on_event: Rc::new(on_event),
            twice: Vec::new(),
            picture: None,
            quick: true,
            renames: true,
            fills: false,
            density: Density::default(),
            look: look::Arranger::default(),
        }
    }

    /// The ribbon as it is with this arrangement, above the rest: a [`Ribbon`](crate::ribbon::Ribbon) that is
    /// [`still`](crate::ribbon::Ribbon::still), open at the tab of [`State::tab`].
    #[must_use]
    pub fn picture(mut self, ribbon: impl Into<Element<'a, Message, R>>) -> Self {
        self.picture = Some(ribbon.into());
        self
    }

    /// The commands of the chosen tab that do not show, from [`Arrangement::twice`]. The page says why beside
    /// them.
    #[must_use]
    pub fn twice(mut self, left_out: Vec<(String, String)>) -> Self {
        self.twice = left_out;
        self
    }

    /// Leaves out the part about the quick access bar, for a ribbon without one.
    #[must_use]
    pub fn no_quick(mut self) -> Self {
        self.quick = false;
        self
    }

    /// Only what somebody made can be renamed, not what the program has.
    #[must_use]
    pub fn renames_own(mut self) -> Self {
        self.renames = false;
        self
    }

    /// It takes all the room there is and scrolls what is below the picture, which stays in sight. Where
    /// the room is so low that too little is left, the picture goes.
    #[must_use]
    pub fn fills(mut self) -> Self {
        self.fills = true;
        self
    }

    /// How high its controls and its rows are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Draws its parts as the program does.
    #[must_use]
    pub fn look(mut self, look: look::Arranger) -> Self {
        self.look = look;
        self
    }
}

/// `{}` in the words of the program is this name.
fn with(words: &str, name: &str) -> String {
    words.replacen("{}", name, 1)
}

fn frame(theme: &Theme) -> container::Style {
    let colors = Colors::of(theme);
    let edge = border::rounded(RADIUS).width(1);
    container::Style::default().border(edge.color(Color::from(colors.field_border())))
}

/// The picture above what scrolls below it. Gives the picture no room where too little is left.
fn place(lay: Lay<'_>, room: Size) -> (Size, Vec<Point>) {
    let up_to = |width: f32, height: f32| {
        let most = Size::new(width.max(0.0), height.max(0.0));
        Limits::with_compression(Size::ZERO, most, Size::new(false, true))
    };
    let mut picture = lay(0, up_to(room.width, room.height)).height;
    if picture > 0.0 && room.height - picture - space::MEDIUM < LEAST {
        lay(0, Limits::new(Size::ZERO, Size::ZERO));
        picture = 0.0;
    }
    let above = if picture > 0.0 {
        picture + space::MEDIUM
    } else {
        0.0
    };
    let below = up_to(room.width + 2.0 * RING, room.height - above + 2.0 * RING);
    let below = lay(1, below).height - 2.0 * RING;
    let places = vec![Point::ORIGIN, Point::new(-RING, above - RING)];
    (Size::new(room.width, above + below), places)
}

/// A part of the page. Without its content it is still there, so that those behind it keep their state.
fn slot<'a, Message: 'a, R: iced_core::Renderer + 'a>(
    content: Option<Element<'a, Message, R>>,
) -> Element<'a, Message, R> {
    match content {
        Some(content) => Container::new(content)
            .padding(Padding::ZERO.top(space::MEDIUM))
            .width(Length::Fill)
            .into(),
        None => Space::new().into(),
    }
}

impl<'a, Message, R> Arranger<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn say(&self, act: Act) -> Message {
        (self.on_event)(Event(act))
    }

    /// A button, which can be used when it does something.
    fn button(
        &self,
        words: &str,
        kind: Kind,
        id: impl Into<Id>,
        act: Option<Act>,
    ) -> Element<'a, Message, R> {
        self.button_of(words, None, kind, id, act)
    }

    /// The same for one that the page has several times, with the name of the list that it is about.
    fn button_of(
        &self,
        words: &str,
        list: Option<&str>,
        kind: Kind,
        id: impl Into<Id>,
        act: Option<Act>,
    ) -> Element<'a, Message, R> {
        let look = match kind {
            Kind::Main => &self.look.main,
            Kind::Danger => &self.look.danger,
            _ => &self.look.button,
        };
        let id = id.into();
        let one = input::button(words, act.map(|act| self.say(act)))
            .kind(kind)
            .density(self.density);
        let one = match look {
            Some(look) => one.look(look.clone()),
            None => one,
        };
        let stop = one.stop();
        let stop = if id == KEEP { stop.safe() } else { stop };
        let stop = match list {
            Some(list) => stop.description(list),
            None => stop,
        };
        stop.id(id).into()
    }

    fn line(buttons: Vec<Element<'a, Message, R>>) -> Element<'a, Message, R> {
        let row = Line::with_children(buttons).spacing(space::SMALL);
        row.wrap().vertical_spacing(space::SMALL).into()
    }

    fn heading(&self, words: String) -> Element<'a, Message, R> {
        let label = Label::new(words.clone().into()).wrap(Alignment::Default);
        let label = match self.look.heading {
            Some((size, font)) => label.size(size).font(font),
            None => label.step(text::Size::Heading),
        };
        said(label, Role::Heading, words, None, None)
    }

    /// Usual words, in as many lines as they need.
    fn label(&self, words: &str) -> Label {
        let label = Label::new(words.to_owned().into()).wrap(Alignment::Default);
        match self.look.text {
            Some((size, _)) => label.size(size),
            None => label,
        }
    }

    /// Words that explain.
    fn note(&self, words: impl Into<String>) -> Element<'a, Message, R> {
        let label = Label::new(words.into().into()).wrap(Alignment::Default);
        let label = match self.look.text {
            Some((_, size)) => label.size(size),
            None => label.step(text::Size::Note),
        };
        let style = |theme: &Theme| container::Style {
            text_color: muted(theme).color,
            ..container::Style::default()
        };
        Container::new(label).style(style).into()
    }

    /// Words that ask, told as one with what goes.
    fn asks(&self, words: &str, goes: Vec<String>) -> Element<'a, Message, R> {
        let mut told = vec![words.to_owned()];
        told.extend(goes.clone());
        let words = self.label(words);
        let all = Column::new().push(words).spacing(space::TINY);
        let all = all.extend(goes.into_iter().map(|line| self.note(line)));
        said(all, Role::Status, told.join("\n"), None, None)
    }

    fn name_of(&self, row: &Row) -> String {
        let own = about(self.arrangement, row).and_then(|about| about.name);
        own.map_or_else(|| (self.name)(row.part()), str::to_owned)
    }

    /// A list in its frame.
    fn list<Key: Ord + Clone + 'static>(
        &self,
        list: List<'a, Key, Message, R>,
        id: Id,
        count: usize,
    ) -> Element<'a, Message, R> {
        let list = list.id(id).single().sortable().height(Length::Shrink);
        // The last row has the gap to the next one below it, too.
        let gap = self.look.list.as_ref().map_or(0.0, look::List::below);
        let (list, row) = match &self.look.list {
            Some(look) => (list.look(look.clone()), look.row),
            None => (list.density(self.density), self.density.row()),
        };
        // One more is no reason to scroll.
        let usual = if count <= 11 { 11.0 } else { ROWS_IN_SIGHT };
        let highest = self.look.highest.unwrap_or(usual * row);
        let paint = self.look.frame.clone();
        Container::new(Container::new(list).max_height(highest))
            .padding(Padding::new(RING).bottom((RING - gap).max(0.0)))
            .style(move |theme| match &paint {
                Some(paint) => paint.style(theme, ()),
                None => frame(theme),
            })
            .into()
    }

    /// The names of commands, each with why it does not show.
    fn commands(
        &self,
        which: Which,
        label: String,
        names: &'a [String],
    ) -> Element<'a, Message, R> {
        let group = match self.state.rows.cursor() {
            Some(Row::Group(_, group)) if which == Which::Commands => Some(group.as_str()),
            _ => None,
        };
        let all = names.iter().map(|name| self.about(group, name));
        let all: Rc<[_]> = all.collect();
        let seen = Rc::clone(&all);
        let chosen = match which {
            Which::Quick => &self.state.quick,
            _ => &self.state.commands,
        };
        let (size, on_event) = (self.look.text, Rc::clone(&self.on_event));
        let list = List::new(
            label,
            Keys::from(names),
            chosen,
            move |row| joined(&[&all[row].0, &all[row].1]),
            move |row| line(size, 0.0, &seen[row].0, &seen[row].1),
        )
        .on_event(move |event| on_event(Event(Act::Command(which, event))));
        let id = match which {
            Which::Quick => QUICK,
            _ => COMMANDS,
        };
        self.list(list, id, names.len())
    }

    /// The first list: each tab, and its groups below it.
    fn rows(&self) -> Element<'a, Message, R> {
        struct Shown {
            name: String,
            detail: String,
            told: String,
            inner: f32,
        }
        let rows = rows(self.arrangement);
        let shown = rows.iter().map(|row| {
            let words = &self.words;
            let about = about(self.arrangement, row);
            let detail = match about.map(|about| (about.shown, about.own)) {
                Some((true, false)) => &words.shown,
                Some((true, true)) => &words.own_shown,
                Some((false, true)) => &words.own_hidden,
                _ => &words.hidden,
            };
            let name = self.name_of(row);
            let (inner, tab) = match row {
                Row::Tab(_) => (0.0, String::new()),
                Row::Group(tab, _) => (
                    self.look.indent.unwrap_or(INNER),
                    self.name_of(&Row::Tab(tab.clone())),
                ),
            };
            Shown {
                told: joined(&[&name, &tab, detail]),
                detail: detail.clone(),
                name,
                inner,
            }
        });
        let shown: Rc<[Shown]> = shown.collect();
        let (told, held) = (Rc::clone(&shown), Rc::clone(&shown));
        let on_event = Rc::clone(&self.on_event);
        let (size, count) = (self.look.text, rows.len());
        let keys: Rc<[Row]> = rows.into();
        let all = Rc::clone(&keys);
        let on_step = Rc::clone(&self.on_event);
        let mut list = List::new(
            self.words.ribbon.clone(),
            Keys::new(count, move |row| keys[row].clone()),
            &self.state.rows,
            move |row| told[row].told.clone(),
            move |row| line(size, shown[row].inner, &shown[row].name, &shown[row].detail),
        )
        .drag_words(move |keys, _| {
            // Its number would count tabs and groups as one.
            let at = all.iter().position(|row| keys.first() == Some(row));
            at.map_or_else(String::new, |at| held[at].name.clone())
        })
        .on_event(move |event| on_event(Event(Act::Row(event))));
        list.on_step = Some(Box::new(move |up, to_edge| {
            on_step(Event(Act::Shift { up, to_edge }))
        }));
        self.list(list, ROWS, count)
    }

    /// The buttons of the chosen row.
    fn of_row(&self) -> Element<'a, Message, R> {
        let words = &self.words;
        let row = self.state.rows.cursor();
        let about = row.and_then(|row| about(self.arrangement, row).map(|about| (row, about)));
        let shown = about.is_none_or(|(_, about)| about.shown);
        let toggles =
            row.is_some_and(|row| can(self.arrangement, |all| all.show(row.part(), !shown)));
        let moves = |up| {
            row.and_then(|row| beside(self.arrangement, row, up))
                .map(|_| Act::Step(Which::Rows, up))
        };
        let toggle = if shown { &words.hide } else { &words.show };
        let show = toggles.then_some(Act::Show(!shown));
        let (usual, of) = (Kind::Secondary, Some(words.ribbon.as_str()));
        let mut buttons = vec![
            self.button(toggle, usual, "rcubes.arranger.show", show),
            self.button_of(&words.up, of, usual, mover(Which::Rows, true), moves(true)),
            self.button_of(
                &words.down,
                of,
                usual,
                mover(Which::Rows, false),
                moves(false),
            ),
        ];
        if let Some((row, about)) = about {
            if about.own || self.renames {
                let name = if about.own {
                    String::new()
                } else {
                    (self.name)(row.part())
                };
                let act = Some(Act::Rename(name));
                buttons.push(self.button(&words.rename, usual, "rcubes.arranger.rename", act));
            }
            if about.own {
                let act = Some(Act::AskRemove);
                buttons.push(self.button_of(
                    &words.remove,
                    of,
                    usual,
                    "rcubes.arranger.remove",
                    act,
                ));
            }
        }
        Self::line(buttons)
    }

    /// The buttons that make something beside the chosen row.
    fn makes(&self) -> Option<Element<'a, Message, R>> {
        let (words, usual) = (&self.words, Kind::Secondary);
        let tab = self.arrangement.takes_tab().then_some(Act::NewTab);
        let group = self.state.tab();
        let group = group.is_some_and(|tab| self.arrangement.takes_group(tab));
        let group = group.then_some(Act::NewGroup);
        self.arrangement.allows_own().then(|| {
            Self::line(vec![
                self.button(&words.new_tab, usual, "rcubes.arranger.new_tab", tab),
                self.button(&words.new_group, usual, "rcubes.arranger.new_group", group),
            ])
        })
    }

    /// The answers: nothing changes, or what is asked.
    fn answers(&self, words: &str) -> Element<'a, Message, R> {
        Self::line(vec![
            self.button(&self.words.cancel, Kind::Secondary, KEEP, Some(Act::Cancel)),
            self.button(words, Kind::Danger, "rcubes.arranger.yes", Some(Act::Yes)),
        ])
    }

    /// The field of a name.
    fn naming(&self, what: &Naming, typed: &'a str) -> Element<'a, Message, R> {
        let words = &self.words;
        let mut usual = "";
        let label = match what {
            Naming::Tab(_) => words.name_tab.clone(),
            Naming::Group(tab, _) => with(&words.name_group, &self.name_of(&Row::Tab(tab.clone()))),
            Naming::Row(..) => words.name_new.clone(),
        };
        let state = self.state;
        if let Some(Open::Name(Naming::Row(_, name), _)) = &state.open {
            usual = name;
        }
        let on_event = Rc::clone(&self.on_event);
        let name = field(label, typed)
            .placeholder(usual)
            .on_input(move |typed| on_event(Event(Act::Typed(typed))))
            .on_submit(self.say(Act::Save(self.usable.clone())))
            .on_cancel(self.say(Act::Cancel))
            .density(self.density)
            .id(NAME);
        let name = match &self.look.field {
            Some(look) => name.look(look.clone()),
            None => name,
        };
        let save = self
            .state
            .can_save()
            .then(|| Act::Save(self.usable.clone()));
        let cancel = Some(Act::Cancel);
        let buttons = Self::line(vec![
            self.button(&words.save, Kind::Main, "rcubes.arranger.save", save),
            self.button(&words.cancel, Kind::Secondary, KEEP, cancel),
        ]);
        Column::new()
            .push(Container::new(name).max_width(CONTROL))
            .push(buttons)
            .spacing(space::MEDIUM)
            .into()
    }

    /// The commands of a group or of the bar, and the choice of one to add.
    fn fills_with(
        &self,
        which: Which,
        label: String,
        names: &'a [String],
        none: &str,
    ) -> Element<'a, Message, R> {
        let words = &self.words;
        let (chosen, picked) = match which {
            Which::Quick => (&self.state.quick, &self.state.add_quick),
            _ => (&self.state.commands, &self.state.add),
        };
        let at = names.iter().position(|name| chosen.cursor() == Some(name));
        let of_quick = which == Which::Quick;
        let list = if names.is_empty() {
            (!none.is_empty()).then(|| self.note(none))
        } else {
            Some(self.commands(which, label.clone(), names))
        };
        let buttons = (!names.is_empty()).then(|| {
            let up = at.is_some_and(|at| at > 0);
            let down = at.is_some_and(|at| at + 1 < names.len());
            let one = |words: &str, id: Id, goes: bool, act| {
                let act = goes.then_some(act);
                self.button_of(words, Some(&label), Kind::Secondary, id, act)
            };
            let take = Id::new(if of_quick {
                "rcubes.arranger.take_quick"
            } else {
                "rcubes.arranger.take"
            });
            Self::line(vec![
                one(&words.up, mover(which, true), up, Act::Step(which, true)),
                one(
                    &words.down,
                    mover(which, false),
                    down,
                    Act::Step(which, false),
                ),
                one(
                    &words.remove,
                    take,
                    at.is_some(),
                    Act::Take(which, self.usable.clone()),
                ),
            ])
        });
        let group = match self.state.rows.cursor() {
            _ if of_quick => None,
            Some(Row::Group(tab, group)) => Some((tab.as_str(), group.as_str())),
            _ => None,
        };
        let known = self.arrangement.offers(group);
        let offers = self
            .offers
            .iter()
            .filter(|offer| offer.reason.is_none() && known.contains(&offer.name.as_str()));
        let offers: Vec<Offer> = offers.cloned().collect();
        let adds = (!offers.is_empty()).then(|| {
            let picked = offers
                .iter()
                .find(|offer| Some(&offer.name) == picked.as_ref());
            let picked = picked.cloned();
            let add = picked
                .is_some()
                .then(|| Act::Add(which, self.usable.clone()));
            let on_event = Rc::clone(&self.on_event);
            let combo = Combo::new(words.command.clone(), offers, picked, move |offer| {
                on_event(Event(Act::Pick(which, offer.name)))
            })
            .placeholder(words.find.clone())
            .empty(words.nothing.clone())
            .description(label.clone())
            .id(pick(which));
            let combo = match &self.look.combo {
                Some(look) => combo.look(look.clone()),
                None => combo.density(self.density),
            };
            let combo = Column::new()
                .push(self.label(&words.command))
                .push(Container::new(combo).max_width(CONTROL))
                .spacing(space::TINY);
            let id = if of_quick {
                "rcubes.arranger.add_quick"
            } else {
                "rcubes.arranger.add"
            };
            Column::new()
                .push(combo)
                .push(self.button_of(&words.add, Some(&label), Kind::Secondary, id, add))
                .spacing(space::MEDIUM)
                .into()
        });
        Column::with_children([list, buttons, adds].map(slot)).into()
    }

    /// What stands below the buttons: a name, a question, or the commands of the chosen group.
    fn below(&self) -> Option<Element<'a, Message, R>> {
        let (words, state) = (&self.words, self.state);
        match &state.open {
            Some(Open::Name(what, typed)) => Some(self.naming(what, typed)),
            Some(Open::Remove(row)) => {
                let ask = match row {
                    Row::Tab(_) => &words.ask_tab,
                    Row::Group(..) => &words.ask_group,
                };
                let ask = self.asks(&with(ask, &self.name_of(row)), Vec::new());
                let answers = self.answers(&words.remove);
                let all = Column::new().push(ask).push(answers);
                Some(all.spacing(space::MEDIUM).into())
            }
            _ => {
                let row = state.rows.cursor();
                let names = commands(self.arrangement, row)?;
                let title = with(&words.commands, &self.name_of(row?));
                let heading = self.heading(title.clone());
                let commands = self.fills_with(Which::Commands, title, names, &words.commands_none);
                Some(Column::new().push(heading).push(commands).into())
            }
        }
    }

    /// The way back, which comes first: whatever is hidden, it is in sight.
    fn way_back(&self) -> Element<'a, Message, R> {
        let words = &self.words;
        let changed = self.arrangement.changed();
        if self.state.open != Some(Open::Reset) {
            let act = changed.is_any().then_some(Act::AskReset);
            return self.button(&words.reset, Kind::Secondary, RESET, act);
        }
        let own = (!changed.own.is_empty()).then(|| with(&words.goes_own, &changed.own.join(", ")));
        let arranged = changed.arranged.then(|| words.goes_arranged.clone());
        let quick = changed.quick.then(|| words.goes_quick.clone());
        let goes = own.into_iter().chain(arranged).chain(quick).collect();
        Column::new()
            .push(self.asks(&words.ask_reset, goes))
            .push(self.answers(&words.reset_now))
            .spacing(space::MEDIUM)
            .into()
    }

    /// The quick access bar.
    fn quick(&self) -> Element<'a, Message, R> {
        let words = &self.words;
        let quick = self.arrangement.quick();
        let shown = self.say(Act::QuickShown(!quick.shown));
        let shown = input::checkbox(words.quick_shown.clone(), quick.shown, Some(shown));
        let shown = match &self.look.tick {
            Some(look) => shown.look(look.clone()),
            None => shown.density(self.density),
        };
        let on_event = Rc::clone(&self.on_event);
        let places = [(false, words.above.clone()), (true, words.below.clone())];
        let place = input::radio(words.place.clone(), places, Some(quick.below))
            .on_choose(move |below| on_event(Event(Act::QuickBelow(below))))
            .density(self.density)
            .id(PLACE)
            .text(self.look.text.map(|(names, _)| names));
        let commands = self.fills_with(Which::Quick, words.quick.clone(), &quick.commands, "");
        let quick = Column::new()
            .push(self.heading(words.quick.clone()))
            .push(shown)
            .push(place)
            .spacing(space::MEDIUM);
        Column::new().push(quick).push(commands).into()
    }

    fn view(mut self) -> Element<'a, Message, R> {
        let picture = self.picture.take().map(|ribbon| {
            let paint = self.look.picture.clone();
            let style = move |theme: &Theme| match &paint {
                Some(paint) => paint.style(theme, ()),
                None => frame(theme),
            };
            // The tabs that have no room end at its edge.
            let ribbon = Container::new(ribbon).clip(true).padding(RING).style(style);
            let ribbon = ribbon.width(Length::Fill);
            let picture = Column::new().push(self.note(self.words.preview.clone()));
            Element::from(picture.push(ribbon).spacing(space::TINY))
        });
        let about = &self.words.ribbon_note;
        let ribbon = Column::new()
            .push(self.heading(self.words.ribbon.clone()))
            .push((!about.is_empty()).then(|| self.note(about)))
            .spacing(self.look.note_gap.unwrap_or(space::TINY));
        let parts = [
            Some(self.way_back()),
            Some(ribbon.into()),
            Some(self.rows()),
            Some(self.of_row()),
            self.makes(),
            self.below(),
            self.quick.then(|| self.quick()),
        ];
        let (asks, on_escape) = match &self.state.open {
            None => (None, None),
            Some(open) => {
                let asks = !matches!(open, Open::Name(..));
                let asks = asks.then(|| key(format!("{open:?}")));
                (asks, Some(self.say(Act::Cancel)))
            }
        };
        let [first, rest @ ..] = parts;
        let rest = Column::with_children(first.into_iter().chain(rest.map(slot)));
        let content = if self.fills {
            let rest = Container::new(rest.width(Length::Fill)).padding(RING);
            let picture = Container::new(picture.unwrap_or_else(|| Space::new().into()));
            let parts = vec![
                picture.clip(true).into(),
                Scrollable::new(rest)
                    .width(Length::Fill)
                    .spacing(RING)
                    .into(),
            ];
            let all = Element::new(Placed {
                parts,
                place: Box::new(place),
                keys: Vec::new(),
                row: false,
                width: Length::Fill,
            });
            Container::new(all).height(Length::Fill).into()
        } else {
            let all = Column::new().push(picture).push(rest);
            all.spacing(space::MEDIUM).width(Length::Fill).into()
        };
        Keeps {
            content,
            asks,
            on_escape,
        }
        .into()
    }

    /// What a command is called, and why it does not show, if so.
    fn about(&self, group: Option<&str>, name: &str) -> (String, String) {
        let Some(offer) = self.offers.iter().find(|offer| offer.name == name) else {
            return (name.to_owned(), self.words.unknown.clone());
        };
        let is_twice = |(key, command): &(String, String)| group == Some(key) && command == name;
        let reason = match &offer.reason {
            Some(reason) => reason.clone(),
            None if self.twice.iter().any(is_twice) => self.words.twice.clone(),
            None => String::new(),
        };
        (offer.label.clone(), reason)
    }
}

fn joined(words: &[&str]) -> String {
    let words = words.iter().copied().filter(|words| !words.is_empty());
    words.collect::<Vec<_>>().join(", ")
}

/// A row: a name, and what is said about it at the edge.
fn line<'a, Message, R>(
    size: Option<(Pixels, Pixels)>,
    inner: f32,
    name: &str,
    detail: &str,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    let is_long = detail.chars().count() > BESIDE;
    let width = if is_long {
        Length::FillPortion(1)
    } else {
        Length::Shrink
    };
    let detail = (!detail.is_empty()).then(|| {
        let detail = shortened(detail.to_owned()).size(text::Size::Note);
        let detail = match size {
            Some((_, size)) => detail.points(size).shaping(Shaping::Auto),
            None => detail,
        };
        detail.style(muted).width(width)
    });
    let name = shortened(name.to_owned()).width(Length::FillPortion(1));
    let name = match size {
        Some((size, _)) => name.points(size).shaping(Shaping::Auto),
        None => name,
    };
    let line = Line::new()
        .push(name)
        .push(detail)
        .spacing(space::SMALL)
        .align_y(iced_core::Alignment::Center);
    Container::new(line)
        .padding(Padding::ZERO.left(inner))
        .into()
}

impl<'a, Message, R> From<Arranger<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(arranger: Arranger<'a, Message, R>) -> Self {
        arranger.view()
    }
}

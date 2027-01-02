//! Events over their days: a day or several, a week, a month or a list.
//!
//! - [`calendar`] shows the [events](Entry) that the program gives it.
//! - [`View`] says which days those are, and which come next.
//! - [`Event`] is what somebody wants: another day, another choice, an event elsewhere or longer, a new
//!   one with its title. The program does it, or does not.
//!
//! The library knows no time zone and no language. The program gives each event with its begin and
//! its end on the clock that shows, and all texts as [`Words`].

mod agenda;
mod arrange;
mod days;
mod drag;
mod entry;
mod grid;
mod keys;
mod led;
mod lines;
mod month;
mod page;
mod picture;
mod plan;
mod scene;
#[cfg(test)]
mod tests;
mod widget;
mod writing;

pub use days::View;
pub use entry::{Chosen, Entry, Held, Moment, Slot};
pub use led::{Draft, reveal};
pub use plan::Person;

use iced_core::widget::Id;
use iced_core::{Point, Rectangle};

use crate::Element;
use crate::date::{Day, WeekRule, Weekday};
use crate::list::Scrolled;
use crate::look;
use crate::theme::{Density, Rgb};
use crate::time::Time;

/// What a calendar says, in the language and the formats of the program. A program makes it once, for
/// its own type of a language.
pub trait Words {
    /// The day in full, such as "Wednesday, 24 March 2027".
    fn day(&self, day: Day) -> String;

    /// The day as short as it is clear, such as "24/03/2027".
    fn date(&self, day: Day) -> String;

    /// The first day of a month in its cell, which says the month as well, such as "1 April".
    fn first_of_month(&self, day: Day) -> String;

    /// The name of a column, such as "Wed".
    fn weekday(&self, weekday: Weekday) -> String;

    /// A time of day, such as "13:30". [`Times::write`](crate::time::Times::write) makes one.
    fn time(&self, time: Time) -> String;

    /// What is said of whole days, such as "all day".
    fn all_day(&self) -> String;

    /// What stands where so many events have no room, such as "3 more".
    fn more(&self, count: usize) -> String;

    /// What stands in place of an empty title, such as "(no title)".
    fn untitled(&self) -> String;

    /// What is said of the day that is today, such as "today".
    fn today(&self) -> String;

    /// What is said of a day without events, such as "no events".
    fn nothing(&self) -> String;

    /// How the time of an event counts, for whoever cannot see its edge, such as "tentative". Empty
    /// for what need not be said.
    fn held(&self, held: Held) -> String;

    /// What is said of an event that nobody has answered, such as "not answered".
    fn asked(&self) -> String;

    /// What is said of an event that was called off, such as "cancelled".
    fn cancelled(&self) -> String;
}

/// One of the calendars whose events show, see [`Calendar::calendars`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Group {
    /// Its name, which stands over its days where each calendar has its own.
    pub name: String,
    /// The colour of its events, else that of the design.
    pub color: Option<Rgb>,
}

impl Group {
    /// A calendar with its colour.
    pub fn new(name: impl Into<String>, color: Rgb) -> Self {
        Self {
            name: name.into(),
            color: Some(color),
        }
    }
}

/// When a day is worked.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Work {
    /// From when to when; 0:00 as the end is the midnight after it. `None` for a day without work.
    pub hours: Option<(Time, Time)>,
    /// Where, beside the name of the day.
    pub place: Option<String>,
}

impl Work {
    /// From when to when.
    pub fn new(from: Time, to: Time) -> Self {
        Self {
            hours: Some((from, to)),
            place: None,
        }
    }

    fn minutes(&self) -> Option<(i32, i32)> {
        let (from, to) = self.hours?;
        let minute = |time: Time| (time.hour() * 60 + time.minute()) as i32;
        let to = match minute(to) {
            0 => entry::DAY,
            to => to,
        };
        Some((minute(from), to.max(minute(from))))
    }
}

/// A further time zone whose hours stand beside those of the days.
pub struct Zone<'a> {
    name: String,
    clock: Box<dyn Fn(Moment) -> Moment + 'a>,
}

impl<'a> Zone<'a> {
    /// Its short name, and what its clock shows at a moment of the calendar's own.
    pub fn new(name: impl Into<String>, clock: impl Fn(Moment) -> Moment + 'a) -> Self {
        Self {
            name: name.into(),
            clock: Box::new(clock),
        }
    }
}

/// What a menu is about, see [`Event::Menu`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target<Key> {
    /// These events. The first one was pressed.
    Events(Vec<Key>),
    /// A place for a new one.
    Slot(Slot),
}

/// What somebody does in a calendar.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Event<Key> {
    /// Something else is chosen.
    Choose(Chosen<Key>),
    /// Another day is to be shown, or the same in another view.
    Show {
        /// The view, which is another one after a click on the name of a day.
        view: View,
        /// The day.
        day: Day,
    },
    /// An event is to be opened: a double click, or Enter.
    Open(Key),
    /// A new event is to be opened in hours or days: a double click, or Enter. In a month and in a plan, which
    /// have no room to write in, also the first letter of its title.
    New {
        /// When.
        slot: Slot,
        /// What was written of its title.
        title: String,
    },
    /// A title was written into hours or days: there is to be an event.
    Create {
        /// When.
        slot: Slot,
        /// Its title, which is never empty.
        title: String,
    },
    /// The title of an event is another one.
    Rename {
        /// The event.
        key: Key,
        /// The title.
        title: String,
    },
    /// An event goes to another time, or begins or ends at another one.
    Move {
        /// The event.
        key: Key,
        /// Its begin.
        from: Moment,
        /// Its end, which is not part of it.
        to: Moment,
        /// The number of the calendar that it goes to, where each has its own columns or its own row.
        calendar: Option<usize>,
        /// It stays where it is, and one like it goes there.
        copy: bool,
    },
    /// Somebody tried to move, rename or delete a [locked](Entry::locked) event.
    Locked(Key),
    /// These events are to be deleted.
    Delete(Vec<Key>),
    /// A click on "3 more", or on what stands there: all events of a day are to be seen.
    Rest {
        /// The day.
        day: Day,
        /// Where that stands in the window, for a card beside it.
        at: Rectangle,
    },
    /// A click into the hours or days that are chosen already, for a program that opens something small
    /// there.
    Again {
        /// When.
        slot: Slot,
        /// Where that is in the window.
        at: Rectangle,
    },
    /// A right click, a finger that rests, or the menu key.
    Menu {
        /// What it is about. It is chosen by then.
        on: Target<Key>,
        /// Where the menu belongs, in the window.
        at: Point,
    },
    /// The title of this event is to be written: a second click on the event that is chosen. Only a program
    /// that has the keys itself hears it, see [`Calendar::writing`].
    Title(Key),
    /// A click into the title that the program [writes](Calendar::writing). A double click into that of a new
    /// event is [`New`](Self::New).
    Field {
        /// The second click of two.
        double: bool,
    },
    /// A click beside the title that the program [writes](Calendar::writing), so the writing ends.
    Leave,
    /// What is dragged from elsewhere is here now, see [`Calendar::carried`].
    Over {
        /// The day.
        day: Day,
        /// The minute of the day, or none over whole days.
        minute: Option<u32>,
        /// The number of the calendar, where each has its own columns.
        calendar: Option<usize>,
    },
    /// What is dragged from elsewhere is over no day any more.
    Away,
}

/// Events over their days, made by [`calendar`].
pub struct Calendar<'a, Key, Message, Renderer = iced_widget::Renderer> {
    label: String,
    view: View,
    day: Day,
    now: Moment,
    entries: &'a [Entry<Key>],
    words: Box<dyn Words + 'a>,
    calendars: &'a [Group],
    people: &'a [Person],
    beside: bool,
    chosen: Chosen<Key>,
    first: Weekday,
    weeks: Option<WeekRule>,
    grid: u32,
    work: Box<dyn Fn(Day) -> Work + 'a>,
    zone: String,
    zones: Vec<Zone<'a>>,
    on_event: Option<Box<dyn Fn(Event<Key>) -> Message + 'a>>,
    id: Option<Id>,
    density: Density,
    look: Option<look::Calendar>,
    draft: Option<Draft<Key>>,
    listed: Option<(Day, Day)>,
    carried: Option<u32>,
    scroll_id: Option<Id>,
    on_scroll: Option<Box<dyn Fn(Scrolled) -> Message + 'a>>,
    hung: Vec<(Target<Key>, Element<'a, Message, Renderer>)>,
}

/// The events of the days that `view` shows with `day`. `now` marks today and has its line in the hours.
/// It fills its room and scrolls by itself. It only shows until [`Calendar::on_event`] gives it a
/// message.
///
/// The program keeps the events, the view, the day and what is chosen, and the calendar says what
/// somebody wants with them. [`View::span`] says which days are to be read. Give all events that touch
/// one of them, those that stand longer first where that matters: bars take the lines in the order given.
///
/// A drag moves an event, its lower and upper edge its end and its begin, all in steps of a quarter of
/// an hour; with Ctrl a copy goes there, on a Mac with Option. A drag over free hours or days chooses
/// them, and typing there writes the title of a new event. A second click on a chosen event, or F2,
/// writes another title for it. A finger scrolls, and drags after it has rested for half a second.
///
/// The arrows go through hours and days, with Shift they choose more of them. Tab goes from event to
/// event and after the last one to the next control. Enter opens, Delete deletes, Page Up and Page Down
/// turn, Alt and Home leads to today, Ctrl and Space keeps an event chosen while Tab goes on, and Ctrl
/// and A chooses all.
///
/// Until something else is said, a week begins on Monday and is worked from Monday to Friday, 8:00 to
/// 17:00.
pub fn calendar<'a, Key, Message, Renderer>(
    label: impl Into<String>,
    view: View,
    day: Day,
    now: Moment,
    entries: &'a [Entry<Key>],
    words: impl Words + 'a,
) -> Calendar<'a, Key, Message, Renderer> {
    Calendar {
        label: label.into(),
        view,
        day,
        now,
        entries,
        words: Box::new(words),
        calendars: &[],
        people: &[],
        beside: false,
        chosen: Chosen::Nothing,
        first: Weekday::Monday,
        weeks: None,
        grid: 30,
        work: Box::new(usual_work),
        zone: String::new(),
        zones: Vec::new(),
        on_event: None,
        id: None,
        density: Density::default(),
        look: None,
        draft: None,
        listed: None,
        carried: None,
        scroll_id: None,
        on_scroll: None,
        hung: Vec::new(),
    }
}

fn usual_work(day: Day) -> Work {
    let hours = Time::new(8, 0).zip(Time::new(17, 0));
    let is_free = matches!(day.weekday(), Weekday::Saturday | Weekday::Sunday);
    Work {
        hours: hours.filter(|_| !is_free),
        place: None,
    }
}

impl<'a, Key, Message, Renderer> Calendar<'a, Key, Message, Renderer> {
    /// What is sent when somebody does something.
    #[must_use]
    pub fn on_event(mut self, on_event: impl Fn(Event<Key>) -> Message + 'a) -> Self {
        self.on_event = Some(Box::new(on_event));
        self
    }

    /// What is chosen, as [`Event::Choose`] said it.
    #[must_use]
    pub fn chosen(mut self, chosen: Chosen<Key>) -> Self {
        self.chosen = chosen;
        self
    }

    /// The calendars that the events are from, each with its colour. [`Entry::calendar`] is the place in
    /// here.
    #[must_use]
    pub fn calendars(mut self, calendars: &'a [Group]) -> Self {
        self.calendars = calendars;
        self
    }

    /// People whose time shows below the calendars of a [plan](View::Plan), such as the guests of an event.
    #[must_use]
    pub fn people(mut self, people: &'a [Person]) -> Self {
        self.people = people;
        self
    }

    /// Each calendar has the days for itself, beside the others. That is for views with hours.
    #[must_use]
    pub fn beside(mut self, beside: bool) -> Self {
        self.beside = beside;
        self
    }

    /// The day of the week that a week begins with.
    #[must_use]
    pub fn first(mut self, first: Weekday) -> Self {
        self.first = first;
        self
    }

    /// Shows the numbers of the weeks beside a month, counted like this.
    #[must_use]
    pub fn weeks(mut self, rule: Option<WeekRule>) -> Self {
        self.weeks = rule;
        self
    }

    /// So many minutes lie between two lines of the hours, from 5 to 60, else 30.
    #[must_use]
    pub fn grid(mut self, minutes: u32) -> Self {
        self.grid = minutes;
        self
    }

    /// When and where a day is worked, also a holiday. What is not worked is shaded, and a week of work
    /// shows only days with hours.
    #[must_use]
    pub fn work(mut self, work: impl Fn(Day) -> Work + 'a) -> Self {
        self.work = Box::new(work);
        self
    }

    /// Shows the hours of further time zones left of the own ones. `own` is the name over these.
    #[must_use]
    pub fn zones(mut self, own: impl Into<String>, zones: Vec<Zone<'a>>) -> Self {
        (self.zone, self.zones) = (own.into(), zones);
        self
    }

    /// Names it whatever its label says, and lets an operation find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How high the hours and the rows are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Calendar) -> Self {
        self.look = Some(look);
        self
    }

    /// The title that is written now, in chosen hours or in an event, with the caret behind it. That is for a
    /// program that has the keys itself, [`look::Focus::Program`]: it keeps the text and adds each letter,
    /// and [`Event::Title`], [`Event::Field`] and [`Event::Leave`] say what the pointer does with it. Else
    /// the calendar writes by itself, and this does nothing.
    #[must_use]
    pub fn writing(mut self, draft: Option<Draft<Key>>) -> Self {
        self.draft = draft;
        self
    }

    /// The list shows these days, both included, instead of a month: such as what a search found over years.
    /// Page Up and Page Down ask for the day a month on as ever.
    #[must_use]
    pub fn listed(mut self, first: Day, last: Day) -> Self {
        self.listed = Some((first, last));
        self
    }

    /// The program drags something from elsewhere, such as a task, and it may become an event here:
    /// [`Event::Over`] and [`Event::Away`] say where it is, in steps of so many minutes. Show there what
    /// letting go will do, such as with an event among the others. `None` when nothing is dragged.
    #[must_use]
    pub fn carried(mut self, step: Option<u32>) -> Self {
        self.carried = step;
        self
    }

    /// Lays an element of the program over a place, as large as that: an empty one with a
    /// [`Popover`](crate::float::Popover) or a [menu](crate::float::Menu) that opens there, also when a
    /// key or a command opens it. It goes along when the days scroll, and stays at the edge when its place
    /// goes out of sight. An event that has no room has the place of "3 more". What the calendar does not
    /// show at all has its upper left corner.
    #[must_use]
    pub fn hang(
        mut self,
        at: Target<Key>,
        element: impl Into<Element<'a, Message, Renderer>>,
    ) -> Self {
        self.hung.push((at, element.into()));
        self
    }

    /// Names what scrolls, for an operation of iced. [`reveal`] leads to a day or an hour and takes the
    /// [`id`](Self::id) of the calendar.
    #[must_use]
    pub fn scroll_id(mut self, id: impl Into<Id>) -> Self {
        self.scroll_id = Some(id.into());
        self
    }

    /// Tells how far the hours or the list are scrolled, first when they are there and whenever that is another
    /// place or height.
    #[must_use]
    pub fn on_scroll(mut self, on_scroll: impl Fn(Scrolled) -> Message + 'a) -> Self {
        self.on_scroll = Some(Box::new(on_scroll));
        self
    }
}

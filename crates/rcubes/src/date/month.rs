//! A month to choose a day in.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::Font;
use iced_core::text::Renderer;
use iced_core::widget::Id;
use iced_widget::{container, scrollable};

use super::grid::{Grid, Keys};
use super::{Dates, Day, WeekRule, Weekday};
use crate::Element;
use crate::input::Opens;
use crate::look;
use crate::theme::Density;

/// What a month to choose from says, in the language of the program. A program makes it once, for its own type
/// of a language, and gives it to each of them.
pub trait Words {
    /// The month of this day with its year, such as "March 2027".
    fn month(&self, day: Day) -> String;

    /// The day for whoever cannot see it, such as "Wednesday, 24 March 2027".
    fn day(&self, day: Day) -> String;

    /// The name above a column, as short as there are seven beside each other, such as "We".
    fn weekday(&self, weekday: Weekday) -> String;

    /// The name of the arrow to the month before, such as "Previous month".
    fn previous(&self) -> String;

    /// The name of the arrow to the month after, such as "Next month".
    fn next(&self) -> String;

    /// What is said of the day that is today, such as "today".
    fn today(&self) -> String;
}

/// How a month chooses a span.
pub(crate) struct Spanning<'a, Message> {
    pub(super) chosen: [Option<Day>; 2],
    /// With this day it begins, so that the next one makes a span with it.
    pub(super) begun: Option<Day>,
    pub(super) send: Box<dyn Fn([Day; 2]) -> Message + 'a>,
}

type Reads<'a> = Box<dyn Fn(&str) -> Option<Day> + 'a>;

/// A month to choose a day in, made by [`month`].
pub struct Month<'a, Message> {
    pub(crate) label: String,
    pub(crate) chosen: Option<Day>,
    pub(crate) today: Day,
    pub(crate) at: Option<Day>,
    pub(crate) words: Box<dyn Words + 'a>,
    pub(crate) first: Weekday,
    pub(crate) weeks: Option<WeekRule>,
    pub(crate) least: Day,
    pub(crate) most: Day,
    pub(crate) closed: Option<Box<dyn Fn(Day) -> bool + 'a>>,
    pub(crate) reads: Option<Reads<'a>>,
    pub(crate) on_choose: Option<Box<dyn Fn(Day) -> Message + 'a>>,
    pub(crate) span: Option<Spanning<'a, Message>>,
    pub(crate) on_show: Option<Box<dyn Fn(Day) -> Message + 'a>>,
    pub(crate) id: Option<Id>,
    pub(crate) density: Density,
    pub(crate) look: Option<look::Month>,
}

/// A month with its days, of which one is `chosen`. Two arrows lead to the other months. It begins
/// at the chosen day, else at `today`, which has a mark. It is disabled until
/// [`Month::on_choose`] gives it a message.
///
/// The arrows of the keyboard go by a day and a week, Page Up and Page Down by a month, with Shift
/// by a year, Home and End to the ends of the month. Enter and Space choose the day that has the
/// ring. That day and the month that shows are no state of the program, so they are kept here.
///
/// The label says what the day is for. It stands anywhere, also in a
/// [`Popover`](crate::float::Popover), there best in a `scrollable`, because a small window may be
/// lower than a month. A [`field`](super::field) brings one with it.
pub fn month<'a, Message>(
    label: impl Into<String>,
    chosen: Option<Day>,
    today: Day,
    words: impl Words + 'a,
) -> Month<'a, Message> {
    Month {
        label: label.into(),
        chosen,
        today,
        at: None,
        words: Box::new(words),
        first: Weekday::Monday,
        weeks: None,
        least: Day::MIN,
        most: Day::MAX,
        closed: None,
        reads: None,
        on_choose: None,
        span: None,
        on_show: None,
        id: None,
        density: Density::default(),
        look: None,
    }
}

impl<'a, Message> Month<'a, Message> {
    /// The day that somebody took. A [`field`](super::field) needs it only to tell a chosen day from
    /// a typed one: then the choice comes here and not to `on_input`, and the program writes the text.
    #[must_use]
    pub fn on_choose(mut self, on_choose: impl Fn(Day) -> Message + 'a) -> Self {
        self.on_choose = Some(Box::new(on_choose));
        self
    }

    /// Chooses a span of days in place of one: the first day and the last one, both of them in it,
    /// in any order, or with a drag of the mouse from one to the other. `chosen` is the span as it is;
    /// one that is open at an end has `None` there. The program hears of both days at once, the first
    /// of them first. Escape lets go of a day that was taken alone.
    ///
    /// Neither end can be a day that is [`closed`](Self::closed), but one may lie between them.
    /// `on_choose` and the day that was given to [`month`] count no more.
    #[must_use]
    pub fn span(
        self,
        chosen: [Option<Day>; 2],
        on_choose: impl Fn([Day; 2]) -> Message + 'a,
    ) -> Self {
        self.spanning(Spanning {
            chosen,
            begun: None,
            send: Box::new(on_choose),
        })
    }

    pub(super) fn spanning(mut self, span: Spanning<'a, Message>) -> Self {
        self.chosen = span.chosen[0].or(span.chosen[1]);
        self.span = Some(span);
        self
    }

    /// What is sent when another day has the ring, for a program that looks up something about the
    /// month that shows then. Nothing is chosen by it.
    #[must_use]
    pub fn on_show(mut self, on_show: impl Fn(Day) -> Message + 'a) -> Self {
        self.on_show = Some(Box::new(on_show));
        self
    }

    /// Goes to this day whenever it is another one than in the view before. It is where one begins
    /// that shall begin neither at the chosen day nor at today, and how a program leads it
    /// that has the keyboard itself. In a [`field`](super::field) a day in the text goes before it.
    #[must_use]
    pub fn at(mut self, day: Day) -> Self {
        self.at = Some(day);
        self
    }

    /// Reads the text of a [`field`](super::field) for its month instead of
    /// [`Dates::read`](super::Dates::read), such as one with a time behind the day, or one that shall
    /// be a day only with its year. Alone, a month does not need it.
    #[must_use]
    pub fn reads(mut self, reads: impl Fn(&str) -> Option<Day> + 'a) -> Self {
        self.reads = Some(Box::new(reads));
        self
    }

    /// The day with which a week begins, else Monday.
    #[must_use]
    pub fn first(mut self, weekday: Weekday) -> Self {
        self.first = weekday;
        self
    }

    /// Shows the number of each week, counted like this.
    #[must_use]
    pub fn weeks(mut self, rule: WeekRule) -> Self {
        self.weeks = Some(rule);
        self
    }

    /// The first day that can be chosen. The keys and the arrows do not go before it.
    #[must_use]
    pub fn least(mut self, day: Day) -> Self {
        self.least = day;
        self
    }

    /// The last day that can be chosen. The keys and the arrows do not go beyond it.
    #[must_use]
    pub fn most(mut self, day: Day) -> Self {
        self.most = day;
        self
    }

    /// Says of a day whether it cannot be chosen, such as a holiday. The keys go over it.
    #[must_use]
    pub fn closed(mut self, closed: impl Fn(Day) -> bool + 'a) -> Self {
        self.closed = Some(Box::new(closed));
        self
    }

    /// Names it whatever its label says, and lets an operation find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How high its rows are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Month) -> Self {
        self.look = Some(look);
        self
    }

    /// Whether a day can be taken at all.
    pub(super) fn is_enabled(&self) -> bool {
        self.on_choose.is_some() || self.span.is_some()
    }

    /// Whether this day can be taken.
    pub(super) fn is_open(&self, day: Day) -> bool {
        let closed = self.closed.as_ref();
        self.is_enabled()
            && (self.least..=self.most).contains(&day)
            && !closed.is_some_and(|closed| closed(day))
    }

    /// The nearest day that it may go to.
    pub(super) fn within(&self, day: Day) -> Day {
        day.max(self.least).min(self.most)
    }

    /// From where a [`field`](super::field) takes what was not typed.
    pub(super) fn near(&self) -> Day {
        self.at.unwrap_or(self.today)
    }

    /// Where it begins.
    pub(super) fn start(&self) -> Day {
        self.within(self.at.or(self.chosen).unwrap_or(self.today))
    }

    /// Whether the month before or after has a day to go to.
    pub(super) fn turns(&self, day: Day, on: bool) -> bool {
        self.is_enabled()
            && if on {
                day.last_of_month() < self.most
            } else {
                day.first_of_month() > self.least
            }
    }

    /// Whether the button of a [`field`](super::field) lies in it.
    pub(crate) fn is_inside(&self) -> bool {
        let look = self.look.as_ref();
        look.is_none_or(|look| look.beside.is_none())
    }

    /// The month for a [`field`](super::field), which has all keys while it is open.
    fn below_field<R>(self) -> Element<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        Element::new(Grid::new(self, Keys::All))
    }
}

impl<'a, Message, R> From<Month<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(month: Month<'a, Message>) -> Self {
        Self::new(Grid::new(month, Keys::Focus))
    }
}

/// The field with its button, and the month while it is open.
pub(crate) fn opens<'a, Message, R>(
    content: Element<'a, Message, R>,
    who: u64,
    text: &str,
    on_input: Option<Rc<dyn Fn(String) -> Message + 'a>>,
    (dates, mut month): (Dates, Month<'a, Message>),
    framed: Rc<Cell<bool>>,
) -> Opens<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    let done = Rc::new(Cell::new(false));
    let look = month.look.clone();
    let look = look.unwrap_or_else(|| look::Month::usual(month.density));
    let typed = match &month.reads {
        Some(reads) => reads(text),
        None => dates.read(text, month.near()),
    };
    month.chosen = typed.or(month.chosen);
    month.at = month.chosen.or(month.at);
    let enabled = on_input.is_some();
    if let Some(span) = month.span.take() {
        let done = Rc::clone(&done);
        let send = move |days| {
            done.set(true);
            (span.send)(days)
        };
        month.span = Some(Spanning {
            send: Box::new(send),
            ..span
        });
    }
    let own = month.on_choose.take();
    month.on_choose = on_input.map(|on_input| {
        let done = Rc::clone(&done);
        let choose = move |day| {
            done.set(true);
            match &own {
                Some(on_choose) => on_choose(day),
                None => on_input(dates.write(day)),
            }
        };
        Box::new(choose) as Box<dyn Fn(_) -> _>
    });
    let (label, opener) = (month.label.clone(), look.opener());
    // A low window may have less room than a month.
    // The bar stands beside it then.
    let panel = container(scrollable(month.below_field()).spacing(2)).padding(look.card.padding);
    Opens::new(content, who, label, enabled, opener, framed).panel(panel.into(), look.card, done)
}

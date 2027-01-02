//! Looks at the stops of a window and leads the focus among them.

use std::any::Any;
use std::time::Duration;

use iced_core::keyboard::{self, Key, key::Named};
use iced_core::widget::operation::scrollable::AbsoluteOffset;
use iced_core::widget::operation::{Focusable, Outcome, Scrollable, black_box};
use iced_core::widget::{Id, Operation};
use iced_core::{Event, Point, Rectangle, Vector};

use super::area::Edge;
use super::arrows::{self, Arrow};
use super::letters::Pressed;
use super::stop::{Kind, State};
use crate::shortcut::Recording;
use crate::theme::{RING_GAP, RING_WIDTH};

/// Runs an operation over the content of the window.
pub(crate) type Run<'a> = &'a mut dyn FnMut(&mut dyn Operation);

/// How to find something again after the view was built anew.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Who {
    Stop(u64),
    /// A field of iced, by its id if it has one.
    Field(Option<Id>),
}

/// Something that can have the focus.
#[derive(Debug, Clone)]
pub(super) struct Seen {
    /// Its number among all of the window, disabled ones too. [`Give`] counts the same way.
    pub at: usize,
    pub who: Who,
    pub focused: bool,
    presses: bool,
    letter: Option<char>,
    safe: bool,
    /// See `Stop::passes`.
    pub passes: bool,
    /// See [`Kind::Heading`].
    heading: bool,
    /// It stands beside the work, see [`Edge::Aside`].
    pub aside: bool,
    /// It takes the place of what had the keyboard, see [`Edge::Heir`].
    pub heir: bool,
    /// The column it stands in, see [`Edge::Docked`].
    pub column: Option<Id>,
    /// Its number among those of the same column, or among all that are in none. So it stays when
    /// a column comes or goes.
    pub nth: usize,
    /// The row of buttons that it is one of.
    row: Option<usize>,
    /// Tab passes all of that row but one.
    in_bar: bool,
    /// Home and End lead to its ends, and an upright one goes round.
    in_tools: bool,
    bounds: Rectangle,
    /// The innermost scrollable around it.
    scroll: Option<usize>,
}

impl Seen {
    /// The bar that it is in.
    fn bar(&self) -> Option<usize> {
        self.row.filter(|_| self.in_bar)
    }
}

/// The window without its areas, or one area.
#[derive(Debug, Default)]
pub(super) struct Zone {
    /// `None` for the window.
    pub key: Option<u64>,
    pub unasked: Option<Duration>,
    pub stops: Vec<Seen>,
    /// From which number to which one the stops of the main part between columns go.
    main: Option<(usize, usize)>,
    /// The letters of the ribbon in it, see [`Owns`](super::Owns).
    owned: Option<Vec<char>>,
}

impl Zone {
    /// The first stop of the main part between columns.
    pub fn home(&self) -> Option<&Seen> {
        let (begin, end) = self.main?;
        let main = |stop: &&Seen| (begin..end).contains(&stop.at) && !stop.aside;
        self.stops.iter().find(main)
    }

    pub fn focused(&self) -> Option<usize> {
        self.stops.iter().position(|stop| stop.focused)
    }

    /// Where the focus begins.
    pub fn first(&self) -> Option<&Seen> {
        let safe = self.stops.iter().find(|stop| stop.safe);
        safe.or(self.stops.first())
    }

    /// Where Tab goes from a stop, or Shift+Tab: into a bar to its first command, and out of it from
    /// each.
    pub fn after(&self, from: Option<usize>, back: bool) -> Option<&Seen> {
        let own = from.and_then(|at| self.stops[at].bar());
        let mut last = None;
        let mut ways = Vec::new();
        for (at, stop) in self.stops.iter().enumerate() {
            let bar = stop.bar();
            let passed = bar.is_some() && (bar == last || bar == own);
            last = bar;
            if !passed || from == Some(at) {
                ways.push(at);
            }
        }
        let from = ways.iter().position(|at| from == Some(*at));
        next(ways.len(), from, back).map(|to| &self.stops[ways[to]])
    }

    /// Where an arrow leads from a button of a row. When nothing has the focus, it leads to the safe
    /// answer, so a key that was pressed blindly never comes to rest on another one.
    pub fn toward(&self, arrow: Arrow) -> Option<&Seen> {
        let Some(from) = self.focused() else {
            let is_arrow = !matches!(arrow, Arrow::First | Arrow::Last);
            return self.stops.iter().find(|stop| stop.safe && is_arrow);
        };
        let is_tool = self.stops[from].in_tools;
        let row = self.stops[from].row?;
        let row = self.stops.iter().filter(|stop| stop.row == Some(row));
        let row: Vec<_> = row.collect();
        let from = row.iter().position(|stop| stop.focused)?;
        let places: Vec<_> = row.iter().map(|stop| stop.bounds).collect();
        let last = row.len() - 1;
        let to = match arrow {
            Arrow::First => is_tool.then_some(0),
            Arrow::Last => is_tool.then_some(last),
            _ => arrows::next(&places, from, arrow).or_else(|| {
                let all = places.iter().copied().reduce(|all, one| all.union(&one))?;
                let is_upright = is_tool && last > 0 && all.height > all.width;
                is_upright.then_some(if arrow == Arrow::Down { 0 } else { last })
            }),
        };
        to.map(|to| row[to])
    }

    /// What a letter reaches, and whether it also presses it. Several with the same letter take
    /// turns with the focus, as in Windows.
    pub fn reached(&self, pressed: Pressed) -> Option<(&Seen, bool)> {
        let focused = self.focused();
        // Without Alt only in a dialog, and not while something is focused that takes letters.
        let alone = self.key.is_some() && focused.is_some_and(|at| self.stops[at].presses);
        if !pressed.alt && !alone {
            return None;
        }
        let with = |letter: Option<char>| {
            let all = self.stops.iter().enumerate();
            let hits = all.filter(|(_, stop)| letter.is_some() && stop.letter == letter);
            hits.collect::<Vec<_>>()
        };
        let mut hits = with(Some(pressed.letter));
        if hits.is_empty() {
            hits = with(pressed.latin);
        }
        let next = hits
            .iter()
            .find(|(at, _)| focused.is_some_and(|from| *at > from));
        let (_, stop) = next.or(hits.first())?;
        Some((stop, stop.presses && hits.len() == 1))
    }
}

#[derive(Debug)]
struct Scroll {
    bounds: Rectangle,
    content: Rectangle,
    moved: Vector,
    around: Option<usize>,
}

/// A wizard and the step that it shows. The stops are told by their numbers, from one to another.
#[derive(Debug)]
pub(super) struct Wizard {
    pub who: u64,
    pub step: u64,
    zone: usize,
    all: (usize, usize),
    page: (usize, usize),
}

/// A part of a form: from which number to which one its stops go, and what is seen of it.
#[derive(Debug)]
struct Part {
    key: u64,
    stops: (usize, usize),
    bounds: Rectangle,
    /// The innermost scrollable around it.
    scroll: Option<usize>,
}

/// All stops of a window as they are now.
#[derive(Debug)]
pub(super) struct Survey {
    /// The window itself, then its areas from the bottom to the top.
    zones: Vec<Zone>,
    inside: Vec<usize>,
    scrolls: Vec<Scroll>,
    scroll: Option<usize>,
    /// The scrollable whose content comes next.
    next: Option<usize>,
    /// The wizards in the window.
    pub wizards: Vec<Wizard>,
    parts: Vec<Part>,
    aside: bool,
    /// The column that goes on, and the last one with the number of its stops.
    docked: bool,
    column: Option<Id>,
    in_column: usize,
    /// How many are in no column.
    free: usize,
    /// The rows of buttons so far, and how deep the last one goes on: a group in a row is a part of it.
    rows: usize,
    in_row: usize,
    in_bar: bool,
    in_tools: bool,
    /// The next stop is that of an [`Edge::Heir`].
    heir: bool,
    count: usize,
    /// Where the keys are within a stop, and the scrollable around it.
    spot: Option<(Rectangle, Option<usize>, Spot)>,
    /// A shortcut is being recorded, so no key does anything else.
    pub records: bool,
    /// See [`HasKeys`].
    pub has_keys: bool,
    /// Which scrollables are [`Slow`].
    #[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
    slow: Vec<usize>,
}

impl Survey {
    pub fn of(run: Run<'_>) -> Self {
        let mut survey = Self::new();
        run(&mut survey);
        survey
    }

    fn new() -> Self {
        Self {
            zones: vec![Zone::default()],
            inside: vec![0],
            scrolls: Vec::new(),
            scroll: None,
            next: None,
            wizards: Vec::new(),
            parts: Vec::new(),
            aside: false,
            docked: false,
            column: None,
            in_column: 0,
            free: 0,
            rows: 0,
            in_row: 0,
            in_bar: false,
            in_tools: false,
            heir: false,
            count: 0,
            spot: None,
            records: false,
            has_keys: false,
            #[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
            slow: Vec::new(),
        }
    }

    /// The first stop in this part of a form that can be used.
    fn in_part(&self, key: u64) -> Option<usize> {
        let part = self.parts.iter().find(|part| part.key == key)?;
        let (begin, end) = part.stops;
        let mut stops = self.zones.iter().flat_map(|zone| &zone.stops);
        let first = stops.find(|stop| (begin..end).contains(&stop.at));
        first.map(|stop| stop.at)
    }

    /// How far each scrollable around a part of a form has to move until all of the part is in sight,
    /// with its label and what is wrong.
    fn needs_part(&self, key: u64) -> Vec<(usize, Vector)> {
        let part = self.parts.iter().find(|part| part.key == key);
        part.map_or_else(Vec::new, |part| {
            let place = part.bounds.expand(RING_GAP + RING_WIDTH);
            self.ways(place, part.scroll, Spot::Part)
        })
    }

    /// Where the keys belong: the area on top, else the window.
    pub fn active(&self) -> &Zone {
        &self.zones[self.zones.len() - 1]
    }

    /// Whether the keys belong to the zone that this wizard is in.
    pub fn is_active(&self, wizard: &Wizard) -> bool {
        wizard.zone + 1 == self.zones.len()
    }

    /// The area that this wizard is in, `None` for the window.
    pub fn area(&self, wizard: &Wizard) -> Option<u64> {
        self.zones[wizard.zone].key
    }

    /// Where the focus goes when this wizard has turned to another page: to the first stop there. It
    /// stays when it is there already, or at something beside the wizard.
    pub fn turned(&self, wizard: &Wizard) -> Option<&Seen> {
        let within = |(begin, end): (usize, usize), stop: &Seen| (begin..end).contains(&stop.at);
        let stops = &self.zones[wizard.zone].stops;
        let mut focused = self.zones.iter().flat_map(|zone| &zone.stops);
        let focused = focused.find(|stop| stop.focused);
        let moves =
            focused.is_none_or(|stop| within(wizard.all, stop) && !within(wizard.page, stop));
        stops.iter().find(|stop| moves && within(wizard.page, stop))
    }

    /// The heading of a page is a stop only where the page has no other one, or while it has the focus.
    fn end_page(&mut self) {
        let end = self.count;
        let Some(wizard) = self.wizards.last_mut() else {
            return;
        };
        wizard.page.1 = end;
        let begin = wizard.page.0;
        let stops = &mut self.zones[wizard.zone].stops;
        if stops.iter().any(|stop| stop.at >= begin && !stop.heading) {
            stops.retain(|stop| !stop.heading || stop.focused);
        }
    }

    pub fn areas(&self) -> &[Zone] {
        &self.zones[1..]
    }

    /// What has the focus, and in which zone.
    pub fn focused(&self) -> Option<(&Zone, &Seen)> {
        let with = |zone| Zone::focused(zone).map(|at| (zone, &zone.stops[at]));
        self.zones.iter().find_map(with)
    }

    /// What takes the place of something that had the keyboard and is gone.
    pub fn heir(&self) -> Option<(&Zone, &Seen)> {
        let with = |zone: &Zone| zone.stops.iter().position(|stop| stop.heir);
        let mut zones = self.zones.iter();
        zones.find_map(|zone| with(zone).map(|at| (zone, &zone.stops[at])))
    }

    /// The stop under a point of the window, in the active zone.
    pub fn under(&self, point: Point) -> Option<usize> {
        self.active().stops.iter().position(|stop| {
            let mut bounds = stop.bounds;
            let mut scroll = stop.scroll;
            while let Some(at) = scroll {
                bounds = bounds - self.scrolls[at].moved;
                scroll = self.scrolls[at].around;
            }
            bounds.contains(point)
        })
    }

    /// How far each scrollable around a stop has to move until the stop and its ring are in sight.
    fn needs(&self, at: usize) -> Vec<(usize, Vector)> {
        let mut stops = self.zones.iter().flat_map(|zone| &zone.stops);
        let stop = stops.find(|stop| stop.at == at);
        stop.map_or_else(Vec::new, |stop| {
            let place = stop.bounds.expand(RING_GAP + RING_WIDTH);
            self.ways(place, stop.scroll, Spot::Part)
        })
    }

    fn ways(
        &self,
        mut place: Rectangle,
        mut scroll: Option<usize>,
        what: Spot,
    ) -> Vec<(usize, Vector)> {
        let mut needs = Vec::new();
        while let Some(at) = scroll {
            let Scroll {
                bounds,
                content,
                moved,
                around,
            } = &self.scrolls[at];
            let Some(inside) = place.intersection(content) else {
                break;
            };
            let sideways = match what {
                Spot::Part => out_of(inside.x - bounds.x, inside.width, moved.x, bounds.width),
                Spot::Row => 0.0,
            };
            let by = Vector::new(
                sideways,
                out_of(inside.y - bounds.y, inside.height, moved.y, bounds.height),
            );
            // iced scrolls by whole dots, so less than one is no way at all.
            if by.x.abs() >= 1.0 || by.y.abs() >= 1.0 {
                needs.push((at, by));
            }
            let Some(seen) = (inside - *moved - by).intersection(bounds) else {
                break;
            };
            place = seen;
            scroll = *around;
        }
        needs
    }

    fn row(&mut self, begins: bool) {
        if begins {
            self.rows += usize::from(self.in_row == 0);
            self.in_row += 1;
        } else {
            self.in_row -= 1;
        }
    }

    fn here(&mut self) -> &mut Vec<Seen> {
        let zone = self.inside.last().copied().unwrap_or(0);
        &mut self.zones[zone].stops
    }
}

/// How far a part lies outside of what is seen of a line, below 0 for the beginning. What is
/// longer than there is room shows its beginning.
fn out_of(start: f32, length: f32, moved: f32, room: f32) -> f32 {
    let (before, after) = (start - moved, start + length - moved - room);
    if before < 0.0 {
        before
    } else {
        after.min(before).max(0.0)
    }
}

impl Operation for Survey {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        let scroll = self.scroll;
        self.scroll = self.next.take().or(scroll);
        visit(self);
        self.scroll = scroll;
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        moved: Vector,
        _: &mut dyn Scrollable,
    ) {
        self.next = Some(self.scrolls.len());
        self.scrolls.push(Scroll {
            bounds,
            content,
            moved,
            around: self.scroll,
        });
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        let numbers = if self.docked {
            &mut self.in_column
        } else {
            &mut self.free
        };
        let nth = *numbers;
        *numbers += 1;
        let seen = Seen {
            at: self.count,
            who: Who::Field(id.cloned()),
            focused: state.is_focused(),
            presses: false,
            letter: None,
            safe: false,
            passes: false,
            heading: false,
            aside: self.aside || self.docked,
            heir: std::mem::take(&mut self.heir),
            column: self.column.clone().filter(|_| self.docked),
            nth,
            row: None,
            in_bar: false,
            in_tools: false,
            bounds,
            scroll: self.scroll,
        };
        self.count += 1;
        self.here().push(seen);
    }

    fn custom(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        #[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
        if state.is::<Slow>() {
            return self.slow.push(self.scrolls.len());
        }
        if let Some(edge) = state.downcast_ref::<Edge>() {
            match *edge {
                Edge::Begin { key, unasked } => {
                    self.inside.push(self.zones.len());
                    self.zones.push(Zone {
                        key: Some(key),
                        unasked,
                        ..Zone::default()
                    });
                }
                Edge::End => {
                    self.inside.pop();
                }
                Edge::Aside(aside) => self.aside = aside,
                Edge::Heir => self.heir = true,
                Edge::Docked { .. } => {
                    self.docked = true;
                    // Its border tells the same id.
                    if self.column.as_ref() != id {
                        self.column = id.cloned();
                        self.in_column = 0;
                    }
                }
                Edge::Undocked => self.docked = false,
                Edge::Main(begins) => {
                    let zone = self.inside.last().copied().unwrap_or(0);
                    let main = &mut self.zones[zone].main;
                    if begins {
                        *main = Some((self.count, usize::MAX));
                    } else if let Some((_, end)) = main {
                        *end = self.count;
                    }
                }
                Edge::Wizard { who, step } => {
                    let from = (self.count, usize::MAX);
                    self.wizards.push(Wizard {
                        who,
                        step,
                        zone: self.inside.last().copied().unwrap_or(0),
                        all: from,
                        page: from,
                    });
                }
                Edge::Left => {
                    if let Some(wizard) = self.wizards.last_mut() {
                        wizard.all.1 = self.count;
                    }
                }
                Edge::Page(true) => {
                    if let Some(wizard) = self.wizards.last_mut() {
                        wizard.page.0 = self.count;
                    }
                }
                Edge::Page(false) => self.end_page(),
                Edge::Part(Some(key)) => self.parts.push(Part {
                    key,
                    stops: (self.count, usize::MAX),
                    bounds,
                    scroll: self.scroll,
                }),
                Edge::Part(None) => {
                    if let Some(part) = self.parts.last_mut() {
                        part.stops.1 = self.count;
                    }
                }
                Edge::Buttons(begins) => self.row(begins),
                #[cfg(feature = "ribbon")]
                Edge::Bar(begins) => {
                    self.row(begins);
                    self.in_bar = begins;
                }
                Edge::Tools(begins) => {
                    self.row(begins);
                    (self.in_bar, self.in_tools) = (begins, begins);
                }
            }
        } else if let Some(spot) = state.downcast_ref::<Spot>() {
            self.spot = Some((bounds, self.scroll, *spot));
        } else if state.is::<HasKeys>() {
            self.has_keys = true;
        } else if state.is::<Recording>() {
            self.records = true;
        } else if let Some(owned) = owned(state) {
            let zone = self.inside.last().copied().unwrap_or(0);
            self.zones[zone].owned = Some(owned);
        } else if let Some(state) = state.downcast_ref::<State>() {
            let field = state.kind == Kind::Field;
            let row = ((self.in_row > 0) && state.kind == Kind::Button).then_some(self.rows);
            let (in_bar, in_tools) = (self.in_bar, self.in_tools);
            if !field && !state.enabled {
                return;
            }
            // The one reported just before is the stop itself, or the field inside it.
            let Some(seen) = self.here().last_mut() else {
                return;
            };
            if field && !bounds.contains(seen.bounds.center()) {
                return;
            }
            if !state.enabled {
                self.here().pop();
                return;
            }
            if !field || state.is_focused() {
                seen.who = Who::Stop(state.key);
            }
            seen.presses = state.presses();
            seen.letter = state.letter;
            seen.safe = state.safe;
            seen.passes = state.passes;
            seen.heading = state.kind == Kind::Heading;
            seen.row = row;
            (seen.in_bar, seen.in_tools) = (in_bar, in_tools);
        }
    }
}

/// The letters that a ribbon says are its own.
#[cfg(feature = "ribbon")]
fn owned(state: &dyn Any) -> Option<Vec<char>> {
    let owns = state.downcast_ref::<super::Owns>()?;
    Some(owns.0.clone())
}

#[cfg(not(feature = "ribbon"))]
fn owned(_: &dyn Any) -> Option<Vec<char>> {
    None
}

/// Gives the focus to one and takes it from all others, without scrolling.
pub(super) fn hand(to: Option<usize>, press: bool, run: Run<'_>) {
    run(&mut Give {
        to,
        press,
        count: 0,
    });
}

/// The same, and what gets the focus scrolls into sight.
pub(crate) fn give(to: Option<usize>, press: bool, run: Run<'_>) {
    hand(to, press, run);
    if let Some(to) = to {
        scroll(run, |survey| survey.needs(to));
    }
}

/// Scrolls until a place inside of the given scrollable is in sight. Both are told as the view tells them.
#[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
pub(crate) fn show(place: Rectangle, scrollable: Option<usize>, run: Run<'_>) {
    let again = std::cell::Cell::new(false);
    scroll(run, |survey| {
        let mut ways = survey.ways(place, scrollable, Spot::Part);
        if again.replace(true) {
            // It has moved and does not show that yet, so another try would lead back.
            ways.retain(|(at, _)| !survey.slow.contains(at));
        }
        ways
    });
}

/// Says in `operate` that the scrollable that comes next moves what is in it only with the next layout.
#[cfg(all(feature = "reader", any(windows, target_os = "linux")))]
pub(crate) struct Slow;

/// What a control has opened has all keys. The control has given up the focus for so long and takes
/// it back itself.
pub(crate) struct HasKeys;

/// Says in `operate` where the keys are in a widget that is one stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Spot {
    /// All of it is to be seen.
    Part,
    /// A line from one side to the other, which moves nothing sideways.
    Row,
}

/// Scrolls until the [`Spot`] is in sight.
pub(crate) fn follow(run: Run<'_>) {
    scroll(run, |survey| {
        let spot = survey.spot;
        spot.map_or_else(Vec::new, |(place, scroll, what)| {
            survey.ways(place, scroll, what)
        })
    });
}

/// Whether a key may have moved the [`Spot`].
pub(crate) fn goes(event: &Event) -> bool {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(key),
        ..
    }) = event
    else {
        return false;
    };
    matches!(
        key,
        Named::ArrowUp
            | Named::ArrowDown
            | Named::ArrowLeft
            | Named::ArrowRight
            | Named::PageUp
            | Named::PageDown
            | Named::Home
            | Named::End
    )
}

fn scroll(run: Run<'_>, needs: impl Fn(&Survey) -> Vec<(usize, Vector)>) {
    // What is held at its end counts the other way round, and iced does not tell. If the first
    // try led away, the second one leads back.
    for way in [1.0, -1.0] {
        let needs = needs(&Survey::of(run));
        if needs.is_empty() {
            break;
        }
        run(&mut Move {
            needs,
            way,
            count: 0,
        });
    }
}

/// Gives the focus to the first stop in a part of a form, and scrolls until all of the part is in
/// sight. A program starts it, so it is one operation after the other.
pub(crate) fn lead<T: 'static>(key: u64) -> impl Operation<T> + 'static {
    Lead {
        key,
        step: Step::Look(Survey::new()),
    }
}

struct Lead {
    key: u64,
    step: Step,
}

enum Step {
    Look(Survey),
    Give(Give),
    /// How far it has to go, and which way that counts. See [`scroll`].
    Measure(Survey, f32),
    Move(Move),
}

impl Step {
    fn operation(&mut self) -> &mut dyn Operation {
        match self {
            Self::Look(survey) | Self::Measure(survey, _) => survey,
            Self::Give(give) => give,
            Self::Move(by) => by,
        }
    }
}

impl<T: 'static> Operation<T> for Lead {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation<T>)) {
        self.step
            .operation()
            .traverse(&mut |operation| visit(&mut black_box(operation)));
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        moved: Vector,
        state: &mut dyn Scrollable,
    ) {
        let step = self.step.operation();
        step.scrollable(id, bounds, content, moved, state);
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        self.step.operation().focusable(id, bounds, state);
    }

    fn custom(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        self.step.operation().custom(id, bounds, state);
    }

    fn finish(&self) -> Outcome<T> {
        let key = self.key;
        let next = match &self.step {
            Step::Look(survey) => survey.in_part(key).map(|at| {
                Step::Give(Give {
                    to: Some(at),
                    press: false,
                    count: 0,
                })
            }),
            Step::Give(_) => Some(Step::Measure(Survey::new(), 1.0)),
            Step::Measure(survey, way) => {
                let needs = survey.needs_part(key);
                (!needs.is_empty()).then_some(Step::Move(Move {
                    needs,
                    way: *way,
                    count: 0,
                }))
            }
            Step::Move(by) => (by.way > 0.0).then(|| Step::Measure(Survey::new(), -1.0)),
        };
        next.map_or(Outcome::None, |step| {
            Outcome::Chain(Box::new(Self { key, step }))
        })
    }
}

struct Give {
    to: Option<usize>,
    press: bool,
    count: usize,
}

impl Operation for Give {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        if self.to == Some(self.count) {
            state.focus();
        } else if state.is_focused() {
            state.unfocus();
        }
        self.count += 1;
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        if let Some(state) = state.downcast_mut::<State>()
            && self.press
            && state.enabled
            && state.is_focused()
        {
            state.armed = true;
        }
        if let Some(alone) = state.downcast_mut::<super::Alone>() {
            alone.alt = false;
        }
    }
}

/// Tells the blocks with letters after Alt whether the keys belong to an area that they are not in.
pub(super) struct Cover {
    /// Where the keys belong.
    top: Option<u64>,
    /// The letters of the ribbon there.
    owned: Option<Vec<char>>,
    inside: Vec<u64>,
}

impl Cover {
    pub fn tell(run: Run<'_>) {
        let survey = Survey::of(run);
        let top = survey.active();
        run(&mut Self {
            top: top.key,
            owned: top.owned.clone(),
            inside: Vec::new(),
        });
    }
}

impl Operation for Cover {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        match state.downcast_ref::<Edge>() {
            Some(Edge::Begin { key, .. }) => self.inside.push(*key),
            Some(Edge::End) => {
                self.inside.pop();
            }
            _ => {}
        }
        if let Some(alone) = state.downcast_mut::<super::Alone>() {
            alone.covered = self.inside.last() != self.top.as_ref();
        } else if let Some(leaves) = state.downcast_mut::<super::Leaves>() {
            leaves.0.clone_from(&self.owned);
        }
    }
}

/// Tells the columns from which one that was opened that has the focus.
pub(super) struct Holds(pub Option<Id>);

impl Operation for Holds {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn custom(&mut self, id: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        if let Some(Edge::Docked { holds }) = state.downcast_mut::<Edge>() {
            *holds = id.is_some() && self.0.as_ref() == id;
        }
    }
}

struct Move {
    needs: Vec<(usize, Vector)>,
    way: f32,
    count: usize,
}

impl Operation for Move {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        _: Vector,
        state: &mut dyn Scrollable,
    ) {
        if let Some((_, by)) = self.needs.iter().find(|(at, _)| *at == self.count) {
            let by = *by * self.way;
            state.scroll_by(AbsoluteOffset { x: by.x, y: by.y }, bounds, content);
        }
        self.count += 1;
    }
}

/// The one after `from`, or before it, round the end. Without `from` the first, or the last.
pub(super) fn next(total: usize, from: Option<usize>, back: bool) -> Option<usize> {
    let last = total.checked_sub(1)?;
    Some(match (from, back) {
        (Some(from), false) if from < last => from + 1,
        (Some(from), true) if from > 0 => from - 1,
        (_, false) => 0,
        (_, true) => last,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_walk_goes_round() {
        for (total, from, back, to) in [
            (2, Some(0), false, Some(1)),
            (2, Some(1), false, Some(0)),
            (2, Some(0), true, Some(1)),
            (3, Some(2), true, Some(1)),
            (3, None, false, Some(0)),
            (3, None, true, Some(2)),
            (0, None, false, None),
        ] {
            assert_eq!(next(total, from, back), to);
        }
    }

    #[test]
    fn only_as_far_as_needed() {
        assert_eq!(out_of(50.0, 20.0, 0.0, 100.0), 0.0, "in sight");
        assert_eq!(out_of(90.0, 20.0, 0.0, 100.0), 10.0, "below");
        assert_eq!(out_of(90.0, 20.0, 100.0, 100.0), -10.0, "above");
        assert_eq!(
            out_of(90.0, 200.0, 0.0, 100.0),
            90.0,
            "longer than the room"
        );
        assert_eq!(out_of(0.0, 200.0, 0.0, 100.0), 0.0);
    }
}

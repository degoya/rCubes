//! Leads the focus of one window.

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::time::Instant;
use iced_core::widget::operation::scope;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Point, Rectangle, Shell, Size, Theme, Vector, Widget, layout,
    mouse, overlay, touch, window,
};
use iced_runtime::Task;

use super::above::Above;
use super::arrows;
use super::caret::{self, Caret};
use super::guard::{self, Guard};
use super::held::Held;
use super::letters;
use super::one::{Ask, One};
use super::walk::{self, Holds, Run, Seen, Survey, Who, Zone};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::carry::{Effect, Sign, There, Top, Watch, Words};
use crate::input::EditMenu;
use crate::input::edit_menu::{Tell, Told};
use crate::list::Hand;

/// Goes round everything in a window: Tab and Shift+Tab walk its stops and fields in the order of
/// the view, letters with Alt reach them, and what gets the focus scrolls into sight.
///
/// Each window has its own, so several never disturb each other.
pub struct Window<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    id: Option<Id>,
    leads: bool,
    fields: Told,
    own: Option<(Hand, Option<There>)>,
    sign: bool,
    words: Option<Words>,
    on_effect: Option<Box<dyn Fn(Option<Effect>) -> Message + 'a>>,
}

impl<'a, Message, Renderer> Window<'a, Message, Renderer> {
    /// Leads the focus in this content.
    pub fn new(content: impl Into<Element<'a, Message, Renderer>>) -> Self {
        Self {
            content: content.into(),
            id: None,
            leads: true,
            fields: Told::default(),
            own: None,
            sign: true,
            words: None,
            on_effect: None,
        }
    }

    /// Which window it is, for [`within`]. A program with one window does not need it.
    #[must_use]
    pub fn id(mut self, id: window::Id) -> Self {
        self.id = Some(name(id));
        self
    }

    /// Whether the window leads the focus. It does without a call. With `false` the program has the keyboard for
    /// itself: the window uses no Tab, no Escape and no letter with Alt, moves no focus after a click and scrolls
    /// nothing into sight. The sign of what is dragged, [`on_effect`](Self::on_effect) and the menu of the fields go
    /// on. Keep to one of both, because a change forgets where the focus was.
    #[must_use]
    pub fn leads(mut self, leads: bool) -> Self {
        self.leads = leads;
        self
    }

    /// The menu that all text fields in the window open with the right mouse button, the menu key and
    /// Shift+F10, also those inside of other blocks. Without it, or one of a field itself, they have none.
    #[must_use]
    pub fn field_menu(mut self, menu: &EditMenu) -> Self {
        self.fields.menu = Some(menu.clone());
        self
    }

    /// Whether the text fields in the window take back with Ctrl+Z what was written, on a Mac with Cmd+Z.
    /// They do without a call. With `false` they leave the key to the program.
    #[must_use]
    pub fn field_undo(mut self, undo: bool) -> Self {
        self.fields.undo = Some(undo);
        self
    }

    /// The words in the sign that goes along with what somebody drags, see [`carry`](crate::carry). Without them
    /// it has pictures and names alone.
    #[must_use]
    pub fn drag_words(mut self, words: &Words) -> Self {
        self.words = Some(words.clone());
        self
    }

    /// What the program drags itself, without a block of the library, and what letting go does where the pointer
    /// is. Give both anew with each view, and `None` when nothing is dragged. Without a [`There`] the blocks under the
    /// pointer say what they do with it, such as a [`goal`](crate::list::goal), and with one they are not asked.
    /// The sign shows while the button or the finger is down that began it.
    #[must_use]
    pub fn drags(mut self, hand: Option<&Hand>, there: Option<&There>) -> Self {
        self.own = hand.map(|hand| (hand.clone(), there.cloned()));
        self
    }

    /// Says what letting go does now, each time that it is something else, and `None` where nothing can go. It
    /// comes before the message of the block that takes it, so the program does what the sign says. Only needed
    /// when a [`Hand`](crate::list::Hand::effects) has several effects. It is `None`, too, where the program
    /// has said what happens with [`There::says`] or [`There::rests`]: only the program knows that.
    #[must_use]
    pub fn on_effect(mut self, message: impl Fn(Option<Effect>) -> Message + 'a) -> Self {
        self.on_effect = Some(Box::new(message));
        self
    }

    /// Whether the window shows that sign, and what the pointer may do. It does without a call. With `false` the
    /// blocks show what they can on their own, for a program that has a sign of its own, and [`on_effect`](Self::on_effect) goes on.
    #[must_use]
    pub fn drag_sign(mut self, sign: bool) -> Self {
        self.sign = sign;
        self
    }
}

pub(crate) fn name(id: window::Id) -> Id {
    Id::from(format!("rcubes.window.{id}"))
}

/// Runs an operation in one window. iced runs its operations in all windows, so a focus meant for
/// one would leave the others, or go to the same id there. The window needs [`Window::id`].
///
/// ```no_run
/// # use iced_core::{widget::operation::focusable::focus, window};
/// # fn give(window: window::Id) -> iced_runtime::Task<()> {
/// rcubes::focus::within(window, focus("name".into()))
/// # }
/// ```
pub fn within<T: Send + 'static>(
    window: window::Id,
    operation: impl Operation<T> + 'static,
) -> Task<T> {
    iced_runtime::task::widget(scope(name(window), operation))
}

/// Runs an operation over the content and over what lies above it in an overlay of iced, in this
/// order, as iced does with the operations of a program.
pub(crate) fn everywhere<Message, Renderer: iced_core::Renderer>(
    content: &mut Element<'_, Message, Renderer>,
    tree: &mut Tree,
    place: (Layout<'_>, Size),
    renderer: &Renderer,
    operation: &mut dyn Operation,
) {
    let widget = content.as_widget_mut();
    widget.operate(tree, place.0, renderer, operation);
    above(content, tree, place, renderer, |above, layout| {
        above.operate(layout, renderer, operation);
    });
}

/// Does something with what lies above the content in an overlay of iced. Says whether there is anything.
pub(crate) fn above<Message, Renderer: iced_core::Renderer>(
    content: &mut Element<'_, Message, Renderer>,
    tree: &mut Tree,
    (layout, window): (Layout<'_>, Size),
    renderer: &Renderer,
    work: impl FnOnce(&mut overlay::Nested<'_, Message, Theme, Renderer>, Layout<'_>),
) -> bool {
    let content = content.as_widget_mut();
    let all = Rectangle::with_size(window);
    let Some(above) = content.overlay(tree, layout, renderer, &all, Vector::ZERO) else {
        return false;
    };
    let mut above = overlay::Nested::new(above);
    let node = above.layout(renderer, window);
    work(&mut above, Layout::new(&node));
    true
}

/// All stops as they are now.
fn look<Message, Renderer: iced_core::Renderer>(
    content: &mut Element<'_, Message, Renderer>,
    tree: &mut Tree,
    place: (Layout<'_>, Size),
    renderer: &Renderer,
) -> Survey {
    Survey::of(&mut |operation| everywhere(content, tree, place, renderer, operation))
}

/// Moves the focus into areas and back, and the caret with it.
fn settle<Message, Renderer: iced_core::text::Renderer>(
    state: &mut State,
    content: &mut Element<'_, Message, Renderer>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
) -> bool {
    let caret = caret::of::<Renderer::Paragraph>(tree);
    let place = (layout, state.size);
    let moved = state.settle(crate::clock::now(), caret, &mut |operation| {
        everywhere(content, tree, place, renderer, operation);
    });
    if let Some(caret) = state.caret.take() {
        caret::set::<Renderer::Paragraph>(tree, caret);
    }
    moved
}

/// Tells a screen reader what the sign shows.
fn tell(watch: &Watch, words: Option<&Words>, operation: &mut dyn Operation) {
    let Some(shown) = &watch.shown else {
        return;
    };
    let sign = Sign {
        shown,
        words,
        look: None,
        looks: mouse::Interaction::None,
    };
    let info = Info::new(Role::Status, sign.told());
    let at = Rectangle::new(shown.at, Size::ZERO);
    access::report(operation, None, at, &info, false);
}

/// Something that had the focus.
#[derive(Debug, Clone)]
struct Place {
    area: Option<u64>,
    who: Who,
    column: Option<Id>,
    nth: usize,
    /// What stands there gave the focus up by itself and does not want it back.
    left: bool,
    /// Where somebody wrote in it.
    caret: Option<Caret>,
    /// Where the work was, when this stands beside it.
    work: Option<Box<Place>>,
}

impl Place {
    fn of(zone: &Zone, seen: &Seen) -> Self {
        Self {
            area: zone.key,
            who: seen.who.clone(),
            column: seen.column.clone(),
            nth: seen.nth,
            left: false,
            caret: None,
            work: None,
        }
    }
}

struct Open {
    key: u64,
    before: Option<Place>,
}

/// Whether a key led somewhere within a control. Some controls keep that place in the program, so it
/// is known only when the view was built anew.
#[derive(Clone, Copy, PartialEq)]
enum Led {
    No,
    Key,
    Anew,
}

/// What the window keeps while the view is built anew.
struct State {
    /// The view was built anew, so areas may have come or gone.
    stale: bool,
    led: Led,
    /// The areas, from the bottom to the top.
    open: Vec<Open>,
    guard: Option<Guard>,
    held: Held,
    /// The guard of the area on top, to begin again.
    unasked: Option<std::time::Duration>,
    /// The last click. Tab goes on from there, as in Windows.
    clicked: Option<Point>,
    /// Where the focus was before it went to something beside the work.
    work: Option<Place>,
    /// Where the focus is while it is in a column.
    beside: Option<Place>,
    /// Where the work was when a finger went down. Some take the focus only when it is lifted.
    touched: Option<Place>,
    /// What had the focus before a click that opened an area at once. The field gives it up by itself before
    /// the area is there.
    pressed: Option<Place>,
    /// The column that knows that something opened from it has the focus.
    holds: Option<Id>,
    /// The wizards with the area that each is in, and the steps that they showed.
    wizards: Vec<(Option<u64>, u64, u64)>,
    /// Where the caret goes in the field that got the focus back.
    caret: Option<Caret>,
    /// The size of the window.
    size: Size,
    /// The fields have to hear of undo and their menu, and whether they ever did.
    tells: bool,
    told: bool,
    /// What is dragged.
    watch: Watch,
}

impl State {
    /// Notes where the work is, before the focus may leave it for something beside it. Without a focus
    /// it is the main part between columns.
    fn note(&mut self, survey: &Survey) {
        if let Some((zone, seen)) = survey.focused() {
            if !seen.aside {
                self.work = Some(Place::of(zone, seen));
            }
        } else if self.work.is_none() {
            let zone = survey.active();
            self.work = zone.home().map(|home| Place::of(zone, home));
        }
    }

    /// How to find what has the focus again.
    fn had(&self, focused: Option<(&Zone, &Seen)>, caret: Option<Caret>) -> Option<Place> {
        focused.map(|(zone, seen)| Place {
            caret,
            work: self.work.clone().filter(|_| seen.aside).map(Box::new),
            ..Place::of(zone, seen)
        })
    }

    /// Follows the focus to where it is now. Only beside the work the way back is needed.
    fn follow(&mut self, now: Option<(&Zone, &Seen)>) {
        if !now.is_some_and(|(_, seen)| seen.aside) {
            self.work = None;
        }
        let in_column = now.filter(|(_, seen)| seen.column.is_some());
        self.beside = in_column.map(|(zone, seen)| Place::of(zone, seen));
    }

    /// The window itself leads the focus there.
    fn lead(&mut self, survey: &Survey, to: &Seen) {
        if to.aside {
            self.note(survey);
        }
        self.follow(Some((survey.active(), to)));
    }

    /// Escape leads out of a column, back to the work. A text field uses the key only to give up the
    /// focus, and then nothing would have it.
    fn leave_column(&mut self, used: bool, run: Run<'_>) -> bool {
        let survey = Survey::of(run);
        let zone = survey.active();
        let focused = zone.focused().map(|at| &zone.stops[at]);
        let in_column =
            focused.map_or(self.beside.is_some(), |stop| stop.column.is_some() && !used);
        let leaves = in_column || focused.is_none() && self.work.is_some();
        if !leaves || survey.records {
            return false;
        }
        let work = self.work.take().filter(|place| place.area == zone.key);
        let back = work.and_then(|place| again(zone, &place));
        let to = back.or(zone.home());
        // A main part that has nothing for the focus gets the keys without one.
        if to.is_some() || in_column {
            self.beside = None;
            walk::give(to.map(|to| to.at), false, run);
        }
        to.is_some() || in_column
    }

    /// Where the focus goes on when it was at this place and the view changed since.
    fn back<'a>(&mut self, zone: &'a Zone, mut place: Place) -> Option<&'a Seen> {
        let work = place.work.take().map(|work| *work);
        let near = || nearest(zone, &place);
        let there = again(zone, &place).or_else(near);
        if let Some(seen) = there.filter(|_| !place.left) {
            self.caret = place.caret.filter(|_| seen.who == place.who);
            self.follow(Some((zone, seen)));
            self.work = work;
            return Some(seen);
        }
        // It stood beside the work and is gone.
        let work = work.and_then(|work| again(zone, &work));
        work.or_else(|| place.column.and_then(|_| zone.home()))
    }

    /// Tells the columns when something that was opened from one has the focus, or no more.
    fn hold(&mut self, run: Run<'_>) {
        let mut top = self.open.last();
        let mut holds = None;
        // Two that opened each other in turn would else lead round for ever.
        for _ in 0..self.open.len() {
            let Some(before) = top.and_then(|open| open.before.as_ref()) else {
                break;
            };
            holds.clone_from(&before.column);
            if holds.is_some() {
                break;
            }
            let below = |open: &&Open| Some(open.key) == before.area;
            top = self.open.iter().find(below);
        }
        if holds != self.holds {
            self.holds.clone_from(&holds);
            run(&mut Holds(holds));
        }
    }

    /// Where the focus goes because a wizard shows another step. One below an area waits until that is
    /// gone.
    fn turn<'a>(&mut self, survey: &'a Survey) -> Option<&'a Seen> {
        let before = std::mem::take(&mut self.wizards);
        let mut to = None;
        for wizard in &survey.wizards {
            let area = survey.area(wizard);
            let now = (area, wizard.who, wizard.step);
            let same = |old: &&(_, _, _)| (old.0, old.1) == (area, wizard.who);
            let old = before.iter().find(same);
            let old = old.copied().unwrap_or(now);
            if old != now && survey.is_active(wizard) {
                to = survey.turned(wizard).or(to);
                self.wizards.push(now);
            } else {
                self.wizards.push(old);
            }
        }
        to
    }

    /// Looks which areas came and went, and moves the focus into them and back. Says whether it
    /// did. The caret is that of the field with the focus.
    fn settle(&mut self, now: Instant, caret: Option<Caret>, run: Run<'_>) -> bool {
        let survey = Survey::of(run);
        // Until that closes the focus is nowhere, and is not lost.
        self.stale = survey.has_keys;
        if survey.has_keys {
            return false;
        }
        if let Some((zone, seen)) = survey.focused().filter(|(_, seen)| seen.passes) {
            let same = |stop: &&Seen| !stop.passes && stop.who == seen.who;
            if let Some(to) = zone.stops.iter().find(same) {
                // The areas come next, once the focus is where it belongs.
                self.stale = true;
                walk::give(Some(to.at), false, run);
                return true;
            }
        }
        let areas: Vec<_> = survey.areas().iter().filter_map(|area| area.key).collect();
        let was = self.open.last().map(|open| open.key);
        let mut back = None;
        while let Some(open) = self.open.pop_if(|open| !areas.contains(&open.key)) {
            back = open.before;
        }
        self.open.retain(|open| areas.contains(&open.key));
        let focused = survey.focused();
        // What had the focus in a column may have gone in the same step.
        let gone = self.beside.take().filter(|_| focused.is_none());
        let gone = gone.map(|place| Place {
            work: self.work.clone().map(Box::new),
            ..place
        });
        let pressed = self.pressed.take();
        let mut before = self.had(focused, caret);
        before = before.or(pressed);
        before = before.or_else(|| gone.clone());
        let heir = survey.heir().filter(|_| focused.is_none());
        before = before.or_else(|| heir.map(|(zone, seen)| Place::of(zone, seen)));
        for key in areas {
            if self.open.iter().any(|open| open.key == key) {
                continue;
            }
            // One question after the other: the second gives back what the first one took.
            let other = before.take_if(|place| place.area != Some(key));
            let before = other.or(back.take());
            self.open.push(Open { key, before });
        }
        self.hold(run);

        let active = survey.active();
        if let Some(to) = self.turn(&survey) {
            if active.key != was {
                self.unasked = active.unasked;
                self.guard = None;
            }
            self.clicked = None;
            self.follow(Some((active, to)));
            walk::give(Some(to.at), false, run);
            return true;
        }
        if active.key == was {
            // Below an area nothing keeps the focus.
            let stray = survey.focused().is_some_and(|(zone, _)| zone.key != was);
            if stray {
                walk::give(None, false, run);
                return true;
            }
            if focused.is_some() {
                self.follow(focused);
                return false;
            }
            if let Some((_, seen)) = heir.filter(|(zone, _)| zone.key == active.key) {
                self.follow(heir);
                walk::hand(Some(seen.at), false, run);
                return true;
            }
            let work = self.work.take().filter(|place| place.area == active.key);
            let to = if let Some(gone) = gone.filter(|place| place.area == active.key) {
                // Nobody led the focus away, so nothing scrolls.
                let to = self.back(active, gone);
                walk::hand(to.map(|to| to.at), false, run);
                to
            } else {
                // What had the focus beside the work is gone.
                let to = work.and_then(|place| again(active, &place));
                if let Some(to) = to {
                    walk::give(Some(to.at), false, run);
                }
                to
            };
            return to.is_some();
        }
        self.work = None;
        self.unasked = active.unasked;
        self.guard = self.unasked.map(|pause| Guard::new(pause, now));
        self.clicked = None;
        let back = back.filter(|place| place.area == active.key);
        let mut still = false;
        let to = if let Some(at) = active.focused() {
            self.follow(Some((active, &active.stops[at])));
            Some(&active.stops[at])
        } else {
            still = back.as_ref().is_some_and(|place| place.column.is_some());
            let to = back.and_then(|place| self.back(active, place));
            to.or(active.first().filter(|_| active.key.is_some()))
        };
        let give = if still { walk::hand } else { walk::give };
        give(to.map(|to| to.at), false, run);
        true
    }

    /// What the window does with an event before its content sees it. Says whether it was used.
    fn before(&mut self, event: &Event, now: Instant, run: Run<'_>) -> bool {
        if matches!(event, Event::Window(window::Event::Focused)) {
            // Until now the keys went to another window.
            self.guard = self.unasked.map(|pause| Guard::new(pause, now));
        }
        let late = self.held.is_late(event, run);
        if let Some(guard) = &mut self.guard
            && guard::answers(event)
        {
            if guard.ignores(now) {
                self.held.forget();
                return true;
            }
            if !late {
                self.guard = None;
            }
        }
        if late {
            return true;
        }
        if let Some((arrow, held)) = arrows::pressed(event) {
            let survey = Survey::of(run);
            if survey.records {
                return false;
            }
            let to = survey.active().toward(arrow);
            if let Some(to) = to.filter(|_| !held) {
                self.lead(&survey, to);
                walk::give(Some(to.at), false, run);
            }
            return to.is_some();
        }
        let Some(pressed) = letters::pressed(event) else {
            return false;
        };
        let survey = Survey::of(run);
        if survey.records {
            return false;
        }
        let Some((to, press)) = survey.active().reached(pressed) else {
            return false;
        };
        let repeat = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed { repeat: true, .. })
        );
        if !repeat {
            self.lead(&survey, to);
            run(&mut Ask::default());
            walk::give(Some(to.at), press, run);
        }
        true
    }

    /// Tab and Shift+Tab, when nothing in the content used them.
    fn walk(&mut self, back: bool, run: Run<'_>) -> bool {
        let survey = Survey::of(run);
        let clicked = self.clicked.take();
        let zone = survey.active();
        let stops = &zone.stops;
        let focused = zone.focused();
        let from = focused.or_else(|| clicked.and_then(|point| survey.under(point)));
        let to = zone.after(from, back);
        if let (Some(from), Some(to)) = (focused, to) {
            let from = &stops[from];
            let round = if back {
                to.at >= from.at
            } else {
                to.at <= from.at
            };
            if round && from.column.is_some() && from.column == to.column {
                // There is nothing but this column. The keys go to the main part all the same.
                self.follow(None);
                walk::give(None, false, run);
                return true;
            }
        }
        if let Some(to) = to {
            self.lead(&survey, to);
            walk::give(Some(to.at), false, run);
        }
        to.is_some()
    }
}

/// Finds something again: at its old number if it is still there, else wherever it is now.
fn again<'a>(zone: &'a Zone, place: &Place) -> Option<&'a Seen> {
    // What stands in another column is not the same, whatever its label is.
    let same = |stop: &&Seen| stop.who == place.who && stop.column == place.column;
    let old = |stop: &&Seen| same(stop) && stop.nth == place.nth;
    let nameless = place.who == Who::Field(None);
    let new = || zone.stops.iter().find(same).filter(|_| !nameless);
    zone.stops.iter().find(old).or_else(new)
}

/// What is at a place of a column now, or closest to it. Nothing when the column does not stand.
fn nearest<'a>(zone: &'a Zone, place: &Place) -> Option<&'a Seen> {
    let column = place.column.as_ref()?;
    let there = zone.stops.iter();
    let there = there.filter(|stop| stop.column.as_ref() == Some(column));
    there.min_by_key(|stop| stop.nth.abs_diff(place.nth))
}

/// Escape alone. What a held one closed, its repeats do not leave, too.
fn escape(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Escape),
            modifiers,
            repeat: false,
            ..
        }) if modifiers.is_empty()
    )
}

/// Whether a key may be one that shows the letters of a ribbon or leads into a menu bar.
fn shows_letters(event: &Event) -> bool {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return false;
    };
    matches!(key, Key::Named(Named::Alt | Named::F10)) || letters::held(*modifiers)
}

/// Tab as `false`, Shift+Tab as `true`.
pub(crate) fn tab(event: &Event) -> Option<bool> {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return None;
    };
    let alone = (*modifiers - Modifiers::SHIFT).is_empty();
    (*key == Key::Named(Named::Tab) && alone).then_some(modifiers.shift())
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Window<'_, Message, Renderer>
where
    Renderer: iced_core::text::Renderer<Font = Font>,
{
    pass_on!(children, size, draw);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            stale: true,
            led: Led::No,
            open: Vec::new(),
            guard: None,
            held: Held::default(),
            unasked: None,
            clicked: None,
            work: None,
            beside: None,
            touched: None,
            pressed: None,
            holds: None,
            wizards: Vec::new(),
            caret: None,
            size: Size::ZERO,
            tells: true,
            told: false,
            watch: Watch::default(),
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        state.stale = true;
        state.tells = true;
        if state.led == Led::Key {
            state.led = Led::Anew;
        }
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        tree.state.downcast_mut::<State>().size = limits.max();
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let (child, content) = (&mut tree.children[0], &mut self.content);
        if !self.leads {
            operation.container(self.id.as_ref(), layout.bounds());
            operation.traverse(&mut |operation| {
                let content = content.as_widget_mut();
                content.operate(child, layout, renderer, operation);
            });
            if self.sign {
                tell(&state.watch, self.words.as_ref(), operation);
            }
            return;
        }
        if state.stale {
            // A program may give the focus to something in an area that is just opening. What had
            // it before has to be known by then.
            settle(state, content, child, layout, renderer);
        }
        // iced itself goes on with what lies in the overlay.
        operation.container(self.id.as_ref(), layout.bounds());
        // It may give the focus to something beside the work.
        let place = (layout, state.size);
        let before = look(content, child, place, renderer);
        // Who only takes it away from there does not end the work.
        let from_beside = |(_, seen): (&Zone, &Seen)| seen.aside && seen.column.is_none();
        let work = state.work.clone();
        let work = work.filter(|_| before.focused().is_none_or(from_beside));
        state.note(&before);
        operation.traverse(&mut |operation| {
            let content = content.as_widget_mut();
            content.operate(child, layout, renderer, operation);
        });
        let after = look(content, child, place, renderer);
        state.follow(after.focused());
        if after.focused().is_none() {
            state.work = work;
        }
        if self.sign {
            tell(&state.watch, self.words.as_ref(), operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let event = &*crate::focus::keypad::meant(event);
        let state = tree.state.downcast_mut::<State>();
        let child = &mut tree.children[0];
        let content = &mut self.content;
        let now = crate::clock::now();
        let place = (layout, state.size);
        if self.leads && state.stale && settle(state, content, child, layout, renderer) {
            shell.request_redraw();
        }
        let mut run = |operation: &mut dyn Operation| {
            everywhere(content, child, place, renderer, operation);
        };
        if self.leads && state.led == Led::Anew {
            state.led = Led::No;
            walk::follow(&mut run);
        }
        // What is laid out late, such as a row of a list, may have come without a new view.
        let asks = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
        );
        let says = self.fields.undo.is_some() || self.fields.menu.is_some();
        if (std::mem::take(&mut state.tells) || asks) && (says || state.told) {
            state.told = says;
            Tell::all(&self.fields, &mut run);
        }
        if self.leads && shows_letters(event) {
            walk::Cover::tell(&mut run);
        }
        if self.leads && !shell.is_event_captured() && state.before(event, now, &mut run) {
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        let clicked = match event {
            _ if !self.leads => None,
            Event::Mouse(mouse::Event::ButtonPressed(_)) => Some(cursor.position()),
            Event::Touch(touch::Event::FingerPressed { position, .. }) => Some(Some(*position)),
            _ => None,
        };
        let one = self.leads.then(|| One::before(event, &mut run)).flatten();
        let mut before = None;
        if clicked.is_some() {
            let survey = Survey::of(&mut run);
            state.note(&survey);
            let caret = caret::of::<Renderer::Paragraph>(child);
            before = state.had(survey.focused(), caret);
        }
        content.as_widget_mut().update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        if let Some(clicked) = clicked {
            state.clicked = clicked;
            state.guard = None;
            if let Some(one) = one
                && one.after(&mut |operation| {
                    everywhere(content, child, place, renderer, operation);
                })
            {
                // Who has lost it says so with the next event.
                shell.request_redraw();
            }
            let work = state.work.clone();
            let survey = look(content, child, place, renderer);
            state.follow(survey.focused());
            let is_open = |area: &Zone| state.open.iter().any(|open| Some(open.key) == area.key);
            let opened = !survey.areas().iter().all(is_open);
            state.pressed = before.filter(|_| opened);
            state.touched = work.filter(|_| matches!(event, Event::Touch(_)));
        }
        if matches!(event, Event::Touch(touch::Event::FingerLifted { .. }))
            && let Some(work) = state.touched.take()
        {
            let survey = look(content, child, place, renderer);
            if survey.focused().is_some_and(|(_, seen)| seen.aside) {
                state.work.get_or_insert(work);
                state.follow(survey.focused());
            }
        }
        if self.leads && escape(event) {
            let mut run = |operation: &mut dyn Operation| {
                everywhere(content, child, place, renderer, operation);
            };
            if state.leave_column(shell.is_event_captured(), &mut run) {
                shell.capture_event();
                shell.request_redraw();
            }
        }
        if matches!(
            event,
            Event::Mouse(mouse::Event::WheelScrolled { .. }) | Event::Touch(_)
        ) {
            // Somebody looks elsewhere.
            state.led = Led::No;
        }
        if self.leads && walk::goes(event) && shell.is_event_captured() {
            state.led = Led::Key;
            walk::follow(&mut |operation| everywhere(content, child, place, renderer, operation));
        }
        // A field of several lines that somebody writes in may be higher than the page around it shows.
        // Only one whose caret has just moved tells its place.
        if self.leads
            && matches!(event, Event::Window(window::Event::RedrawRequested(_)))
            && shell.input_method().is_enabled()
        {
            walk::follow(&mut |operation| everywhere(content, child, place, renderer, operation));
        }
        if let Some(back) = tab(event)
            && self.leads
            && !shell.is_event_captured()
        {
            let mut run = |operation: &mut dyn Operation| {
                everywhere(content, child, place, renderer, operation);
            };
            if state.walk(back, &mut run) {
                shell.capture_event();
                shell.request_redraw();
            }
        }
        // Only now it can be told from a control that goes with the next view.
        if let Some(beside) = &mut state.beside {
            beside.left = look(content, child, place, renderer).focused().is_none();
        }
        state.watch.hidden = !self.sign;
        state.watch.own.clone_from(&self.own);
        if (self.sign || self.on_effect.is_some())
            && state.watch.after(event, &mut |operation| {
                everywhere(content, child, place, renderer, operation);
            })
        {
            shell.request_redraw();
            if let Some((tell, effect)) = self.on_effect.as_ref().zip(state.watch.news()) {
                shell.publish(tell(effect));
            }
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if let Some(shown) = &tree.state.downcast_ref::<State>().watch.shown
            && self.sign
        {
            return shown.looks();
        }
        let content = self.content.as_widget();
        content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let content = self.content.as_widget_mut();
        let above = content.overlay(&mut tree.children[0], layout, renderer, viewport, moved);
        let id = self.id.as_ref();
        let State { held, watch, .. } = tree.state.downcast_mut::<State>();
        let leads = self.leads;
        let above = above.map(|above| {
            let above = Above {
                above,
                id,
                held,
                leads,
            };
            overlay::Element::new(Box::new(above))
        });
        watch.hidden = !self.sign;
        if self.sign || self.on_effect.is_some() {
            Top::over(above, watch, self.words.as_ref())
        } else {
            above
        }
    }
}

impl<'a, Message, Renderer> From<Window<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::text::Renderer<Font = Font> + 'a,
{
    fn from(window: Window<'a, Message, Renderer>) -> Self {
        Self::new(window)
    }
}

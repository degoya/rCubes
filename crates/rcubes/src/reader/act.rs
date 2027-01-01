//! Does in a window what a screen reader wishes, as the keyboard or the pointer would do it. So nothing can be done
//! that a person could not do, and the program gets the same messages.

use std::any::Any;

use accesskit::{Action, ActionData, ActionRequest};
use iced_core::keyboard::{self, Key, Location, Modifiers, key, key::Named};
use iced_core::mouse::{self, Button, Cursor, Interaction};
use iced_core::widget::{Id, Operation};
use iced_core::{Clipboard, Event, Point, Rectangle, Shell, input_method};

use super::collect::Found;
use super::live::View;
use super::tree::{ids, takes_click};
use crate::access::{AsksRow, Node, Role, RowWish};
use crate::focus;

/// Finds it once more. What is gone, cannot be used or lies behind a dialog is not there.
fn find<Message, Renderer: iced_core::Renderer>(
    wish: &ActionRequest,
    view: &mut View<'_, '_, Message, Renderer>,
) -> Option<Target> {
    let found = view.found();
    let at = ids(&found).iter().position(|id| *id == wish.target_node)?;
    let one = &found[at];
    if one.info.state.disabled {
        return None;
    }
    let one = found.get(at)?.clone();
    let mut around = Vec::new();
    let mut parent = one.parent;
    while let Some(at) = parent {
        around.push(found[at].clone());
        parent = found[at].parent;
    }
    let clear = one.seen.and_then(|seen| clear(seen, &found[at + 1..]));
    Some(Target { one, around, clear })
}

/// Where a click on it meets nothing else: neither what stands in it nor what lies over it, which is told behind it.
fn clear(seen: Rectangle, behind: &[Found]) -> Option<Point> {
    const DOWN: [f32; 3] = [0.5, 0.25, 0.75];
    const ACROSS: [f32; 5] = [0.5, 0.25, 0.75, 0.1, 0.9];
    let covers = |one: &&Found| {
        let gives_notice = matches!(one.info.role, Role::Status | Role::Dialog);
        one.stop.is_some() || takes_click(&one.info) || gives_notice
    };
    let others: Vec<Rectangle> = behind
        .iter()
        .filter(covers)
        .filter_map(|one| one.seen)
        .collect();
    let places = DOWN.iter().flat_map(|down| {
        ACROSS.iter().map(move |across| {
            Point::new(seen.x + seen.width * across, seen.y + seen.height * down)
        })
    });
    let mut free = places.filter(|at| !others.iter().any(|other| other.contains(*at)));
    free.next()
}

/// What a wish is about.
struct Target {
    one: Found,
    /// What it belongs to, and what that belongs to.
    around: Vec<Found>,
    clear: Option<Point>,
}

/// Where a part of a text is that shall be seen. Nothing else can be done with it, the field around it takes the rest.
#[cfg(feature = "rich")]
fn part<Message, Renderer: iced_core::Renderer>(
    wish: &ActionRequest,
    view: &mut View<'_, '_, Message, Renderer>,
) -> Option<(Rectangle, Option<usize>)> {
    if wish.action != Action::ScrollIntoView {
        return None;
    }
    let found = view.found();
    let mut fields = found.iter().zip(ids(&found));
    fields.find_map(|(one, id)| {
        let parts = &one.parts.as_ref()?.found;
        let own = super::text::ids(parts, id);
        let at = own.iter().position(|id| *id == wish.target_node)?;
        Some(parts[at].inside)
    })
}

/// What became of a wish.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Done {
    /// The content got no events, so what stands there is as it was.
    Quietly,
    /// The content got events, after which its layout may be old.
    Sent,
    /// It scrolls into sight. Where it can be pressed is known with the next picture.
    Later,
    /// It got a step, and the next one goes from what the program makes of that.
    Goes(Way),
}

/// How a slider gets to a number, with one key for each picture, because the program answers in between.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Way {
    before: f64,
    /// Whether the number shall grow.
    grows: bool,
    /// The keys go the other way round there.
    turned: bool,
    left: u32,
}

/// A way with more steps is left off there.
const STEPS: u32 = 1000;

/// Does one of them.
pub fn carry_out<Message, Renderer: iced_core::Renderer>(
    wish: &ActionRequest,
    way: Option<Way>,
    held: Modifiers,
    view: &mut View<'_, '_, Message, Renderer>,
    clipboard: &mut dyn Clipboard,
    shell: &mut Shell<'_, Message>,
) -> Done {
    let Some(target) = find(wish, view) else {
        #[cfg(feature = "rich")]
        if let Some((place, scroll)) = part(wish, view) {
            let mut hand = Hand {
                view,
                clipboard,
                shell,
                sent: false,
                held,
            };
            hand.scroll(place, scroll);
        }
        return Done::Quietly;
    };
    let mut hand = Hand {
        view,
        clipboard,
        shell,
        sent: false,
        held,
    };
    let one = target.one.clone();
    let role = one.info.role;
    let open = one.info.state.expanded;
    if one.has_parts() && wish.action == Action::SetValue {
        return Done::Quietly;
    }
    match (wish.action, &wish.data) {
        (Action::Click, _) => return hand.press(&target, None),
        (Action::Expand, _) if open == Some(false) => {
            return hand.press(&target, Some(true));
        }
        (Action::Collapse, _) if open == Some(true) => {
            return hand.press(&target, Some(false));
        }
        (Action::Focus, _) => hand.lead(&one, false),
        (Action::ScrollIntoView, _) => hand.scroll(one.inside.0, one.inside.1),
        (Action::Increment, _) if role == Role::Slider => hand.key(&one, Named::ArrowUp),
        (Action::Decrement, _) if role == Role::Slider => hand.key(&one, Named::ArrowDown),
        (Action::SetValue, Some(ActionData::NumericValue(to))) if role == Role::Slider => {
            return hand.slide(&one, *to, way);
        }
        (Action::SetValue, Some(ActionData::Value(words))) if role == Role::Field => {
            hand.write(&one, words, true);
        }
        (Action::ReplaceSelectedText, Some(ActionData::Value(words))) if role == Role::Field => {
            hand.write(&one, words, false);
        }
        _ => {}
    }
    hand.done()
}

struct Hand<'h, 'a, 'b, 's, Message, Renderer> {
    view: &'h mut View<'a, 'b, Message, Renderer>,
    clipboard: &'h mut dyn Clipboard,
    shell: &'h mut Shell<'s, Message>,
    sent: bool,
    /// The keys for the reader that somebody holds while it does this. They shall not change what a click does.
    held: Modifiers,
}

impl<Message, Renderer: iced_core::Renderer> Hand<'_, '_, '_, '_, Message, Renderer> {
    fn run(&mut self, work: impl FnOnce(&mut dyn FnMut(&mut dyn Operation))) {
        let view = &mut *self.view;
        work(&mut |operation| {
            focus::everywhere(
                view.content,
                view.tree,
                (view.layout, view.size),
                view.renderer,
                operation,
            );
        });
    }

    /// Presses it, or clicks where it is seen. A row is chosen, opened or closed by its list.
    fn press(&mut self, target: &Target, opens: Option<bool>) -> Done {
        let Target { one, around, clear } = target;
        let row = match (one.info.role, opens) {
            (Role::Row, _) => Some(one),
            // The sign stands in a cell and is about its row.
            (Role::GridCell, Some(_)) => around.iter().find(|one| one.info.role == Role::Row),
            _ => None,
        };
        let wish = opens.map_or(RowWish::Choose, RowWish::Turn);
        if let Some(row) = row
            && self.ask(row, wish)
        {
            let list = around.iter().find(|one| one.stop.is_some());
            if let Some(list) = list.filter(|one| !one.focused) {
                self.lead(list, false);
            }
            // It does so with the next event, whatever that is.
            self.send(&[modifiers(Modifiers::empty())]);
            return self.done();
        }
        if one.presses {
            self.lead(one, true);
            return self.done();
        }
        if !takes_click(&one.info) {
            return self.done();
        }
        if one.seen.is_none() {
            self.scroll(one.inside.0, one.inside.1);
            return Done::Later;
        }
        if let Some(at) = clear {
            self.click(*at);
        }
        self.done()
    }

    /// Tells the list that this is about that row. Whether there is such a list.
    fn ask(&mut self, row: &Found, wish: RowWish) -> bool {
        let mut asks = Asks {
            row,
            wish,
            is_it: false,
            done: false,
        };
        self.run(|run| run(&mut asks));
        asks.done
    }

    /// One step to the number. `way` is how it went so far.
    fn slide(&mut self, one: &Found, to: f64, way: Option<Way>) -> Done {
        let Some(amount) = one.info.state.amount.filter(|_| to.is_finite()) else {
            return Done::Quietly;
        };
        let now = amount.now;
        let gap = to.clamp(amount.low, amount.high) - now;
        let grows = gap > 0.0;
        if gap.abs() <= amount.step * 0.5 {
            return Done::Quietly;
        }
        let mut next = Way {
            before: now,
            grows,
            turned: false,
            left: STEPS,
        };
        if let Some(way) = way {
            let stands = now.total_cmp(&way.before).is_eq();
            let went_on = !stands && (now > way.before) == way.grows;
            // At an end the wrong key does nothing.
            let at_end = now <= amount.low || now >= amount.high;
            let is_over = way.turned || stands && !at_end;
            if way.left == 0 || went_on && grows != way.grows || !went_on && is_over {
                // The program does not take it, or has no nearer number.
                return Done::Quietly;
            }
            next.turned = way.turned || !went_on;
            next.left = way.left - 1;
        }
        let up = grows != next.turned;
        self.key(one, if up { Named::ArrowUp } else { Named::ArrowDown });
        self.done();
        Done::Goes(next)
    }

    fn done(&mut self) -> Done {
        if !self.sent {
            return Done::Quietly;
        }
        if !self.held.is_empty() {
            self.send(&[modifiers(self.held)]);
        }
        Done::Sent
    }

    /// Gives it the focus, and presses it as its letter does.
    fn lead(&mut self, one: &Found, press: bool) {
        if let Some(stop) = one.stop {
            self.run(|run| focus::give(Some(stop), press, run));
        }
    }

    /// Scrolls until a place is in sight. A list then builds other rows.
    fn scroll(&mut self, place: Rectangle, scroll: Option<usize>) {
        self.run(|run| focus::show(place, scroll, run));
        self.shell.invalidate_layout();
    }

    fn key(&mut self, one: &Found, key: Named) {
        self.lead(one, false);
        self.send(&[pressed(Key::Named(key), Modifiers::empty())]);
    }

    /// Writes into a field, over all that is there or over what is selected.
    fn write(&mut self, one: &Found, words: &str, all: bool) {
        // Else the caret would leave its place.
        if !one.focused {
            self.lead(one, false);
        }
        if all {
            // A field looks at what it heard of the modifiers before.
            self.send(&[
                modifiers(Modifiers::COMMAND),
                pressed(Key::Character("a".into()), Modifiers::COMMAND),
                modifiers(Modifiers::empty()),
            ]);
        }
        // As iced does it with keys and with what is pasted.
        let has_lines = one.info.state.multiline;
        let takes = |one: &char| !one.is_control() || has_lines && matches!(one, '\n' | '\t');
        let words: String = words.chars().filter(takes).collect();
        self.send(&[if words.is_empty() {
            pressed(Key::Named(Named::Backspace), Modifiers::empty())
        } else {
            Event::InputMethod(input_method::Event::Commit(words))
        }]);
    }

    fn click(&mut self, at: Point) {
        self.send_at(
            &[
                Event::Mouse(mouse::Event::CursorMoved { position: at }),
                Event::Mouse(mouse::Event::ButtonPressed(Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(Button::Left)),
            ],
            Cursor::Available(at),
        );
    }

    fn send(&mut self, events: &[Event]) {
        self.send_at(events, Cursor::Unavailable);
    }

    /// Sends events as iced does: first all of them to what lies above, then what that left to the content.
    fn send_at(&mut self, events: &[Event], cursor: Cursor) {
        if !std::mem::replace(&mut self.sent, true) && !self.held.is_empty() {
            self.send(&[modifiers(Modifiers::empty())]);
        }
        let view = &mut *self.view;
        let mut messages = Vec::new();
        for event in events {
            let mut shell = Shell::new(&mut messages);
            let mut below = cursor;
            // Anew for each event, because the one before may have closed what lay above.
            focus::over(
                view.content,
                view.tree,
                (view.layout, view.size),
                view.renderer,
                |above, layout| {
                    above.update(
                        event,
                        layout,
                        cursor,
                        view.renderer,
                        self.clipboard,
                        &mut shell,
                    );
                    if above.mouse_interaction(layout, cursor, view.renderer) != Interaction::None {
                        below = Cursor::Unavailable;
                    }
                },
            );
            if shell.is_event_captured() {
                continue;
            }
            view.content.as_widget_mut().update(
                view.tree,
                event,
                view.layout,
                below,
                view.renderer,
                self.clipboard,
                &mut shell,
                &Rectangle::with_size(view.size),
            );
        }
        // The event that goes on through the window is another one, so only what comes of these is passed on.
        for message in messages {
            self.shell.publish(message);
        }
        self.shell.invalidate_layout();
        self.shell.request_redraw();
    }
}

fn modifiers(held: Modifiers) -> Event {
    Event::Keyboard(keyboard::Event::ModifiersChanged(held))
}

/// Finds a row once more and tells its list what is wished.
struct Asks<'f> {
    row: &'f Found,
    wish: RowWish,
    /// The one that was told last.
    is_it: bool,
    done: bool,
}

impl Operation for Asks<'_> {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn custom(&mut self, _: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        if let Some(node) = state.downcast_ref::<Node>() {
            self.is_it = node.info == self.row.info && bounds == self.row.inside.0;
        } else if let Some(asks) = state.downcast_mut::<AsksRow>()
            && self.is_it
            && !self.done
        {
            asks.0 = Some(self.wish);
            self.done = true;
        }
    }
}

fn pressed(key: Key, modifiers: Modifiers) -> Event {
    let physical_key = match &key {
        Key::Character(_) => key::Physical::Code(key::Code::KeyA),
        _ => key::Physical::Unidentified(key::NativeCode::Unidentified),
    };
    Event::Keyboard(keyboard::Event::KeyPressed {
        modified_key: key.clone(),
        key,
        physical_key,
        location: Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    })
}

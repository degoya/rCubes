//! Any part of the window as a place for what is dragged out of a list.

#[cfg(test)]
mod tests;

use iced_core::keyboard::{self, Key, Modifiers, key::Named};
use iced_core::mouse::{self, Button};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Event, Layout, Rectangle, Shell, Theme, Widget, border, renderer, touch,
    window,
};

use super::Hand;
use crate::Element;
use crate::carry::{Effect, Here, Report};
use crate::focus::holds_focus;
use crate::theme::{Colors, EDGE, RADIUS, Rgb, Role};

/// How thick the edge is while something is over it.
const EDGE_WIDTH: f32 = 2.0;

/// Something that takes what is in a [`Hand`], made by [`goal`].
pub struct Goal<'a, Message, Renderer = iced_widget::Renderer> {
    content: Element<'a, Message, Renderer>,
    hand: Option<&'a Hand>,
    put: Message,
    does: Option<Box<dyn Fn(Effect) -> Message + 'a>>,
    here: Here,
    radius: f32,
    tint: Option<Rgb>,
}

/// The content takes what is dragged out of a list that [gives](super::List::gives), and `put` comes
/// when it is let go over it. The program empties the hand then, and [`Event::LetGo`](super::Event)
/// does not come. So a `LetGo` always means that it goes nowhere, whether it was let go beside every
/// goal or put back with Escape.
///
/// While it is over the content, that has an edge. Without a hand the content is as ever. Give the
/// hand only to a goal that can take what is on its way now.
///
/// Ctrl+V puts what was cut in the list, while something in the content has the keyboard.
pub fn goal<'a, Message, Renderer>(
    content: impl Into<Element<'a, Message, Renderer>>,
    hand: Option<&'a Hand>,
    put: Message,
) -> Goal<'a, Message, Renderer> {
    Goal {
        content: content.into(),
        hand,
        put,
        does: None,
        here: Here::default(),
        radius: RADIUS,
        tint: None,
    }
}

impl<Message, Renderer> Goal<'_, Message, Renderer> {
    /// The corners of the edge, such as those of the content.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// The colour of the edge instead of the accent. It is moved towards black or white until it can
    /// be seen.
    #[must_use]
    pub fn tint(mut self, tint: Rgb) -> Self {
        self.tint = Some(tint);
        self
    }
}

impl<'a, Message, Renderer> Goal<'a, Message, Renderer> {
    /// What it is called, for the sign at the pointer: "Copy to Pictures".
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.here.name = Some(name.into());
        self
    }

    /// What it can do with what is dragged, the usual first. Without it that is all that may be done with the
    /// [`Hand`]. The message comes for the one that somebody asked for with the keys of the system.
    #[must_use]
    pub fn effects(
        mut self,
        effects: impl IntoIterator<Item = Effect>,
        message: impl Fn(Effect) -> Message + 'a,
    ) -> Self {
        self.here.effects = effects.into_iter().collect();
        self.does = Some(Box::new(message));
        self
    }

    /// It does not take what is in the hand, and why, in the language of the program. The sign says so, and
    /// nothing can be let go here.
    #[must_use]
    pub fn refuses(mut self, reason: Option<impl Into<String>>) -> Self {
        self.here.refused = reason.map(|reason| Some(reason.into()));
        self
    }

    /// Whether it takes this.
    fn takes(&self, hand: &Hand) -> bool {
        self.here.refused.is_none() && Effect::fits(hand.may(), &self.here.effects)
    }

    /// What comes when it is let go here, or put here with the keyboard.
    fn message(&self, hand: &Hand, modifiers: Modifiers) -> Message
    where
        Message: Clone,
    {
        let does = self.does.as_ref();
        let effect = Effect::chosen(hand.may(), &self.here.effects, modifiers);
        let message = does.zip(effect).map(|(does, effect)| does(effect));
        message.unwrap_or_else(|| self.put.clone())
    }
}

/// Which place what is dragged is over, for whatever has one or more of them.
#[derive(Default)]
pub(crate) struct Aim {
    pub over: Option<usize>,
    /// The keys that are held with it.
    pub modifiers: Modifiers,
    /// Escape was pressed, and the program has not emptied the hand yet.
    given_up: bool,
}

impl Aim {
    /// Follows an event. `at` is the place below the cursor now, and `used` says that something else
    /// had the event. Gives the place that gets what was in the hand.
    pub fn follow(
        &mut self,
        event: &Event,
        hand: &Hand,
        at: Option<usize>,
        used: bool,
    ) -> Option<usize> {
        self.given_up |= matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            })
        );
        if self.given_up {
            self.over = None;
        } else if is_of(event, hand) {
            // A menu or a dialog above it has it for itself.
            self.over = at;
        }
        let released = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. })
        );
        if !hand.is_let_go(event) {
            return None;
        }
        self.over.take().filter(|_| released && !used)
    }
}

/// Whether the event asks for what was cut.
pub(crate) fn is_paste(event: &Event) -> bool {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return false;
    };
    matches!(key, Key::Character(key) if key.eq_ignore_ascii_case("v"))
        && *modifiers == Modifiers::COMMAND
}

/// The edge round what would take it.
pub(crate) fn edge<R: iced_core::Renderer>(
    renderer: &mut R,
    theme: &Theme,
    bounds: Rectangle,
    radius: f32,
    tint: Option<Rgb>,
) {
    let colors = Colors::of(theme);
    let grounds = [Role::Background, Role::Surface].map(|role| colors.get(role));
    let own = tint.unwrap_or(colors.get(Role::Accent));
    let edge = renderer::Quad {
        bounds,
        border: border::rounded(radius)
            .width(EDGE_WIDTH)
            .color(Color::from(own.readable(&grounds, EDGE))),
        ..renderer::Quad::default()
    };
    // Above everything that the content draws.
    renderer.with_layer(bounds, |renderer| {
        renderer.fill_quad(edge, Color::TRANSPARENT);
    });
}

impl<'a, Message, Renderer> From<Goal<'a, Message, Renderer>> for Element<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(goal: Goal<'a, Message, Renderer>) -> Self {
        Self::new(goal)
    }
}

impl<Message, Renderer> Goal<'_, Message, Renderer> {
    /// What the mouse or a finger holds now.
    fn dragged(&self) -> Option<&Hand> {
        self.hand.filter(|hand| !hand.is_cut())
    }
}

/// Whether the event moves or ends what this hand holds, so the cursor is where that is.
fn is_of(event: &Event, hand: &Hand) -> bool {
    match (event, hand.finger()) {
        (Event::Touch(event), Some(finger)) => {
            let (touch::Event::FingerPressed { id, .. }
            | touch::Event::FingerMoved { id, .. }
            | touch::Event::FingerLifted { id, .. }
            | touch::Event::FingerLost { id, .. }) = event;
            *id == finger
        }
        // The hand may be filled only after the last move, when that was a fast one.
        (Event::Mouse(_) | Event::Window(window::Event::RedrawRequested(_)), None) => true,
        _ => false,
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Goal<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    pass_on!(children, size, layout, overlay);

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let aim = tree.state.downcast_mut::<Aim>();
        if let Some(hand) = self.dragged() {
            let bounds = layout.bounds();
            if let Some(held) = Report::holds(hand, operation, bounds) {
                // It may have come only after the keys went down.
                aim.modifiers = held;
            }
            if aim.over.is_some() {
                Report::Over(self.here.clone()).tell(operation, bounds);
            }
        }
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Aim>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Aim::default())
    }

    fn diff(&self, tree: &mut Tree) {
        if self.dragged().is_none() {
            let aim = tree.state.downcast_mut::<Aim>();
            // A key may be held before something is dragged.
            *aim = Aim {
                modifiers: aim.modifiers,
                ..Aim::default()
            };
        }
        tree.diff_children(std::slice::from_ref(&self.content));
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
        let content = self.content.as_widget_mut();
        let child = &mut tree.children[0];
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        if let Event::Keyboard(keyboard::Event::ModifiersChanged(held)) = event {
            // Also before something is dragged.
            tree.state.downcast_mut::<Aim>().modifiers = *held;
        }
        let Some(hand) = self.hand else {
            return;
        };
        if hand.is_cut() {
            if self.takes(hand)
                && is_paste(event)
                && !shell.is_event_captured()
                && holds_focus(child)
            {
                shell.publish(self.message(hand, Modifiers::empty()));
                shell.capture_event();
            }
            return;
        }
        let aim = tree.state.downcast_mut::<Aim>();
        let was = aim.over;
        let at = cursor.is_over(layout.bounds()).then_some(0);
        let used = shell.is_event_captured();
        if aim.follow(event, hand, at, used).is_some() && self.takes(hand) {
            shell.publish(self.message(hand, aim.modifiers));
            shell.capture_event();
        }
        if aim.over != was {
            shell.request_redraw();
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
        if let Some(hand) = self.dragged()
            && cursor.is_over(layout.bounds())
        {
            return if self.takes(hand) {
                mouse::Interaction::Grabbing
            } else {
                mouse::Interaction::NotAllowed
            };
        }
        let content = self.content.as_widget();
        content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let (child, content) = (&tree.children[0], self.content.as_widget());
        content.draw(child, renderer, theme, style, layout, cursor, viewport);
        let is_over = tree.state.downcast_ref::<Aim>().over.is_some();
        if !is_over || !self.dragged().is_some_and(|hand| self.takes(hand)) {
            return;
        }
        edge(renderer, theme, layout.bounds(), self.radius, self.tint);
    }
}

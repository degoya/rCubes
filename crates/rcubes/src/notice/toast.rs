//! A short word at the foot of the window, with a way back.

use std::collections::VecDeque;
use std::time::Duration;

use iced_core::text::{self, Wrapping};
use iced_core::time::Instant;
use iced_core::widget::{Operation, Tree};
use iced_core::{
    Alignment, Clipboard, Color, Event as Input, Font, Layout, Length, Rectangle, Shell, Theme,
    Widget, mouse, window,
};
use iced_widget::{Column, Responsive, Row, container, opaque, space as gap};

use super::said::said;
use crate::focus::{Edge, Focused, Marked};
use crate::icon::Icon;
use crate::input::{self, icon_button};
use crate::theme::{Colors, Density, RADIUS_LARGE, Role, space};
use crate::{Element, access};

/// How long one stands, without the time that the pointer or the focus is on it.
pub const STANDS: Duration = Duration::from_secs(8);
/// How wide it gets.
const WIDEST: f32 = 440.0;
/// Below this width its button stands under the words.
const NARROW: f32 = 260.0;

/// What is said, and what its button does.
#[derive(Debug, Clone)]
pub struct Toast<Action> {
    words: String,
    action: Option<(Marked, Action)>,
}

impl<Action> Toast<Action> {
    /// For what may go unseen. What somebody has to know belongs into a [`Bar`](super::Bar).
    pub fn new(words: impl Into<String>) -> Self {
        Self {
            words: words.into(),
            action: None,
        }
    }

    /// Its button, such as "Undo". Give it a letter: with Alt it is reached and pressed at once.
    /// Whatever it does must also be reached in another way, because the toast goes.
    #[must_use]
    pub fn action(mut self, words: Marked, action: Action) -> Self {
        self.action = Some((words, action));
        self
    }
}

#[derive(Debug, Clone, Copy)]
enum Clock {
    /// It goes then.
    Runs(Instant),
    /// So much is left when the pointer and the focus are gone.
    Stands(Duration),
}

/// What happened to the one that shows. Give it to [`Toasts::update`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// Which one, because it may be gone by now.
    pub(super) toast: u64,
    pub(super) does: Does,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Does {
    Hold,
    Go,
    Over,
    Close,
    Act,
}

/// All that wait to be seen, one after the other. The program keeps it, and says what time it is.
#[derive(Debug, Clone)]
pub struct Toasts<Action> {
    waiting: VecDeque<Toast<Action>>,
    clock: Clock,
    /// The number of the one that shows.
    turn: u64,
}

impl<Action> Default for Toasts<Action> {
    fn default() -> Self {
        Self {
            waiting: VecDeque::new(),
            clock: Clock::Stands(STANDS),
            turn: 0,
        }
    }
}

impl<Action> Toasts<Action> {
    /// Shows it when those before it are gone.
    pub fn push(&mut self, toast: Toast<Action>, now: Instant) {
        if self.waiting.is_empty() {
            self.clock = Clock::Runs(now + STANDS);
        }
        self.waiting.push_back(toast);
    }

    /// Takes all away, for example when the way back is no longer there.
    pub fn clear(&mut self) {
        self.waiting.clear();
        self.turn += 1;
    }

    /// The words of the one that shows.
    pub fn shown(&self) -> Option<&str> {
        self.waiting.front().map(|toast| toast.words.as_str())
    }

    /// Follows an event of the view. Returns the action when its button was pressed.
    pub fn update(&mut self, event: Event, now: Instant) -> Option<Action> {
        if event.toast != self.turn {
            return None;
        }
        match (event.does, self.clock) {
            (Does::Hold, Clock::Runs(until)) => {
                self.clock = Clock::Stands(until.saturating_duration_since(now));
            }
            (Does::Go, Clock::Stands(left)) => self.clock = Clock::Runs(now + left),
            (Does::Hold | Does::Go, _) => {}
            (Does::Over | Does::Close | Does::Act, _) => {
                let gone = self.waiting.pop_front();
                self.turn += 1;
                self.clock = Clock::Runs(now + STANDS);
                let action = gone.and_then(|toast| toast.action);
                return action
                    .filter(|_| event.does == Does::Act)
                    .map(|(_, act)| act);
            }
        }
        None
    }

    /// The layer that shows the first one at the foot of the window. Lay it over the page with
    /// `stack!`, inside of [`focus::Window`](crate::focus::Window) and below dialogs, and leave it
    /// there when there is nothing to show. A stack is as large as its first layer, so the page has
    /// to fill the window. `close` is the name of the cross.
    ///
    /// It never takes the focus by itself. Who goes there with Tab or a letter is back at the work
    /// when it goes.
    pub fn view<'a, Message, R>(
        &self,
        close: &str,
        density: Density,
        on_event: impl Fn(Event) -> Message,
    ) -> Element<'a, Message, R>
    where
        Message: Clone + 'a,
        R: text::Renderer<Font = Font> + 'a,
    {
        let Some(toast) = self.waiting.front() else {
            return gap().into();
        };
        let turn = self.turn;
        let tell = |does| on_event(Event { toast: turn, does });
        let (words, action) = (toast.words.clone(), toast.action.as_ref());
        let action = action.map(|(words, _)| (words.clone(), tell(Does::Act)));
        let close = (close.to_owned(), tell(Does::Close));
        let card = Responsive::new(move |size| {
            let words = iced_widget::text(words.clone())
                .width(Length::Fill)
                .wrapping(Wrapping::WordOrGlyph);
            // With names of their own, or the next one would take over the focus, and the second
            // Enter would undo something else.
            let act = action.clone().map(|(words, message)| {
                let act = input::button(words, Some(message)).density(density);
                act.stop().id(format!("rcubes.toast.{turn}.act"))
            });
            let (name, message) = close.clone();
            let close = icon_button(Icon::Close, name, Some(message)).density(density);
            let close = close.stop().id(format!("rcubes.toast.{turn}.close"));
            let line = Row::new().spacing(space::SMALL).align_y(Alignment::Center);
            if size.width < NARROW {
                let first = line.push(words).push(close);
                let all = Column::new().push(first).push(act);
                return all.spacing(space::SMALL).into();
            }
            line.push(words).push(act).push(close).into()
        });
        let card = card.height(Length::Shrink);
        let card = container(card)
            .padding([space::SMALL, space::MEDIUM])
            .max_width(WIDEST)
            .style(|theme: &Theme| {
                let colors = Colors::of(theme);
                let edge = iced_core::border::rounded(RADIUS_LARGE).width(1.0);
                container::background(Color::from(colors.get(Role::Surface)))
                    .border(edge.color(colors.field_border()))
            });
        let card = said(
            opaque(card),
            access::Role::Status,
            &*toast.words,
            None,
            None,
        );
        let watch = Element::new(Watch {
            content: card,
            clock: self.clock,
            hold: tell(Does::Hold),
            go: tell(Does::Go),
            over: tell(Does::Over),
        });
        container(watch)
            .padding(space::HUGE)
            .center_x(Length::Fill)
            .align_bottom(Length::Fill)
            .into()
    }
}

/// Looks whether the pointer or the focus is on the toast, and when its time is over.
struct Watch<'a, Message, Renderer> {
    content: Element<'a, Message, Renderer>,
    clock: Clock,
    hold: Message,
    go: Message,
    over: Message,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Watch<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    pass_on!(children, size, layout, mouse_interaction, draw, overlay);

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        operation.custom(None, bounds, &mut Edge::Aside(true));
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
        operation.custom(None, bounds, &mut Edge::Aside(false));
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Input,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let (content, child) = (self.content.as_widget_mut(), &mut tree.children[0]);
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        let mut focused = Focused(false);
        content.operate(child, layout, renderer, &mut focused);
        let held = focused.0 || cursor.is_over(layout.bounds());
        match (self.clock, event) {
            (Clock::Runs(_), _) if held => shell.publish(self.hold.clone()),
            (Clock::Stands(_), _) if !held => shell.publish(self.go.clone()),
            (Clock::Runs(until), Input::Window(window::Event::RedrawRequested(now))) => {
                if *now >= until {
                    shell.publish(self.over.clone());
                } else {
                    shell.request_redraw_at(until);
                }
            }
            _ => {}
        }
    }
}

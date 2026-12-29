//! A value on a line.

use std::ops::RangeInclusive;
use std::rc::Rc;

use iced_core::keyboard;
use iced_core::text::{Alignment, Renderer};
use iced_core::widget::{Id, Tree};
use iced_core::{Clipboard, Event, Font, Layout, Length, Rectangle, Shell, Theme, Widget, mouse};
use iced_widget::{Column, Row, Space, Text, container};

use super::drag::{Drag, Face, leads};
use super::steps::Steps;
use crate::Element;
use crate::access;
use crate::focus::{Label, Marked, Stop, has_focus, key};
use crate::look;
use crate::theme::{Density, space};

/// A value on a line under its label, made by [`slider`].
pub struct Slider<'a, Message> {
    label: Marked,
    words: String,
    value: f64,
    steps: Steps,
    fine: Option<f64>,
    usual: Option<f64>,
    on_change: Option<Box<dyn Fn(f64) -> Message + 'a>>,
    on_end: Option<Message>,
    id: Option<Id>,
    density: Density,
    width: Length,
    look: Option<look::Slider>,
}

/// A slider for a value of which the size counts more than the digits. `words` say the value, such
/// as "40 %", and stand beside the label. It is disabled until [`Slider::on_change`] gives it a
/// message.
///
/// The arrows, the wheel and a drag go in steps, Page up and Page down go about a tenth of the way,
/// Home and End to the ends. With Shift, arrows, wheel and drag are finer.
pub fn slider<'a, Message>(
    label: impl Into<Marked>,
    value: f64,
    range: RangeInclusive<f64>,
    words: impl Into<String>,
) -> Slider<'a, Message> {
    let (low, high) = range.into_inner();
    Slider {
        label: label.into(),
        words: words.into(),
        value,
        steps: Steps {
            low,
            high,
            step: 1.0,
        },
        fine: None,
        usual: None,
        on_change: None,
        on_end: None,
        id: None,
        density: Density::default(),
        width: Length::Fill,
        look: None,
    }
}

impl<'a, Message> Slider<'a, Message> {
    /// How far one step goes, else 1. It is ignored when it is not above 0.
    #[must_use]
    pub fn step(mut self, step: f64) -> Self {
        self.steps = self.steps.by(step);
        self
    }

    /// How far one step goes while Shift is held, else as far as without it.
    #[must_use]
    pub fn fine(mut self, step: f64) -> Self {
        self.fine = Some(step);
        self
    }

    /// The value that a double click and the key Delete bring back.
    #[must_use]
    pub fn usual(mut self, value: f64) -> Self {
        self.usual = Some(value);
        self
    }

    /// What is sent with each new value, also in the middle of a drag.
    #[must_use]
    pub fn on_change(mut self, on_change: impl Fn(f64) -> Message + 'a) -> Self {
        self.on_change = Some(Box::new(on_change));
        self
    }

    /// What is sent once after a drag that changed something, and after wheel or keys have come to
    /// rest. All changes before it are one thing to undo. It does not come when the slider leaves
    /// the view before.
    #[must_use]
    pub fn on_end(mut self, on_end: Message) -> Self {
        self.on_end = Some(on_end);
        self
    }

    /// The name for iced's `focus`, and for operations that look for the slider.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How high the part is that can be clicked.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// How wide it is, else as wide as its room.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density), and without the
    /// label and the words.
    #[must_use]
    pub fn look(mut self, look: look::Slider) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> From<Slider<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(mut slider: Slider<'a, Message>) -> Self {
        if let Some(look) = slider.look.take() {
            return painted(slider, look);
        }
        let Slider {
            label,
            words,
            value,
            steps,
            fine,
            usual,
            on_change,
            on_end,
            id,
            density,
            width,
            look: _,
        } = slider;
        let on_change = on_change.filter(|_| steps.has_way());
        let room = Space::new().width(Length::Fill).height(density.control());
        let mut stop = Stop::choice(room, &label.text, None, None)
            .role(access::Role::Slider)
            .value(&words)
            .enabled(on_change.is_some())
            .letter(label.letter);
        let mut who = key(&label.text);
        if let Some(id) = id {
            who = key(&id);
            stop = stop.id(id);
        }
        let line = Element::new(Drag {
            content: stop.into(),
            face: Face::Line,
            who,
            value: [value, 0.0],
            steps: [steps, Steps::NONE],
            fine: [steps.by(fine.unwrap_or(steps.step)), Steps::NONE],
            usual,
            on_change: on_change.map(|send| {
                let send = move |[value, _]: [f64; 2]| (send(value), true);
                Box::new(send) as Box<dyn Fn(_) -> _ + 'a>
            }),
            on_end,
        });
        let label = container(Label::new(label).wrap(Alignment::Default)).width(Length::Fill);
        let above = Row::new().push(label).push(Text::new(words));
        Column::new()
            .push(above.spacing(space::SMALL))
            .push(line)
            // The ring needs it.
            .spacing(space::TINY)
            .width(width)
            .into()
    }
}

/// iced's own slider with the look of a program.
fn painted<'a, Message, R>(
    slider: Slider<'a, Message>,
    look: look::Slider,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    let Slider {
        label,
        words,
        value,
        steps,
        fine,
        usual,
        on_change,
        on_end,
        id,
        width,
        ..
    } = slider;
    let on_change: Option<Rc<dyn Fn(f64) -> Message + 'a>> =
        on_change.filter(|_| steps.has_way()).map(Rc::from);
    let fine = steps.by(fine.unwrap_or(steps.step));
    let focus = look.focus;
    let shape = Shape {
        value,
        steps,
        fine,
        usual,
        width,
        look,
    };
    let enabled = on_change.is_some();
    let line = match on_change.clone() {
        Some(on_change) => shape.line(move |value| on_change(value), on_end),
        // iced has no disabled one.
        None => Element::new(Still {
            content: shape.line(|_| (), None),
        }),
    };
    let stop = Stop::choice(line, &label.text, None, None)
        .role(access::Role::Slider)
        .value(words)
        .enabled(enabled)
        .letter(label.letter)
        .look(focus);
    let content = match id {
        Some(id) => stop.id(id).into(),
        None => stop.into(),
    };
    match on_change {
        Some(on_change) if !matches!(focus, look::Focus::Program) => Element::new(Keys {
            content,
            value,
            steps,
            fine,
            usual,
            on_change,
        }),
        _ => content,
    }
}

/// What iced's slider has to know, whatever it sends.
struct Shape {
    value: f64,
    steps: Steps,
    fine: Steps,
    usual: Option<f64>,
    width: Length,
    look: look::Slider,
}

impl Shape {
    fn line<'a, Message, R>(
        self,
        on_change: impl Fn(f64) -> Message + 'a,
        on_end: Option<Message>,
    ) -> Element<'a, Message, R>
    where
        Message: Clone + 'a,
        R: iced_core::Renderer + 'a,
    {
        let look::Slider {
            paint,
            thick,
            upright,
            ..
        } = self.look;
        let Steps { low, high, step } = self.steps;
        let style = move |theme: &Theme, status| paint.style(theme, status);
        // Both have the same settings and no trait for them.
        macro_rules! set {
            ($line:expr) => {{
                let line = $line.step(step).shift_step(self.fine.step);
                let mut line = line.style(style);
                if let Some(usual) = self.usual {
                    line = line.default(self.steps.within(usual));
                }
                if let Some(on_end) = on_end {
                    line = line.on_release(on_end);
                }
                line.into()
            }};
        }
        // no-keyboard: the stop goes round both
        match upright {
            Some(height) => set!(
                // no-keyboard: the same
                iced_widget::vertical_slider(low..=high, self.value, on_change)
                    .width(thick)
                    .height(height)
            ),
            None => set!(
                // no-keyboard: the same
                iced_widget::slider(low..=high, self.value, on_change)
                    .width(self.width)
                    .height(thick)
            ),
        }
    }
}

/// Shows a control and hears of nothing.
struct Still<'a, Renderer> {
    content: Element<'a, (), Renderer>,
}

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Still<'_, Renderer>
{
    pass_on!(children, size, layout, draw);

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }
}

/// Has the keys of the usual slider, for the one with the focus. iced's own would move the one
/// under the pointer, whoever has the focus.
struct Keys<'a, Message, Renderer> {
    content: Element<'a, Message, Renderer>,
    /// As the program knows it, or will after the messages that are under way.
    value: f64,
    steps: Steps,
    fine: Steps,
    usual: Option<f64>,
    on_change: Rc<dyn Fn(f64) -> Message + 'a>,
}

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Keys<'_, Message, Renderer>
{
    pass_on!(
        children,
        size,
        layout,
        operate,
        mouse_interaction,
        draw,
        overlay
    );

    fn diff(&self, tree: &mut Tree) {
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
        let child = &mut tree.children[0];
        let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
            self.content.as_widget_mut().update(
                child, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
            return;
        };
        let (steps, fine) = ([self.steps, Steps::NONE], [self.fine, Steps::NONE]);
        let now = [self.value, 0.0];
        if let Some([value, _]) = leads(&steps, &fine, self.usual, now, key, *modifiers)
            && !shell.is_event_captured()
            && has_focus(&mut self.content, child, layout, renderer)
        {
            if value != self.value {
                self.value = value;
                shell.publish((self.on_change)(value));
            }
            shell.capture_event();
        }
    }
}

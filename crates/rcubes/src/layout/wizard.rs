//! Leads through a task, one page after the other.

use iced_core::layout::Limits;
use iced_core::text::Renderer;
use iced_core::text::Shaping;
use iced_core::time::Instant;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Alignment, Clipboard, Event, Font, Layout, Length, Point, Rectangle, Shell, Size, Theme,
    Widget, mouse, touch,
};
use iced_widget::{Column, Container, Row, Scrollable, text};

use super::placed::{Lay, Placed};
use super::steps::Steps;
use super::{Buttons, Dialog, dialog};
use crate::access::Role;
use crate::focus::{Edge, Marked, PAUSE, Stop};
use crate::icon::icon;
use crate::input::{self, Button, Kind};
use crate::notice::{self, said};
use crate::text::{Cut, Size as Step, shortened};
use crate::theme::{Colors, Density, RING_GAP, RING_WIDTH, space};
use crate::{Element, look};

/// How wide the steps at the left are, and the least that the page beside them has.
const LEFT: (f32, f32) = (180.0, 280.0);
/// The usual height of a page, with the reason why it goes no further.
const HEIGHT: f32 = 260.0;
/// The usual width in a dialog.
const WIDTH: f32 = 640.0;
/// The room of the ring round what stands at the edge of a page.
const RING: f32 = RING_GAP + RING_WIDTH;

type Press<Message> = (Marked, Option<Message>);

/// A task in steps, made by [`wizard`]: where one is, the page of the step with its heading, and the
/// buttons that lead on and back. It stands on a page of the program, or in a [`dialog`](Self::dialog).
///
/// The program keeps the step and all that was typed, so nothing is lost on the way back. When the step
/// changes, the page begins at its top, and the focus goes to its first control, or to the heading of
/// one that is only to be read; Enter leads on from there. For 0.4 seconds it takes no click then,
/// because the second click of a double click would answer a page that nobody has read.
pub struct Wizard<'a, Message, Renderer = iced_widget::Renderer> {
    steps: Steps<Message>,
    content: Element<'a, Message, Renderer>,
    heading: Option<String>,
    left: bool,
    back: Option<Press<Message>>,
    next: Option<Press<Message>>,
    finish: Option<Press<Message>>,
    cancel: Option<(Marked, Message)>,
    missing: Option<String>,
    height: Option<f32>,
    density: Density,
    look: Option<look::Wizard>,
}

/// A wizard that shows the page of one of these [steps](super::steps). Steps with the same label are
/// the same wizard.
pub fn wizard<'a, Message, R>(
    steps: Steps<Message>,
    content: impl Into<Element<'a, Message, R>>,
) -> Wizard<'a, Message, R> {
    Wizard {
        steps,
        content: content.into(),
        heading: None,
        left: false,
        back: None,
        next: None,
        finish: None,
        cancel: None,
        missing: None,
        height: Some(HEIGHT),
        density: Density::default(),
        look: None,
    }
}

impl<'a, Message, R> Wizard<'a, Message, R> {
    /// What the page asks or says, above its content. Without a call it is the name of the step.
    #[must_use]
    pub fn heading(mut self, words: impl Into<String>) -> Self {
        self.heading = Some(words.into());
        self
    }

    /// The steps stand at the left, and above the page where that would leave too little room.
    #[must_use]
    pub fn at_left(mut self) -> Self {
        self.left = true;
        self
    }

    /// The button to the step before. Without a message it is disabled, as on the first page.
    #[must_use]
    pub fn back(mut self, words: impl Into<Marked>, on_press: Option<Message>) -> Self {
        self.back = Some((words.into(), on_press));
        self
    }

    /// The button to the next step. Leave it out on the last page.
    #[must_use]
    pub fn next(mut self, words: impl Into<Marked>, on_press: Option<Message>) -> Self {
        self.next = Some((words.into(), on_press));
        self
    }

    /// The button that does it. On the last page it is the main one, before that it stands behind
    /// Next, for a task that can end early.
    #[must_use]
    pub fn finish(mut self, words: impl Into<Marked>, on_press: Option<Message>) -> Self {
        self.finish = Some((words.into(), on_press));
        self
    }

    /// Leaves everything as it is. In a [`dialog`](Self::dialog) Escape does the same.
    #[must_use]
    pub fn cancel(mut self, words: impl Into<Marked>, on_press: Message) -> Self {
        self.cancel = Some((words.into(), on_press));
        self
    }

    /// What is still missing on this page, in words that stand above the buttons. While there is
    /// something, Next and Finish are disabled.
    #[must_use]
    pub fn missing(mut self, words: Option<String>) -> Self {
        self.missing = words;
        self
    }

    /// How high every page is, 260 without a call, so that the buttons stay where they are. A longer
    /// one scrolls, and in a low window all are lower. With `None` each is as high as its content.
    #[must_use]
    pub fn height(mut self, height: Option<f32>) -> Self {
        self.height = height;
        self
    }

    /// How high its buttons and its steps are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Draws it as the program does. What is in the page is up to the program anyway.
    #[must_use]
    pub fn look(mut self, look: look::Wizard) -> Self {
        self.look = Some(look);
        self
    }
}

impl<'a, Message, R> Wizard<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    /// The wizard in a dialog with this title, 640 wide. A [cross](Dialog::close) can be added; the
    /// buttons are those of the wizard.
    pub fn dialog(self, title: impl Into<String>) -> Dialog<'a, Message, R> {
        let on_escape = self.cancel.as_ref().map(|(_, on)| on.clone());
        let density = self.density;
        let mut dialog = dialog(title, self).width(WIDTH).density(density);
        dialog.whole = Some(on_escape);
        dialog
    }
}

/// The buttons of a wizard, and what Enter does on a heading.
fn buttons<Message: Clone>(
    [back, next, finish]: [Option<Press<Message>>; 3],
    cancel: Option<(Marked, Message)>,
    missing: Option<&String>,
    look: Option<&look::Wizard>,
) -> (Buttons<Message>, Option<Message>) {
    let stays = look.is_some_and(|look| look.next_stays);
    let may = |(words, on): Press<Message>| (words, on.filter(|_| missing.is_none() || stays));
    let (next, finish) = (next.map(may), finish.map(may));
    let last = next.as_ref().is_none_or(|(_, on)| on.is_none()) && finish.is_some();
    let main = if last { &finish } else { &next };
    let on_enter = main.as_ref().and_then(|(_, on)| on.clone());
    let made = |(words, on): Press<Message>, main: bool, ends: bool| -> Button<Message> {
        let button = input::button(words, on);
        match look {
            Some(look) if ends => button.look(look.finish.clone()),
            Some(look) => button.look(look.button.clone()),
            None if main => button.kind(Kind::Main),
            None => button,
        }
    };
    let mut all = Buttons::new();
    all.why = missing.cloned();
    all.before.extend(back.map(|back| made(back, false, false)));
    let next = next.map(|next| made(next, !last, false));
    let finish = finish.map(|finish| made(finish, last, true));
    let mut answers = next.into_iter().chain(finish);
    all.accept = answers.next();
    all.others.extend(answers);
    if let Some((words, on)) = cancel {
        let cancel = made((words, Some(on)), false, false);
        if look.is_some_and(|look| look.cancel_first) {
            all.apart.push(cancel);
        } else {
            all.others.push(cancel);
        }
    }
    (all, on_enter)
}

/// Why it goes no further.
fn reason<'a, Message, R>(words: String, look: Option<&look::Wizard>) -> Element<'a, Message, R>
where
    Message: 'a,
    R: Renderer<Font = Font> + 'a,
{
    let shown = shortened(words.clone()).cut(Cut::Lines(3));
    let all: Element<'a, Message, R> = if let Some(look) = look {
        let (size, color) = look.reason.clone();
        let shown = shown.shaping(Shaping::default());
        let shown = shown.style(move |theme| text::Style {
            color: Some(color.style(theme, ())),
        });
        match size {
            Some(size) => shown.points(size),
            None => shown,
        }
        .into()
    } else {
        let sign = icon(notice::Kind::Info.icon(), 20.0).style(|theme: &Theme| text::Style {
            color: Some(Colors::of(theme).accent_text().into()),
        });
        let row = Row::new().push(sign).push(shown.width(Length::Fill));
        row.spacing(space::SMALL).align_y(Alignment::Center).into()
    };
    said(all, Role::Status, words, None, None)
}

impl<'a, Message, R> From<Wizard<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(wizard: Wizard<'a, Message, R>) -> Self {
        let look = wizard.look.as_ref();
        let (who, step) = wizard.steps.key();
        let presses = [wizard.back, wizard.next, wizard.finish];
        let missing = wizard.missing.as_ref();
        let (buttons, on_enter) = buttons(presses, wizard.cancel, missing, look);

        let steps = wizard.steps.density(wizard.density);
        let words = wizard.heading.unwrap_or_else(|| steps.name().to_owned());
        let mut heading = shortened(words.clone()).cut(Cut::Lines(3));
        match look.map(|look| look.heading) {
            Some((size, font)) => {
                // As the program sets its other texts.
                heading = heading.shaping(Shaping::default());
                if let Some(size) = size {
                    heading = heading.points(size);
                }
                if let Some(font) = font {
                    heading = heading.font(font);
                }
            }
            None => heading = heading.size(Step::Heading),
        }
        let page = Column::new()
            .push(Stop::heading(heading, words, on_enter))
            .push(wizard.content)
            .spacing(space::MEDIUM);
        let page = Container::new(page).padding(RING).width(Length::Fill);
        let page = Scrollable::new(page).width(Length::Fill);
        let page = Self::new(Turned {
            content: page.spacing(space::TINY).into(),
            who,
            step,
            page: true,
        });

        let gap = look.map_or(space::LARGE, |look| look.gap);
        let missing = wizard.missing.map(|words| reason(words, look));
        let unseen = look.is_some_and(|look| look.steps_unseen);
        let tall = steps.tall();
        let left: Option<Self> = (wizard.left && !unseen).then(|| steps.clone().upright().into());
        let above = if unseen { steps.unseen() } else { steps.into() };
        let sizes = Sizes {
            height: wizard.height,
            tall: left.is_some().then_some(tall),
            unseen,
            gap,
        };
        let all = Self::new(Placed {
            width: Length::Fill,
            // The steps come last for Tab, so the way from the page to Next is short.
            parts: vec![
                page,
                missing.into(),
                buttons.density(wizard.density).into(),
                left.into(),
                above,
            ],
            place: Box::new(move |lay, room| sizes.place(lay, room)),
            keys: Vec::new(),
            row: false,
        });
        Self::new(Turned {
            content: all,
            who,
            step,
            page: false,
        })
    }
}

/// What the places of the parts depend on beside the room.
struct Sizes {
    height: Option<f32>,
    /// The height of the steps at the left, if they shall stand there.
    tall: Option<f32>,
    unseen: bool,
    /// Above the buttons.
    gap: f32,
}

impl Sizes {
    fn place(&self, lay: Lay<'_>, room: Size) -> (Size, Vec<Point>) {
        let up_to = |width: f32, height: f32| {
            Limits::new(Size::ZERO, Size::new(width.max(0.0), height.max(0.0)))
        };
        let nothing = up_to(0.0, 0.0);
        let buttons = lay(2, up_to(room.width, room.height));
        let below = if buttons.height > 0.0 {
            buttons.height + self.gap
        } else {
            0.0
        };
        let under = room.height - below;
        let (left, least) = LEFT;
        let beside = self
            .tall
            .filter(|tall| *tall <= under && room.width >= left + space::HUGE + least);
        let (x, y) = if beside.is_some() {
            lay(3, up_to(left, under));
            lay(4, nothing);
            (left + space::HUGE, 0.0)
        } else {
            lay(3, nothing);
            let steps = lay(4, up_to(room.width, under));
            let below = steps.height + space::LARGE;
            (0.0, if self.unseen { 0.0 } else { below })
        };
        let width = room.width - x;
        let missing = lay(1, up_to(width, under - y));
        let reason = if missing.height > 0.0 {
            missing.height + space::MEDIUM
        } else {
            0.0
        };
        let most = self.height.unwrap_or(f32::INFINITY).min(under - y);
        let page = Size::new(width, (most - reason).max(0.0)) + Size::new(2.0 * RING, 2.0 * RING);
        let page = lay(
            0,
            Limits::with_compression(Size::ZERO, page, Size::new(false, true)),
        );
        let high = if self.height.is_some() {
            most.max(0.0)
        } else {
            page.height - 2.0 * RING + reason
        };
        let end = (y + high).max(beside.unwrap_or(0.0));
        let places = vec![
            Point::new(x - RING, y - RING),
            Point::new(x, end - missing.height),
            Point::new(0.0, end + self.gap),
            Point::ORIGIN,
            Point::ORIGIN,
        ];
        (Size::new(room.width, end + below), places)
    }
}

/// All of a wizard, or the page of its step.
struct Turned<'a, Message, Renderer> {
    content: Element<'a, Message, Renderer>,
    who: u64,
    step: u64,
    page: bool,
}

/// Content of which another page takes the place of the one before. The keyboard goes into the new one.
#[cfg(feature = "themes")]
pub(crate) fn pages<'a, Message, R>(
    who: u64,
    step: u64,
    content: Element<'a, Message, R>,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    let turned = |content, page| {
        Element::new(Turned {
            content,
            who,
            step,
            page,
        })
    };
    turned(turned(content, true), false)
}

/// The step that it showed, and when it became another one.
struct Shown {
    step: (u64, u64),
    since: Option<Instant>,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Turned<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    pass_on!(children, size, layout, mouse_interaction, draw, overlay);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Shown>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Shown {
            step: (self.who, self.step),
            since: None,
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let shown = tree.state.downcast_mut::<Shown>();
        let now = (self.who, self.step);
        if shown.step != now {
            shown.step = now;
            shown.since = Some(crate::clock::now());
            if self.page {
                // It begins with nothing of the one before, not its scrolling and not its caret.
                tree.children = vec![Tree::new(&self.content)];
                return;
            }
        }
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let (who, step) = (self.who, self.step);
        let (mut begin, mut end) = if self.page {
            (Edge::Page(true), Edge::Page(false))
        } else {
            (Edge::Wizard { who, step }, Edge::Left)
        };
        let bounds = layout.bounds();
        operation.custom(None, bounds, &mut begin);
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
        operation.custom(None, bounds, &mut end);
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
        let shown = tree.state.downcast_ref::<Shown>();
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        let is_early = |since| crate::clock::now() - since < PAUSE;
        if pressed && shown.since.is_some_and(is_early) && cursor.is_over(layout.bounds()) {
            shell.capture_event();
            return;
        }
        let content = self.content.as_widget_mut();
        let child = &mut tree.children[0];
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }
}

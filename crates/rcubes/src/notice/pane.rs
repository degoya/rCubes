//! What a pane shows while it has no content: that it is on its way, that there is none, or why not.

use std::time::Duration;

use iced_core::text::{self, Wrapping};
use iced_core::time::Instant;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Alignment, Clipboard, Color, Event, Font, Layout, Length, Rectangle, Shell, Theme, Widget,
    mouse, renderer, window,
};
use iced_widget::{Column, Responsive, Row, container, scrollable, space as gap};

use super::Kind;
use super::said::said;
use crate::Element;
use crate::access::{self, Info};
use crate::focus::{Marked, Stop};
use crate::icon::icon;
use crate::input;
use crate::look;
use crate::text::muted;
use crate::theme::{Colors, Density, RADIUS, Role, space};

/// The icon above an error.
const SIGN: f32 = 32.0;
/// Shorter than this nobody has to be told that something is loading.
const AFTER: Duration = Duration::from_millis(300);
/// How much of the text is in the grey of a placeholder, in percent.
const GREY: u16 = 18;
/// The placeholders of a row: its picture and its lines.
const PICTURE: f32 = 32.0;
const LINES: [f32; 2] = [12.0, 8.0];

/// What stands in the place of a content that is not there: [`loading`](Self::loading),
/// [`empty`](Self::empty) or [`failed`](Self::failed). It fills its room.
///
/// The program knows how it is with its content and gives the pane or the content.
pub struct Pane<'a, Message, Renderer = iced_widget::Renderer> {
    stage: Stage,
    words: String,
    reason: Option<String>,
    button: Option<(Marked, Message)>,
    density: Density,
    placeholder: Option<Element<'a, Message, Renderer>>,
    after: Duration,
    look: look::Pane,
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Loading,
    Empty,
    Failed,
}

impl<'a, Message, R> Pane<'a, Message, R> {
    fn new(stage: Stage, words: impl Into<String>) -> Self {
        Self {
            stage,
            words: words.into(),
            reason: None,
            button: None,
            density: Density::default(),
            placeholder: None,
            after: AFTER,
            look: look::Pane::default(),
        }
    }

    /// It is on its way: grey rows that stand still. The words say what is loading, such as "Loading
    /// the mails". They are only told, or with a [`placeholder`](Self::placeholder) shown by that.
    ///
    /// For the first 0.3 seconds the pane is empty, so nothing flashes when it goes fast.
    pub fn loading(words: impl Into<String>) -> Self {
        Self::new(Stage::Loading, words)
    }

    /// There is nothing: one sentence, and the button that does something about it. The same as
    /// [`empty`](super::empty).
    pub fn empty(words: impl Into<String>) -> Self {
        Self::new(Stage::Empty, words)
    }

    /// It went wrong. The words say what, the [`reason`](Self::reason) why, and the
    /// [`button`](Self::button) tries again.
    pub fn failed(words: impl Into<String>) -> Self {
        Self::new(Stage::Failed, words)
    }

    /// Why, below the words. Not while it is loading.
    #[must_use]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    /// The one thing to do now: "Try again", "Add songs", or "Cancel" while it is loading.
    #[must_use]
    pub fn button(mut self, words: impl Into<Marked>, on_press: Message) -> Self {
        self.button = Some((words.into(), on_press));
        self
    }

    /// How high the button is.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Draws the words and the button as the program does. The [`density`](Self::density) is then that of a
    /// button without a look.
    #[must_use]
    pub fn look(mut self, look: look::Pane) -> Self {
        self.look = look;
        self
    }

    /// What is seen while it is loading, in place of the grey rows: a [`spinner`](super::Ring), or
    /// some [`blank`]s that stand as the content will. It is only looked at: `access` and the
    /// keyboard do not go into it, the words of the pane are told.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Element<'a, Message, R>>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// How long the pane stays empty before it says that something is loading, 0.3 seconds without a
    /// call.
    #[must_use]
    pub fn after(mut self, after: Duration) -> Self {
        self.after = after;
        self
    }
}

impl<'a, Message, R> From<Pane<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    fn from(pane: Pane<'a, Message, R>) -> Self {
        if pane.stage != Stage::Loading {
            let kind = (pane.stage == Stage::Failed).then_some(Kind::Danger);
            let (words, reason, button) = (pane.words, pane.reason, pane.button);
            return middle(kind, words, reason, button, pane.density, &pane.look);
        }
        let placeholder = pane.placeholder.unwrap_or_else(rows);
        let button = pane.button.map(|(words, message)| {
            let button = input::button(words, Some(message)).density(pane.density);
            container(pressed(button, &pane.look))
                .padding(space::LARGE)
                .center_x(Length::Fill)
        });
        let seen = container(Self::new(Seen {
            content: placeholder,
        }))
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true);
        let content = Column::new().push(seen).push(button);
        Self::new(Late {
            content: content.width(Length::Fill).height(Length::Fill).into(),
            words: pane.words,
            after: pane.after,
        })
    }
}

/// The button of a pane in its look.
fn pressed<'a, Message, R>(
    button: input::Button<Message>,
    look: &look::Pane,
) -> Stop<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let stop = match &look.button {
        Some(own) => button.look((**own).clone()).stop(),
        None => button.stop(),
    };
    match look.focus {
        Some(focus) => stop.look(focus),
        None => stop,
    }
}

/// Words in the middle of a pane, with a sign, a reason and a button where there are some. In a pane
/// that is too low all of it scrolls.
pub(super) fn middle<'a, Message, R>(
    kind: Option<Kind>,
    words: String,
    reason: Option<String>,
    button: Option<(Marked, Message)>,
    density: Density,
    look: &look::Pane,
) -> Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let sentence = |words| {
        let words = iced_widget::text(words)
            .align_x(text::Alignment::Center)
            .font_maybe(look.font)
            .wrapping(Wrapping::WordOrGlyph);
        match look.text {
            Some(size) => words.size(size),
            None => words,
        }
    };
    let quiet = |words: iced_widget::Text<'a, Theme, R>| match look.color.clone() {
        Some(color) => words.style(move |theme: &Theme| iced_widget::text::Style {
            color: Some(color.style(theme, ())),
        }),
        None => words.style(muted),
    };
    let shown = sentence(words.clone());
    let shown: Element<'a, Message, R> = if kind.is_none() && reason.is_none() {
        quiet(shown).into()
    } else {
        let sign = kind.map(|kind| {
            icon(kind.icon(), SIGN).style(move |theme: &Theme| iced_widget::text::Style {
                color: Some(kind.color(&Colors::of(theme)).into()),
            })
        });
        let reason = reason.clone();
        Column::new()
            .push(sign)
            .push(shown)
            .push(reason.map(|reason| quiet(sentence(reason))))
            .spacing(space::SMALL)
            .align_x(Alignment::Center)
            .into()
    };
    let button = button.map(|(words, message)| {
        let button = input::button(words, Some(message));
        pressed(button.kind(input::Kind::Main).density(density), look)
    });
    let inside = Column::new()
        .push(said(shown, access::Role::Status, words, reason, None))
        .push(button)
        .spacing(look.spacing)
        .align_x(Alignment::Center)
        .max_width(look.widest);
    let inside = container(inside)
        .padding(look.padding)
        .center_x(Length::Fill);
    container(scrollable(inside).width(Length::Fill))
        .center_y(Length::Fill)
        .width(Length::Fill)
        .into()
}

/// A grey place where something will stand, such as a line of text or a picture. It stands still and
/// says nothing. Put some of them together as the content will be, for [`Pane::placeholder`].
pub fn blank<'a, Message, R>(
    width: impl Into<Length>,
    height: impl Into<Length>,
) -> Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    container(gap())
        .width(width)
        .height(height)
        .style(|theme| {
            let edge = iced_core::border::rounded(RADIUS);
            container::background(grey(&Colors::of(theme))).border(edge)
        })
        .into()
}

fn grey(colors: &Colors) -> Color {
    let ground = colors.get(Role::Background);
    ground.mix(colors.get(Role::Text), GREY).into()
}

/// The usual placeholder: rows with a picture and two lines, not all of the same length. Only as many
/// as have room.
fn rows<'a, Message, R>() -> Element<'a, Message, R>
where
    Message: 'a,
    R: iced_core::Renderer + 'a,
{
    // So much of ten parts each line gets.
    let lengths = [(5, 8), (7, 6), (4, 9), (6, 7), (5, 5), (7, 8)];
    let line = |part: u16, height: f32| {
        let rest = gap().width(Length::FillPortion(10 - part));
        let line = blank(Length::FillPortion(part), height);
        Row::new().push(line).push(rest).into()
    };
    let row = move |(first, second): (u16, u16)| {
        let [high, low] = LINES;
        let lines = Column::with_children([line(first, high), line(second, low)]);
        Row::new()
            .push(blank(PICTURE, PICTURE))
            .push(lines.spacing(space::SMALL).width(Length::Fill))
            .spacing(space::MEDIUM)
            .align_y(Alignment::Center)
            .into()
    };
    Responsive::new(move |size| {
        let one = PICTURE + space::LARGE;
        let fits = |at: &usize| (at + 1) as f32 * one + space::LARGE <= size.height;
        let count = (0..lengths.len()).take_while(fits).count();
        Column::with_children(lengths.into_iter().take(count).map(row))
            .spacing(space::LARGE)
            .padding(space::LARGE)
            .width(Length::Fill)
            .into()
    })
    .into()
}

/// Something that is only looked at.
struct Seen<'a, Message, Renderer> {
    content: Element<'a, Message, Renderer>,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Seen<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    // Without `operate`: nothing in it is told or gets the keyboard.
    pass_on!(children, size, layout, update, mouse_interaction, draw);

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }
}

/// Something that shows only after a while.
struct Late<'a, Message, Renderer> {
    content: Element<'a, Message, Renderer>,
    words: String,
    after: Duration,
}

#[derive(Default)]
struct Waited {
    since: Option<Instant>,
    enough: bool,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Late<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    pass_on!(children, size, layout);

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Waited>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Waited::default())
    }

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
        if !tree.state.downcast_ref::<Waited>().enough {
            return;
        }
        let info = Info::new(access::Role::Progress, &*self.words);
        access::report(operation, None, layout.bounds(), &info, false);
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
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
        let waited = tree.state.downcast_mut::<Waited>();
        if !waited.enough {
            let Event::Window(window::Event::RedrawRequested(now)) = event else {
                return;
            };
            let until = *waited.since.get_or_insert(*now) + self.after;
            if *now < until {
                shell.request_redraw_at(until);
                return;
            }
            waited.enough = true;
        }
        let (content, child) = (self.content.as_widget_mut(), &mut tree.children[0]);
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if !tree.state.downcast_ref::<Waited>().enough {
            return mouse::Interaction::None;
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
        if tree.state.downcast_ref::<Waited>().enough {
            let content = self.content.as_widget();
            let child = &tree.children[0];
            content.draw(child, renderer, theme, style, layout, cursor, viewport);
        }
    }
}

#[cfg(test)]
mod tests {
    use iced_core::keyboard::key::Named;
    use iced_core::window::RedrawRequest;
    use iced_runtime::Task;
    use rcubes_test::Rig;

    use super::*;
    use crate::access::Node;
    use crate::focus::Window;
    use crate::notice::empty;

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Show {
        Loading,
        /// With a placeholder and a button of the program.
        Own,
        Empty,
        Bare,
        Failed,
    }

    struct App {
        show: Show,
        pressed: usize,
    }

    fn view(app: &App) -> rcubes_test::Element<'_, ()> {
        let loading = Pane::loading("Loading the mails");
        let pane = match app.show {
            Show::Loading => loading.into(),
            Show::Own => loading
                .placeholder(input::button("In the picture", Some(())))
                .button(Marked::parse("&Cancel"), ())
                .after(Duration::from_secs(2))
                .into(),
            Show::Empty => Pane::empty("No mail yet.")
                .button(Marked::parse("&Write"), ())
                .into(),
            Show::Bare => empty(
                "No mail yet.",
                Some((Marked::parse("&Write"), ())),
                Density::Normal,
            ),
            Show::Failed => Pane::failed("The mails could not be loaded.")
                .reason("The server does not answer.")
                .button(Marked::parse("&Try again"), ())
                .into(),
        };
        Window::new(pane).into()
    }

    fn rig(show: Show) -> Rig<App, ()> {
        rcubes_test::load_font(crate::icon::FONT);
        let update = |app: &mut App, ()| {
            app.pressed += 1;
            Task::none()
        };
        Rig::new(App { show, pressed: 0 }, view, update, (300.0, 200.0))
    }

    fn nodes(rig: &mut Rig<App, ()>) -> Vec<Node> {
        rig.result(access::tree()).unwrap_or_default()
    }

    /// Whether anything but the ground is drawn.
    fn draws(rig: &mut Rig<App, ()>) -> bool {
        let (_, dots) = rig.picture(&Colors::LIGHT.theme("Light"), 1.0);
        dots.chunks(4).any(|dot| dot != &dots[..4])
    }

    #[test]
    fn a_short_wait_shows_nothing() {
        let mut rig = rig(Show::Loading);
        let begin = rig.now;
        assert!(!draws(&mut rig));
        assert!(nodes(&mut rig).is_empty(), "nor is it told");
        rig.now += Duration::from_millis(299);
        assert_eq!(rig.frame(), RedrawRequest::At(begin + AFTER));
        assert!(!draws(&mut rig));
        rig.now = begin + AFTER;
        assert_eq!(rig.frame(), RedrawRequest::Wait, "then it stands still");
        assert!(draws(&mut rig));
        let nodes = nodes(&mut rig);
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].info.role, access::Role::Progress);
        assert_eq!(nodes[0].info.label, "Loading the mails");
    }

    #[test]
    fn a_row_without_room_is_left_out() {
        // How high the grey picture of each row is, in the column of its middle.
        let pictures = |height: f32| {
            let mut rig = rig(Show::Loading);
            rig.resize((300.0, height));
            rig.now += AFTER;
            rig.frame();
            let (size, dots) = rig.picture(&Colors::LIGHT.theme("Light"), 1.0);
            let width = size.width as usize;
            let row = |line: &[u8]| line[4 * 32..4 * 33] != dots[..4];
            let lines: Vec<_> = dots.chunks(4 * width).map(row).collect();
            let runs = lines.chunk_by(|one, next| one == next);
            let runs = runs.filter(|run| run[0]);
            runs.map(<[bool]>::len).collect::<Vec<_>>()
        };
        assert_eq!(pictures(200.0), [32; 3]);
        assert_eq!(pictures(60.0), Vec::<usize>::new());
        assert_eq!(pictures(900.0), [32; 6]);
    }

    #[test]
    fn each_wait_begins_anew() {
        let mut rig = rig(Show::Loading);
        rig.now += AFTER;
        rig.frame();
        assert!(draws(&mut rig));
        rig.app.show = Show::Failed;
        rig.frame();
        rig.app.show = Show::Loading;
        rig.frame();
        assert!(!draws(&mut rig));
    }

    #[test]
    fn a_picture_of_the_program_is_only_looked_at() {
        let mut rig = rig(Show::Own);
        rig.now += Duration::from_secs(1);
        rig.frame();
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        assert_eq!(rig.app.pressed, 0, "nobody sees the button yet");
        rig.now += Duration::from_secs(1);
        rig.frame();
        assert!(draws(&mut rig));
        let labels: Vec<_> = nodes(&mut rig)
            .into_iter()
            .map(|node| node.info.label)
            .collect();
        assert_eq!(labels, ["Loading the mails", "Cancel"]);
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        assert_eq!(rig.app.pressed, 1);
    }

    #[test]
    fn an_error_says_what_and_why_and_tries_again() {
        let mut rig = rig(Show::Failed);
        rig.find("The mails could not be loaded.");
        rig.find("The server does not answer.");
        let found = nodes(&mut rig);
        assert_eq!(found[0].info.role, access::Role::Status);
        assert_eq!(found[0].info.label, "The mails could not be loaded.");
        let reason = found[0].info.description.as_deref();
        assert_eq!(reason, Some("The server does not answer."));
        rig.named(Named::Tab);
        rig.named(Named::Enter);
        assert_eq!(rig.app.pressed, 1);
        // Its sign is there without the colour, too.
        let sign = Kind::Danger.icon().glyph().to_string();
        assert!(rig.texts().iter().any(|(text, _)| *text == sign));
    }

    #[test]
    fn an_empty_one_is_the_empty_view() {
        let theme = Colors::LIGHT.theme("Light");
        let [own, bare] = [Show::Empty, Show::Bare].map(|show| {
            let mut rig = rig(show);
            (rig.picture(&theme, 1.0), nodes(&mut rig))
        });
        assert!(own == bare);
    }

    #[test]
    fn a_program_draws_it_its_own_way() {
        let view = |keys: &Option<look::Focus>| -> rcubes_test::Element<'_, ()> {
            let small = look::Button::new(iced_widget::button::text).text(11);
            let mut own = look::Pane::default().text(30).words(600.0).button(small);
            if let Some(keys) = keys {
                own = own.focus(*keys);
            }
            let button = Marked::parse("&Write");
            Window::new(Pane::empty("No mail").button(button, ()).look(own)).into()
        };
        let update = |_: &mut Option<look::Focus>, ()| Task::none();
        let place = |rig: &mut Rig<_, ()>, words: &str| {
            let all = rig.texts();
            let found = all.into_iter().find(|(text, _)| text == words);
            found.expect("the words").1
        };
        let mut rig = Rig::new(None, view, update, (400.0, 300.0));
        let (words, button) = (place(&mut rig, "No mail"), place(&mut rig, "Write"));
        assert!(
            words.height > 30.0 && button.height < 20.0,
            "{words:?} {button:?}"
        );
        let focused = |rig: &mut Rig<_, ()>| {
            rig.named(Named::Tab);
            let all: Vec<Node> = rig.result(access::tree()).unwrap_or_default();
            all.iter().any(|node| node.focused)
        };
        assert!(focused(&mut rig));
        let program = Some(look::Focus::Program);
        let mut rig = Rig::new(program, view, update, (400.0, 300.0));
        assert!(!focused(&mut rig), "the program has the keyboard");
    }

    #[test]
    fn a_blank_is_seen_on_each_ground() {
        for colors in Colors::ALL {
            let [red, green, blue, _] = grey(&colors).into_rgba8();
            for ground in [Role::Background, Role::Surface] {
                let ground = colors.get(ground);
                let contrast = crate::theme::Rgb([red, green, blue]).contrast(ground);
                assert!(contrast >= 1.2, "{contrast}");
            }
        }
    }
}

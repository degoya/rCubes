use std::collections::VecDeque;
use std::time::Instant;

use iced_core::event::Status;
use iced_core::keyboard::{self, Key, Location, Modifiers, key};
use iced_core::mouse::{self, Button, Cursor};
use iced_core::renderer::{self, Headless};
use iced_core::widget::operation::Outcome;
use iced_core::widget::{Id, Operation};
use iced_core::window::{self, RedrawRequest};
use iced_core::{
    Event, Font, InputMethod, Point, Rectangle, Size, Theme, Vector, clipboard, touch, widget,
};
use iced_futures::futures::{FutureExt, StreamExt, executor};
use iced_runtime::user_interface::{Cache, State, UserInterface};
use iced_runtime::{Action, Task};
use iced_widget::Renderer;

use crate::fonts;

/// What a view returns.
pub type Element<'a, Message> = iced_core::Element<'a, Message, Theme, Renderer>;

type Work = Box<dyn Operation>;

/// A window without a screen, for one state of a program.
pub struct Rig<App, Message> {
    /// The state. A test may look at it and change it; [`Rig::frame`] shows the change.
    pub app: App,
    /// The time that the view sees. A test moves it on by itself.
    pub now: Instant,
    view: fn(&App) -> Element<'_, Message>,
    update: fn(&mut App, Message) -> Task<Message>,
    unused: Option<fn(&Event) -> Option<Message>>,
    size: Size,
    cache: Cache,
    cursor: Cursor,
    interaction: mouse::Interaction,
    input_method: InputMethod,
    renderer: Renderer,
    clipboard: Board,
}

/// What is copied. The test keeps it for itself, never the machine.
#[derive(Default)]
struct Board(Option<String>);

impl clipboard::Clipboard for Board {
    fn read(&self, kind: clipboard::Kind) -> Option<String> {
        let copied = self.0.as_ref();
        copied
            .filter(|_| kind == clipboard::Kind::Standard)
            .cloned()
    }

    fn write(&mut self, kind: clipboard::Kind, contents: String) {
        if kind == clipboard::Kind::Standard {
            self.0 = Some(contents);
        }
    }
}

impl<App, Message: Send + 'static> Rig<App, Message> {
    /// Opens the window and draws it once.
    ///
    /// # Panics
    /// Like every step of the rig, when the view never comes to rest.
    pub fn new(
        app: App,
        view: fn(&App) -> Element<'_, Message>,
        update: fn(&mut App, Message) -> Task<Message>,
        size: impl Into<Size>,
    ) -> Self {
        fonts::only_bundled();
        // Not `Renderer::new`: some renderers have another one of that name.
        let drawing = <Renderer as Headless>::new(
            Font::with_name("Fira Sans"),
            16.0.into(),
            Some("tiny-skia"),
        );
        let mut rig = Self {
            app,
            now: Instant::now(),
            view,
            update,
            unused: None,
            size: size.into(),
            cache: Cache::default(),
            cursor: Cursor::Unavailable,
            interaction: mouse::Interaction::default(),
            input_method: InputMethod::Disabled,
            renderer: executor::block_on(drawing).expect("tiny-skia always draws"),
            clipboard: Board::default(),
        };
        rig.frame();
        rig
    }

    /// What the subscription of the program does with events that the view did not use.
    #[must_use]
    pub fn unused(mut self, listen: fn(&Event) -> Option<Message>) -> Self {
        self.unused = Some(listen);
        self
    }

    /// Lets the window have another size.
    pub fn resize(&mut self, size: impl Into<Size>) {
        self.size = size.into();
        self.frame();
    }

    /// Lets the window have another size as a system does it while somebody drags its edge: the view that is
    /// there is laid out again, and only then comes a new one. [`resize`](Self::resize) begins with that.
    pub fn stretch(&mut self, size: impl Into<Size>) {
        let cache = std::mem::take(&mut self.cache);
        let view = (self.view)(&self.app);
        let page = UserInterface::build(view, self.size, cache, &mut self.renderer);
        self.size = size.into();
        let mut page = page.relayout(self.size, &mut self.renderer);
        let mut messages = Vec::new();
        let event = Event::Window(window::Event::RedrawRequested(self.now));
        let _ = page.update(
            &[event],
            self.cursor,
            &mut self.renderer,
            &mut self.clipboard,
            &mut messages,
        );
        self.cache = page.into_cache();
        self.carry_out(messages);
        self.frame();
    }

    /// Shows events to the view as it is now. Returns its messages, which events it used and
    /// when it wants to be drawn again.
    fn show(
        &mut self,
        events: &[Event],
        work: Vec<Work>,
    ) -> (Vec<Message>, Vec<Status>, RedrawRequest) {
        let mut messages = Vec::new();
        let cache = std::mem::take(&mut self.cache);
        let mut page =
            UserInterface::build((self.view)(&self.app), self.size, cache, &mut self.renderer);
        for work in work {
            let mut next = Some(work);
            while let Some(mut work) = next.take() {
                page.operate(&self.renderer, work.as_mut());
                if let Outcome::Chain(more) = work.finish() {
                    next = Some(more);
                }
            }
        }
        let (state, used) = page.update(
            events,
            self.cursor,
            &mut self.renderer,
            &mut self.clipboard,
            &mut messages,
        );
        self.cache = page.into_cache();
        let redraw = match state {
            State::Updated {
                redraw_request,
                mouse_interaction,
                input_method,
                ..
            } => {
                self.input_method = input_method;
                self.interaction = mouse_interaction;
                redraw_request
            }
            State::Outdated => RedrawRequest::NextFrame,
        };
        (messages, used, redraw)
    }

    /// Carries out messages and what follows from them without waiting.
    pub fn carry_out(&mut self, messages: Vec<Message>) {
        let mut messages = VecDeque::from(messages);
        while let Some(message) = messages.pop_front() {
            let Some(mut task) =
                iced_runtime::task::into_stream((self.update)(&mut self.app, message))
            else {
                continue;
            };
            loop {
                let mut work = Vec::new();
                // Some need a second look before they give what they have.
                for _ in 0..3 {
                    while let Some(Some(action)) = task.next().now_or_never() {
                        match action {
                            Action::Output(message) => messages.push_back(message),
                            Action::Widget(operation) => work.push(operation),
                            _ => {}
                        }
                    }
                }
                if work.is_empty() {
                    break;
                }
                // The task may wait for what this finds, for example which field is focused.
                messages.extend(self.show(&[], work).0);
            }
        }
    }

    /// Draws the view and says when it wants the next frame.
    ///
    /// # Panics
    /// When the view sends messages for ever.
    pub fn frame(&mut self) -> RedrawRequest {
        for _ in 0..9 {
            let event = Event::Window(window::Event::RedrawRequested(self.now));
            let (messages, _, redraw) = self.show(&[event], Vec::new());
            if messages.is_empty() {
                return redraw;
            }
            self.carry_out(messages);
        }
        panic!("the view never comes to rest");
    }

    /// Sends one event and returns the messages, without carrying them out.
    ///
    /// As in iced the pointer is where the last finger was.
    pub fn ask(&mut self, event: Event) -> Vec<Message> {
        self.follow(&event);
        let (mut messages, used, _) = self.show(std::slice::from_ref(&event), Vec::new());
        if used == [Status::Ignored]
            && let Some(message) = self.unused.and_then(|listen| listen(&event))
        {
            messages.push(message);
        }
        messages
    }

    /// Puts the pointer to where a finger is.
    fn follow(&mut self, event: &Event) {
        if let Event::Touch(
            touch::Event::FingerPressed { position, .. }
            | touch::Event::FingerMoved { position, .. }
            | touch::Event::FingerLifted { position, .. }
            | touch::Event::FingerLost { position, .. },
        ) = event
        {
            self.cursor = Cursor::Available(*position);
        }
    }

    /// Sends events that come within one frame, such as those of two fingers, and carries out what
    /// comes of them. As in iced the view finds the pointer at the last of them for each.
    pub fn together(&mut self, events: &[Event]) {
        for event in events {
            self.follow(event);
        }
        let (messages, _, _) = self.show(events, Vec::new());
        self.carry_out(messages);
        self.frame();
    }

    /// Sends one event and carries out what comes of it.
    pub fn send(&mut self, event: Event) {
        let messages = self.ask(event);
        self.carry_out(messages);
        self.frame();
    }

    /// Presses a key and lets it go. A character writes only without Ctrl, Alt and the logo key.
    pub fn press(&mut self, key: Key, modifiers: Modifiers) {
        let writes = !(modifiers.control() || modifiers.alt() || modifiers.logo());
        let text = match &key {
            Key::Character(text) if writes => Some(text.clone()),
            Key::Named(key::Named::Space) if writes => Some(" ".into()),
            _ => None,
        };
        let physical_key = key::Physical::Unidentified(key::NativeCode::Unidentified);
        self.send(Event::Keyboard(keyboard::Event::ModifiersChanged(
            modifiers,
        )));
        self.send(Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key.clone(),
            physical_key,
            location: Location::Standard,
            modifiers,
            text,
            repeat: false,
        }));
        self.send(Event::Keyboard(keyboard::Event::KeyReleased {
            key: key.clone(),
            modified_key: key,
            physical_key,
            location: Location::Standard,
            modifiers,
        }));
        self.send(Event::Keyboard(keyboard::Event::ModifiersChanged(
            Modifiers::empty(),
        )));
    }

    /// Presses a key such as Tab, without others.
    pub fn named(&mut self, key: key::Named) {
        self.press(Key::Named(key), Modifiers::empty());
    }

    /// Copies a text as another program would, for the view to paste.
    pub fn copy(&mut self, text: impl Into<String>) {
        self.clipboard.0 = Some(text.into());
    }

    /// What was copied last.
    pub fn copied(&self) -> Option<&str> {
        self.clipboard.0.as_deref()
    }

    /// Types letter by letter.
    pub fn write(&mut self, text: &str) {
        for letter in text.chars() {
            self.press(
                Key::Character(letter.to_string().into()),
                Modifiers::empty(),
            );
        }
    }

    /// Moves the pointer.
    pub fn point(&mut self, at: Point) {
        self.cursor = Cursor::Available(at);
        self.send(Event::Mouse(mouse::Event::CursorMoved { position: at }));
    }

    /// What the pointer looks like where it is, such as a hand over something to press.
    pub fn interaction(&self) -> mouse::Interaction {
        self.interaction
    }

    /// Where somebody writes, as the keyboard of the system hears it, since the last frame.
    pub fn input_method(&self) -> InputMethod {
        self.input_method.clone()
    }

    /// Moves the pointer there and presses the button.
    pub fn hold(&mut self, at: Point, button: Button) {
        self.point(at);
        self.send(Event::Mouse(mouse::Event::ButtonPressed(button)));
    }

    /// Lets the button go where the pointer is.
    pub fn let_go(&mut self, button: Button) {
        self.send(Event::Mouse(mouse::Event::ButtonReleased(button)));
    }

    /// Clicks with the left button.
    pub fn click(&mut self, at: Point) {
        self.hold(at, Button::Left);
        self.let_go(Button::Left);
    }

    /// Turns the wheel, down when `lines` is below 0.
    pub fn wheel(&mut self, at: Point, lines: f32) {
        // A pointer that rests sends no move. iced takes one for the end of a turn of the wheel when
        // the computer is slow.
        if self.cursor.position() != Some(at) {
            self.point(at);
        }
        let delta = mouse::ScrollDelta::Lines { x: 0.0, y: lines };
        self.send(Event::Mouse(mouse::Event::WheelScrolled { delta }));
    }

    /// Lets an operation look at the view, or change its focus or scrolling.
    pub fn operate(&mut self, operation: &mut dyn Operation) {
        let cache = std::mem::take(&mut self.cache);
        let mut page =
            UserInterface::build((self.view)(&self.app), self.size, cache, &mut self.renderer);
        page.operate(&self.renderer, operation);
        self.cache = page.into_cache();
    }

    /// What an operation finds out, for example which field has the focus.
    pub fn result<T: 'static>(&mut self, operation: impl Operation<T> + 'static) -> Option<T> {
        let mut next: Box<dyn Operation<T>> = Box::new(operation);
        loop {
            self.operate(&mut widget::operation::black_box(next.as_mut()));
            match next.finish() {
                Outcome::None => return None,
                Outcome::Some(found) => return Some(found),
                Outcome::Chain(more) => next = more,
            }
        }
    }

    /// The texts in sight with their places, in the order of the view.
    pub fn texts(&mut self) -> Vec<(String, Rectangle)> {
        let mut texts = Texts {
            found: Vec::new(),
            clip: Rectangle::with_size(self.size),
            moved: Vector::ZERO,
            next: None,
        };
        self.operate(&mut texts);
        texts.found
    }

    /// The middle of a text in sight.
    ///
    /// # Panics
    /// When it is not in sight.
    pub fn find(&mut self, wanted: &str) -> Point {
        let texts = self.texts();
        let found = texts.iter().find(|(text, _)| text == wanted);
        let Some((_, place)) = found else {
            panic!("{wanted:?} is not in sight, only {texts:?}");
        };
        place.center()
    }

    /// Draws the view without a frame of its own and lets `look` see what is drawn.
    pub(crate) fn draw<T>(
        &mut self,
        theme: &Theme,
        look: impl FnOnce(&mut Renderer, Size) -> T,
    ) -> T {
        let cache = std::mem::take(&mut self.cache);
        let mut page =
            UserInterface::build((self.view)(&self.app), self.size, cache, &mut self.renderer);
        let event = Event::Window(window::Event::RedrawRequested(self.now));
        let _ = page.update(
            &[event],
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut Vec::new(),
        );
        let style = renderer::Style {
            text_color: iced_core::theme::Base::base(theme).text_color,
        };
        page.draw(&mut self.renderer, theme, &style, self.cursor);
        // Before the page is gone, because its texts are gone with it.
        let seen = look(&mut self.renderer, self.size);
        self.cache = page.into_cache();
        seen
    }

    /// The window as a picture: its size in dots, and four bytes for each dot (RGBA).
    pub fn picture(&mut self, theme: &Theme, scale: f32) -> (Size<u32>, Vec<u8>) {
        let ground = iced_core::theme::Base::base(theme).background_color;
        self.draw(theme, |renderer, window| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a window is small"
            )]
            let size = Size::new(
                (window.width * scale).ceil() as u32,
                (window.height * scale).ceil() as u32,
            );
            (size, renderer.screenshot(size, scale, ground))
        })
    }

    /// The size of the window.
    pub fn size(&self) -> Size {
        self.size
    }
}

/// Collects texts, minus what a scrollable hides.
struct Texts {
    found: Vec<(String, Rectangle)>,
    clip: Rectangle,
    /// How far the content is scrolled. The view reports places without that.
    moved: Vector,
    /// The scrollable whose content comes next.
    next: Option<(Rectangle, Vector)>,
}

impl Operation for Texts {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        let (clip, moved) = (self.clip, self.moved);
        if let Some((next, more)) = self.next.take() {
            self.clip = clip.intersection(&(next - moved)).unwrap_or_default();
            self.moved = moved + more;
        }
        visit(self);
        (self.clip, self.moved) = (clip, moved);
    }

    fn text(&mut self, _: Option<&Id>, bounds: Rectangle, text: &str) {
        if let Some(seen) = (bounds - self.moved).intersection(&self.clip) {
            self.found.push((text.to_owned(), seen));
        }
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        _: Rectangle,
        moved: Vector,
        _: &mut dyn widget::operation::Scrollable,
    ) {
        self.next = Some((bounds, moved));
    }
}

#[cfg(test)]
mod tests;

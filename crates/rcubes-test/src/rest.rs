//! A window at rest draws nothing.

use std::time::Duration;

use iced_core::window::RedrawRequest;

use crate::Rig;

const STEP: Duration = Duration::from_millis(50);
/// So long may a movement go on that was started by the last event.
const SETTLE: Duration = Duration::from_secs(2);
const WATCH: Duration = Duration::from_secs(2);

impl<App, Message: Send + 'static> Rig<App, Message> {
    /// Leaves the window alone and says if it still asks for frames after 2 seconds.
    ///
    /// It moves [`Rig::now`] on. A view that reads the clock by itself does not notice that. It also
    /// does not see what the program does beside the view: a subscription to every frame or a clock.
    /// A field with the focus is no window at rest, because its caret blinks.
    pub fn restless(&mut self) -> Option<String> {
        let start = self.now;
        while self.now < start + SETTLE + WATCH {
            self.now += STEP;
            let wish = self.frame();
            let after = self.now - start;
            if after <= SETTLE || wish == RedrawRequest::Wait {
                continue;
            }
            let when = match wish {
                RedrawRequest::At(at) => {
                    format!("in {:?}", at.saturating_duration_since(self.now))
                }
                _ => "at once".to_owned(),
            };
            return Some(format!(
                "after {after:?} without an event the window wants to be drawn again {when}"
            ));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use iced_core::layout::{Limits, Node};
    use iced_core::widget::Tree;
    use iced_core::{
        Clipboard, Event, Layout, Length, Rectangle, Shell, Size, Theme, Widget, mouse, renderer,
        window,
    };
    use iced_runtime::Task;
    use iced_widget::Renderer;

    use super::*;
    use crate::Element;

    /// Asks for the next frame until its time is over.
    struct Spinner {
        until: std::time::Instant,
    }

    impl Widget<(), Theme, Renderer> for Spinner {
        fn size(&self) -> Size<Length> {
            Size::new(Length::Shrink, Length::Shrink)
        }

        fn layout(&mut self, _: &mut Tree, _: &Renderer, _: &Limits) -> Node {
            Node::new(Size::new(10.0, 10.0))
        }

        fn update(
            &mut self,
            _: &mut Tree,
            event: &Event,
            _: Layout<'_>,
            _: mouse::Cursor,
            _: &Renderer,
            _: &mut dyn Clipboard,
            shell: &mut Shell<'_, ()>,
            _: &Rectangle,
        ) {
            if let Event::Window(window::Event::RedrawRequested(now)) = event
                && *now < self.until
            {
                shell.request_redraw_at(*now + Duration::from_millis(16));
            }
        }

        fn draw(
            &self,
            _: &Tree,
            _: &mut Renderer,
            _: &Theme,
            _: &renderer::Style,
            _: Layout<'_>,
            _: mouse::Cursor,
            _: &Rectangle,
        ) {
        }
    }

    fn found(turns: Duration) -> Option<String> {
        let until = std::time::Instant::now() + turns;
        let view = |until: &std::time::Instant| Element::new(Spinner { until: *until });
        Rig::new(until, view, |_, ()| Task::none(), (100.0, 100.0)).restless()
    }

    #[test]
    fn a_picture_that_turns_for_ever_is_found() {
        let found = found(Duration::from_secs(60)).expect("it still turns");
        assert!(found.ends_with("drawn again in 16ms"), "{found}");
    }

    #[test]
    fn a_short_movement_is_none_of_it() {
        assert_eq!(found(Duration::from_secs(1)), None);
    }
}

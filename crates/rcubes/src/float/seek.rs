//! A menu in which typing searches.

use iced_core::keyboard::{self, Modifiers, key::Named};
use iced_core::{Event, InputMethod, Rectangle, Shell, Size, input_method, window};
use unicode_segmentation::UnicodeSegmentation;

use super::open::{Open, changed, is_key};
use crate::focus::writes;

/// What somebody typed in a menu that [searches](super::Menu::on_type).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Typed {
    /// This comes behind what is typed already.
    Text(String),
    /// The last letter goes.
    Back,
    /// All of it goes.
    Clear,
}

impl Typed {
    /// Does it with the text that the program keeps.
    pub fn change(&self, typed: &mut String) {
        match self {
            Self::Text(text) => typed.push_str(text),
            // A letter with its accent, or a sign of several parts, goes as one.
            Self::Back => {
                let last = typed.grapheme_indices(true).next_back();
                typed.truncate(last.map_or(0, |(at, _)| at));
            }
            Self::Clear => typed.clear(),
        }
    }
}

/// The message for what was typed.
pub(super) type OnType<'a, Message> = Box<dyn Fn(Typed) -> Message + 'a>;

/// What a key writes. A dead key writes with the one after it.
fn written(event: &Event) -> Option<String> {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            text: Some(text),
            modifiers,
            ..
        }) if writes(*modifiers) => Some(seen(text)),
        Event::InputMethod(input_method::Event::Commit(text)) => Some(seen(text)),
        _ => None,
    }
    .filter(|text| !text.is_empty())
}

fn seen(text: &str) -> String {
    text.chars().filter(|sign| !sign.is_control()).collect()
}

fn is_back(event: &Event) -> bool {
    matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { modifiers, .. })
        if is_key(event, &[Named::Backspace]) && (*modifiers - Modifiers::SHIFT).is_empty())
}

impl<Message: Clone> Open<'_, Message> {
    /// What an event means for the search. Says whether it is done with.
    pub(super) fn seek(
        &mut self,
        event: &Event,
        on_type: &OnType<'_, Message>,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if !self.state.seeks {
            return false;
        }
        match event {
            Event::Window(window::Event::RedrawRequested(_)) => {
                self.state.behind = false;
                // It has no caret, so an input method writes at the control.
                shell.request_input_method(&InputMethod::Enabled {
                    cursor: Rectangle::new(
                        self.face.position(),
                        Size::new(1.0, self.face.height.max(1.0)),
                    ),
                    purpose: input_method::Purpose::Normal,
                    preedit: self.state.preedit.as_ref().map(|preedit| preedit.as_ref()),
                });
                return false;
            }
            Event::Window(window::Event::Unfocused)
            | Event::InputMethod(input_method::Event::Closed) => self.state.preedit = None,
            Event::InputMethod(input_method::Event::Preedit(content, selection)) => {
                self.state.preedit = Some(input_method::Preedit {
                    content: content.clone(),
                    selection: selection.clone(),
                    text_size: None,
                });
                shell.request_redraw();
                shell.capture_event();
                return true;
            }
            Event::InputMethod(input_method::Event::Commit(_)) => self.state.preedit = None,
            _ => {}
        }
        if self.state.turned.swallows(event) {
            // It is held since before the menu opened, or it has just cleared the text.
            return false;
        }
        let going = self.state.going;
        let typed = if going && is_key(event, &[Named::Escape]) {
            self.state.turned.note(event);
            Typed::Clear
        } else if is_back(event) {
            if !going {
                shell.capture_event();
                return true;
            }
            Typed::Back
        } else if self.state.behind && is_key(event, &[Named::Enter]) {
            // Nobody has seen yet what this would take. The next Enter does it.
            shell.capture_event();
            return true;
        } else {
            match written(event) {
                // Space chooses until something is typed.
                Some(text) if going || !text.trim().is_empty() => Typed::Text(text),
                _ => return false,
            }
        };
        self.state.down.follow(event);
        let before = self.told();
        self.state.going = typed != Typed::Clear;
        self.state.behind = true;
        self.state.typing();
        self.tell(&before, shell);
        shell.publish(on_type(typed));
        changed(shell);
        shell.capture_event();
        true
    }
}

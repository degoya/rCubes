//! Pages to look at instead of items to work on, for the print preview. The pointer moves them, there
//! is nothing beyond their edge, and the keys and the wheel turn them.

use std::hash::Hash;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::{Font, Shell, Size, Vector, text};
use iced_widget::graphics::geometry;

use super::hand::Hand;
use super::widget::Surface;

/// How much of what is in sight an arrow moves.
const PART: f32 = 0.15;

/// What somebody wants to see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Turn {
    Back,
    Next,
    First,
    Last,
    /// The page as a whole.
    Whole,
    /// The page as wide as there is room.
    Wide,
}

type Turns<'a, Message> = Box<dyn Fn(Turn) -> Option<Message> + 'a>;
type Came<'a, Message> = Box<dyn Fn(f32) -> Message + 'a>;

pub(crate) struct Sheets<'a, Message> {
    /// None at the end.
    pub turn: Turns<'a, Message>,
    /// How large a view is that was only a wish.
    pub came: Came<'a, Message>,
    /// The board has another size now, and what is in sight was no wish any more. It says from where
    /// on the pages were seen.
    pub resized: Came<'a, Message>,
    /// Whether the program knows what came of its wish.
    pub knows: bool,
    /// The number of the first page that is there, and how many the document has.
    pub first: usize,
    pub count: usize,
}

impl<K, Message, R> Surface<'_, K, Message, R>
where
    K: Clone + Eq + Hash + 'static,
    R: text::Renderer<Font = Font> + geometry::Renderer + 'static,
{
    /// Whether there is a page to turn to.
    pub(super) fn turn(&self, turn: Turn, shell: &mut Shell<'_, Message>) -> bool {
        let sheets = self.own.sheets.as_ref();
        let message = sheets.and_then(|sheets| (sheets.turn)(turn));
        let turns = message.is_some();
        if let Some(message) = message {
            shell.publish(message);
        }
        turns
    }

    /// The wheel is at the end of a page. A smooth one comes in many small steps.
    pub(super) fn wheel_turns(&self, hand: &mut Hand<K>, by: f32, shell: &mut Shell<'_, Message>) {
        if hand.turned * by < 0.0 {
            hand.turned = 0.0;
        }
        hand.turned += by;
        if hand.turned.abs() >= 1.0 {
            let turn = if hand.turned > 0.0 {
                Turn::Back
            } else {
                Turn::Next
            };
            hand.turned = 0.0;
            self.turn(turn, shell);
        }
    }

    /// The keys that turn pages and move them. The others are for the program or the board.
    pub(super) fn sheet_key(
        &self,
        hand: &mut Hand<K>,
        (key, modifiers): (&Key, Modifiers),
        size: Size,
        shell: &mut Shell<'_, Message>,
    ) -> Option<bool> {
        let bare = modifiers.is_empty();
        let named = match key {
            Key::Named(named) if bare => *named,
            Key::Character(letter) if bare && matches!(letter.as_str(), "1" | "2") => {
                let turn = if letter == "1" {
                    Turn::Whole
                } else {
                    Turn::Wide
                };
                self.turn(turn, shell);
                return Some(true);
            }
            // Those that come closer.
            Key::Character(_) if !modifiers.command() => return None,
            _ => return Some(false),
        };
        let (way, turn) = match named {
            Named::PageUp => (None, Turn::Back),
            Named::PageDown => (None, Turn::Next),
            Named::Home => (None, Turn::First),
            Named::End => (None, Turn::Last),
            Named::ArrowUp => (Some(Vector::new(0.0, -1.0)), Turn::Back),
            Named::ArrowDown => (Some(Vector::new(0.0, 1.0)), Turn::Next),
            Named::ArrowLeft => (Some(Vector::new(-1.0, 0.0)), Turn::Back),
            Named::ArrowRight => (Some(Vector::new(1.0, 0.0)), Turn::Next),
            _ => return Some(false),
        };
        if let Some(way) = way {
            let plan = self.plan(hand.view, size);
            let by = Vector::new(way.x * size.width, way.y * size.height) * PART;
            if self.shows_anew(hand, size, plan.shifted(by), shell) {
                return Some(true);
            }
        }
        self.turn(turn, shell);
        Some(true)
    }
}

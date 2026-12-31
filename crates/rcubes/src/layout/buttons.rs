//! The row of buttons below a dialog or a form.

use iced_core::layout::Limits;
use iced_core::text::Renderer;
use iced_core::{Font, Length, Point, Size};

use super::placed::Placed;
use crate::Element;
use crate::focus::Marked;
use crate::input::{self, Button, Kind};
use crate::look;
use crate::theme::{Density, space};

/// Rounding of the widths.
const SLACK: f32 = 0.01;

/// The buttons of a dialog or a form, in whatever order they are given. They stand in the order of
/// Windows: at the right what the window is for, the other answers, Cancel and Apply; at the left
/// what does not answer, such as Help. Where one line is too narrow they take more.
///
/// The arrows go from one to the next, Enter and Space press.
#[derive(Debug, Clone)]
pub struct Buttons<Message> {
    /// Before what the window is for, such as Back.
    pub(super) before: Vec<Button<Message>>,
    pub(super) accept: Option<Button<Message>>,
    danger: bool,
    pub(super) others: Vec<Button<Message>>,
    pub(super) cancel: Option<(Marked, Message)>,
    apply: Option<Button<Message>>,
    pub(super) apart: Vec<Button<Message>>,
    density: Density,
    /// Why what it is for cannot be done now.
    pub(super) why: Option<String>,
    /// How the program draws what the window is for, the same where something is lost, and the others.
    pub(super) looks: Option<Box<[look::Button; 3]>>,
}

impl<Message> Default for Buttons<Message> {
    fn default() -> Self {
        Self {
            before: Vec::new(),
            accept: None,
            danger: false,
            others: Vec::new(),
            cancel: None,
            apply: None,
            apart: Vec::new(),
            density: Density::default(),
            why: None,
            looks: None,
        }
    }
}

impl<Message> Buttons<Message> {
    /// No button yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// What the dialog is for, such as Save. Without a message it is disabled, like every other one.
    #[must_use]
    pub fn accept(mut self, words: impl Into<Marked>, on_press: Option<Message>) -> Self {
        self.accept = Some(input::button(words, on_press).kind(Kind::Main));
        self.danger = false;
        self
    }

    /// The same where something is lost. Its words name the deed. A dialog then opens with the
    /// focus on Cancel, or on the last of the other answers when there is no Cancel.
    #[must_use]
    pub fn danger(mut self, words: impl Into<Marked>, on_press: Option<Message>) -> Self {
        self.accept = Some(input::button(words, on_press).kind(Kind::Danger));
        self.danger = true;
        self
    }

    /// One more answer, such as Don't save. Several stand in the order they are given.
    #[must_use]
    pub fn other(mut self, words: impl Into<Marked>, on_press: Option<Message>) -> Self {
        self.others.push(input::button(words, on_press));
        self
    }

    /// Leaves everything as it is. Escape does the same in a dialog.
    #[must_use]
    pub fn cancel(mut self, words: impl Into<Marked>, on_press: Message) -> Self {
        self.cancel = Some((words.into(), on_press));
        self
    }

    /// Does it and leaves the dialog open.
    #[must_use]
    pub fn apply(mut self, words: impl Into<Marked>, on_press: Option<Message>) -> Self {
        self.apply = Some(input::button(words, on_press));
        self
    }

    /// Something that is no answer, such as Help or Reset. It stands at the left and comes last
    /// for Tab.
    #[must_use]
    pub fn apart(mut self, words: impl Into<Marked>, on_press: Option<Message>) -> Self {
        self.apart.push(input::button(words, on_press));
        self
    }

    /// How high they are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }
}

impl<'a, Message, R> From<Buttons<Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(buttons: Buttons<Message>) -> Self {
        let cancel = buttons
            .cancel
            .map(|(words, on)| input::button(words, Some(on)));
        let others = buttons.others.len();
        let safe = if !buttons.danger {
            None
        } else if cancel.is_some() {
            Some(1 + others)
        } else {
            others.checked_sub(1).map(|last| 1 + last)
        };
        let first = buttons.before.len();
        let safe = safe.map(|at| at + first);
        let deed = first..first + 1 + others;
        let answers = buttons.before.into_iter().chain(buttons.accept);
        let answers = answers.chain(buttons.others);
        let answers: Vec<_> = answers.chain(cancel).chain(buttons.apply).collect();
        let count = answers.len();
        let all = answers.into_iter().chain(buttons.apart).enumerate();
        let parts = all.map(|(at, button)| {
            let button = match &buttons.looks {
                Some(looks) => {
                    let which = match button.kind {
                        Kind::Main => 0,
                        Kind::Danger => 1,
                        Kind::Secondary | Kind::Quiet => 2,
                    };
                    button.look_or(|| looks[which].clone())
                }
                None => button,
            };
            let mut stop = button.density(buttons.density).stop();
            if stop.info.state.disabled && deed.contains(&at) {
                stop.info.description.clone_from(&buttons.why);
            }
            if safe == Some(at) { stop.safe() } else { stop }.into()
        });
        let parts: Vec<_> = parts.collect();
        let all = parts.len();
        Self::new(Placed {
            parts,
            place: Box::new(move |lay, room| {
                let limits = Limits::new(Size::ZERO, room);
                let sizes: Vec<_> = (0..all).map(|at| lay(at, limits)).collect();
                arrange(&sizes, count, room.width)
            }),
            keys: Vec::new(),
            row: true,
            width: Length::Fill,
        })
    }
}

/// The answers come first and stand at the right, the others at the left: all on one line if they
/// fit, else on lines of their own.
fn arrange(sizes: &[Size], answers: usize, room: f32) -> (Size, Vec<Point>) {
    let width = |line: &[Size]| {
        let all = line
            .iter()
            .map(|size| size.width + space::SMALL)
            .sum::<f32>();
        (all - space::SMALL).max(0.0)
    };
    let height = |line: &[Size]| line.iter().map(|size| size.height).fold(0.0, f32::max);
    let one = width(sizes) <= room + SLACK;
    let room = if room.is_finite() { room } else { width(sizes) };
    let (mut places, mut y) = (Vec::with_capacity(sizes.len()), 0.0);
    let (right, left) = sizes.split_at(answers);
    for (mut rest, at_right) in [(right, true), (left, false)] {
        while !rest.is_empty() {
            let fits = |count: &usize| width(&rest[..*count]) <= room + SLACK;
            let count = (1..=rest.len()).take_while(fits).last().unwrap_or(1);
            let (line, more) = rest.split_at(count);
            let high = height(if one { sizes } else { line });
            let mut x = if at_right { room - width(line) } else { 0.0 };
            for size in line {
                places.push(Point::new(x, y + (high - size.height) / 2.0));
                x += size.width + space::SMALL;
            }
            if !one {
                y += high + space::SMALL;
            }
            rest = more;
        }
    }
    let high = if one { height(sizes) } else { y - space::SMALL };
    (Size::new(room, high), places)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arranged(widths: &[f32], answers: usize, room: f32) -> (f32, Vec<(f32, f32)>) {
        let sizes: Vec<_> = widths.iter().map(|width| Size::new(*width, 28.0)).collect();
        let (size, places) = arrange(&sizes, answers, room);
        (size.height, places.iter().map(|at| (at.x, at.y)).collect())
    }

    #[test]
    fn answers_stand_at_the_right_and_the_others_at_the_left() {
        let all = arranged(&[60.0, 80.0, 40.0], 2, 300.0);
        assert_eq!(all, (28.0, vec![(152.0, 0.0), (220.0, 0.0), (0.0, 0.0)]));
        assert_eq!(arranged(&[], 0, 300.0), (0.0, vec![]));
    }

    #[test]
    fn without_room_they_take_more_lines() {
        let lines = arranged(&[60.0, 80.0, 40.0, 50.0], 3, 160.0);
        let wanted = vec![(12.0, 0.0), (80.0, 0.0), (120.0, 36.0), (0.0, 72.0)];
        assert_eq!(lines, (100.0, wanted));
        let stacked = arranged(&[60.0, 80.0], 2, 90.0);
        assert_eq!(stacked, (64.0, vec![(30.0, 0.0), (10.0, 36.0)]));
    }
}
